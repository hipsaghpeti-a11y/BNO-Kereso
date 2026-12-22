package com.bno.search.engine.algorithms

import kotlin.math.abs

data class SymSpellSuggestion(
    val termId: Int,
    val term: String,
    val distance: Int,
    val docFreq: Int,
)

/**
 * Prefix-korlátozott SymSpell (1:1 symspell.rs, Wolf Garbe specifikációja szerint).
 */
class SymSpellIndex private constructor(
    private val prefixLength: Int,
    private val maxEditDistance: Int,
    private val terms: Array<String>,
    private val termFreqs: IntArray,
    private val deletes: HashMap<String, IntArray>,
    private val exact: HashMap<String, Int>,
) {
    fun lookup(query: String, maxDist: Int): List<SymSpellSuggestion> {
        val effMax = minOf(maxDist, maxEditDistance)
        val results = ArrayList<SymSpellSuggestion>()
        val considered = HashSet<Int>()

        exact[query]?.let { tid ->
            considered.add(tid)
            results.add(
                SymSpellSuggestion(
                    termId = tid,
                    term = terms[tid],
                    distance = 0,
                    docFreq = termFreqs[tid],
                )
            )
            if (effMax == 0) return results
        }

        if (query.length < 3) return results

        val qPrefix = if (query.length > prefixLength) query.substring(0, prefixLength) else query
        val qDeletes = HashSet<String>()
        qDeletes.add(qPrefix)
        generateDeletes(qPrefix, effMax, qDeletes)

        for (del in qDeletes) {
            // 1. Törlés közvetlenül egy rövidebb szótári szóval egyezik
            exact[del]?.let { tid ->
                if (considered.add(tid)) {
                    val cand = terms[tid]
                    if (abs(cand.length - query.length) <= effMax) {
                        val d = DamerauLevenshtein.trueDamerauLevenshtein(query, cand)
                        if (d <= effMax) {
                            results.add(SymSpellSuggestion(tid, cand, d, termFreqs[tid]))
                        }
                    }
                }
            }
            // 2. Törlés megegyezik egy szótári szó törlésével
            deletes[del]?.let { tids ->
                for (tid in tids) {
                    if (considered.add(tid)) {
                        val cand = terms[tid]
                        if (abs(cand.length - query.length) <= effMax) {
                            val d = DamerauLevenshtein.trueDamerauLevenshtein(query, cand)
                            if (d <= effMax) {
                                results.add(SymSpellSuggestion(tid, cand, d, termFreqs[tid]))
                            }
                        }
                    }
                }
            }
        }

        results.sortWith(
            compareBy<SymSpellSuggestion> { it.distance }
                .thenByDescending { it.docFreq }
                .thenBy { abs(it.term.length - query.length) }
                .thenBy { it.termId }
        )
        return results
    }

    companion object {
        fun build(
            vocab: List<String>,
            docFreqs: IntArray,
            maxEditDistance: Int,
            prefixLength: Int,
        ): SymSpellIndex {
            val exact = HashMap<String, Int>(vocab.size * 2)
            val deleteLists = HashMap<String, ArrayList<Int>>(vocab.size * 4)
            val terms = Array(vocab.size) { vocab[it] }
            val termFreqs = IntArray(vocab.size) { i -> if (i < docFreqs.size) docFreqs[i] else 1 }

            val localDeletes = HashSet<String>(64)
            for (idx in vocab.indices) {
                val word = vocab[idx]
                exact[word] = idx
                if (word.length < 3) continue

                val prefix = if (word.length > prefixLength) word.substring(0, prefixLength) else word
                localDeletes.clear()
                generateDeletes(prefix, maxEditDistance, localDeletes)
                if (word.length > prefixLength) {
                    localDeletes.add(prefix)
                }

                for (del in localDeletes) {
                    deleteLists.getOrPut(del) { ArrayList(2) }.add(idx)
                }
            }

            val deletes = HashMap<String, IntArray>(deleteLists.size * 2)
            for ((k, list) in deleteLists) {
                val arr = IntArray(list.size)
                for (i in list.indices) arr[i] = list[i]
                deletes[k] = arr
            }

            return SymSpellIndex(prefixLength, maxEditDistance, terms, termFreqs, deletes, exact)
        }

        private fun generateDeletes(word: String, maxDepth: Int, out: HashSet<String>) {
            if (maxDepth == 0 || word.length <= 1) return
            val len = word.length
            for (i in 0 until len) {
                val del = StringBuilder(len - 1)
                    .append(word, 0, i)
                    .append(word, i + 1, len)
                    .toString()
                if (out.add(del) && maxDepth > 1) {
                    generateDeletes(del, maxDepth - 1, out)
                }
            }
        }
    }
}
