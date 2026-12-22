/// Jaro hasonlóság `[0.0, 1.0]` ASCII byte-szeleteken.
pub fn jaro_similarity(a: &str, b: &str) -> f32 {
    let a = a.as_bytes();
    let b = b.as_bytes();
    let len_a = a.len();
    let len_b = b.len();

    if len_a == 0 && len_b == 0 {
        return 1.0;
    }
    if len_a == 0 || len_b == 0 {
        return 0.0;
    }
    if a == b {
        return 1.0;
    }

    let match_window = (len_a.max(len_b) / 2).saturating_sub(1);
    let mut a_matches = vec![false; len_a];
    let mut b_matches = vec![false; len_b];

    let mut matches = 0usize;
    for i in 0..len_a {
        let start = i.saturating_sub(match_window);
        let end = (i + match_window + 1).min(len_b);
        for j in start..end {
            if !b_matches[j] && a[i] == b[j] {
                a_matches[i] = true;
                b_matches[j] = true;
                matches += 1;
                break;
            }
        }
    }

    if matches == 0 {
        return 0.0;
    }

    let mut transpositions = 0usize;
    let mut k = 0usize;
    for i in 0..len_a {
        if !a_matches[i] {
            continue;
        }
        while !b_matches[k] {
            k += 1;
        }
        if a[i] != b[k] {
            transpositions += 1;
        }
        k += 1;
    }

    let m = matches as f32;
    let t = (transpositions / 2) as f32;
    ((m / len_a as f32) + (m / len_b as f32) + ((m - t) / m)) / 3.0
}

/// Jaro-Winkler hasonlóság `[0.0, 1.0]`, prefix bónusszal (`p = 0.1`, max 4 karakter).
/// Kiváló orvosi előtagoknál (*hyper-*, *hypo-*, *cardio-*, *append-*).
pub fn jaro_winkler_similarity(a: &str, b: &str) -> f32 {
    let jaro = jaro_similarity(a, b);
    if jaro < 0.7 {
        return jaro;
    }

    let prefix_len = a
        .bytes()
        .zip(b.bytes())
        .take(4)
        .take_while(|(x, y)| x == y)
        .count();

    (jaro + (prefix_len as f32 * 0.1 * (1.0 - jaro))).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jaro_winkler_medical_prefixes() {
        let s1 = jaro_winkler_similarity("appendicitis", "apendicitis");
        let s2 = jaro_winkler_similarity("appendicitis", "bronchitis");
        assert!(s1 > 0.93, "s1={}", s1);
        assert!(s1 > s2);
    }
}
