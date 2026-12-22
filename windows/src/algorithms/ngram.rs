use rustc_hash::{FxHashMap, FxHashSet};

/// Kompakt, stack-allokált Trigram (`[u8; 3]`) és Bigram (`[u8; 2]`) invertált index.
/// Zero-heap key típusokkal (`[u8; 3]`, `[u8; 2]`) a villámgyors lookuphoz.
pub struct NGramIndex {
    trigram_postings: FxHashMap<[u8; 3], Vec<u32>>,
    bigram_postings: FxHashMap<[u8; 2], Vec<u32>>,
    doc_trigram_counts: Vec<u16>,
    doc_bigram_counts: Vec<u16>,
}

impl NGramIndex {
    pub fn build(doc_blobs: &[String]) -> Self {
        let mut trigram_postings: FxHashMap<[u8; 3], Vec<u32>> = FxHashMap::default();
        let mut bigram_postings: FxHashMap<[u8; 2], Vec<u32>> = FxHashMap::default();
        let mut doc_trigram_counts = Vec::with_capacity(doc_blobs.len());
        let mut doc_bigram_counts = Vec::with_capacity(doc_blobs.len());

        for (doc_id, blob) in doc_blobs.iter().enumerate() {
            let tris = extract_trigrams(blob);
            doc_trigram_counts.push(tris.len().min(u16::MAX as usize) as u16);
            for t in tris {
                trigram_postings.entry(t).or_default().push(doc_id as u32);
            }

            let bis = extract_bigrams(blob);
            doc_bigram_counts.push(bis.len().min(u16::MAX as usize) as u16);
            for b in bis {
                bigram_postings.entry(b).or_default().push(doc_id as u32);
            }
        }

        Self {
            trigram_postings,
            bigram_postings,
            doc_trigram_counts,
            doc_bigram_counts,
        }
    }

    /// Visszaadja a legjobb N-gram jelölteket `(doc_id, combined_dice_jaccard_score)` párokban.
    pub fn search(&self, normalized_query: &str, top_k: usize) -> Vec<(usize, f32)> {
        if normalized_query.is_empty() {
            return Vec::new();
        }

        let q_tris = extract_trigrams(normalized_query);
        let q_bis = extract_bigrams(normalized_query);

        let mut tri_hits: FxHashMap<u32, u16> = FxHashMap::default();
        for t in &q_tris {
            if let Some(postings) = self.trigram_postings.get(t) {
                for &doc_id in postings {
                    *tri_hits.entry(doc_id).or_insert(0) += 1;
                }
            }
        }

        // Rövid lekérdezéseknél (<= 4 karakter) vagy kevés trigram találatnál bigramokat is használunk
        let mut bi_hits: FxHashMap<u32, u16> = FxHashMap::default();
        if normalized_query.len() <= 5 || tri_hits.len() < 30 {
            for b in &q_bis {
                if let Some(postings) = self.bigram_postings.get(b) {
                    for &doc_id in postings {
                        *bi_hits.entry(doc_id).or_insert(0) += 1;
                    }
                }
            }
        }

        let mut candidates: FxHashSet<u32> = FxHashSet::default();
        candidates.extend(tri_hits.keys().copied());
        candidates.extend(bi_hits.keys().copied());

        let q_tri_len = q_tris.len().max(1) as f32;
        let q_bi_len = q_bis.len().max(1) as f32;

        let mut scored: Vec<(usize, f32)> = candidates
            .into_iter()
            .filter_map(|doc_id| {
                let d_idx = doc_id as usize;
                let t_inter = *tri_hits.get(&doc_id).unwrap_or(&0) as f32;
                let b_inter = *bi_hits.get(&doc_id).unwrap_or(&0) as f32;

                // Trigram Sørensen-Dice + query-coverage (fontos rövid lekérdezésnél hosszú BNO leírásban!)
                let d_tri_len = self.doc_trigram_counts[d_idx].max(1) as f32;
                let tri_dice = (2.0 * t_inter) / (q_tri_len + d_tri_len);
                let tri_cov = t_inter / q_tri_len;
                let tri_score = 0.45 * tri_dice + 0.55 * tri_cov;

                let bi_score = if b_inter > 0.0 {
                    let d_bi_len = self.doc_bigram_counts[d_idx].max(1) as f32;
                    let bi_dice = (2.0 * b_inter) / (q_bi_len + d_bi_len);
                    let bi_cov = b_inter / q_bi_len;
                    0.45 * bi_dice + 0.55 * bi_cov
                } else {
                    0.0
                };

                let combined = if !bi_hits.is_empty() {
                    0.70 * tri_score + 0.30 * bi_score
                } else {
                    tri_score
                };

                if combined > 0.08 {
                    Some((d_idx, combined))
                } else {
                    None
                }
            })
            .collect();

        scored.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        scored.truncate(top_k);
        scored
    }
}

/// Padded trigramok kinyerése (`" " + text + " "`) duplikátumok nélkül.
/// Az egységes egyszeres szóköz-padding minden szóhatárt egyformán kezel
/// (a dupla kezdőszóköz a dokumentumban csak a BNO-kód első betűjére illeszkedne).
pub fn extract_trigrams(text: &str) -> Vec<[u8; 3]> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return Vec::new();
    }
    let mut padded = Vec::with_capacity(bytes.len() + 2);
    padded.push(b' ');
    padded.extend_from_slice(bytes);
    padded.push(b' ');

    let mut set = FxHashSet::default();
    let mut out = Vec::with_capacity(padded.len());
    for w in padded.windows(3) {
        let gram = [w[0], w[1], w[2]];
        if set.insert(gram) {
            out.push(gram);
        }
    }
    out
}

/// Padded bigramok kinyerése (`" " + text + " "`) duplikátumok nélkül.
pub fn extract_bigrams(text: &str) -> Vec<[u8; 2]> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return Vec::new();
    }
    let mut padded = Vec::with_capacity(bytes.len() + 2);
    padded.push(b' ');
    padded.extend_from_slice(bytes);
    padded.push(b' ');

    let mut set = FxHashSet::default();
    let mut out = Vec::with_capacity(padded.len());
    for w in padded.windows(2) {
        let gram = [w[0], w[1]];
        if set.insert(gram) {
            out.push(gram);
        }
    }
    out
}
