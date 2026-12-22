package com.bno.search.engine.algorithms

import kotlin.math.max
import kotlin.math.min

/**
 * Kompakt Trigram és Bigram invertált index (1:1 ngram.rs).
 * Az ASCII 3- és 2-gramokat primitív Int kulcsokba csomagolja a gyors kereséshez.
 */
class NGramIndex private constructor(
    private val trigramPostings: HashMap<Int, IntArray>,
    private val bigramPostings: HashMap<Int, IntArray>,
    private val docTrigramCounts: ShortArray,
    private val docBigramCounts: ShortArray,
    private val numDocs: Int,
) {
    fun search(normalizedQuery: String, topK: Int): List<Pair<Int, Float>> {
        if (normalizedQuery.isEmpty() || numDocs == 0) return emptyList()

        val qTris = extractTrigrams(normalizedQuery)
        val qBis = extractBigrams(normalizedQuery)

        val triHits = IntArray(numDocs)
        val touchedList = ArrayList<Int>(256)
        val touchedFlag = BooleanArray(numDocs)
        var triHitCount = 0

        for (t in qTris) {
            val postings = trigramPostings[t] ?: continue
            for (docId in postings) {
                if (triHits[docId] == 0) {
                    triHitCount++
                    if (!touchedFlag[docId]) {
                        touchedFlag[docId] = true
                        touchedList.add(docId)
                    }
                }
                triHits[docId]++
            }
        }

        val useBigrams = normalizedQuery.length <= 5 || triHitCount < 30
        var biHits: IntArray? = null
        var hasBiHits = false
        if (useBigrams) {
            val bh = IntArray(numDocs)
            for (b in qBis) {
                val postings = bigramPostings[b] ?: continue
                for (docId in postings) {
                    if (bh[docId] == 0 && !touchedFlag[docId]) {
                        touchedFlag[docId] = true
                        touchedList.add(docId)
                    }
                    bh[docId]++
                    hasBiHits = true
                }
            }
            biHits = bh
        }

        val qTriLen = max(1, qTris.size).toFloat()
        val qBiLen = max(1, qBis.size).toFloat()

        val scored = ArrayList<Pair<Int, Float>>(touchedList.size)
        for (dIdx in touchedList) {
            val tInter = triHits[dIdx].toFloat()
            val bInter = biHits?.get(dIdx)?.toFloat() ?: 0f

            val dTriLen = max(1, docTrigramCounts[dIdx].toInt() and 0xFFFF).toFloat()
            val triDice = (2.0f * tInter) / (qTriLen + dTriLen)
            val triCov = tInter / qTriLen
            val triScore = 0.45f * triDice + 0.55f * triCov

            val biScore = if (bInter > 0f) {
                val dBiLen = max(1, docBigramCounts[dIdx].toInt() and 0xFFFF).toFloat()
                val biDice = (2.0f * bInter) / (qBiLen + dBiLen)
                val biCov = bInter / qBiLen
                0.45f * biDice + 0.55f * biCov
            } else {
                0.0f
            }

            val combined = if (hasBiHits) {
                0.70f * triScore + 0.30f * biScore
            } else {
                triScore
            }

            if (combined > 0.08f) {
                scored.add(dIdx to combined)
            }
        }

        scored.sortWith { a, b ->
            val cmp = b.second.compareTo(a.second)
            if (cmp != 0) cmp else a.first.compareTo(b.first)
        }
        return if (scored.size > topK) scored.subList(0, topK) else scored
    }

    companion object {
        fun build(docBlobs: List<String>): NGramIndex {
            val triLists = HashMap<Int, ArrayList<Int>>(16384)
            val biLists = HashMap<Int, ArrayList<Int>>(2048)
            val docTriCounts = ShortArray(docBlobs.size)
            val docBiCounts = ShortArray(docBlobs.size)

            for (docId in docBlobs.indices) {
                val blob = docBlobs[docId]
                val tris = extractTrigrams(blob)
                docTriCounts[docId] = min(tris.size, 65535).toShort()
                for (t in tris) {
                    triLists.getOrPut(t) { ArrayList(4) }.add(docId)
                }

                val bis = extractBigrams(blob)
                docBiCounts[docId] = min(bis.size, 65535).toShort()
                for (b in bis) {
                    biLists.getOrPut(b) { ArrayList(8) }.add(docId)
                }
            }

            val triPostings = HashMap<Int, IntArray>(triLists.size * 2)
            for ((k, list) in triLists) {
                val arr = IntArray(list.size)
                for (i in list.indices) arr[i] = list[i]
                triPostings[k] = arr
            }

            val biPostings = HashMap<Int, IntArray>(biLists.size * 2)
            for ((k, list) in biLists) {
                val arr = IntArray(list.size)
                for (i in list.indices) arr[i] = list[i]
                biPostings[k] = arr
            }

            return NGramIndex(triPostings, biPostings, docTriCounts, docBiCounts, docBlobs.size)
        }

        fun extractTrigrams(text: String): IntArray {
            val n = text.length
            if (n == 0) return IntArray(0)
            val paddedLen = n + 2
            val seen = HashSet<Int>(paddedLen * 2)
            val buf = IntArray(paddedLen)
            var count = 0
            for (i in 0 until paddedLen - 2) {
                val c0 = if (i == 0) 32 else (text[i - 1].code and 0xFF)
                val c1 = if (i + 1 == paddedLen - 1) 32 else (text[i].code and 0xFF)
                val c2 = if (i + 2 == paddedLen - 1) 32 else (text[i + 1].code and 0xFF)
                val key = (c0 shl 16) or (c1 shl 8) or c2
                if (seen.add(key)) {
                    buf[count++] = key
                }
            }
            return buf.copyOf(count)
        }

        fun extractBigrams(text: String): IntArray {
            val n = text.length
            if (n == 0) return IntArray(0)
            val paddedLen = n + 2
            val seen = HashSet<Int>(paddedLen * 2)
            val buf = IntArray(paddedLen)
            var count = 0
            for (i in 0 until paddedLen - 1) {
                val c0 = if (i == 0) 32 else (text[i - 1].code and 0xFF)
                val c1 = if (i + 1 == paddedLen - 1) 32 else (text[i].code and 0xFF)
                val key = (c0 shl 8) or c1
                if (seen.add(key)) {
                    buf[count++] = key
                }
            }
            return buf.copyOf(count)
        }
    }
}
