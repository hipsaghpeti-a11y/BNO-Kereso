package com.bno.search

import com.bno.search.data.dataset.DatasetLoader
import com.bno.search.data.model.AlgorithmKind
import com.bno.search.data.model.SearchOptions
import com.bno.search.engine.BnoSearchEngine
import com.bno.search.engine.algorithms.Bitap
import com.bno.search.engine.algorithms.BkTree
import com.bno.search.engine.algorithms.DamerauLevenshtein
import com.bno.search.engine.algorithms.JaroWinkler
import com.bno.search.engine.algorithms.QwertzWeighted
import com.bno.search.engine.text.HungarianStemmer
import com.bno.search.engine.text.Phonetics
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.io.FileInputStream

/**
 * 1:1 port a Windows bno_search/tests/search_tests.rs teljes tesztkészletéről + algoritmus unit tesztek.
 */
class BnoSearchEngineTest {
    companion object {
        private val sharedEngine: BnoSearchEngine by lazy {
            val candidates = listOf(
                File("src/main/assets/${DatasetLoader.ASSET_NAME}"),
                File("app/src/main/assets/${DatasetLoader.ASSET_NAME}"),
                File("../bno_dataset.json"),
                File("../../bno_dataset.json"),
            )
            val file = candidates.firstOrNull { it.isFile }
                ?: error("Nem található a BNO adatállomány a tesztekhez! Munka könyvtár: ${File(".").absolutePath}")
            val gzipped = file.name.endsWith(".gz")
            val records = FileInputStream(file).use { DatasetLoader.loadFromStream(it, gzipped = gzipped) }
            BnoSearchEngine.build(records)
        }
    }

    private fun assertCode3InTop(query: String, expectedPrefixes: List<String>, topN: Int) {
        val resp = sharedEngine.search(
            query,
            SearchOptions(algorithm = AlgorithmKind.HybridEnsemble, limit = topN, chapterFilter = null),
        )
        val found = resp.hits.take(topN).any { h ->
            expectedPrefixes.any { p -> h.record.code3.equals(p, ignoreCase = true) }
        }
        val got = resp.hits.take(topN).map { "${it.record.displayCode} (${it.record.officialName})" }
        assertTrue(
            "A '$query' lekérdezésnél várt $expectedPrefixes egyik sem szerepel a Top-$topN-ban! Kapott: $got",
            found,
        )
    }

    @Test
    fun testDatasetCountAndBuild() {
        assertEquals(11680, sharedEngine.recordCount)
        assertEquals(23, sharedEngine.chapters.size)
        println("Android Kotlin BnoSearchEngine build time: ${sharedEngine.buildTimeMs} ms, vocab: ${sharedEngine.vocabSize}")
    }

    @Test
    fun testAlgorithmPrimitives() {
        // Stemmer
        assertEquals("vesegorcs", HungarianStemmer.stem("vesegorccsel"))
        assertEquals("vakbelgyulladas", HungarianStemmer.stem("vakbelgyulladassal"))
        assertEquals("vakbelgyulladas", HungarianStemmer.stem("vakbelgyulladasban"))
        assertEquals("szivinfarktus", HungarianStemmer.stem("szivinfarktusban"))
        assertEquals("cukorbetegseg", HungarianStemmer.stem("cukorbetegsegre"))
        assertEquals("appendicitis", HungarianStemmer.stem("appendicitis"))

        // Phonetics
        assertEquals(Phonetics.phoneticStrict("apendicitisz"), Phonetics.phoneticStrict("appendicitis"))
        assertEquals(Phonetics.phoneticStrict("pharyngitis"), Phonetics.phoneticStrict("faringitisz"))
        assertEquals(Phonetics.phoneticStrict("colitis"), Phonetics.phoneticStrict("kolitisz"))
        assertEquals(Phonetics.phoneticStrict("vakbelgyulladas"), Phonetics.phoneticStrict("vakbelgyuladas"))
        assertEquals(Phonetics.phoneticStrict("talyog"), Phonetics.phoneticStrict("tajog"))

        // True Damerau-Levenshtein vs OSA
        assertEquals(2, DamerauLevenshtein.trueDamerauLevenshtein("ca", "abc"))
        assertEquals(1, DamerauLevenshtein.trueDamerauLevenshtein("vakbegl", "vakbel"))
        assertEquals(1, DamerauLevenshtein.trueDamerauLevenshtein("vakble", "vakbel"))
        assertEquals(1, DamerauLevenshtein.trueDamerauLevenshtein("diabtesz", "diabetesz"))
        assertEquals(1, DamerauLevenshtein.levenshtein("vakbelgyulladas", "vakbelgyuladas"))

        // QWERTZ
        val dZy = QwertzWeighted.weightedDistance("syivroham", "szivroham")
        val dFar = QwertzWeighted.weightedDistance("spivroham", "szivroham")
        assertTrue("z/y csere legyen olcsóbb: $dZy vs $dFar", dZy < dFar)

        // Jaro-Winkler
        val s1 = JaroWinkler.similarity("appendicitis", "apendicitis")
        val s2 = JaroWinkler.similarity("appendicitis", "bronchitis")
        assertTrue("s1=$s1", s1 > 0.93f)
        assertTrue(s1 > s2)

        // Bitap
        assertEquals(0, Bitap.fuzzySubstring("hashartyagyulladassal", "gyulladas", 2))
        assertEquals(1, Bitap.fuzzySubstring("hashartyagyulladassal", "gyuladas", 2))
        assertEquals(null, Bitap.fuzzySubstring("hashartyagyulladassal", "cukorbeteg", 2))

        // BK-Tree exact match with brute force
        val vocab = listOf(
            "vakbelgyulladas", "vakbel", "appendicitis", "apendicitis",
            "szivroham", "szivinfarktus", "cukorbetegseg", "vesegorcs", "tudogyulladas", "gyulladas",
        )
        val tree = BkTree.build(vocab, IntArray(vocab.size) { 1 })
        for (q in listOf("vakbelgyuladas", "apendicitisz", "szivinfarkus", "tudogyuladas")) {
            val bkRes = tree.search(q, 2).sortedBy { it.first }
            val bfRes = vocab.mapIndexedNotNull { i, w ->
                val d = DamerauLevenshtein.levenshtein(w, q)
                if (d <= 2) i to d else null
            }.sortedBy { it.first }
            assertEquals("BK-Tree eltérés lekérdezésnél: $q", bfRes, bkRes)
        }
    }

    @Test
    fun testTyposAndPhonetics() {
        assertCode3InTop("vakbélgyúlladás", listOf("K35"), 3)
        assertCode3InTop("apendicitisz", listOf("K35"), 3)
        assertCode3InTop("Appendicitis acuta", listOf("K35"), 3)
        assertCode3InTop("szívinfarkus", listOf("I21"), 5)
        assertCode3InTop("tudogyuladas", listOf("J18", "J12", "J15"), 5)
    }

    @Test
    fun testQwertzAndTranspositions() {
        assertCode3InTop("syivroham", listOf("I21"), 5)
        assertCode3InTop("vakbégl", listOf("K35", "C18", "D12"), 5)
        assertCode3InTop("diabtesz", listOf("E10", "E11", "E14"), 5)
        assertCode3InTop("infleunza", listOf("J10", "J11", "J09"), 5)
    }

    @Test
    fun testHungarianInflectionsAndAssimilations() {
        assertCode3InTop("vesegörccsel", listOf("N23", "N20"), 5)
        assertCode3InTop("vakbélgyulladásban", listOf("K35"), 5)
        assertCode3InTop("szívinfarktusban", listOf("I21"), 5)
        assertCode3InTop("cukorbetegségre", listOf("E10", "E11", "E14"), 5)
    }

    @Test
    fun testExactCodesAndWhoHierarchicalFallback() {
        val exact = sharedEngine.search("K35.90", SearchOptions())
        assertEquals("K3590", exact.hits[0].record.code)

        val compact = sharedEngine.search("k3590", SearchOptions())
        assertEquals("K3590", compact.hits[0].record.code)

        val fallback = sharedEngine.search("K35.8", SearchOptions())
        assertTrue(fallback.hits.isNotEmpty())
        assertEquals("K35", fallback.hits[0].record.code3)
    }

    @Test
    fun testAll12AlgorithmsExecuteCleanly() {
        for (algo in AlgorithmKind.ALL) {
            val resp = sharedEngine.search(
                "vakbelgyulladas",
                SearchOptions(algorithm = algo, limit = 10, chapterFilter = null),
            )
            if (algo != AlgorithmKind.ExactCode) {
                assertTrue(
                    "Az $algo algoritmus nem adott találatot 'vakbelgyulladas'-ra",
                    resp.hits.isNotEmpty(),
                )
            }
        }
    }

    @Test
    fun testPrimaryKmnDiagnosisRanksFirst() {
        val migren = sharedEngine.search("migrén", SearchOptions())
        assertEquals(
            "Várt: G4390, kapott: ${migren.hits[0].record.displayCode} (${migren.hits[0].record.officialName})",
            "G4390",
            migren.hits[0].record.code,
        )

        val tudo = sharedEngine.search("tüdőgyulladás", SearchOptions())
        assertEquals(
            "Várt: J1890, kapott: ${tudo.hits[0].record.displayCode} (${tudo.hits[0].record.officialName})",
            "J1890",
            tudo.hits[0].record.code,
        )

        val herpesz = sharedEngine.search("herpesz", SearchOptions())
        assertEquals(
            "Várt: B0090, kapott: ${herpesz.hits[0].record.displayCode} (${herpesz.hits[0].record.officialName})",
            "B0090",
            herpesz.hits[0].record.code,
        )

        val szivroham = sharedEngine.search("szívroham", SearchOptions())
        assertEquals(
            "Várt: I2190, kapott: ${szivroham.hits[0].record.displayCode} (${szivroham.hits[0].record.officialName})",
            "I2190",
            szivroham.hits[0].record.code,
        )
    }

    @Test
    fun testHungarianNeakAlphanumericBnoCodes() {
        for (q in listOf("I10.H0", "I10H0", "I10.H")) {
            val resp = sharedEngine.search(q, SearchOptions())
            assertTrue(
                "A '$q' NEAK kódra I10H0 az elvárt #1 találat, kapott: ${resp.hits.firstOrNull()?.record?.code}",
                resp.hits.isNotEmpty() && resp.hits[0].record.code == "I10H0",
            )
        }

        val a15 = sharedEngine.search("A15.0A", SearchOptions())
        assertTrue(
            "Az 'A15.0A' NEAK kódra A150A az elvárt #1 találat",
            a15.hits.isNotEmpty() && a15.hits[0].record.code == "A150A",
        )
    }

    @Test
    fun testAbbreviationBoundaryNoSzovetelesCorruption() {
        val resp = sharedEngine.search("szoveteles", SearchOptions())
        assertTrue("A 'szoveteles' lekérdezésnek adnia kell találatot", resp.hits.isNotEmpty())
        assertFalse(
            "A 'szoveteles' ne korrumpált A16 rekordokat hozzon fel! Kapott: ${resp.hits[0].record.displayCode}",
            resp.hits[0].record.code3.equals("A16", ignoreCase = true),
        )
    }

    @Test
    fun testMixedCodeAndTextQuery() {
        val resp = sharedEngine.search("K35 vakbél", SearchOptions())
        assertTrue(resp.hits.isNotEmpty())
        assertEquals("K35", resp.hits[0].record.code3)
        assertFalse(
            "A 'k35' BNO kódot ne javítsa elírásként a SymSpell: ${resp.corrections}",
            resp.corrections.any { it.first == "k35" },
        )
    }

    @Test
    fun testSplitCompoundWithTypoAndSymspellGating() {
        assertCode3InTop("vakbél gyuladás", listOf("K35"), 3)
        assertCode3InTop("infleunza", listOf("J10", "J11", "J09"), 1)
        assertCode3InTop("pneumonia", listOf("J18", "J12", "J15"), 1)
        assertCode3InTop("agyvérzés", listOf("I61", "I60", "I64"), 1)
    }

    @Test
    fun testChapterFilterPrefiltersBeforeTruncation() {
        val urogenitalChapter = sharedEngine.chapters.first {
            it.contains("XIV.") || it.lowercase().contains("urogenit")
        }
        val resp = sharedEngine.search(
            "gyulladás",
            SearchOptions(
                algorithm = AlgorithmKind.HybridEnsemble,
                limit = 15,
                chapterFilter = urogenitalChapter,
            ),
        )
        assertTrue("Kevés találat a XIV. fejezetből: ${resp.hits.size}", resp.hits.size >= 5)
        assertTrue(resp.hits.all { it.record.chapter == urogenitalChapter })
    }
}
