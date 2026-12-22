/// Szigorú (nagy pontosságú) magyar–orvosi latin fonetikai kódoló.
/// Bemenet: ékezetmentesített kisbetűs szó (ASCII `a-z0-9`).
///
/// Kezeli:
/// - Orvosi latin írásmódokat: `ph`->`f`, `th`->`t`, `rh`->`r`, `ch`->`k`, `ae`/`oe`->`e`,
///   `qu`->`kv`, `x`->`ksz`, kemény `c` (a/o/u/msh előtt) -> `k`
/// - Magyarosított latin végződéseket: `itisz`->`itis`, `ozisz`->`ozis`, `usz`->`us`
/// - Magyar helyesírási/kiejtési párokat: `ly`->`j`, `cz`->`c`, `dj`->`gy`, `tj`->`ty`
/// - Kettőzött mássalhangzók egyszerűsítését (`pp`->`p`, `ll`->`l`, `ss`->`s`, stb.)
pub fn phonetic_strict(word: &str) -> String {
    if word.is_empty() {
        return String::new();
    }

    // 1. Latin-magyar végződések egységesítése
    let mut s = word.to_string();
    if s.ends_with("itisz") {
        s.truncate(s.len() - 1); // itisz -> itis
    } else if s.ends_with("ozisz") {
        s.truncate(s.len() - 1); // ozisz -> ozis
    } else if s.ends_with("osis") {
        let base = &s[..s.len() - 4];
        s = format!("{}ozis", base);
    } else if s.ends_with("usz") && s.len() > 4 {
        s.truncate(s.len() - 1); // infarktusz -> infarktus
    }

    // 2. Sorrendérzékeny digráf és orvosi latin cserék
    let bytes = s.as_bytes();
    let n = bytes.len();
    let mut out = String::with_capacity(n);
    let mut i = 0;

    while i < n {
        let b = bytes[i];
        let next = if i + 1 < n { bytes[i + 1] } else { 0 };

        // Kétbetűs kapcsolatok
        if b == b'p' && next == b'h' {
            out.push('f');
            i += 2;
            continue;
        }
        if b == b't' && next == b'h' {
            out.push('t');
            i += 2;
            continue;
        }
        if b == b'r' && next == b'h' {
            out.push('r');
            i += 2;
            continue;
        }
        if b == b'c' && next == b'h' {
            out.push('k');
            i += 2;
            continue;
        }
        if (b == b'a' || b == b'o') && next == b'e' {
            out.push('e');
            i += 2;
            continue;
        }
        if b == b'q' && next == b'u' {
            out.push_str("kv");
            i += 2;
            continue;
        }
        if b == b'l' && next == b'y' {
            out.push('j');
            i += 2;
            continue;
        }
        if b == b'c' && next == b'z' {
            out.push('c');
            i += 2;
            continue;
        }
        if b == b'd' && next == b'j' {
            out.push_str("gy");
            i += 2;
            continue;
        }
        if b == b't' && next == b'j' {
            out.push_str("ty");
            i += 2;
            continue;
        }
        if b == b'c' && next == b's' {
            out.push_str("cs");
            i += 2;
            continue;
        }
        if b == b's' && next == b'z' {
            out.push_str("sz");
            i += 2;
            continue;
        }
        if b == b'z' && next == b's' {
            out.push_str("zs");
            i += 2;
            continue;
        }
        if (b == b'g' || b == b'n' || b == b't') && next == b'y' {
            out.push(b as char);
            out.push('y');
            i += 2;
            continue;
        }

        // Egybetűs szabályok
        match b {
            b'x' => out.push_str("ksz"),
            b'y' => out.push('i'),
            b'w' => out.push('v'),
            b'c' => {
                // Kemény 'c' (a, o, u, mássalhangzó előtt vagy szó végén) -> 'k'
                // pl. carcinoma -> karkinoma, colitis -> kolitis, coecum -> kekum
                if next == b'e' || next == b'i' || next == b'y' {
                    out.push('c');
                } else {
                    out.push('k');
                }
            }
            _ => out.push(b as char),
        }
        i += 1;
    }

    // 3. Egymás melletti azonos karakterek összevonása (pp -> p, ll -> l, ss -> s)
    collapse_duplicates(&out)
}

/// Lazább fonetikai kulcs (másodlagos, alacsonyabb súlyú egyezéshez):
/// Összevonja a magyar `sz`/`s`, `zs`/`z`, `cs`/`c` párokat is, hogy súlyos kiejtési
/// elírásokat (pl. `sivroham`, `cukorbetegseg`) is megtaláljon.
pub fn phonetic_loose(word: &str) -> String {
    let strict = phonetic_strict(word);
    let replaced = strict
        .replace("sz", "s")
        .replace("zs", "z")
        .replace("cs", "c");
    collapse_duplicates(&replaced)
}

fn collapse_duplicates(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev = 0u8;
    for b in s.bytes() {
        if b != prev {
            out.push(b as char);
            prev = b;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_medical_latin_hungarian_phonetics() {
        assert_eq!(phonetic_strict("apendicitisz"), phonetic_strict("appendicitis"));
        assert_eq!(phonetic_strict("pharyngitis"), phonetic_strict("faringitisz"));
        assert_eq!(phonetic_strict("colitis"), phonetic_strict("kolitisz"));
        assert_eq!(phonetic_strict("vakbelgyulladas"), phonetic_strict("vakbelgyuladas"));
        assert_eq!(phonetic_strict("talyog"), phonetic_strict("tajog"));
    }
}
