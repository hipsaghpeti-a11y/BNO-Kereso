package com.bno.search.engine.algorithms

import kotlin.math.max
import kotlin.math.min

/**
 * Myers / Baeza-Yates–Gonnet Bit-Parallel (Bitap / Shift-Or) fuzzy substring kereső (1:1 bitap.rs).
 */
object Bitap {
    fun fuzzySubstring(text: String, pattern: String, maxErrors: Int): Int? {
        val mRaw = pattern.length
        if (mRaw == 0) return 0
        if (text.isEmpty()) return if (mRaw <= maxErrors) mRaw else null

        val m = min(mRaw, 63)
        val maxK = min(maxErrors, m)

        val patternMask = LongArray(128) { -1L }
        for (i in 0 until m) {
            val c = pattern[i].code
            if (c < 128) {
                patternMask[c] = patternMask[c] and (1L shl i).inv()
            }
        }

        val matchBit = 1L shl (m - 1)
        val r = LongArray(maxK + 1) { -1L }
        for (k in 1..maxK) {
            r[k] = r[k - 1] shl 1
        }

        var best: Int? = null

        for (idx in 0 until text.length) {
            val c = text[idx].code
            val mask = if (c < 128) patternMask[c] else -1L

            var oldRd1 = r[0]
            r[0] = (r[0] shl 1) or mask

            if ((r[0] and matchBit) == 0L) {
                return 0
            }

            for (k in 1..maxK) {
                val tmp = r[k]
                val sub = oldRd1 shl 1
                val del = r[k - 1] shl 1
                val ins = oldRd1
                r[k] = ((r[k] shl 1) or mask) and sub and del and ins
                oldRd1 = tmp

                if ((r[k] and matchBit) == 0L) {
                    best = if (best == null) k else min(best, k)
                }
            }
        }

        return best
    }

    fun substringScore(text: String, pattern: String): Float {
        val m = pattern.length
        if (m < 3) {
            return if (text.contains(pattern)) 1.0f else 0.0f
        }
        val maxErr = when (m) {
            in 3..4 -> 1
            in 5..8 -> 2
            else -> 3
        }
        return when (val err = fuzzySubstring(text, pattern, maxErr)) {
            null -> 0.0f
            0 -> 1.0f
            else -> max(0.15f, 1.0f - (err.toFloat() / (m.toFloat() * 0.85f)))
        }
    }
}
