package com.bno.search.engine.algorithms

import kotlin.math.max
import kotlin.math.min

/**
 * Magyar QWERTZ billentyűzet-tudatos súlyozott Damerau-Levenshtein távolság (1:1 qwertz.rs).
 */
object QwertzWeighted {
    private val ROW = FloatArray(128) { -1f }
    private val COL = FloatArray(128) { -1f }

    init {
        fun set(c: Char, r: Float, col: Float) {
            ROW[c.code] = r
            COL[c.code] = col
        }
        // Számsor (row 0)
        for (d in 0..9) set(('0'.code + d).toChar(), 0f, d.toFloat())
        // Felső sor (row 1): q w e r t z u i o p
        "qwertzuiop".forEachIndexed { idx, c -> set(c, 1f, idx.toFloat()) }
        // Középső sor (row 2): a s d f g h j k l
        "asdfghjkl".forEachIndexed { idx, c -> set(c, 2f, idx + 0.25f) }
        // Alsó sor (row 3): y x c v b n m
        "yxcvbnm".forEachIndexed { idx, c -> set(c, 3f, idx + 0.75f) }
    }

    fun subCost(a: Char, b: Char): Float {
        if (a == b) return 0.0f
        if ((a == 'z' && b == 'y') || (a == 'y' && b == 'z')) return 0.25f
        val ac = a.code
        val bc = b.code
        if (ac < 128 && bc < 128 && ROW[ac] >= 0f && ROW[bc] >= 0f) {
            val dr = ROW[ac] - ROW[bc]
            val dc = COL[ac] - COL[bc]
            val distSq = dr * dr + dc * dc
            if (distSq <= 1.85f) return 0.40f
            if (distSq <= 4.4f) return 0.75f
        }
        return 1.0f
    }

    fun weightedDistance(a: String, b: String): Float {
        val m = a.length
        val n = b.length
        if (a == b) return 0.0f
        if (m == 0) return n.toFloat()
        if (n == 0) return m.toFloat()

        var prev2 = FloatArray(n + 1)
        var prev1 = FloatArray(n + 1) { it.toFloat() }
        var curr = FloatArray(n + 1)

        for (i in 1..m) {
            curr[0] = i.toFloat()
            val ai = a[i - 1]
            val delCost = if (i > 1 && ai == a[i - 2]) 0.45f else 1.0f
            for (j in 1..n) {
                val bj = b[j - 1]
                val sub = subCost(ai, bj)
                val insCost = if (j > 1 && bj == b[j - 2]) 0.45f else 1.0f

                var best = min(
                    min(prev1[j] + delCost, curr[j - 1] + insCost),
                    prev1[j - 1] + sub
                )
                if (i > 1 && j > 1 && ai == b[j - 2] && a[i - 2] == bj) {
                    best = min(best, prev2[j - 2] + 0.55f)
                }
                curr[j] = best
            }
            val tmp = prev2
            prev2 = prev1
            prev1 = curr
            curr = tmp
        }

        return prev1[n]
    }

    fun similarity(a: String, b: String): Float {
        val maxLen = max(a.length, b.length)
        if (maxLen == 0) return 1.0f
        val dist = weightedDistance(a, b)
        return max(0.0f, 1.0f - dist / maxLen.toFloat())
    }
}
