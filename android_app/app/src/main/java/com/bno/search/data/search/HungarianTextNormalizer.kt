package com.bno.search.data.search

import java.text.Normalizer

object HungarianTextNormalizer {
    
    /**
     * Eltávolítja az ékezeteket és kisbetűsíti a szöveget a gyors, hibatűrő kereséshez.
     */
    fun normalize(text: String?): String {
        if (text.isNullOrBlank()) return ""
        val normalized = Normalizer.normalize(text.lowercase(), Normalizer.Form.NFD)
        return normalized.replace(Regex("\\p{M}"), "").replace(Regex("[^a-z0-9\\s]"), " ").trim()
    }

    /**
     * Trigram halmazt képez a szövegből a fuzzy hasonlósághoz.
     */
    fun getTrigrams(text: String): Set<String> {
        val padded = "  ${normalize(text)} "
        val set = mutableSetOf<String>()
        for (i in 0 until (padded.length - 2)) {
            set.add(padded.substring(i, i + 3))
        }
        return set
    }

    /**
     * Trigram Jaccard hasonlósági együttható számítása (0.0 - 1.0).
     */
    fun trigramSimilarity(setA: Set<String>, setB: Set<String>): Float {
        if (setA.isEmpty() || setB.isEmpty()) return 0f
        val intersection = setA.intersect(setB).size
        val union = setA.union(setB).size
        return if (union > 0) intersection.toFloat() / union.toFloat() else 0f
    }

    /**
     * Gyors Levenshtein távolság számítás.
     */
    fun levenshteinDistance(s1: String, s2: String): Int {
        if (s1 == s2) return 0
        if (s1.isEmpty()) return s2.length
        if (s2.isEmpty()) return s1.length

        val d = Array(s1.length + 1) { IntArray(s2.length + 1) }
        for (i in 0..s1.length) d[i][0] = i
        for (j in 0..s2.length) d[0][j] = j

        for (i in 1..s1.length) {
            for (j in 1..s2.length) {
                val cost = if (s1[i - 1] == s2[j - 1]) 0 else 1
                d[i][j] = minOf(
                    d[i - 1][j] + 1,      // törlés
                    d[i][j - 1] + 1,      // beszúrás
                    d[i - 1][j - 1] + cost // csere
                )
            }
        }
        return d[s1.length][s2.length]
    }
}
