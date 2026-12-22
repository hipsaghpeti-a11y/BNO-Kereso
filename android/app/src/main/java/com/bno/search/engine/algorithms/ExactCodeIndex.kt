package com.bno.search.engine.algorithms

import com.bno.search.data.model.BnoRecord
import com.bno.search.engine.text.TextNormalize

enum class CodeMatchKind {
    Exact,
    Prefix,
    HierarchicalFallback,
}

data class CodeMatch(
    val docId: Int,
    val score: Float,
    val kind: CodeMatchKind,
)

/**
 * BNO kód, prefix és hierarchikus 3-jegyű fallback index (1:1 exact_code.rs).
 */
class ExactCodeIndex private constructor(
    private val exactMap: HashMap<String, Int>,
    private val code3Map: HashMap<String, IntArray>,
    private val normCodes: Array<String>,
) {
    fun search(rawQuery: String, limit: Int): List<CodeMatch> {
        val q = TextNormalize.normalizeCode(rawQuery)
        if (q.length < 2) return emptyList()

        val results = ArrayList<CodeMatch>()

        // 1. Pontos egyezés (O(1))
        exactMap[q]?.let { docId ->
            results.add(CodeMatch(docId, 1.0f, CodeMatchKind.Exact))
        }

        // 2. Prefix egyezés (pl. "k35" vagy "k359")
        if (q.length >= 3) {
            val c3 = q.substring(0, 3)
            val group = code3Map[c3]
            if (group != null) {
                for (docId in group) {
                    if (results.any { it.docId == docId }) continue
                    val nc = normCodes[docId]
                    if (nc.startsWith(q)) {
                        val isPrimary = nc.endsWith("90") || nc.endsWith("h0")
                        val score = if (isPrimary) 0.92f else 0.90f
                        results.add(CodeMatch(docId, score, CodeMatchKind.Prefix))
                    }
                }

                // 3. Hierarchikus fallback (pl. "K35.8" -> K35 csoport)
                if (results.isEmpty() && q.length >= 4) {
                    for (docId in group) {
                        val nc = normCodes[docId]
                        val isPrimary = nc.endsWith("90") || nc.endsWith("h0")
                        val score = if (isPrimary) 0.78f else 0.72f
                        results.add(CodeMatch(docId, score, CodeMatchKind.HierarchicalFallback))
                    }
                }
            }
        } else {
            // 2 karakteres prefix (pl. "k3")
            for (idx in normCodes.indices) {
                if (normCodes[idx].startsWith(q)) {
                    results.add(CodeMatch(idx, 0.80f, CodeMatchKind.Prefix))
                    if (results.size >= limit) break
                }
            }
        }

        results.sortWith { a, b -> b.score.compareTo(a.score) }
        return if (results.size > limit) results.subList(0, limit) else results
    }

    companion object {
        fun build(records: List<BnoRecord>): ExactCodeIndex {
            val exactMap = HashMap<String, Int>(records.size * 2)
            val code3Lists = HashMap<String, ArrayList<Int>>(2048)
            val normCodes = Array(records.size) { "" }

            for (idx in records.indices) {
                val r = records[idx]
                val c = TextNormalize.normalizeCode(r.code)
                val c3 = TextNormalize.normalizeCode(r.code3)
                exactMap[c] = idx
                code3Lists.getOrPut(c3) { ArrayList(4) }.add(idx)
                normCodes[idx] = c
            }

            val code3Map = HashMap<String, IntArray>(code3Lists.size * 2)
            for ((k, list) in code3Lists) {
                val arr = IntArray(list.size)
                for (i in list.indices) arr[i] = list[i]
                code3Map[k] = arr
            }

            return ExactCodeIndex(exactMap, code3Map, normCodes)
        }
    }
}
