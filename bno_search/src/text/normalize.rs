use unicode_normalization::UnicodeNormalization;

/// Hivatalos magyar BNO-10 törzsben előforduló leggyakoribb rövidítések feloldása.
/// Megjegyzés: a `k.m.n.` és `m.n.o.` tömör 1-tokenes alakban marad (`kmn`, `mno`),
/// hogy ne torzítsa el a BM25F és N-Gram dokumentumhossz-normalizálását!
const MEDICAL_ABBREVS: &[(&str, &str)] = &[
    ("k.m.n.", "kmn"),
    ("m.n.o.", "mno"),
    ("kozl.bal.", "kozlekedesi baleset"),
    ("osszeutk.", "osszeutkozes"),
    ("kozl.", "kozlekedesi"),
    ("utk.", "utkozes"),
    ("motork.", "motorkerekpar"),
    ("mot.", "motoros"),
    ("bales.", "baleset"),
    ("ser.", "serules"),
    ("szovett.", "szovettani"),
    ("szov.", "szovodmeny"),
    ("bakt.", "bakteriologiai"),
    ("vizsg.", "vizsgalat"),
    ("fert.", "fertozes"),
    ("rendell.", "rendellenesseg"),
    ("dag.", "daganat"),
    ("mash.", "mashol"),
    ("oszt.", "osztalyozott"),
    ("alt.", "altalanos"),
    ("kp.", "kozponti"),
    ("vet.", "veteles"),
];

/// Levágja a záró `kmn` / `mno` jelölőt a hivatalos diagnózisról a tiszta alapfogalomhoz.
pub fn strip_kmn_suffix(normalized_official: &str) -> (&str, bool) {
    if let Some(core) = normalized_official.strip_suffix(" kmn") {
        return (core.trim(), true);
    }
    if let Some(core) = normalized_official.strip_suffix(" mno") {
        return (core.trim(), true);
    }
    (normalized_official, false)
}

/// Ékezetmentesítés és kisbetűsítés (NFKD + diakritikus jelek eltávolítása),
/// megtartva a pontokat a rövidítés-felismeréshez.
pub fn fold_accents_lower(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.nfkd() {
        if unicode_normalization::char::is_combining_mark(ch) {
            continue;
        }
        for lc in ch.to_lowercase() {
            out.push(lc);
        }
    }
    out
}

/// Bővíti a magyar BNO orvosi rövidítéseket (ékezetmentesített kisbetűs szövegen).
pub fn expand_medical_abbreviations(folded_lower: &str) -> String {
    if !folded_lower.contains('.') {
        return folded_lower.to_string();
    }
    let mut result = folded_lower.to_string();
    for &(abbr, expansion) in MEDICAL_ABBREVS {
        if result.contains(abbr) {
            result = result.replace(abbr, expansion);
        }
    }
    result
}

/// Teljes szövegnormalizálás kereséshez és indexeléshez:
/// 1. Ékezetmentesítés és kisbetűsítés
/// 2. Hivatalos BNO rövidítések feloldása (pl. `k.m.n.`, `bakt.`, `fert.`)
/// 3. Írásjelek lecserélése szóközre, többszörös szóközök összevonása
pub fn normalize_text(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let folded = fold_accents_lower(text);
    let expanded = expand_medical_abbreviations(&folded);

    let mut out = String::with_capacity(expanded.len());
    let mut prev_space = true;
    for b in expanded.bytes() {
        if b.is_ascii_alphanumeric() {
            out.push(b as char);
            prev_space = false;
        } else if !prev_space {
            out.push(' ');
            prev_space = true;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

/// BNO kód normalizálása (`"K35.90+"` -> `"k3590"`, `"k 35.8"` -> `"k358"`).
pub fn normalize_code(text: &str) -> String {
    let mut out = String::with_capacity(8);
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        }
    }
    out
}

/// Eldönti, hogy egy keresőkifejezés valószínűsíthetően BNO-kód-e (pl. `K35`, `K35.9`, `a0000`, `i21`).
pub fn looks_like_bno_code(raw: &str) -> bool {
    let code = normalize_code(raw);
    let bytes = code.as_bytes();
    if bytes.len() < 2 || bytes.len() > 6 {
        return false;
    }
    bytes[0].is_ascii_alphabetic() && bytes[1..].iter().all(|b| b.is_ascii_digit())
}

/// Tokenekre bontás már normalizált szövegen.
pub fn tokenize(normalized: &str) -> Vec<String> {
    normalized
        .split_whitespace()
        .filter(|t| !t.is_empty())
        .map(String::from)
        .collect()
}

/// Tokenek + azok magyar stemmelt tövei (duplikátumok nélkül, sorrendtartó).
pub fn tokenize_with_stems(normalized: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    for raw in normalized.split_whitespace() {
        if raw.is_empty() {
            continue;
        }
        let s = raw.to_string();
        let stemmed = crate::text::stem_hungarian(&s);
        if !tokens.contains(&s) {
            tokens.push(s);
        }
        if stemmed.len() >= 3 && !tokens.contains(&stemmed) {
            tokens.push(stemmed);
        }
    }
    tokens
}
