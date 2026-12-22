package com.bno.search.data.search

import com.bno.search.data.database.BnoDatabaseHelper
import com.bno.search.data.model.BnoRecord
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class BnoSearchEngine(private val dbHelper: BnoDatabaseHelper) {

    private var allRecords: List<BnoRecord> = emptyList()
    private val recordsById = mutableMapOf<Long, BnoRecord>()
    
    // Inverted in-memory index
    private val invertedTrigrams = mutableMapOf<String, MutableList<Int>>()
    private val docTrigrams = mutableListOf<Set<String>>()
    private val docWords = mutableListOf<Set<String>>()
    private val docNormalized = mutableListOf<NormalizedDoc>()

    data class NormalizedDoc(
        val code: String,
        val displayCode: String,
        val official: String,
        val latin: String,
        val synonyms: List<String>,
        val blob: String
    )

    suspend fun initialize() = withContext(Dispatchers.IO) {
        if (allRecords.isNotEmpty()) return@withContext
        
        allRecords = dbHelper.getAllRecords()
        recordsById.clear()
        invertedTrigrams.clear()
        docTrigrams.clear()
        docWords.clear()
        docNormalized.clear()

        allRecords.forEachIndexed { index, r ->
            recordsById[r.id] = r
            
            val codeNorm = HungarianTextNormalizer.normalize(r.code)
            val dispNorm = HungarianTextNormalizer.normalize(r.displayCode)
            val offNorm = HungarianTextNormalizer.normalize(r.officialName)
            val latNorm = HungarianTextNormalizer.normalize(r.latinName)
            val synsNorm = r.synonyms.map { HungarianTextNormalizer.normalize(it) }
            val blobNorm = "$codeNorm $dispNorm $offNorm $latNorm ${synsNorm.joinToString(" ")}"

            docNormalized.add(
                NormalizedDoc(
                    code = codeNorm,
                    displayCode = dispNorm,
                    official = offNorm,
                    latin = latNorm,
                    synonyms = synsNorm,
                    blob = blobNorm
                )
            )

            val words = blobNorm.split(Regex("\\s+")).filter { it.isNotBlank() }.toSet()
            docWords.add(words)

            val tris = HungarianTextNormalizer.getTrigrams(blobNorm)
            docTrigrams.add(tris)

            for (t in tris) {
                val list = invertedTrigrams.getOrPut(t) { mutableListOf() }
                list.add(index)
            }
        }
    }

    suspend fun search(query: String, limit: Int = 30): List<BnoRecord> = withContext(Dispatchers.Default) {
        val trimmed = query.trim()
        if (trimmed.isEmpty()) return@withContext emptyList()
        val normQuery = HungarianTextNormalizer.normalize(trimmed)
        if (normQuery.isEmpty()) return@withContext emptyList()

        val qTokens = normQuery.split(Regex("\\s+")).filter { it.isNotBlank() }
        val qTrigrams = HungarianTextNormalizer.getTrigrams(normQuery)

        // 1. Fast SQLite FTS5 matching
        val ftsRowIds = dbHelper.searchFts(normQuery, limit = 40)
        val ftsIndexSet = ftsRowIds.mapNotNull { recordsById[it] }.map { allRecords.indexOf(it) }

        // 2. Inverted Trigram & Fuzzy Candidate Filtering
        val candidateCounts = mutableMapOf<Int, Int>()
        for (tri in qTrigrams) {
            invertedTrigrams[tri]?.forEach { docIdx ->
                candidateCounts[docIdx] = (candidateCounts[docIdx] ?: 0) + 1
            }
        }

        // Top 200 candidates by trigram overlap + FTS results
        val topCandidateIndices = candidateCounts.entries
            .sortedByDescending { it.value }
            .take(200)
            .map { it.key }
            .toMutableSet()
        topCandidateIndices.addAll(ftsIndexSet)

        // 3. Multi-field Weighted Scoring with Levenshtein
        val scoredList = mutableListOf<Pair<BnoRecord, Float>>()

        for (idx in topCandidateIndices) {
            if (idx !in docNormalized.indices) continue
            val doc = docNormalized[idx]
            val record = allRecords[idx]
            var score = 0f

            // Direct code match boost (Max priority)
            if (normQuery == doc.code || normQuery == doc.displayCode) {
                score += 200f
            } else if (doc.code.startsWith(normQuery) || doc.displayCode.startsWith(normQuery)) {
                score += 100f
            }

            // Exact phrase match
            if (doc.official.contains(normQuery)) {
                score += 60f
            }
            if (doc.latin.contains(normQuery)) {
                score += 50f
            }
            for (syn in doc.synonyms) {
                if (syn.contains(normQuery)) {
                    score += 70f
                }
            }

            // Trigram similarity
            val triSim = HungarianTextNormalizer.trigramSimilarity(qTrigrams, docTrigrams[idx])
            score += triSim * 45f

            // Token match & typo tolerance
            val dWords = docWords[idx]
            for (qt in qTokens) {
                if (qt in dWords) {
                    score += 25f
                } else {
                    // Check Levenshtein typo distance
                    var minDistance = 99
                    for (dw in dWords) {
                        if (Math.abs(qt.length - dw.length) <= 2) {
                            val dist = HungarianTextNormalizer.levenshteinDistance(qt, dw)
                            if (dist < minDistance) {
                                minDistance = dist
                            }
                        }
                    }
                    if (minDistance == 1) {
                        score += 18f // 1 betűs elírás
                    } else if (minDistance == 2 && qt.length >= 5) {
                        score += 10f // 2 betűs elírás hosszabb szónál
                    }
                }
            }

            // FTS bonus
            if (idx in ftsIndexSet) {
                score += 30f
            }

            if (score > 5f) {
                record.matchScore = score
                scoredList.add(Pair(record, score))
            }
        }

        return@withContext scoredList.sortedByDescending { it.second }.take(limit).map { it.first }
    }

    fun getRecordsByChapter(chapter: String): List<BnoRecord> {
        return allRecords.filter { it.chapter == chapter }
    }

    fun getChapters(): List<String> {
        return allRecords.map { it.chapter }.filter { it.isNotBlank() }.distinct()
    }
}
