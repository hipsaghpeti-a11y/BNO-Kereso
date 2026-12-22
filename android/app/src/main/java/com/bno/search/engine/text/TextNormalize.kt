package com.bno.search.engine.text

import java.text.Normalizer
import java.util.Locale

object TextNormalize {
    private val MEDICAL_ABBREVS: Array<Pair<String, String>> = arrayOf(
        "k.m.n." to "kmn",
        "m.n.o." to "mno",
        "kozl.bal." to "kozlekedesi baleset",
        "szov.vizsg." to "szovettani vizsgalat",
        "szov. vizsg." to "szovettani vizsgalat",
        "szovet.vizsg." to "szovettani vizsgalat",
        "szovet. vizsg." to "szovettani vizsgalat",
        "osszeutk." to "osszeutkozes",
        "kozl." to "kozlekedesi",
        "utk." to "utkozes",
        "motork." to "motorkerekpar",
        "mot." to "motoros",
        "bales." to "baleset",
        "ser." to "serules",
        "szovett." to "szovettani",
        "szovet." to "szovettani",
        "szov." to "szovodmeny",
        "bakt." to "bakteriologiai",
        "vizsg." to "vizsgalat",
        "fert." to "fertozes",
        "rendell." to "rendellenesseg",
        "dag." to "daganat",
        "mash." to "mashol",
        "oszt." to "osztalyozott",
        "alt." to "altalanos",
        "kp." to "kozponti",
        "vet." to "veteles",
    )

    private fun isAsciiAlphaNum(c: Char): Boolean =
        (c in 'a'..'z') || (c in 'A'..'Z') || (c in '0'..'9')

    private fun isAsciiAlpha(c: Char): Boolean =
        (c in 'a'..'z') || (c in 'A'..'Z')

    private fun isAsciiDigit(c: Char): Boolean = c in '0'..'9'

    /** Levágja a záró `kmn` / `mno` jelölőt a hivatalos diagnózisról a tiszta alapfogalomhoz. */
    fun stripKmnSuffix(normalizedOfficial: String): Pair<String, Boolean> {
        if (normalizedOfficial.endsWith(" kmn")) {
            return normalizedOfficial.removeSuffix(" kmn").trim() to true
        }
        if (normalizedOfficial.endsWith(" mno")) {
            return normalizedOfficial.removeSuffix(" mno").trim() to true
        }
        return normalizedOfficial to false
    }

    /** Ékezetmentesítés és kisbetűsítés (NFKD + diakritikus jelek eltávolítása), pontok megtartásával. */
    fun foldAccentsLower(text: String): String {
        val decomposed = Normalizer.normalize(text, Normalizer.Form.NFKD)
        val out = StringBuilder(decomposed.length)
        for (i in 0 until decomposed.length) {
            val ch = decomposed[i]
            val type = Character.getType(ch)
            if (type == Character.NON_SPACING_MARK.toInt() ||
                type == Character.COMBINING_SPACING_MARK.toInt() ||
                type == Character.ENCLOSING_MARK.toInt()
            ) {
                continue
            }
            if (ch in 'A'..'Z') {
                out.append((ch.code + 32).toChar())
            } else if (ch.code < 128) {
                out.append(ch)
            } else {
                out.append(ch.toString().lowercase(Locale.ROOT))
            }
        }
        return out.toString()
    }

    /** Szóhatár-érzékeny orvosi BNO rövidítés-feloldó. */
    fun expandMedicalAbbreviations(foldedLower: String): String {
        if (foldedLower.indexOf('.') < 0) return foldedLower
        var result = foldedLower
        for ((abbr, expansion) in MEDICAL_ABBREVS) {
            var idx = result.indexOf(abbr)
            if (idx < 0) continue
            val next = StringBuilder(result.length + 16)
            var cursor = 0
            while (idx >= 0) {
                val end = idx + abbr.length
                val boundaryOk = idx == 0 || !isAsciiAlphaNum(result[idx - 1])
                if (boundaryOk) {
                    next.append(result, cursor, idx)
                    next.append(expansion)
                    if (end < result.length && isAsciiAlphaNum(result[end])) {
                        next.append(' ')
                    }
                    cursor = end
                } else {
                    next.append(result, cursor, idx + 1)
                    cursor = idx + 1
                }
                idx = result.indexOf(abbr, cursor)
            }
            next.append(result, cursor, result.length)
            result = next.toString()
        }
        return result
    }

    /** Teljes szövegnormalizálás kereséshez és indexeléshez. */
    fun normalizeText(text: String): String {
        if (text.isEmpty()) return ""
        val folded = foldAccentsLower(text)
        val expanded = expandMedicalAbbreviations(folded)

        val out = StringBuilder(expanded.length)
        var prevSpace = true
        for (i in 0 until expanded.length) {
            val ch = expanded[i]
            if (isAsciiAlphaNum(ch)) {
                out.append(ch)
                prevSpace = false
            } else if (!prevSpace) {
                out.append(' ')
                prevSpace = true
            }
        }
        if (out.isNotEmpty() && out[out.length - 1] == ' ') {
            out.setLength(out.length - 1)
        }
        return out.toString()
    }

    /** BNO kód normalizálása (`"K35.90+"` -> `"k3590"`, `"k 35.8"` -> `"k358"`). */
    fun normalizeCode(text: String): String {
        val out = StringBuilder(8)
        for (i in 0 until text.length) {
            val ch = text[i]
            if (isAsciiAlphaNum(ch)) {
                out.append(if (ch in 'A'..'Z') (ch.code + 32).toChar() else ch)
            }
        }
        return out.toString()
    }

    /** Eldönti, hogy egy keresőkifejezés valószínűsíthetően BNO-kód-e (beleértve NEAK I10H0, A150A). */
    fun looksLikeBnoCode(raw: String): Boolean {
        val code = normalizeCode(raw)
        return when (code.length) {
            2 -> isAsciiAlpha(code[0]) && isAsciiDigit(code[1])
            in 3..6 -> {
                if (!isAsciiAlpha(code[0]) || !isAsciiDigit(code[1]) || !isAsciiDigit(code[2])) {
                    false
                } else {
                    var ok = true
                    for (i in 3 until code.length) {
                        if (!isAsciiAlphaNum(code[i])) {
                            ok = false
                            break
                        }
                    }
                    ok
                }
            }
            else -> false
        }
    }

    /** Igaz, ha `needle` pontos szóhatáron (eleje és vége is szóhatár) szerepel `haystack`-ben. */
    fun containsWholePhrase(haystack: String, needle: String): Boolean {
        if (needle.isEmpty() || haystack.length < needle.length) return false
        var offset = 0
        while (offset <= haystack.length - needle.length) {
            val start = haystack.indexOf(needle, offset)
            if (start < 0) return false
            val end = start + needle.length
            val leftOk = start == 0 || haystack[start - 1] == ' '
            val rightOk = end == haystack.length || haystack[end] == ' '
            if (leftOk && rightOk) return true
            offset = start + 1
        }
        return false
    }

    /** Igaz, ha `needle` szóeleji határon (szókezdő prefixként) szerepel `haystack`-ben. */
    fun containsWordPrefix(haystack: String, needle: String): Boolean {
        if (needle.isEmpty() || haystack.length < needle.length) return false
        var offset = 0
        while (offset <= haystack.length - needle.length) {
            val start = haystack.indexOf(needle, offset)
            if (start < 0) return false
            if (start == 0 || haystack[start - 1] == ' ') return true
            offset = start + 1
        }
        return false
    }

    /** Tokenekre bontás már normalizált szövegen. */
    fun tokenize(normalized: String): List<String> {
        if (normalized.isEmpty()) return emptyList()
        val res = ArrayList<String>(4)
        var start = -1
        for (i in 0 until normalized.length) {
            if (normalized[i].isWhitespace()) {
                if (start >= 0) {
                    res.add(normalized.substring(start, i))
                    start = -1
                }
            } else if (start < 0) {
                start = i
            }
        }
        if (start >= 0) {
            res.add(normalized.substring(start))
        }
        return res
    }

    /** Tokenek + azok magyar stemmelt tövei (duplikátumok nélkül, sorrendtartó). */
    fun tokenizeWithStems(normalized: String): List<String> {
        if (normalized.isEmpty()) return emptyList()
        val rawTokens = tokenize(normalized)
        val tokens = ArrayList<String>(rawTokens.size * 2)
        for (s in rawTokens) {
            val stemmed = HungarianStemmer.stem(s)
            if (!tokens.contains(s)) {
                tokens.add(s)
            }
            if (stemmed.length >= 3 && !tokens.contains(stemmed)) {
                tokens.add(stemmed)
            }
        }
        return tokens
    }

    /** Megvizsgálja, hogy egy szinonima illeszkedik-e az aktuális keresésre (kiemeléshez). */
    fun synonymMatchesQuery(syn: String, normQuery: String, queryTokens: List<String>): Boolean {
        if (normQuery.length < 2) return false
        val normSyn = normalizeText(syn)
        if (normSyn.isEmpty()) return false
        if (normSyn == normQuery || normSyn.contains(normQuery)) return true
        if (queryTokens.isEmpty()) return false
        val synTokens = tokenize(normSyn)
        return queryTokens.any { qt ->
            if (qt.length < 2) false
            else synTokens.any { st ->
                st == qt || (qt.length >= 3 && (st.contains(qt) || qt.contains(st)))
            }
        }
    }
}
