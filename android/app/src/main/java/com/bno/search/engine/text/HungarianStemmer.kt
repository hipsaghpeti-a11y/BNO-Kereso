package com.bno.search.engine.text

/**
 * Magyar morfológiai toldalékcsupaszító (Stemmer) hasonulás-kezeléssel.
 * Bemenet: ékezetmentesített, kisbetűs ASCII szó (pl. "vesegorccsel", "vakbelgyulladasban").
 */
object HungarianStemmer {
    private val ASSIMILATED: Array<Pair<String, String>> = arrayOf(
        "ccsel" to "cs",
        "ccsal" to "cs",
        "sszel" to "sz",
        "sszal" to "sz",
        "zzsel" to "zs",
        "zzsal" to "zs",
        "ggyel" to "gy",
        "ggyal" to "gy",
        "nnyel" to "ny",
        "nnyal" to "ny",
        "ttyel" to "ty",
        "ttyal" to "ty",
        "ssel" to "s",
        "ssal" to "s",
        "ttel" to "t",
        "ttal" to "t",
        "kkel" to "k",
        "kkal" to "k",
        "ppel" to "p",
        "ppal" to "p",
        "bbel" to "b",
        "bbal" to "b",
        "ddel" to "d",
        "ddal" to "d",
        "ffel" to "f",
        "ffal" to "f",
        "ggel" to "g",
        "ggal" to "g",
        "llel" to "l",
        "llal" to "l",
        "mmel" to "m",
        "mmal" to "m",
        "nnel" to "n",
        "nnal" to "n",
        "rrel" to "r",
        "rral" to "r",
        "zzel" to "z",
        "zzal" to "z",
    )

    private val SUFFIXES: Array<String> = arrayOf(
        "onkent", "enkent", "ankent", "stul", "kent", "ban", "ben", "bol", "nak", "nek", "nal",
        "nel", "rol", "tol", "hoz", "hez", "ert", "val", "vel", "ig", "ba", "be", "ra", "re",
        "on", "en", "ok", "ek", "ak", "ot", "et", "at", "ja", "je",
    )

    private val SINGLE_CHAR_SUFFIXES = charArrayOf('a', 'e', 'k', 't', 'i')

    fun stem(word: String): String {
        val len = word.length
        if (len <= 4) return word

        if (isProtectedMedicalEnding(word)) return word

        // 1. Teljes hasonulású -val/-vel esetragok
        for ((suffix, replacement) in ASSIMILATED) {
            if (word.endsWith(suffix)) {
                val prefixLen = len - suffix.length
                if (prefixLen + replacement.length >= 4) {
                    return word.substring(0, prefixLen) + replacement
                }
            }
        }

        // 2. Hosszabb esetragok és képzők
        for (suffix in SUFFIXES) {
            if (word.endsWith(suffix)) {
                val stemLen = len - suffix.length
                if (stemLen >= 4) {
                    return word.substring(0, stemLen)
                }
            }
        }

        // 3. Egykarakteres birtokjel / tárgyrag / többesszám csak hosszabb szavaknál
        if (len >= 7) {
            val last = word[len - 1]
            for (ch in SINGLE_CHAR_SUFFIXES) {
                if (last == ch) {
                    val stem = word.substring(0, len - 1)
                    if (stem.length >= 6 && !isProtectedMedicalEnding(stem)) {
                        return stem
                    }
                }
            }
        }

        return word
    }

    private fun isProtectedMedicalEnding(word: String): Boolean {
        return word.endsWith("itis") ||
            word.endsWith("itisz") ||
            word.endsWith("osis") ||
            word.endsWith("ozis") ||
            word.endsWith("oma") ||
            word.endsWith("emia") ||
            word.endsWith("aemia") ||
            word.endsWith("pathia") ||
            word.endsWith("algia") ||
            word.endsWith("plasia") ||
            word.endsWith("megalia") ||
            word.endsWith("scopia") ||
            word.endsWith("tomia") ||
            word.endsWith("ae")
    }
}
