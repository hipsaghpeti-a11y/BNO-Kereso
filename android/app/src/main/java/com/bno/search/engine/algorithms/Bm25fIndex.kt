package com.bno.search.engine.algorithms

import kotlin.math.ln
import kotlin.math.max

data class Bm25DocFields(
    val official: List<String>,
    val desc3: List<String>,
    val latin: List<String>,
    val synonyms: List<String>,
    val block: List<String>,
    val chapter: List<String>,
)

/**
 * Mező-súlyozott Okapi BM25F index (1:1 bm25f.rs).
 */
class Bm25fIndex private constructor(
    private val numDocs: Float,
    private val avgWeightedLen: Float,
    private val docWeightedLen: FloatArray,
    private val postingDocIds: HashMap<String, IntArray>,
    private val postingTfs: HashMap<String, FloatArray>,
    private val idf: HashMap<String, Float>,
) {
    fun searchWeighted(weightedTokens: List<Pair<String, Float>>, topK: Int): List<Pair<Int, Float>> {
        if (weightedTokens.isEmpty() || numDocs == 0f) return emptyList()

        val scores = HashMap<Int, Float>()
        for ((tok, qWeight) in weightedTokens) {
            val docIds = postingDocIds[tok] ?: continue
            val tfs = postingTfs[tok] ?: continue
            val tokIdf = idf[tok] ?: continue
            for (i in docIds.indices) {
                val docId = docIds[i]
                val tf = tfs[i]
                val dl = docWeightedLen[docId]
                val denom = tf + K1 * (1.0f - B + B * (dl / avgWeightedLen))
                val s = qWeight * tokIdf * ((tf * (K1 + 1.0f)) / denom)
                scores[docId] = (scores[docId] ?: 0f) + s
            }
        }

        val ranked = scores.entries.map { it.key to it.value }.toMutableList()
        ranked.sortWith { a, b ->
            val cmp = b.second.compareTo(a.second)
            if (cmp != 0) cmp else a.first.compareTo(b.first)
        }
        return if (ranked.size > topK) ranked.subList(0, topK) else ranked
    }

    /** Csoportosított BM25F pontozás: egy token variánsai (eredeti, stem, SymSpell) max-szal aggregálódnak. */
    fun searchGrouped(tokenGroups: List<List<Pair<String, Float>>>, topK: Int): List<Pair<Int, Float>> {
        if (tokenGroups.isEmpty() || numDocs == 0f) return emptyList()

        val totalScores = HashMap<Int, Float>()
        val groupBest = HashMap<Int, Float>()

        for (group in tokenGroups) {
            groupBest.clear()
            for ((tok, qWeight) in group) {
                val docIds = postingDocIds[tok] ?: continue
                val tfs = postingTfs[tok] ?: continue
                val tokIdf = idf[tok] ?: continue
                for (i in docIds.indices) {
                    val docId = docIds[i]
                    val tf = tfs[i]
                    val dl = docWeightedLen[docId]
                    val denom = tf + K1 * (1.0f - B + B * (dl / avgWeightedLen))
                    val s = qWeight * tokIdf * ((tf * (K1 + 1.0f)) / denom)
                    val cur = groupBest[docId]
                    if (cur == null || s > cur) {
                        groupBest[docId] = s
                    }
                }
            }
            for ((docId, bestS) in groupBest) {
                totalScores[docId] = (totalScores[docId] ?: 0f) + bestS
            }
        }

        val ranked = totalScores.entries.map { it.key to it.value }.toMutableList()
        ranked.sortWith { a, b ->
            val cmp = b.second.compareTo(a.second)
            if (cmp != 0) cmp else a.first.compareTo(b.first)
        }
        return if (ranked.size > topK) ranked.subList(0, topK) else ranked
    }

    companion object {
        private const val K1 = 1.2f
        private const val B = 0.75f

        private val FIELD_WEIGHTS = floatArrayOf(2.0f, 1.4f, 1.8f, 2.4f, 0.7f, 0.35f)

        fun build(docs: List<Bm25DocFields>): Bm25fIndex {
            val numDocs = docs.size.toFloat()
            val postingDocLists = HashMap<String, ArrayList<Int>>(16384)
            val postingTfLists = HashMap<String, ArrayList<Float>>(16384)
            val docWeightedLen = FloatArray(docs.size)
            var totalLen = 0.0f

            val localTf = HashMap<String, Float>(32)
            for (docId in docs.indices) {
                val f = docs[docId]
                localTf.clear()
                var wLen = 0.0f

                val lists = arrayOf(f.official, f.desc3, f.latin, f.synonyms, f.block, f.chapter)
                for (fIdx in lists.indices) {
                    val weight = FIELD_WEIGHTS[fIdx]
                    for (tok in lists[fIdx]) {
                        localTf[tok] = (localTf[tok] ?: 0f) + weight
                        wLen += weight
                    }
                }

                val clampedLen = max(1.0f, wLen)
                docWeightedLen[docId] = clampedLen
                totalLen += clampedLen

                for ((tok, tf) in localTf) {
                    postingDocLists.getOrPut(tok) { ArrayList(4) }.add(docId)
                    postingTfLists.getOrPut(tok) { ArrayList(4) }.add(tf)
                }
            }

            val avgWeightedLen = max(1.0f, totalLen / max(1.0f, numDocs))
            val postingDocIds = HashMap<String, IntArray>(postingDocLists.size * 2)
            val postingTfs = HashMap<String, FloatArray>(postingTfLists.size * 2)
            val idf = HashMap<String, Float>(postingDocLists.size * 2)

            for ((tok, docList) in postingDocLists) {
                val tfList = postingTfLists[tok]!!
                val dArr = IntArray(docList.size)
                val tArr = FloatArray(tfList.size)
                for (i in docList.indices) {
                    dArr[i] = docList[i]
                    tArr[i] = tfList[i]
                }
                postingDocIds[tok] = dArr
                postingTfs[tok] = tArr

                val df = docList.size.toFloat()
                val rawIdf = ln(((numDocs - df + 0.5f) / (df + 0.5f)) + 1.0f)
                idf[tok] = max(0.01f, rawIdf)
            }

            return Bm25fIndex(numDocs, avgWeightedLen, docWeightedLen, postingDocIds, postingTfs, idf)
        }
    }
}
