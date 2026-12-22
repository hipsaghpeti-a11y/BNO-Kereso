/// Magyar morfológiai toldalékcsupaszító (Stemmer) hasonulás-kezeléssel.
/// Bemenet: ékezetmentesített, kisbetűs ASCII szó (pl. `"vesegorccsel"`, `"vakbelgyulladasban"`).
pub fn stem_hungarian(word: &str) -> String {
    let len = word.len();
    if len <= 4 {
        return word.to_string();
    }

    // Ne csonkítsuk a klasszikus latin/orvosi végződéseket (-itis, -osis, -oma, -emia, -pathia)
    if is_protected_medical_ending(word) {
        return word.to_string();
    }

    // 1. Teljes hasonulású -val/-vel esetragok (pl. vesegorccsel -> vesegorcs, gyulladassal -> gyulladas)
    let assimilated: &[(&str, &str)] = &[
        ("ccsel", "cs"),
        ("ccsal", "cs"),
        ("sszel", "sz"),
        ("sszal", "sz"),
        ("zzsel", "zs"),
        ("zzsal", "zs"),
        ("ggyel", "gy"),
        ("ggyal", "gy"),
        ("nnyel", "ny"),
        ("nnyal", "ny"),
        ("ttyel", "ty"),
        ("ttyal", "ty"),
        ("ssel", "s"),
        ("ssal", "s"),
        ("ttel", "t"),
        ("ttal", "t"),
        ("kkel", "k"),
        ("kkal", "k"),
        ("ppel", "p"),
        ("ppal", "p"),
        ("bbel", "b"),
        ("bbal", "b"),
        ("ddel", "d"),
        ("ddal", "d"),
        ("ffel", "f"),
        ("ffal", "f"),
        ("ggel", "g"),
        ("ggal", "g"),
        ("llel", "l"),
        ("llal", "l"),
        ("mmel", "m"),
        ("mmal", "m"),
        ("nnel", "n"),
        ("nnal", "n"),
        ("rrel", "r"),
        ("rral", "r"),
        ("zzel", "z"),
        ("zzal", "z"),
    ];

    for &(suffix, replacement) in assimilated {
        if let Some(prefix) = word.strip_suffix(suffix) {
            if prefix.len() + replacement.len() >= 4 {
                return format!("{}{}", prefix, replacement);
            }
        }
    }

    // 2. Hosszabb esetragok és képzők (leghosszabbtól a legrövidebbig)
    let suffixes: &[&str] = &[
        "onkent", "enkent", "ankent", "stul", "kent", "ban", "ben", "bol", "nak", "nek", "nal",
        "nel", "rol", "tol", "hoz", "hez", "ert", "val", "vel", "ig", "ba", "be", "ra", "re",
        "on", "en", "ok", "ek", "ak", "ot", "et", "at", "ja", "je",
    ];

    for &suffix in suffixes {
        if let Some(stem) = word.strip_suffix(suffix) {
            if stem.len() >= 4 {
                return stem.to_string();
            }
        }
    }

    // 3. Egykarakteres birtokjel / tárgyrag / többesszám csak hosszabb szavaknál
    if len >= 7 {
        for &ch in &['a', 'e', 'k', 't', 'i'] {
            if let Some(stem) = word.strip_suffix(ch) {
                if stem.len() >= 6 && !is_protected_medical_ending(stem) {
                    return stem.to_string();
                }
            }
        }
    }

    word.to_string()
}

fn is_protected_medical_ending(word: &str) -> bool {
    word.ends_with("itis")
        || word.ends_with("itisz")
        || word.ends_with("osis")
        || word.ends_with("ozis")
        || word.ends_with("oma")
        || word.ends_with("emia")
        || word.ends_with("aemia")
        || word.ends_with("pathia")
        || word.ends_with("algia")
        || word.ends_with("plasia")
        || word.ends_with("megalia")
        || word.ends_with("scopia")
        || word.ends_with("tomia")
        || word.ends_with("ae")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hungarian_stem_assimilations_and_cases() {
        assert_eq!(stem_hungarian("vesegorccsel"), "vesegorcs");
        assert_eq!(stem_hungarian("vakbelgyulladassal"), "vakbelgyulladas");
        assert_eq!(stem_hungarian("vakbelgyulladasban"), "vakbelgyulladas");
        assert_eq!(stem_hungarian("szivinfarktusban"), "szivinfarktus");
        assert_eq!(stem_hungarian("cukorbetegsegre"), "cukorbetegseg");
        assert_eq!(stem_hungarian("appendicitis"), "appendicitis");
    }
}
