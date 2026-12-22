package com.bno.search.engine.text

/**
 * Szigorú és laza magyar–orvosi latin fonetikai kódoló (1:1 a Rust phonetics.rs-sel).
 */
object Phonetics {
    fun phoneticStrict(word: String): String {
        if (word.isEmpty()) return ""

        // 1. Latin-magyar végződések egységesítése
        val s = when {
            word.endsWith("itisz") -> word.substring(0, word.length - 1)
            word.endsWith("ozisz") -> word.substring(0, word.length - 1)
            word.endsWith("osis") -> word.substring(0, word.length - 4) + "ozis"
            word.endsWith("usz") && word.length > 4 -> word.substring(0, word.length - 1)
            else -> word
        }

        // 2. Sorrendérzékeny digráf és orvosi latin cserék
        val n = s.length
        val out = StringBuilder(n)
        var i = 0
        while (i < n) {
            val b = s[i]
            val next = if (i + 1 < n) s[i + 1] else '\u0000'

            if (b == 'p' && next == 'h') {
                out.append('f'); i += 2; continue
            }
            if (b == 't' && next == 'h') {
                out.append('t'); i += 2; continue
            }
            if (b == 'r' && next == 'h') {
                out.append('r'); i += 2; continue
            }
            if (b == 'c' && next == 'h') {
                out.append('k'); i += 2; continue
            }
            if ((b == 'a' || b == 'o') && next == 'e') {
                out.append('e'); i += 2; continue
            }
            if (b == 'q' && next == 'u') {
                out.append("kv"); i += 2; continue
            }
            if (b == 'l' && next == 'y') {
                out.append('j'); i += 2; continue
            }
            if (b == 'c' && next == 'z') {
                out.append('c'); i += 2; continue
            }
            if (b == 'd' && next == 'j') {
                out.append("gy"); i += 2; continue
            }
            if (b == 't' && next == 'j') {
                out.append("ty"); i += 2; continue
            }
            if (b == 'c' && next == 's') {
                out.append("cs"); i += 2; continue
            }
            if (b == 's' && next == 'z') {
                out.append("sz"); i += 2; continue
            }
            if (b == 'z' && next == 's') {
                out.append("zs"); i += 2; continue
            }
            if ((b == 'g' || b == 'n' || b == 't') && next == 'y') {
                out.append(b); out.append('y'); i += 2; continue
            }

            when (b) {
                'x' -> out.append("ksz")
                'y' -> out.append('i')
                'w' -> out.append('v')
                'c' -> {
                    if (next == 'e' || next == 'i' || next == 'y') {
                        out.append('c')
                    } else {
                        out.append('k')
                    }
                }
                else -> out.append(b)
            }
            i += 1
        }

        // 3. Egymás melletti azonos karakterek összevonása
        return collapseDuplicates(out)
    }

    fun phoneticLoose(word: String): String {
        val strict = phoneticStrict(word)
        val replaced = strict
            .replace("sz", "s")
            .replace("zs", "z")
            .replace("cs", "c")
        return collapseDuplicates(replaced)
    }

    private fun collapseDuplicates(s: CharSequence): String {
        val out = StringBuilder(s.length)
        var prev = '\u0000'
        for (i in 0 until s.length) {
            val ch = s[i]
            if (ch != prev) {
                out.append(ch)
                prev = ch
            }
        }
        return out.toString()
    }
}
