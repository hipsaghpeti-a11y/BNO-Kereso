package com.bno.search.data.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/** Egyetlen hivatalos magyar BNO-10 rekord (NEAK BNOTORZS2022 + kiegészítések). */
@Serializable
data class BnoRecord(
    val code: String,
    @SerialName("display_code") val displayCode: String,
    val code3: String,
    @SerialName("official_name") val officialName: String,
    val chapter: String = "",
    val block: String = "",
    val desc3: String = "",
    @SerialName("latin_name") val latinName: String = "",
    val synonyms: List<String> = emptyList(),
    @SerialName("search_text") val searchText: String = "",
)

/** Választható keresőalgoritmusok (1:1 a Windows bno_search appal). */
enum class AlgorithmKind(
    val displayName: String,
    val shortId: String,
) {
    HybridEnsemble("Hybrid Ensemble (RRF + Összes)", "ensemble"),
    ExactCode("BNO Kód & Hierarchikus Fallback", "code"),
    SymSpell("SymSpell (D≤2 Elírásjavító)", "symspell"),
    DamerauLevenshtein("True Damerau-Levenshtein", "damerau"),
    QwertzWeighted("Magyar QWERTZ Billentyűzet-távolság", "qwertz"),
    JaroWinkler("Jaro-Winkler (Prefix Metrika)", "jaro_winkler"),
    BkTree("BK-Tree (Levenshtein Metrikus Fa)", "bk_tree"),
    NGram("N-Gram (Trigram + Bigram Dice/Jaccard)", "ngram"),
    Bm25f("Okapi BM25F (Mező-súlyozott)", "bm25f"),
    BitapFuzzy("Myers Bitap (Bit-Parallel Substring)", "bitap"),
    Phonetic("Magyar–Latin Fonetikus Motor", "phonetic"),
    HungarianStem("Magyar Stemmer & Rövidítés-feloldó", "stem");

    companion object {
        val ALL: List<AlgorithmKind> = entries
    }
}

/** Keresési paraméterek. */
data class SearchOptions(
    val algorithm: AlgorithmKind = AlgorithmKind.HybridEnsemble,
    val limit: Int = 40,
    val chapterFilter: String? = null,
)

/** Részletes indoklás egy-egy al-algoritmus hozzájárulásáról. */
data class MatchReason(
    val signal: String,
    val detail: String,
    val contribution: Float,
)

/** Egy találati elem a pontszámmal és magyarázattal. */
data class SearchHit(
    val docId: Int,
    val record: BnoRecord,
    val score: Float,
    val reasons: List<MatchReason>,
)

/** A keresőmotor teljes válasza metrikákkal. */
data class SearchResponse(
    val query: String,
    val normalizedQuery: String,
    val algorithm: AlgorithmKind,
    val elapsedUs: Long,
    val candidatesEvaluated: Int,
    val corrections: List<Pair<String, String>>,
    val hits: List<SearchHit>,
)
