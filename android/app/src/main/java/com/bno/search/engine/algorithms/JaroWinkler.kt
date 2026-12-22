package com.bno.search.engine.algorithms

import kotlin.math.max
import kotlin.math.min

/**
 * Jaro és Jaro-Winkler hasonlóság (1:1 jaro_winkler.rs).
 */
object JaroWinkler {
    fun jaroSimilarity(a: String, b: String): Float {
        val lenA = a.length
        val lenB = b.length
        if (lenA == 0 && lenB == 0) return 1.0f
        if (lenA == 0 || lenB == 0) return 0.0f
        if (a == b) return 1.0f

        val matchWindow = max(0, (max(lenA, lenB) / 2) - 1)
        val aMatches = BooleanArray(lenA)
        val bMatches = BooleanArray(lenB)

        var matches = 0
        for (i in 0 until lenA) {
            val start = max(0, i - matchWindow)
            val end = min(lenB, i + matchWindow + 1)
            val ai = a[i]
            for (j in start until end) {
                if (!bMatches[j] && ai == b[j]) {
                    aMatches[i] = true
                    bMatches[j] = true
                    matches++
                    break
                }
            }
        }

        if (matches == 0) return 0.0f

        var transpositions = 0
        var k = 0
        for (i in 0 until lenA) {
            if (!aMatches[i]) continue
            while (!bMatches[k]) k++
            if (a[i] != b[k]) transpositions++
            k++
        }

        val m = matches.toFloat()
        val t = (transpositions / 2).toFloat()
        return ((m / lenA.toFloat()) + (m / lenB.toFloat()) + ((m - t) / m)) / 3.0f
    }

    fun similarity(a: String, b: String): Float {
        val jaro = jaroSimilarity(a, b)
        if (jaro < 0.7f) return jaro

        val maxPrefix = min(4, min(a.length, b.length))
        var prefixLen = 0
        while (prefixLen < maxPrefix && a[prefixLen] == b[prefixLen]) {
            prefixLen++
        }

        return min(1.0f, jaro + (prefixLen.toFloat() * 0.1f * (1.0f - jaro)))
    }
}
