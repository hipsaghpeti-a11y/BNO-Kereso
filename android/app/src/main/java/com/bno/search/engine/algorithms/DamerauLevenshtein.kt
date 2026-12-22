package com.bno.search.engine.algorithms

import kotlin.math.min

/**
 * Szigorú Levenshtein és True Damerau-Levenshtein (Lowrance-Wagner) metrikák (1:1 damerau.rs).
 */
object DamerauLevenshtein {
    fun levenshtein(a: String, b: String): Int {
        if (a == b) return 0
        if (a.isEmpty()) return b.length
        if (b.isEmpty()) return a.length

        val shortStr: String
        val longStr: String
        if (a.length <= b.length) {
            shortStr = a; longStr = b
        } else {
            shortStr = b; longStr = a
        }
        val m = shortStr.length
        val n = longStr.length

        var prev = IntArray(m + 1) { it }
        var curr = IntArray(m + 1)

        for (i in 0 until n) {
            val lc = longStr[i]
            curr[0] = i + 1
            for (j in 0 until m) {
                val cost = if (lc != shortStr[j]) 1 else 0
                val del = prev[j + 1] + 1
                val ins = curr[j] + 1
                val sub = prev[j] + cost
                curr[j + 1] = min(min(del, ins), sub)
            }
            val tmp = prev
            prev = curr
            curr = tmp
        }
        return prev[m]
    }

    /** True Damerau-Levenshtein (Lowrance-Wagner algoritmus, nem csak OSA!). */
    fun trueDamerauLevenshtein(a: String, b: String): Int {
        val lenA = a.length
        val lenB = b.length
        if (a == b) return 0
        if (lenA == 0) return lenB
        if (lenB == 0) return lenA

        val maxDist = lenA + lenB
        val cols = lenB + 2
        val d = IntArray((lenA + 2) * cols)

        d[0] = maxDist
        for (i in 0..lenA) {
            d[(i + 1) * cols] = maxDist
            d[(i + 1) * cols + 1] = i
        }
        for (j in 0..lenB) {
            d[j + 1] = maxDist
            d[cols + j + 1] = j
        }

        val da = IntArray(128)

        for (i in 1..lenA) {
            var db = 0
            val ai = a[i - 1].code
            for (j in 1..lenB) {
                val bj = b[j - 1].code
                val k = if (bj < 128) da[bj] else 0
                val l = db
                val cost = if (ai == bj) {
                    db = j
                    0
                } else {
                    1
                }

                val sub = d[i * cols + j] + cost
                val ins = d[(i + 1) * cols + j] + 1
                val del = d[i * cols + j + 1] + 1
                val trans = d[k * cols + l] + (i - k - 1) + 1 + (j - l - 1)

                d[(i + 1) * cols + j + 1] = min(min(sub, ins), min(del, trans))
            }
            if (ai < 128) {
                da[ai] = i
            }
        }

        return d[(lenA + 1) * cols + (lenB + 1)]
    }

    fun similarity(a: String, b: String): Float {
        val maxLen = maxOf(a.length, b.length)
        if (maxLen == 0) return 1.0f
        val dist = trueDamerauLevenshtein(a, b)
        return 1.0f - (dist.toFloat() / maxLen.toFloat())
    }
}
