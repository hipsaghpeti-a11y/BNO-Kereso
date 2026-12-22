package com.bno.search.engine.algorithms

import kotlin.math.max

/**
 * Burkhard-Keller metrikus fa (BK-Tree) szigorú Levenshtein metrikával (1:1 bk_tree.rs).
 */
class BkTree private constructor(
    private val nodes: ArrayList<BkNode>,
) {
    private class BkNode(
        val termId: Int,
        val docFreq: Int,
        val term: String,
    ) {
        // Két párhuzamos tömb a memóriatakarékos (edgeDist, childIdx) tároláshoz
        var childDists: IntArray = EMPTY_INT
        var childIdxs: IntArray = EMPTY_INT
        var childCount: Int = 0

        fun findChild(dist: Int): Int {
            for (i in 0 until childCount) {
                if (childDists[i] == dist) return childIdxs[i]
            }
            return -1
        }

        fun addChild(dist: Int, idx: Int) {
            if (childCount == childDists.size) {
                val newCap = if (childCount == 0) 4 else childCount * 2
                childDists = childDists.copyOf(newCap)
                childIdxs = childIdxs.copyOf(newCap)
            }
            childDists[childCount] = dist
            childIdxs[childCount] = idx
            childCount++
        }
    }

    private fun insert(termId: Int, docFreq: Int, word: String) {
        if (nodes.isEmpty()) {
            nodes.add(BkNode(termId, docFreq, word))
            return
        }
        var currIdx = 0
        while (true) {
            val curr = nodes[currIdx]
            val d = DamerauLevenshtein.levenshtein(curr.term, word)
            if (d == 0) return
            val nextIdx = curr.findChild(d)
            if (nextIdx >= 0) {
                currIdx = nextIdx
            } else {
                val newIdx = nodes.size
                nodes.add(BkNode(termId, docFreq, word))
                curr.addChild(d, newIdx)
                return
            }
        }
    }

    /** Visszaadja a `(termId, distance)` párokat távolság, DF csökkenő, termId szerint rendezve. */
    fun search(query: String, maxDist: Int): List<Pair<Int, Int>> {
        if (nodes.isEmpty()) return emptyList()

        data class RawMatch(val termId: Int, val dist: Int, val docFreq: Int)

        val rawResults = ArrayList<RawMatch>()
        val stack = IntArray(nodes.size.coerceAtLeast(64))
        var sp = 0
        stack[sp++] = 0

        while (sp > 0) {
            val node = nodes[stack[--sp]]
            val d = DamerauLevenshtein.levenshtein(node.term, query)
            if (d <= maxDist) {
                rawResults.add(RawMatch(node.termId, d, node.docFreq))
            }
            val minD = max(0, d - maxDist)
            val maxD = d + maxDist
            for (i in 0 until node.childCount) {
                val ed = node.childDists[i]
                if (ed in minD..maxD) {
                    stack[sp++] = node.childIdxs[i]
                }
            }
        }

        rawResults.sortWith(
            compareBy<RawMatch> { it.dist }
                .thenByDescending { it.docFreq }
                .thenBy { it.termId }
        )
        return rawResults.map { it.termId to it.dist }
    }

    companion object {
        private val EMPTY_INT = IntArray(0)

        fun build(vocab: List<String>, docFreqs: IntArray): BkTree {
            val tree = BkTree(ArrayList(vocab.size))
            for (idx in vocab.indices) {
                val word = vocab[idx]
                if (word.length >= 2) {
                    val df = if (idx < docFreqs.size) docFreqs[idx] else 1
                    tree.insert(idx, df, word)
                }
            }
            return tree
        }
    }
}
