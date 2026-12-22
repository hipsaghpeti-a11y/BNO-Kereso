/// Magyar QWERTZ billentyűzet koordináta-térkép (sor, oszlop).
/// Kezeli a magyar billentyűzet sajátosságait: `z` felül az `t` és `u` között,
/// `y` alul balra az `x` mellett, valamint a `z↔y` klasszikus QWERTY/QWERTZ felcserélést!
fn qwertz_pos(b: u8) -> Option<(f32, f32)> {
    match b {
        // Számsor (row 0)
        b'0' => Some((0.0, 0.0)),
        b'1' => Some((0.0, 1.0)),
        b'2' => Some((0.0, 2.0)),
        b'3' => Some((0.0, 3.0)),
        b'4' => Some((0.0, 4.0)),
        b'5' => Some((0.0, 5.0)),
        b'6' => Some((0.0, 6.0)),
        b'7' => Some((0.0, 7.0)),
        b'8' => Some((0.0, 8.0)),
        b'9' => Some((0.0, 9.0)),
        // Felső betűsor (row 1): q w e r t z u i o p
        b'q' => Some((1.0, 0.0)),
        b'w' => Some((1.0, 1.0)),
        b'e' => Some((1.0, 2.0)),
        b'r' => Some((1.0, 3.0)),
        b't' => Some((1.0, 4.0)),
        b'z' => Some((1.0, 5.0)),
        b'u' => Some((1.0, 6.0)),
        b'i' => Some((1.0, 7.0)),
        b'o' => Some((1.0, 8.0)),
        b'p' => Some((1.0, 9.0)),
        // Középső betűsor (row 2): a s d f g h j k l
        b'a' => Some((2.0, 0.25)),
        b's' => Some((2.0, 1.25)),
        b'd' => Some((2.0, 2.25)),
        b'f' => Some((2.0, 3.25)),
        b'g' => Some((2.0, 4.25)),
        b'h' => Some((2.0, 5.25)),
        b'j' => Some((2.0, 6.25)),
        b'k' => Some((2.0, 7.25)),
        b'l' => Some((2.0, 8.25)),
        // Alsó betűsor (row 3): y x c v b n m
        b'y' => Some((3.0, 0.75)),
        b'x' => Some((3.0, 1.75)),
        b'c' => Some((3.0, 2.75)),
        b'v' => Some((3.0, 3.75)),
        b'b' => Some((3.0, 4.75)),
        b'n' => Some((3.0, 5.75)),
        b'm' => Some((3.0, 6.75)),
        _ => None,
    }
}

/// Két karakter csereköltsége magyar QWERTZ billentyűzeten.
/// - Azonos: `0.0`
/// - `z` ↔ `y` (QWERTY/QWERTZ átkapcsolási elütés): `0.25`
/// - Közvetlen szomszédos billentyűk (Euklideszi táv <= 1.35): `0.40`
/// - Másodszomszéd (<= 2.1): `0.75`
/// - Távoli billentyűk: `1.0`
#[inline]
pub fn qwertz_sub_cost(a: u8, b: u8) -> f32 {
    if a == b {
        return 0.0;
    }
    if (a == b'z' && b == b'y') || (a == b'y' && b == b'z') {
        return 0.25;
    }
    if let (Some((r1, c1)), Some((r2, c2))) = (qwertz_pos(a), qwertz_pos(b)) {
        let dist_sq = (r1 - r2) * (r1 - r2) + (c1 - c2) * (c1 - c2);
        if dist_sq <= 1.85 {
            return 0.40;
        }
        if dist_sq <= 4.4 {
            return 0.75;
        }
    }
    1.0
}

/// Magyar QWERTZ billentyűzet-tudatos súlyozott Damerau-Levenshtein távolság.
pub fn qwertz_weighted_distance(a: &str, b: &str) -> f32 {
    let a = a.as_bytes();
    let b = b.as_bytes();
    let m = a.len();
    let n = b.len();

    if a == b {
        return 0.0;
    }
    if m == 0 {
        return n as f32;
    }
    if n == 0 {
        return m as f32;
    }

    // Stack-allokált 2-soros/3-soros DP a heap-allokációk elkerülésére (szavak 99.9%-a <= 63 byte)
    if n < 64 {
        let mut prev2 = [0.0f32; 64];
        let mut prev1 = [0.0f32; 64];
        let mut curr = [0.0f32; 64];
        for j in 0..=n {
            prev1[j] = j as f32;
        }

        for i in 1..=m {
            curr[0] = i as f32;
            let del_cost = if i > 1 && a[i - 1] == a[i - 2] { 0.45 } else { 1.0 };
            for j in 1..=n {
                let sub_cost = qwertz_sub_cost(a[i - 1], b[j - 1]);
                let ins_cost = if j > 1 && b[j - 1] == b[j - 2] { 0.45 } else { 1.0 };

                let mut best = (prev1[j] + del_cost)
                    .min(curr[j - 1] + ins_cost)
                    .min(prev1[j - 1] + sub_cost);

                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    best = best.min(prev2[j - 2] + 0.55);
                }
                curr[j] = best;
            }
            prev2[..=n].copy_from_slice(&prev1[..=n]);
            prev1[..=n].copy_from_slice(&curr[..=n]);
        }
        return prev1[n];
    }

    let cols = n + 1;
    let mut dp = vec![0.0f32; (m + 1) * cols];
    for i in 0..=m {
        dp[i * cols] = i as f32;
    }
    for j in 0..=n {
        dp[j] = j as f32;
    }

    for i in 1..=m {
        for j in 1..=n {
            let sub_cost = qwertz_sub_cost(a[i - 1], b[j - 1]);
            // Dupla leütés (pl. "vakbelgyuulladas") kisebb költségű törlés/beszúrás
            let del_cost = if i > 1 && a[i - 1] == a[i - 2] {
                0.45
            } else {
                1.0
            };
            let ins_cost = if j > 1 && b[j - 1] == b[j - 2] {
                0.45
            } else {
                1.0
            };

            let mut best = (dp[(i - 1) * cols + j] + del_cost)
                .min(dp[i * cols + (j - 1)] + ins_cost)
                .min(dp[(i - 1) * cols + (j - 1)] + sub_cost);

            // Szomszédos betűk felcserélése (gyors gépelési hiba: 0.55)
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(dp[(i - 2) * cols + (j - 2)] + 0.55);
            }

            dp[i * cols + j] = best;
        }
    }

    dp[m * cols + n]
}

/// Normalizált QWERTZ hasonlóság `[0.0, 1.0]`.
pub fn qwertz_similarity(a: &str, b: &str) -> f32 {
    let max_len = a.len().max(b.len());
    if max_len == 0 {
        return 1.0;
    }
    let dist = qwertz_weighted_distance(a, b);
    (1.0 - dist / max_len as f32).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qwertz_adjacent_and_zy_swap() {
        let d_zy = qwertz_weighted_distance("syivroham", "szivroham");
        let d_far = qwertz_weighted_distance("spivroham", "szivroham");
        assert!(d_zy < d_far, "z/y csere legyen olcsóbb: {} vs {}", d_zy, d_far);

        let d_adj = qwertz_weighted_distance("vakbelgyulladas", "vakbelgyulladaa");
        let d_distant = qwertz_weighted_distance("vakbelgyulladas", "vakbelgyulladap");
        assert!(d_adj < d_distant);
    }
}
