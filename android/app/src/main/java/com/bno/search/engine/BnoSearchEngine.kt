package com.bno.search.engine

import com.bno.search.data.model.AlgorithmKind
import com.bno.search.data.model.BnoRecord
import com.bno.search.data.model.MatchReason
import com.bno.search.data.model.SearchHit
import com.bno.search.data.model.SearchOptions
import com.bno.search.data.model.SearchResponse
import com.bno.search.engine.algorithms.Bitap
import com.bno.search.engine.algorithms.BkTree
import com.bno.search.engine.algorithms.Bm25DocFields
import com.bno.search.engine.algorithms.Bm25fIndex
import com.bno.search.engine.algorithms.CodeMatchKind
import com.bno.search.engine.algorithms.DamerauLevenshtein
import com.bno.search.engine.algorithms.ExactCodeIndex
import com.bno.search.engine.algorithms.JaroWinkler
import com.bno.search.engine.algorithms.NGramIndex
import com.bno.search.engine.algorithms.QwertzWeighted
import com.bno.search.engine.algorithms.SymSpellIndex
import com.bno.search.engine.text.HungarianStemmer
import com.bno.search.engine.text.Phonetics
import com.bno.search.engine.text.TextNormalize
import java.util.Locale
import java.util.concurrent.CompletableFuture
import kotlin.math.abs
import kotlin.math.ln
import kotlin.math.max
import kotlin.math.min

/**
 * A teljes BNO-10 keresőmotor, 1:1 Kotlin port a Windows bno_search/src/engine.rs-ből.
 * Mind a 12 algoritmust és a kalibrált Hybrid Ensemble (RRF) fúziót tartalmazza.
 */
class BnoSearchEngine private constructor(
    private val records: List<BnoRecord>,
    private val docs: Array<IndexedDoc>,
    private val chaptersList: List<String>,
    private val vocab: List<String>,
    private val termToDocs: Array<IntArray>,
    private val termIdf: FloatArray,
    private val stemPostings: HashMap<String, IntArray>,
    private val phoneticStrictPostings: HashMap<String, IntArray>,
    private val phoneticLoosePostings: HashMap<String, IntArray>,
    private val codeIndex: ExactCodeIndex,
    private val symspell: SymSpellIndex,
    private val bkTree: BkTree,
    private val ngram: NGramIndex,
    private val bm25f: Bm25fIndex,
    val buildTimeMs: Long,
) {
    private class IndexedDoc(
        val officialNorm: String,
        val officialCore: String,
        val isKmn: Boolean,
        val isPrimaryCode: Boolean,
        val hasEgyeb: Boolean,
        val desc3Norm: String,
        val latinNorm: String,
        val synonymsNorm: List<String>,
        val blobNorm: String,
        val primaryWords: List<String>,
        val words: List<String>,
        val stems: List<String>,
        val phoneticsStrict: List<String>,
        val phoneticsLoose: List<String>,
    )

    private data class InternalSearchResult(
        val hits: MutableList<SearchHit>,
        val evaluated: Int,
        val corrections: List<Pair<String, String>>,
    )

    val recordCount: Int get() = records.size
    val vocabSize: Int get() = vocab.size
    val chapters: List<String> get() = chaptersList

    fun findByDisplayCode(code: String): BnoRecord? {
        val trimmed = code.trim()
        if (trimmed.isEmpty()) return null

        // 1. Pontos display_code egyezés
        records.firstOrNull { it.displayCode.equals(trimmed, ignoreCase = true) }?.let { return it }

        // 2. Pontos NEAK kód egyezés (pont és szóköz nélkül)
        val compact = trimmed.filter { it.isLetterOrDigit() && it.code < 128 }.uppercase(Locale.ROOT)
        if (compact.isEmpty()) return null
        records.firstOrNull { it.code.equals(compact, ignoreCase = true) }?.let { return it }

        // 3. Prefix egyezés (pl. J06.9 -> J0690, I10.H -> I10H0, E11.9 -> E1190)
        records.firstOrNull { it.code.uppercase(Locale.ROOT).startsWith(compact) }?.let { return it }

        // 4. 3-jegyű BNO csoport fallback (pl. K35.8 -> K35.90 / H0 / első K35 tétel)
        if (compact.length >= 3) {
            val group3 = compact.substring(0, 3)
            val preferred90 = "${group3}90"
            records.firstOrNull { it.code.equals(preferred90, ignoreCase = true) }?.let { return it }
            val preferredH0 = "${group3}H0"
            records.firstOrNull { it.code.equals(preferredH0, ignoreCase = true) }?.let { return it }
            records.firstOrNull { it.code3.equals(group3, ignoreCase = true) }?.let { return it }
        }
        return null
    }

    fun relatedInGroup(code3: String, excludeDisplayCode: String, limit: Int): List<BnoRecord> {
        if (code3.isEmpty()) return emptyList()
        val res = ArrayList<BnoRecord>(limit)
        for (r in records) {
            if (r.code3.equals(code3, ignoreCase = true) &&
                !r.displayCode.equals(excludeDisplayCode, ignoreCase = true)
            ) {
                res.add(r)
                if (res.size >= limit) break
            }
        }
        return res
    }

    fun recordsInChapter(chapter: String, limit: Int): List<SearchHit> {
        val res = ArrayList<SearchHit>(limit)
        for (docId in records.indices) {
            val r = records[docId]
            if (r.chapter == chapter) {
                res.add(SearchHit(docId, r, 100.0f, emptyList()))
                if (res.size >= limit) break
            }
        }
        return res
    }

    fun search(rawQuery: String, opts: SearchOptions = SearchOptions()): SearchResponse {
        val startNs = System.nanoTime()
        val trimmed = rawQuery.trim()
        val normQuery = TextNormalize.normalizeText(trimmed)

        if (normQuery.isEmpty()) {
            return SearchResponse(
                query = trimmed,
                normalizedQuery = "",
                algorithm = opts.algorithm,
                elapsedUs = (System.nanoTime() - startNs) / 1000L,
                candidatesEvaluated = 0,
                corrections = emptyList(),
                hits = emptyList(),
            )
        }

        val res = when (opts.algorithm) {
            AlgorithmKind.HybridEnsemble -> searchHybrid(trimmed, normQuery, opts)
            AlgorithmKind.ExactCode -> searchExactCode(trimmed, opts)
            AlgorithmKind.SymSpell -> searchSymSpell(normQuery, opts)
            AlgorithmKind.DamerauLevenshtein -> searchDamerau(normQuery, opts)
            AlgorithmKind.QwertzWeighted -> searchQwertz(normQuery, opts)
            AlgorithmKind.JaroWinkler -> searchJaroWinkler(normQuery, opts)
            AlgorithmKind.BkTree -> searchBkTree(normQuery, opts)
            AlgorithmKind.NGram -> searchNGram(normQuery, opts)
            AlgorithmKind.Bm25f -> searchBm25f(normQuery, opts)
            AlgorithmKind.BitapFuzzy -> searchBitap(normQuery, opts)
            AlgorithmKind.Phonetic -> searchPhonetic(normQuery, opts)
            AlgorithmKind.HungarianStem -> searchHungarianStem(normQuery, opts)
        }

        val ch = chapterFilterStr(opts)
        val filtered = if (ch != null) {
            res.hits.filter { it.record.chapter == ch }
        } else {
            res.hits
        }
        val finalHits = if (filtered.size > opts.limit) filtered.subList(0, opts.limit) else filtered

        return SearchResponse(
            query = trimmed,
            normalizedQuery = normQuery,
            algorithm = opts.algorithm,
            elapsedUs = (System.nanoTime() - startNs) / 1000L,
            candidatesEvaluated = res.evaluated,
            corrections = res.corrections,
            hits = finalHits,
        )
    }

    // -------------------------------------------------------------------------
    // 1. Exact Code & Hierarchical Fallback
    // -------------------------------------------------------------------------
    private fun searchExactCode(rawQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val fetch = if (ch != null) 500 else max(opts.limit, 50)
        val matches = codeIndex.search(rawQuery, fetch)
            .filter { matchesChapter(it.docId, ch) }
            .take(max(opts.limit, 50))
        val hits = matches.mapTo(ArrayList(matches.size)) { m ->
            val detail = when (m.kind) {
                CodeMatchKind.Exact -> "Pontos BNO kód egyezés"
                CodeMatchKind.Prefix -> "BNO kód prefix egyezés"
                CodeMatchKind.HierarchicalFallback -> "Hierarchikus 3-jegyű BNO csoport fallback"
            }
            makeHit(
                m.docId,
                m.score * 100.0f,
                listOf(MatchReason("BNO Kód", detail, m.score * 100.0f)),
            )
        }
        return InternalSearchResult(hits, matches.size, emptyList())
    }

    // -------------------------------------------------------------------------
    // 2. SymSpell (D <= 2)
    // -------------------------------------------------------------------------
    private fun searchSymSpell(normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val tokens = TextNormalize.tokenize(normQuery)
        val docScores = HashMap<Int, Float>()
        val corrections = ArrayList<Pair<String, String>>()
        var evaluated = 0

        for (tok in tokens) {
            val maxD = if (tok.length >= 5) 2 else 1
            val suggs = symspell.lookup(tok, maxD)
            evaluated += suggs.size
            val best = suggs.firstOrNull() ?: continue
            val bestDist = best.distance
            val bestDf = best.docFreq
            if (bestDist > 0) {
                corrections.add(tok to best.term)
            }
            val maxUseDist = when {
                bestDist == 0 && bestDf >= 3 -> 0
                bestDist == 0 -> 1
                else -> bestDist
            }
            val perTok = HashMap<Int, Float>()
            for (s in suggs.asSequence().filter { it.distance <= maxUseDist }.take(20)) {
                val baseW = when (s.distance) {
                    0 -> 1.0f
                    1 -> if (bestDist == 0) 0.40f else 0.78f
                    else -> 0.52f
                }
                val w = baseW * termIdf[s.termId]
                for (d in termToDocs[s.termId]) {
                    if (matchesChapter(d, ch)) {
                        val cur = perTok[d]
                        if (cur == null || w > cur) perTok[d] = w
                    }
                }
            }
            for ((d, w) in perTok) {
                docScores[d] = (docScores[d] ?: 0f) + w
            }
        }

        val hits = finalizeSimpleScores(docScores, "SymSpell", max(opts.limit, 50))
        return InternalSearchResult(hits, evaluated, corrections)
    }

    // -------------------------------------------------------------------------
    // 3. True Damerau-Levenshtein
    // -------------------------------------------------------------------------
    private fun searchDamerau(normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val tokens = TextNormalize.tokenize(normQuery)
        val candidates = gatherFastCandidates(normQuery, tokens, 260, ch)
        val scored = ArrayList<SearchHit>()

        for (docId in candidates) {
            val doc = docs[docId]
            var sum = 0.0f
            for (qt in tokens) {
                var best = 0.0f
                for (dw in doc.words) {
                    if (abs(dw.length - qt.length) <= 3) {
                        val sim = DamerauLevenshtein.similarity(qt, dw)
                        if (sim > best) best = sim
                    }
                }
                sum += best
            }
            val avg = sum / max(1, tokens.size).toFloat()
            if (avg > 0.45f) {
                scored.add(
                    makeHit(
                        docId,
                        avg * 100.0f,
                        listOf(
                            MatchReason(
                                "Damerau-Levenshtein",
                                String.format(Locale.US, "Átlagos hasonlóság: %.1f%%", avg * 100.0f),
                                avg * 100.0f,
                            )
                        ),
                    )
                )
            }
        }

        scored.sortWith(HIT_COMPARATOR)
        val trimmed = if (scored.size > max(opts.limit, 50)) scored.subList(0, max(opts.limit, 50)).toMutableList() else scored
        return InternalSearchResult(trimmed, candidates.size, emptyList())
    }

    // -------------------------------------------------------------------------
    // 4. Magyar QWERTZ Weighted Edit Distance
    // -------------------------------------------------------------------------
    private fun searchQwertz(normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val tokens = TextNormalize.tokenize(normQuery)
        val candidates = gatherFastCandidates(normQuery, tokens, 260, ch)
        val scored = ArrayList<SearchHit>()

        for (docId in candidates) {
            val doc = docs[docId]
            var sum = 0.0f
            for (qt in tokens) {
                var best = 0.0f
                for (dw in doc.words) {
                    if (abs(dw.length - qt.length) <= 3) {
                        val sim = QwertzWeighted.similarity(qt, dw)
                        if (sim > best) best = sim
                    }
                }
                sum += best
            }
            val avg = sum / max(1, tokens.size).toFloat()
            if (avg > 0.48f) {
                scored.add(
                    makeHit(
                        docId,
                        avg * 100.0f,
                        listOf(
                            MatchReason(
                                "Magyar QWERTZ",
                                String.format(Locale.US, "Billentyűzet-tudatos egyezés: %.1f%%", avg * 100.0f),
                                avg * 100.0f,
                            )
                        ),
                    )
                )
            }
        }

        scored.sortWith(HIT_COMPARATOR)
        val trimmed = if (scored.size > max(opts.limit, 50)) scored.subList(0, max(opts.limit, 50)).toMutableList() else scored
        return InternalSearchResult(trimmed, candidates.size, emptyList())
    }

    // -------------------------------------------------------------------------
    // 5. Jaro-Winkler
    // -------------------------------------------------------------------------
    private fun searchJaroWinkler(normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val tokens = TextNormalize.tokenize(normQuery)
        val candidates = gatherFastCandidates(normQuery, tokens, 260, ch)
        val scored = ArrayList<SearchHit>()

        for (docId in candidates) {
            val doc = docs[docId]
            var sum = 0.0f
            for (qt in tokens) {
                var best = 0.0f
                for (dw in doc.words) {
                    val sim = JaroWinkler.similarity(qt, dw)
                    if (sim > best) best = sim
                }
                sum += best
            }
            val avg = sum / max(1, tokens.size).toFloat()
            if (avg > 0.65f) {
                scored.add(
                    makeHit(
                        docId,
                        avg * 100.0f,
                        listOf(
                            MatchReason(
                                "Jaro-Winkler",
                                String.format(Locale.US, "Prefix-súlyozott egyezés: %.1f%%", avg * 100.0f),
                                avg * 100.0f,
                            )
                        ),
                    )
                )
            }
        }

        scored.sortWith(HIT_COMPARATOR)
        val trimmed = if (scored.size > max(opts.limit, 50)) scored.subList(0, max(opts.limit, 50)).toMutableList() else scored
        return InternalSearchResult(trimmed, candidates.size, emptyList())
    }

    // -------------------------------------------------------------------------
    // 6. BK-Tree (Levenshtein Metric Tree)
    // -------------------------------------------------------------------------
    private fun searchBkTree(normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val tokens = TextNormalize.tokenize(normQuery)
        val docScores = HashMap<Int, Float>()
        val corrections = ArrayList<Pair<String, String>>()
        var evaluated = 0

        for (tok in tokens) {
            val maxD = if (tok.length >= 6) 2 else 1
            val matches = bkTree.search(tok, maxD)
            evaluated += matches.size
            val (bestTid, bestD) = matches.firstOrNull() ?: continue
            if (bestD > 0) {
                corrections.add(tok to vocab[bestTid])
            }
            val maxUseDist = when {
                bestD == 0 && termToDocs[bestTid].size >= 3 -> 0
                bestD == 0 -> 1
                else -> bestD
            }
            val perTok = HashMap<Int, Float>()
            for ((tid, dist) in matches.asSequence().filter { it.second <= maxUseDist }.take(25)) {
                val baseW = when (dist) {
                    0 -> 1.0f
                    1 -> if (bestD == 0) 0.35f else 0.75f
                    else -> 0.45f
                }
                val w = baseW * termIdf[tid]
                for (d in termToDocs[tid]) {
                    if (matchesChapter(d, ch)) {
                        val cur = perTok[d]
                        if (cur == null || w > cur) perTok[d] = w
                    }
                }
            }
            for ((d, w) in perTok) {
                docScores[d] = (docScores[d] ?: 0f) + w
            }
        }

        val hits = finalizeSimpleScores(docScores, "BK-Tree", max(opts.limit, 50))
        return InternalSearchResult(hits, evaluated, corrections)
    }

    // -------------------------------------------------------------------------
    // 7. N-Gram (Trigram + Bigram)
    // -------------------------------------------------------------------------
    private fun searchNGram(normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val fetch = if (ch != null) 1500 else max(opts.limit, 50)
        val matches = ngram.search(normQuery, fetch)
            .filter { matchesChapter(it.first, ch) }
            .take(max(opts.limit, 50))
        val hits = matches.mapTo(ArrayList(matches.size)) { (docId, sim) ->
            makeHit(
                docId,
                sim * 100.0f,
                listOf(
                    MatchReason(
                        "N-Gram",
                        String.format(Locale.US, "Trigram/Bigram Dice+lefedettség: %.1f%%", sim * 100.0f),
                        sim * 100.0f,
                    )
                ),
            )
        }
        return InternalSearchResult(hits, matches.size, emptyList())
    }

    // -------------------------------------------------------------------------
    // 8. Okapi BM25F
    // -------------------------------------------------------------------------
    private fun searchBm25f(normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val fetch = if (ch != null) 1500 else max(opts.limit, 50)
        val weighted = TextNormalize.tokenize(normQuery).map { it to 1.0f }
        val matches = bm25f.searchWeighted(weighted, fetch)
            .filter { matchesChapter(it.first, ch) }
            .take(max(opts.limit, 50))
        val hits = matches.mapTo(ArrayList(matches.size)) { (docId, score) ->
            makeHit(
                docId,
                score * 10.0f,
                listOf(
                    MatchReason(
                        "BM25F",
                        String.format(Locale.US, "Mező-súlyozott relevancia: %.2f", score),
                        score * 10.0f,
                    )
                ),
            )
        }
        return InternalSearchResult(hits, matches.size, emptyList())
    }

    // -------------------------------------------------------------------------
    // 9. Myers Bit-Parallel Fuzzy Substring (Bitap)
    // -------------------------------------------------------------------------
    private fun searchBitap(normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val tokens = TextNormalize.tokenize(normQuery)
        val candidates = gatherFastCandidates(normQuery, tokens, 260, ch)
        val scored = ArrayList<SearchHit>()

        for (docId in candidates) {
            val doc = docs[docId]
            var sum = 0.0f
            for (qt in tokens) {
                sum += Bitap.substringScore(doc.blobNorm, qt)
            }
            val avg = sum / max(1, tokens.size).toFloat()
            if (avg > 0.35f) {
                scored.add(
                    makeHit(
                        docId,
                        avg * 100.0f,
                        listOf(
                            MatchReason(
                                "Myers Bitap",
                                String.format(Locale.US, "Bit-párhuzamos részszó egyezés: %.1f%%", avg * 100.0f),
                                avg * 100.0f,
                            )
                        ),
                    )
                )
            }
        }

        scored.sortWith(HIT_COMPARATOR)
        val trimmed = if (scored.size > max(opts.limit, 50)) scored.subList(0, max(opts.limit, 50)).toMutableList() else scored
        return InternalSearchResult(trimmed, candidates.size, emptyList())
    }

    // -------------------------------------------------------------------------
    // 10. Magyar–Latin Fonetikus Motor
    // -------------------------------------------------------------------------
    private fun searchPhonetic(normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val tokens = TextNormalize.tokenize(normQuery)
        val docScores = HashMap<Int, Float>()
        var eval = 0

        for (tok in tokens) {
            val perTok = HashMap<Int, Float>()
            val ps = Phonetics.phoneticStrict(tok)
            phoneticStrictPostings[ps]?.let { list ->
                eval += list.size
                for (docId in list) {
                    if (matchesChapter(docId, ch)) perTok[docId] = 1.0f
                }
            }
            val pl = Phonetics.phoneticLoose(tok)
            phoneticLoosePostings[pl]?.let { list ->
                eval += list.size
                for (docId in list) {
                    if (matchesChapter(docId, ch) && !perTok.containsKey(docId)) {
                        perTok[docId] = 0.45f
                    }
                }
            }
            for ((d, w) in perTok) {
                docScores[d] = (docScores[d] ?: 0f) + w
            }
        }

        val hits = finalizeSimpleScores(docScores, "Fonetika", max(opts.limit, 50))
        return InternalSearchResult(hits, eval, emptyList())
    }

    // -------------------------------------------------------------------------
    // 11. Magyar Stemmer & Rövidítés-feloldó
    // -------------------------------------------------------------------------
    private fun searchHungarianStem(normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val tokens = TextNormalize.tokenize(normQuery)
        val docScores = HashMap<Int, Float>()
        var eval = 0

        for (tok in tokens) {
            val st = HungarianStemmer.stem(tok)
            stemPostings[st]?.let { list ->
                eval += list.size
                for (docId in list) {
                    if (matchesChapter(docId, ch)) {
                        docScores[docId] = (docScores[docId] ?: 0f) + 1.0f
                    }
                }
            }
        }

        val hits = finalizeSimpleScores(docScores, "Magyar Stemmer", max(opts.limit, 50))
        return InternalSearchResult(hits, eval, emptyList())
    }

    // -------------------------------------------------------------------------
    // 12. Hybrid Multi-Algorithm Ensemble (RRF + Kalibrált Mezőfúzió)
    // -------------------------------------------------------------------------
    private fun searchHybrid(rawQuery: String, normQuery: String, opts: SearchOptions): InternalSearchResult {
        val ch = chapterFilterStr(opts)
        val tokens = TextNormalize.tokenize(normQuery)
        val corrections = ArrayList<Pair<String, String>>()
        val candidates = HashSet<Int>(512)

        // A. BNO kód jelöltek — gyors út (fast-path)
        if (TextNormalize.looksLikeBnoCode(rawQuery)) {
            val fetch = if (ch != null) 500 else max(opts.limit, 60)
            val codeMatches = codeIndex.search(rawQuery, fetch)
                .filter { matchesChapter(it.docId, ch) }
                .take(max(opts.limit, 60))
            if (codeMatches.isNotEmpty()) {
                val hits = codeMatches.mapTo(ArrayList(codeMatches.size)) { m ->
                    val (pts, detail) = when (m.kind) {
                        CodeMatchKind.Exact -> 180.0f to "Pontos BNO kód egyezés"
                        CodeMatchKind.Prefix -> (115.0f * m.score) to "BNO kód prefix egyezés"
                        CodeMatchKind.HierarchicalFallback ->
                            (92.0f * m.score) to "Hierarchikus 3-jegyű BNO csoport fallback"
                    }
                    makeHit(m.docId, pts, listOf(MatchReason("BNO Kód", detail, pts)))
                }
                return InternalSearchResult(hits, codeMatches.size, emptyList())
            }
        }

        // Vegyes kód + szöveg lekérdezés támogatása (pl. "K35 vakbél")
        val codeMap = HashMap<Int, Pair<Float, CodeMatchKind>>()
        val codeNormTokens = HashSet<String>()
        val rawParts = rawQuery.split(WHITESPACE_REGEX).filter { it.isNotEmpty() }
        if (rawParts.size > 1) {
            for (part in rawParts) {
                if (TextNormalize.looksLikeBnoCode(part)) {
                    val matches = codeIndex.search(part, 120)
                    if (matches.isNotEmpty()) {
                        for (nt in TextNormalize.tokenize(TextNormalize.normalizeText(part))) {
                            codeNormTokens.add(nt)
                        }
                        for (m in matches) {
                            if (matchesChapter(m.docId, ch)) {
                                candidates.add(m.docId)
                                val cur = codeMap[m.docId]
                                if (cur == null || m.score > cur.first) {
                                    codeMap[m.docId] = m.score to m.kind
                                }
                            }
                        }
                    }
                }
            }
        }

        val textTokens = if (codeNormTokens.isEmpty()) {
            tokens
        } else {
            val filtered = tokens.filter { !codeNormTokens.contains(it) }
            if (filtered.isEmpty()) tokens else filtered
        }
        val textQuery = textTokens.joinToString(" ")
        val qCompact = textQuery.replace(" ", "")

        // B. Lekérdezés bővítése: Eredeti + Stemmer + SymSpell + Fonetika
        val bm25Groups = ArrayList<List<Pair<String, Float>>>(textTokens.size + 1)
        val phoneticScores = HashMap<Int, Float>()
        val symspellDocScores = HashMap<Int, Float>()

        for (tok in textTokens) {
            val group = ArrayList<Pair<String, Float>>(10)
            group.add(tok to 1.0f)

            val st = HungarianStemmer.stem(tok)
            if (st != tok && st.length >= 3) {
                group.add(st to 0.92f)
            }
            stemPostings[st]?.let { list ->
                if (ch != null || list.size <= MAX_DIRECT_POSTINGS) {
                    for (docId in list) {
                        if (matchesChapter(docId, ch)) candidates.add(docId)
                    }
                }
            }

            // SymSpell elírásjavítás (eredeti és stemmelt alakra is, min-distance kapuzással)
            if (tok.length >= 3) {
                val maxD = if (tok.length >= 5) 2 else 1
                var suggs = symspell.lookup(tok, maxD)
                if (suggs.isEmpty() && st != tok && st.length >= 3) {
                    suggs = symspell.lookup(st, maxD)
                }
                val best = suggs.firstOrNull()
                if (best != null) {
                    val bestDist = best.distance
                    if (bestDist > 0 && best.term != tok) {
                        corrections.add(tok to best.term)
                    }
                    val maxExpandDist = when {
                        bestDist == 0 && best.docFreq >= 3 -> 0
                        bestDist == 0 -> 1
                        else -> bestDist
                    }
                    val perTokSym = HashMap<Int, Float>()
                    for (s in suggs.asSequence().filter { it.distance <= maxExpandDist }.take(8)) {
                        val baseW = when (s.distance) {
                            0 -> 1.0f
                            1 -> if (bestDist == 0) 0.35f else 0.80f
                            else -> 0.52f
                        }
                        if (s.distance > 0) {
                            group.add(s.term to (baseW * 0.85f))
                        }
                        val w = baseW * termIdf[s.termId]
                        val postings = termToDocs[s.termId]
                        if (ch != null || postings.size <= MAX_DIRECT_POSTINGS) {
                            for (docId in postings) {
                                if (matchesChapter(docId, ch)) {
                                    candidates.add(docId)
                                    val cur = perTokSym[docId]
                                    if (cur == null || w > cur) perTokSym[docId] = w
                                }
                            }
                        }
                    }
                    for ((docId, w) in perTokSym) {
                        symspellDocScores[docId] = (symspellDocScores[docId] ?: 0f) + w
                    }
                }
            }

            // Fonetikai illesztés
            val perTokPhon = HashMap<Int, Float>()
            val ps = Phonetics.phoneticStrict(tok)
            phoneticStrictPostings[ps]?.let { list ->
                if (ch != null || list.size <= MAX_DIRECT_POSTINGS) {
                    for (docId in list) {
                        if (matchesChapter(docId, ch)) {
                            candidates.add(docId)
                            perTokPhon[docId] = 1.0f
                        }
                    }
                }
            }
            if (st != tok && st.length >= 4) {
                val psSt = Phonetics.phoneticStrict(st)
                if (psSt != ps) {
                    phoneticStrictPostings[psSt]?.let { list ->
                        if (ch != null || list.size <= MAX_DIRECT_POSTINGS) {
                            for (docId in list) {
                                if (matchesChapter(docId, ch)) {
                                    candidates.add(docId)
                                    val cur = perTokPhon[docId]
                                    if (cur == null || 0.85f > cur) perTokPhon[docId] = 0.85f
                                }
                            }
                        }
                    }
                }
            }
            val pl = Phonetics.phoneticLoose(tok)
            phoneticLoosePostings[pl]?.let { list ->
                if (ch != null || list.size <= MAX_DIRECT_POSTINGS) {
                    for (docId in list) {
                        if (matchesChapter(docId, ch)) {
                            candidates.add(docId)
                            if (!perTokPhon.containsKey(docId)) perTokPhon[docId] = 0.35f
                        }
                    }
                }
            }
            for ((docId, w) in perTokPhon) {
                phoneticScores[docId] = (phoneticScores[docId] ?: 0f) + w
            }

            bm25Groups.add(group)
        }

        // Különírt magyar összetett szó + elírás támogatása (pl. "vakbél gyuladás" -> "vakbelgyulladas")
        var compoundSymWord: String? = null
        if (textTokens.size in 2..3 && qCompact.length >= 6) {
            val maxD = if (qCompact.length >= 8) 2 else 1
            val compSuggs = symspell.lookup(qCompact, maxD)
            val best = compSuggs.firstOrNull()
            if (best != null && (best.distance <= 1 || (best.distance == 2 && qCompact.length >= 10))) {
                compoundSymWord = best.term
                val cw = if (best.distance == 0) 1.0f else 0.88f
                bm25Groups.add(listOf(best.term to cw))
                for (docId in termToDocs[best.termId]) {
                    if (matchesChapter(docId, ch)) {
                        candidates.add(docId)
                        symspellDocScores[docId] =
                            (symspellDocScores[docId] ?: 0f) + cw * termIdf[best.termId]
                    }
                }
            }
        }

        // C. Csoportosított BM25F rangsor
        val fetchK = if (ch != null) 1500 else 200
        val bm25Ranked = bm25f.searchGrouped(bm25Groups, fetchK)
            .filter { matchesChapter(it.first, ch) }
            .take(200)
        for ((docId, _) in bm25Ranked) candidates.add(docId)

        // D. N-Gram (Trigram + Bigram) rangsor
        val ngramQuery = if (codeMap.isEmpty()) normQuery else textQuery
        val ngramRanked = ngram.search(ngramQuery, fetchK)
            .filter { matchesChapter(it.first, ch) }
            .take(180)
        val ngramMap = HashMap<Int, Float>(ngramRanked.size * 2)
        for ((docId, sim) in ngramRanked) {
            candidates.add(docId)
            ngramMap[docId] = sim
        }

        // E. BK-Tree fallback, ha a gyors jelöltek száma < 15
        val bkDocScores = HashMap<Int, Float>()
        if (candidates.size < 15) {
            for (tok in textTokens) {
                if (tok.length >= 4) {
                    for ((tid, dist) in bkTree.search(tok, 2).take(15)) {
                        val w = when (dist) {
                            0 -> 1.0f
                            1 -> 0.75f
                            else -> 0.45f
                        } * termIdf[tid]
                        for (docId in termToDocs[tid]) {
                            if (matchesChapter(docId, ch)) {
                                candidates.add(docId)
                                val cur = bkDocScores[docId]
                                if (cur == null || w > cur) bkDocScores[docId] = w
                            }
                        }
                    }
                }
            }
        }

        // F. Determinisztikus, holtverseny-tudatos Reciprocal Rank Fusion (RRF, k = 40)
        val rrfK = 40.0f
        val rrfScores = HashMap<Int, Float>(candidates.size * 2)
        val bm25RankMap = HashMap<Int, Pair<Int, Float>>(bm25Ranked.size * 2)
        for (rank in bm25Ranked.indices) {
            val (docId, s) = bm25Ranked[rank]
            bm25RankMap[docId] = rank to s
        }

        addTiedRrf(rrfScores, bm25Ranked.toMutableList(), 1.4f, rrfK, 200)
        addTiedRrf(rrfScores, ngramRanked.toMutableList(), 1.0f, rrfK, 180)
        addTiedRrf(rrfScores, symspellDocScores.entries.map { it.key to it.value }.toMutableList(), 1.0f, rrfK, 180)
        addTiedRrf(rrfScores, phoneticScores.entries.map { it.key to it.value }.toMutableList(), 0.85f, rrfK, 180)
        if (bkDocScores.isNotEmpty()) {
            addTiedRrf(rrfScores, bkDocScores.entries.map { it.key to it.value }.toMutableList(), 0.80f, rrfK, 100)
        }

        // Szűkítés a legígéretesebb ~90 jelöltre
        val candList = candidates.toMutableList()
        candList.sortWith { a, b ->
            val sa = (rrfScores[a] ?: 0f) + if (codeMap.containsKey(a)) 10.0f else 0.0f
            val sb = (rrfScores[b] ?: 0f) + if (codeMap.containsKey(b)) 10.0f else 0.0f
            val cmp = sb.compareTo(sa)
            if (cmp != 0) cmp else a.compareTo(b)
        }
        val topCands = if (candList.size > 90) candList.subList(0, 90) else candList
        val evaluated = topCands.size

        // G. 2. Fázis: Kalibrált mező-, kifejezés-, karakterszintű és klinikai finompontozás
        val qStems = textTokens.map { HungarianStemmer.stem(it) }
        val qPhonStrict = textTokens.map { Phonetics.phoneticStrict(it) }
        val queryAsksEgyeb = TextNormalize.containsWholePhrase(textQuery, "egyeb")
        val correctedQuery: String? = if (corrections.isEmpty()) {
            null
        } else {
            val corrMap = HashMap<String, String>(corrections.size * 2)
            for ((a, b) in corrections) corrMap[a] = b
            val cq = textTokens.joinToString(" ") { corrMap[it] ?: it }
            if (cq != textQuery) cq else null
        }

        val hits = ArrayList<SearchHit>(topCands.size)

        for (docId in topCands) {
            val doc = docs[docId]
            var totalScore = 0.0f
            val reasons = ArrayList<MatchReason>(5)

            // 1. Vegyes lekérdezés BNO kód egyezés
            codeMap[docId]?.let { (cs, kind) ->
                val pts = when (kind) {
                    CodeMatchKind.Exact -> 180.0f
                    CodeMatchKind.Prefix -> 115.0f * cs
                    CodeMatchKind.HierarchicalFallback -> 92.0f * cs
                }
                totalScore += pts
                reasons.add(
                    MatchReason(
                        "BNO Kód",
                        when (kind) {
                            CodeMatchKind.Exact -> "Pontos kód egyezés"
                            CodeMatchKind.Prefix -> "Kód prefix egyezés"
                            CodeMatchKind.HierarchicalFallback -> "3-jegyű kódcsoport fallback"
                        },
                        pts,
                    )
                )
            }

            // 2. Mező-szintű pontos / alapdiagnózis / kifejezés egyezések
            val (rawPhrasePts, rawPhraseDetail) = scoreDocPhrase(
                doc, textQuery, textTokens.size, qCompact, compoundSymWord
            )
            var phrasePts: Float
            val phraseDetail: String
            if (correctedQuery != null) {
                val (corrPts, corrDetail) = scoreDocPhrase(
                    doc, correctedQuery, textTokens.size, qCompact, compoundSymWord
                )
                val discounted = corrPts * 0.82f
                if (discounted > rawPhrasePts) {
                    phrasePts = discounted
                    phraseDetail = corrDetail
                } else {
                    phrasePts = rawPhrasePts
                    phraseDetail = rawPhraseDetail
                }
            } else {
                phrasePts = rawPhrasePts
                phraseDetail = rawPhraseDetail
            }

            if (!queryAsksEgyeb) {
                if (doc.officialNorm.startsWith("egyeb ")) {
                    phrasePts -= 12.0f
                } else if (doc.hasEgyeb) {
                    phrasePts -= 7.0f
                }
            }

            if (phrasePts > 0.0f) {
                totalScore += phrasePts
                reasons.add(MatchReason("Kifejezés", phraseDetail, phrasePts))
            } else if (phrasePts < 0.0f) {
                totalScore += phrasePts
            }

            // 3. RRF fúziós alappontszám
            val rrfPts = (rrfScores[docId] ?: 0f) * 900.0f
            if (rrfPts > 1.0f) {
                totalScore += rrfPts
                bm25RankMap[docId]?.let { (rank, rawBm25) ->
                    reasons.add(
                        MatchReason(
                            "BM25F + RRF",
                            String.format(Locale.US, "BM25F #%d, nyers=%.2f", rank + 1, rawBm25),
                            rrfPts,
                        )
                    )
                }
            }

            // 4. N-Gram hasonlóság
            ngramMap[docId]?.let { ng ->
                val ngPts = ng * 28.0f
                totalScore += ngPts
                if (ngPts >= 6.0f) {
                    reasons.add(
                        MatchReason(
                            "N-Gram",
                            String.format(Locale.US, "Trigram/Bigram: %.0f%%", ng * 100.0f),
                            ngPts,
                        )
                    )
                }
            }

            // 5. Token-szintű hibatűrő egyezések
            var fuzzySum = 0.0f
            var matchedTokens = 0
            var bestFuzzyLabel = ""

            for (i in textTokens.indices) {
                val qt = textTokens[i]
                val qStem = qStems[i]
                val qPs = qPhonStrict[i]

                if (doc.primaryWords.contains(qt)) {
                    fuzzySum += 1.0f
                    matchedTokens++
                    continue
                }
                if (doc.words.contains(qt)) {
                    fuzzySum += 0.60f
                    matchedTokens++
                    continue
                }
                if (doc.stems.contains(qStem)) {
                    fuzzySum += 0.92f
                    matchedTokens++
                    if (bestFuzzyLabel.isEmpty()) bestFuzzyLabel = "Magyar stemmer"
                    continue
                }
                if (doc.phoneticsStrict.contains(qPs)) {
                    fuzzySum += 0.88f
                    matchedTokens++
                    if (bestFuzzyLabel.isEmpty()) bestFuzzyLabel = "Magyar–Latin fonetika"
                    continue
                }

                var bestTokSim = 0.0f
                for (dw in doc.words) {
                    if (abs(dw.length - qt.length) <= 2) {
                        val jw = JaroWinkler.similarity(qt, dw)
                        if (jw >= 0.65f) {
                            val dl = DamerauLevenshtein.similarity(qt, dw)
                            val qw = QwertzWeighted.similarity(qt, dw)
                            val comb = 0.40f * dl + 0.35f * qw + 0.25f * jw
                            if (comb > bestTokSim) bestTokSim = comb
                        }
                    }
                }

                val bitapSim = if (qt.length >= 4 && bestTokSim < 0.78f) {
                    Bitap.substringScore(doc.blobNorm, qt) * 0.88f
                } else {
                    0.0f
                }

                val tokFinal = max(bestTokSim, bitapSim)
                if (tokFinal >= 0.62f) {
                    fuzzySum += tokFinal
                    matchedTokens++
                    if (bestFuzzyLabel.isEmpty()) {
                        bestFuzzyLabel = if (bitapSim > bestTokSim) {
                            "Bitap részszó"
                        } else {
                            "Damerau/QWERTZ/JW"
                        }
                    }
                }
            }

            if (fuzzySum > 0.0f) {
                val denom = max(1, textTokens.size).toFloat()
                val coverage = matchedTokens.toFloat() / denom
                val fuzzyPts = (fuzzySum / denom) * 48.0f * (0.5f + 0.5f * coverage)
                totalScore += fuzzyPts
                reasons.add(
                    MatchReason(
                        if (bestFuzzyLabel.isEmpty()) "Token Egyezés" else bestFuzzyLabel,
                        "$matchedTokens/${textTokens.size} kifejezés illeszkedik",
                        fuzzyPts,
                    )
                )
            }

            // 6. Klinikai alapdiagnózis-preferencia (.90 / H0 / k.m.n.)
            if (totalScore > 6.0f && (doc.isKmn || doc.isPrimaryCode)) {
                val baseBonus = if (doc.isKmn && doc.isPrimaryCode) 6.0f else 4.5f
                totalScore += baseBonus
            }

            if (totalScore > 6.0f) {
                reasons.sortWith { a, b -> b.contribution.compareTo(a.contribution) }
                hits.add(makeHit(docId, totalScore, reasons))
            }
        }

        hits.sortWith(HIT_COMPARATOR)
        val trimmed = if (hits.size > max(opts.limit, 60)) hits.subList(0, max(opts.limit, 60)).toMutableList() else hits
        return InternalSearchResult(trimmed, evaluated, corrections)
    }

    // -------------------------------------------------------------------------
    // Segédfüggvények
    // -------------------------------------------------------------------------
    private fun chapterFilterStr(opts: SearchOptions): String? =
        opts.chapterFilter?.takeIf { it.isNotEmpty() }

    private fun matchesChapter(docId: Int, chapter: String?): Boolean =
        chapter == null || records[docId].chapter == chapter

    private fun scoreDocPhrase(
        doc: IndexedDoc,
        query: String,
        numTokens: Int,
        qCompact: String,
        compoundSymWord: String?,
    ): Pair<Float, String> {
        if (query.isEmpty()) return 0.0f to ""

        var officialPts = 0.0f
        var officialDetail = ""
        when {
            doc.officialNorm == query -> {
                officialPts = 115.0f
                officialDetail = "Pontos hivatalos diagnózis"
            }
            doc.isKmn && doc.officialCore == query -> {
                officialPts = 108.0f
                officialDetail = "Alapdiagnózis (k.m.n.) egyezés"
            }
            doc.officialNorm.startsWith(query) &&
                (TextNormalize.containsWholePhrase(doc.officialNorm, query) || query.length >= 3) -> {
                val ratio = min(1.0f, query.length.toFloat() / max(1, doc.officialCore.length).toFloat())
                officialPts = 50.0f + 28.0f * ratio
                officialDetail = "Hivatalos név eleji egyezés"
            }
            TextNormalize.containsWholePhrase(doc.officialNorm, query) -> {
                officialPts = 54.0f
                officialDetail = "Hivatalos név kifejezés egyezés"
            }
            query.length >= 3 && TextNormalize.containsWordPrefix(doc.officialNorm, query) -> {
                officialPts = 44.0f
                officialDetail = "Hivatalos név szóeleji egyezés"
            }
        }

        var synPts = 0.0f
        var synDetail = ""
        when {
            doc.synonymsNorm.any { it == query } -> {
                synPts = 74.0f
                synDetail = "Pontos szinonima egyezés"
            }
            doc.synonymsNorm.any { TextNormalize.containsWholePhrase(it, query) } -> {
                synPts = 48.0f
                synDetail = "Szinonima kifejezés egyezés"
            }
            query.length >= 3 && doc.synonymsNorm.any { TextNormalize.containsWordPrefix(it, query) } -> {
                synPts = 38.0f
                synDetail = "Szinonima részlet egyezés"
            }
        }

        var latinPts = 0.0f
        var latinDetail = ""
        if (doc.latinNorm.isNotEmpty()) {
            when {
                doc.latinNorm == query -> {
                    latinPts = 68.0f
                    latinDetail = "Pontos latin név egyezés"
                }
                TextNormalize.containsWholePhrase(doc.latinNorm, query) -> {
                    latinPts = 50.0f
                    latinDetail = "Latin név egyezés"
                }
                query.length >= 4 && TextNormalize.containsWordPrefix(doc.latinNorm, query) -> {
                    latinPts = 36.0f
                    latinDetail = "Latin név szóeleji egyezés"
                }
            }
        }

        var desc3Pts = 0.0f
        var desc3Detail = ""
        if (doc.desc3Norm.isNotEmpty()) {
            when {
                doc.desc3Norm == query -> {
                    desc3Pts = 48.0f
                    desc3Detail = "Pontos 3-jegyű csoportnév egyezés"
                }
                TextNormalize.containsWholePhrase(doc.desc3Norm, query) -> {
                    desc3Pts = 32.0f
                    desc3Detail = "3-jegyű csoportnév (desc3) egyezés"
                }
                query.length >= 4 && TextNormalize.containsWordPrefix(doc.desc3Norm, query) -> {
                    desc3Pts = 22.0f
                    desc3Detail = "3-jegyű csoportnév szóeleji egyezés"
                }
            }
        }

        var compoundPts = 0.0f
        var compoundDetail = ""
        if (numTokens > 1 && qCompact.length >= 6) {
            if (doc.blobNorm.contains(qCompact)) {
                compoundPts = 46.0f
                compoundDetail = "Összetett szó összevont egyezés"
            } else if (compoundSymWord != null && doc.primaryWords.contains(compoundSymWord)) {
                compoundPts = 40.0f
                compoundDetail = "Összetett szó elírásjavított egyezés"
            }
        }

        var bestFieldPts = 0.0f
        var phraseDetail = ""
        var fieldSum = 0.0f
        fun consider(pts: Float, detail: String) {
            fieldSum += pts
            if (pts > bestFieldPts) {
                bestFieldPts = pts
                phraseDetail = detail
            }
        }
        consider(officialPts, officialDetail)
        consider(synPts, synDetail)
        consider(latinPts, latinDetail)
        consider(desc3Pts, desc3Detail)
        consider(compoundPts, compoundDetail)

        val secondaryBonus = min(36.0f, (fieldSum - bestFieldPts) * 0.28f)
        return (bestFieldPts + secondaryBonus) to phraseDetail
    }

    private fun addTiedRrf(
        rrfScores: HashMap<Int, Float>,
        items: MutableList<Pair<Int, Float>>,
        weight: Float,
        rrfK: Float,
        maxItems: Int,
    ) {
        items.sortWith { a, b ->
            val cmp = b.second.compareTo(a.second)
            if (cmp != 0) cmp else a.first.compareTo(b.first)
        }
        var currentRank = 0
        var prevScore: Float? = null
        val limit = min(maxItems, items.size)
        for (idx in 0 until limit) {
            val (docId, score) = items[idx]
            if (prevScore == null || abs(prevScore - score) > 1e-5f) {
                currentRank = idx
                prevScore = score
            }
            rrfScores[docId] = (rrfScores[docId] ?: 0f) + weight / (rrfK + currentRank.toFloat() + 1.0f)
        }
    }

    private fun gatherFastCandidates(
        normQuery: String,
        tokens: List<String>,
        maxCands: Int,
        chapter: String?,
    ): List<Int> {
        val counts = HashMap<Int, Float>()
        val ngramFetch = if (chapter != null) 1500 else maxCands

        for ((docId, sim) in ngram.search(normQuery, ngramFetch)) {
            if (matchesChapter(docId, chapter)) {
                counts[docId] = (counts[docId] ?: 0f) + sim * 2.0f
            }
        }
        for (tok in tokens) {
            val st = HungarianStemmer.stem(tok)
            stemPostings[st]?.let { list ->
                if (chapter != null || list.size <= 600) {
                    for (docId in list) {
                        if (matchesChapter(docId, chapter)) {
                            counts[docId] = (counts[docId] ?: 0f) + 1.5f
                        }
                    }
                }
            }
            if (tok.length >= 3) {
                val maxD = if (tok.length >= 5) 2 else 1
                for (s in symspell.lookup(tok, maxD).take(6)) {
                    val postings = termToDocs[s.termId]
                    if (chapter != null || postings.size <= 600) {
                        for (docId in postings) {
                            if (matchesChapter(docId, chapter)) {
                                counts[docId] = (counts[docId] ?: 0f) + 1.2f
                            }
                        }
                    }
                }
            }
        }

        val list = counts.entries.map { it.key to it.value }.toMutableList()
        list.sortWith { a, b ->
            val cmp = b.second.compareTo(a.second)
            if (cmp != 0) cmp else a.first.compareTo(b.first)
        }
        val lim = min(maxCands, list.size)
        return List(lim) { list[it].first }
    }

    private fun finalizeSimpleScores(
        docScores: HashMap<Int, Float>,
        signalName: String,
        limit: Int,
    ): MutableList<SearchHit> {
        val list = docScores.entries.map { it.key to it.value }.toMutableList()
        list.sortWith { a, b ->
            val cmp = b.second.compareTo(a.second)
            if (cmp != 0) cmp else a.first.compareTo(b.first)
        }
        val lim = min(limit, list.size)
        val out = ArrayList<SearchHit>(lim)
        for (i in 0 until lim) {
            val (docId, s) = list[i]
            out.add(
                makeHit(
                    docId,
                    s * 50.0f,
                    listOf(
                        MatchReason(
                            signalName,
                            String.format(Locale.US, "Algoritmus pontszám: %.2f", s),
                            s * 50.0f,
                        )
                    ),
                )
            )
        }
        return out
    }

    private fun makeHit(docId: Int, score: Float, reasons: List<MatchReason>): SearchHit =
        SearchHit(docId = docId, record = records[docId], score = score, reasons = reasons)

    companion object {
        private const val MAX_DIRECT_POSTINGS = 600
        private val WHITESPACE_REGEX = Regex("\\s+")

        private val HIT_COMPARATOR = Comparator<SearchHit> { a, b ->
            val cmp = b.score.compareTo(a.score)
            if (cmp != 0) cmp else a.docId.compareTo(b.docId)
        }

        private class RawPrep(
            val doc: IndexedDoc,
            val bm25Fields: Bm25DocFields,
        )

        private fun prepRecord(r: BnoRecord): RawPrep {
            val officialNorm = TextNormalize.normalizeText(r.officialName)
            val (officialCore, isKmn) = TextNormalize.stripKmnSuffix(officialNorm)
            val normCode = TextNormalize.normalizeCode(r.code)
            val isPrimaryCode = normCode.endsWith("90") || normCode.endsWith("h0")
            val hasEgyeb = TextNormalize.containsWholePhrase(officialNorm, "egyeb")
            val desc3Norm = TextNormalize.normalizeText(r.desc3)
            val latinNorm = TextNormalize.normalizeText(r.latinName)
            val synonymsNorm = r.synonyms.map { TextNormalize.normalizeText(it) }
            val blockNorm = TextNormalize.normalizeText(r.block)
            val chapterNorm = TextNormalize.normalizeText(r.chapter)

            val synJoined = synonymsNorm.joinToString(" ")
            val primaryBlob = "$officialNorm $desc3Norm $latinNorm $synJoined"
            val blobNorm = "${r.code.lowercase(Locale.ROOT)} $primaryBlob $blockNorm"

            val officialToks = TextNormalize.tokenizeWithStems(officialNorm)
            val desc3Toks = TextNormalize.tokenizeWithStems(desc3Norm)
            val latinToks = TextNormalize.tokenizeWithStems(latinNorm)
            val synToks = TextNormalize.tokenizeWithStems(synJoined)
            val blockToks = TextNormalize.tokenizeWithStems(blockNorm)
            val chapterToks = TextNormalize.tokenizeWithStems(chapterNorm)

            val primaryWordSet = HashSet<String>(16)
            val primaryWords = ArrayList<String>(16)
            for (w in TextNormalize.tokenize(primaryBlob)) {
                if (w.length >= 2 && primaryWordSet.add(w)) {
                    primaryWords.add(w)
                }
            }

            val wordSet = HashSet<String>(24)
            val words = ArrayList<String>(24)
            for (w in TextNormalize.tokenize(blobNorm)) {
                if (w.length >= 2 && wordSet.add(w)) {
                    words.add(w)
                }
            }

            val stemSet = HashSet<String>(24)
            val stems = ArrayList<String>(24)
            for (w in words) {
                val st = HungarianStemmer.stem(w)
                if (st.length >= 2 && stemSet.add(st)) {
                    stems.add(st)
                }
            }

            val psSet = HashSet<String>(24)
            val phoneticsStrict = ArrayList<String>(24)
            val plSet = HashSet<String>(24)
            val phoneticsLoose = ArrayList<String>(24)
            for (w in words) {
                if (w.length >= 3 && w.any { (it in 'a'..'z') || (it in 'A'..'Z') }) {
                    val ps = Phonetics.phoneticStrict(w)
                    if (ps.length >= 3 && psSet.add(ps)) phoneticsStrict.add(ps)
                    val pl = Phonetics.phoneticLoose(w)
                    if (pl.length >= 3 && plSet.add(pl)) phoneticsLoose.add(pl)
                }
            }

            return RawPrep(
                doc = IndexedDoc(
                    officialNorm = officialNorm,
                    officialCore = officialCore,
                    isKmn = isKmn,
                    isPrimaryCode = isPrimaryCode,
                    hasEgyeb = hasEgyeb,
                    desc3Norm = desc3Norm,
                    latinNorm = latinNorm,
                    synonymsNorm = synonymsNorm,
                    blobNorm = blobNorm,
                    primaryWords = primaryWords,
                    words = words,
                    stems = stems,
                    phoneticsStrict = phoneticsStrict,
                    phoneticsLoose = phoneticsLoose,
                ),
                bm25Fields = Bm25DocFields(
                    official = officialToks,
                    desc3 = desc3Toks,
                    latin = latinToks,
                    synonyms = synToks,
                    block = blockToks,
                    chapter = chapterToks,
                ),
            )
        }

        private fun toIntArrayMap(src: HashMap<String, ArrayList<Int>>): HashMap<String, IntArray> {
            val out = HashMap<String, IntArray>(src.size * 2)
            for ((k, list) in src) {
                val arr = IntArray(list.size)
                for (i in list.indices) arr[i] = list[i]
                out[k] = arr
            }
            return out
        }

        /** Felépíti az összes indexet a BNO-10 rekordokból párhuzamosított előfeldolgozással. */
        fun build(records: List<BnoRecord>): BnoSearchEngine {
            val startMs = System.currentTimeMillis()
            val n = records.size

            // 1. Párhuzamos előfeldolgozás
            val cores = max(1, min(4, Runtime.getRuntime().availableProcessors()))
            val prepped = arrayOfNulls<RawPrep>(n)
            if (cores > 1 && n >= 1000) {
                val chunkSize = (n + cores - 1) / cores
                val futures = (0 until cores).map { part ->
                    val from = part * chunkSize
                    val to = min(n, from + chunkSize)
                    CompletableFuture.runAsync {
                        for (i in from until to) {
                            prepped[i] = prepRecord(records[i])
                        }
                    }
                }
                futures.forEach { it.join() }
            } else {
                for (i in 0 until n) prepped[i] = prepRecord(records[i])
            }

            // 2. Fejezetek, szótár, invertált listák és BM25F
            val chapters = ArrayList<String>(24)
            val chapterSeen = HashSet<String>(32)
            for (r in records) {
                if (r.chapter.isNotEmpty() && chapterSeen.add(r.chapter)) {
                    chapters.add(r.chapter)
                }
            }

            val vocabMap = HashMap<String, Int>(24576)
            val vocab = ArrayList<String>(16384)
            val termToDocLists = ArrayList<ArrayList<Int>>(16384)
            val stemLists = HashMap<String, ArrayList<Int>>(16384)
            val psLists = HashMap<String, ArrayList<Int>>(16384)
            val plLists = HashMap<String, ArrayList<Int>>(16384)

            val bm25Docs = ArrayList<Bm25DocFields>(n)
            val docs = Array(n) { i ->
                val p = prepped[i]!!
                bm25Docs.add(p.bm25Fields)
                val doc = p.doc
                for (w in doc.words) {
                    var tid = vocabMap[w]
                    if (tid == null) {
                        tid = vocab.size
                        vocabMap[w] = tid
                        vocab.add(w)
                        termToDocLists.add(ArrayList(4))
                    }
                    termToDocLists[tid].add(i)
                }
                for (st in doc.stems) {
                    stemLists.getOrPut(st) { ArrayList(4) }.add(i)
                }
                for (ps in doc.phoneticsStrict) {
                    psLists.getOrPut(ps) { ArrayList(4) }.add(i)
                }
                for (pl in doc.phoneticsLoose) {
                    plLists.getOrPut(pl) { ArrayList(4) }.add(i)
                }
                doc
            }

            val termToDocs = Array(termToDocLists.size) { i ->
                val list = termToDocLists[i]
                IntArray(list.size) { list[it] }
            }
            val docFreqs = IntArray(termToDocs.size) { termToDocs[it].size }
            val numDocsF = max(1, n).toFloat()
            val maxIdf = max(1.0f, ln(numDocsF + 1.0f))
            val termIdf = FloatArray(docFreqs.size) { i ->
                val raw = ln((numDocsF + 1.0f) / (docFreqs[i].toFloat() + 1.0f))
                (raw / maxIdf).coerceIn(0.22f, 1.0f)
            }

            val blobs = List(n) { docs[it].blobNorm }

            // 3. Indexstruktúrák párhuzamos építése (BM25F, SymSpell, BK-Tree, N-Gram, ExactCode)
            val bm25Future = CompletableFuture.supplyAsync { Bm25fIndex.build(bm25Docs) }
            val symFuture = CompletableFuture.supplyAsync { SymSpellIndex.build(vocab, docFreqs, 2, 7) }
            val bkFuture = CompletableFuture.supplyAsync { BkTree.build(vocab, docFreqs) }
            val ngramFuture = CompletableFuture.supplyAsync { NGramIndex.build(blobs) }
            val codeIndex = ExactCodeIndex.build(records)

            val bm25f = bm25Future.join()
            val symspell = symFuture.join()
            val bkTree = bkFuture.join()
            val ngram = ngramFuture.join()

            val buildTimeMs = System.currentTimeMillis() - startMs

            return BnoSearchEngine(
                records = records,
                docs = docs,
                chaptersList = chapters,
                vocab = vocab,
                termToDocs = termToDocs,
                termIdf = termIdf,
                stemPostings = toIntArrayMap(stemLists),
                phoneticStrictPostings = toIntArrayMap(psLists),
                phoneticLoosePostings = toIntArrayMap(plLists),
                codeIndex = codeIndex,
                symspell = symspell,
                bkTree = bkTree,
                ngram = ngram,
                bm25f = bm25f,
                buildTimeMs = buildTimeMs,
            )
        }
    }
}
