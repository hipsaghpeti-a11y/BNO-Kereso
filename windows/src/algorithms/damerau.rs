/// Szigorú Levenshtein távolság (teljesíti a háromszög-egyenlőtlenséget -> BK-Tree metrika).
/// Mivel minden normalizált szöveg ASCII, byte-szinten dolgozik (zero UTF-8 dekódolás).
pub fn levenshtein(a: &str, b: &str) -> usize {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a == b {
        return 0;
    }
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }

    // Kisebb tömb használata + stack gyorsút (zero heap allocation <= 63 byte)
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let m = short.len();

    if m < 64 {
        let mut prev = [0usize; 64];
        let mut curr = [0usize; 64];
        for j in 0..=m {
            prev[j] = j;
        }
        for (i, &lc) in long.iter().enumerate() {
            curr[0] = i + 1;
            for (j, &sc) in short.iter().enumerate() {
                let cost = usize::from(lc != sc);
                let del = prev[j + 1] + 1;
                let ins = curr[j] + 1;
                let sub = prev[j] + cost;
                curr[j + 1] = del.min(ins).min(sub);
            }
            prev[..=m].copy_from_slice(&curr[..=m]);
        }
        return prev[m];
    }

    let mut prev: Vec<usize> = (0..=m).collect();
    let mut curr = vec![0usize; m + 1];

    for (i, &lc) in long.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &sc) in short.iter().enumerate() {
            let cost = usize::from(lc != sc);
            let del = prev[j + 1] + 1;
            let ins = curr[j] + 1;
            let sub = prev[j] + cost;
            curr[j + 1] = del.min(ins).min(sub);
        }
        std::mem::swap(&mut prev, &mut curr);
    }

    prev[m]
}

/// True Damerau-Levenshtein távolság (Lowrance-Wagner algoritmus, nem csak OSA!).
/// Teljesíti a háromszög-egyenlőtlenséget és helyesen kezeli a szomszédos transzpozíciókat
/// még további szerkesztések jelenlétében is.
pub fn true_damerau_levenshtein(a: &str, b: &str) -> usize {
    let a = a.as_bytes();
    let b = b.as_bytes();
    let len_a = a.len();
    let len_b = b.len();

    if a == b {
        return 0;
    }
    if len_a == 0 {
        return len_b;
    }
    if len_b == 0 {
        return len_a;
    }

    // Stack-allokált gyorsút (szavak 99.9%-a <= 32 byte, zero heap allocation)
    if len_a <= 32 && len_b <= 32 {
        let max_dist = (len_a + len_b) as u16;
        let cols = len_b + 2;
        let mut d = [0u16; 34 * 34];

        d[0] = max_dist;
        for i in 0..=len_a {
            d[(i + 1) * cols] = max_dist;
            d[(i + 1) * cols + 1] = i as u16;
        }
        for j in 0..=len_b {
            d[j + 1] = max_dist;
            d[cols + j + 1] = j as u16;
        }

        let mut da = [0usize; 128];

        for i in 1..=len_a {
            let mut db = 0usize;
            let ai = a[i - 1];
            for j in 1..=len_b {
                let bj = b[j - 1];
                let k = if (bj as usize) < 128 { da[bj as usize] } else { 0 };
                let l = db;
                let cost = if ai == bj {
                    db = j;
                    0u16
                } else {
                    1u16
                };

                let sub = d[i * cols + j] + cost;
                let ins = d[(i + 1) * cols + j] + 1;
                let del = d[i * cols + j + 1] + 1;
                let trans = d[k * cols + l] + (i - k - 1) as u16 + 1 + (j - l - 1) as u16;

                d[(i + 1) * cols + j + 1] = sub.min(ins).min(del).min(trans);
            }
            if (ai as usize) < 128 {
                da[ai as usize] = i;
            }
        }

        return d[(len_a + 1) * cols + (len_b + 1)] as usize;
    }

    let max_dist = len_a + len_b;
    let cols = len_b + 2;
    let mut d = vec![0usize; (len_a + 2) * cols];

    d[0] = max_dist;
    for i in 0..=len_a {
        d[(i + 1) * cols] = max_dist;
        d[(i + 1) * cols + 1] = i;
    }
    for j in 0..=len_b {
        d[j + 1] = max_dist;
        d[cols + j + 1] = j;
    }

    // Utolsó látott pozíció minden ASCII karakterhez (0..128)
    let mut da = [0usize; 128];

    for i in 1..=len_a {
        let mut db = 0usize;
        let ai = a[i - 1];
        for j in 1..=len_b {
            let bj = b[j - 1];
            let k = if (bj as usize) < 128 { da[bj as usize] } else { 0 };
            let l = db;
            let cost = if ai == bj {
                db = j;
                0
            } else {
                1
            };

            let sub = d[i * cols + j] + cost;
            let ins = d[(i + 1) * cols + j] + 1;
            let del = d[i * cols + j + 1] + 1;
            let trans = d[k * cols + l] + (i - k - 1) + 1 + (j - l - 1);

            d[(i + 1) * cols + j + 1] = sub.min(ins).min(del).min(trans);
        }
        if (ai as usize) < 128 {
            da[ai as usize] = i;
        }
    }

    d[(len_a + 1) * cols + (len_b + 1)]
}

/// Normalizált Damerau-Levenshtein hasonlóság `[0.0, 1.0]` tartományban.
pub fn damerau_similarity(a: &str, b: &str) -> f32 {
    let max_len = a.len().max(b.len());
    if max_len == 0 {
        return 1.0;
    }
    let dist = true_damerau_levenshtein(a, b);
    1.0 - (dist as f32 / max_len as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_true_damerau_vs_osa() {
        // OSA itt 3-at adna ("ca" -> "ac" -> "abc"), True Damerau-Levenshtein helyesen 2!
        assert_eq!(true_damerau_levenshtein("ca", "abc"), 2);
        assert_eq!(true_damerau_levenshtein("vakbegl", "vakbel"), 1);
        assert_eq!(true_damerau_levenshtein("vakble", "vakbel"), 1);
        assert_eq!(true_damerau_levenshtein("diabtesz", "diabetesz"), 1);
        assert_eq!(levenshtein("vakbelgyulladas", "vakbelgyuladas"), 1);
    }
}
