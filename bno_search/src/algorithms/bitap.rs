/// Myers / Baeza-Yates–Gonnet Bit-Parallel (Bitap / Shift-Or) fuzzy substring kereső.
///
/// 64-bites CPU regiszterekben $O(n \cdot k)$ időben megtalálja a legkisebb szerkesztési
/// távolságú részszó-egyezést egy hosszabb szövegben (pl. `"gyulladas"` vagy `"gyuladas"`
/// a `"hashartyagyulladassal"` összetett szó belsejében!).
///
/// Visszatérési érték: `Some(min_edit_distance)` ha van `<= max_errors` hibájú részszó-egyezés.
pub fn bitap_fuzzy_substring(text: &str, pattern: &str, max_errors: usize) -> Option<usize> {
    let pat = pattern.as_bytes();
    let txt = text.as_bytes();
    let m = pat.len();
    if m == 0 {
        return Some(0);
    }
    if txt.is_empty() {
        return if m <= max_errors { Some(m) } else { None };
    }
    // 64 bites bitmaszk korlát; hosszabb mintánál az első 63 byte-ot használjuk
    let m = m.min(63);
    let max_k = max_errors.min(m);

    // Karakter maszkok: 0 jelöli az egyező pozíciót (Shift-Or konvenció)
    let mut pattern_mask = [!0u64; 128];
    for (i, &b) in pat[..m].iter().enumerate() {
        if (b as usize) < 128 {
            pattern_mask[b as usize] &= !(1u64 << i);
        }
    }

    let match_bit = 1u64 << (m - 1);
    let mut r = vec![!0u64; max_k + 1];
    // Kezdeti hiba-állapotok (törlések a minta elején)
    for k in 1..=max_k {
        r[k] = r[k - 1] << 1;
    }

    let mut best: Option<usize> = None;

    for &b in txt {
        let mask = if (b as usize) < 128 {
            pattern_mask[b as usize]
        } else {
            !0u64
        };

        let mut old_rd1 = r[0];
        r[0] = (r[0] << 1) | mask;

        if (r[0] & match_bit) == 0 {
            return Some(0); // Pontos részszó-egyezés, ennél jobb nincs!
        }

        for k in 1..=max_k {
            let tmp = r[k];
            // Csere, törlés vagy beszúrás a bit-párhuzamos állapotgépben
            let sub = old_rd1 << 1;
            let del = r[k - 1] << 1;
            let ins = old_rd1;
            r[k] = ((r[k] << 1) | mask) & sub & del & ins;
            old_rd1 = tmp;

            if (r[k] & match_bit) == 0 {
                best = Some(best.map_or(k, |prev| prev.min(k)));
            }
        }
    }

    best
}

/// Normalizált Bitap fuzzy substring pontszám `[0.0, 1.0]`.
pub fn bitap_substring_score(text: &str, pattern: &str) -> f32 {
    let m = pattern.len();
    if m < 3 {
        return if text.contains(pattern) { 1.0 } else { 0.0 };
    }
    let max_err = match m {
        3..=4 => 1,
        5..=8 => 2,
        _ => 3,
    };
    match bitap_fuzzy_substring(text, pattern, max_err) {
        Some(0) => 1.0,
        Some(err) => (1.0 - (err as f32 / (m as f32 * 0.85))).max(0.15),
        None => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bitap_compound_hungarian_words() {
        // Pontos részszó hosszú összetett szóban
        assert_eq!(
            bitap_fuzzy_substring("hashartyagyulladassal", "gyulladas", 2),
            Some(0)
        );
        // 1 elírással ("gyuladas" -> "gyulladas")
        assert_eq!(
            bitap_fuzzy_substring("hashartyagyulladassal", "gyuladas", 2),
            Some(1)
        );
        // Nem illeszkedő szó
        assert_eq!(
            bitap_fuzzy_substring("hashartyagyulladassal", "cukorbeteg", 2),
            None
        );
    }
}
