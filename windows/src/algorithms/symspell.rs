use crate::algorithms::damerau::true_damerau_levenshtein;
use rustc_hash::{FxHashMap, FxHashSet};

/// Prefix-korlátozott SymSpell (Wolf Garbe specifikációja szerint).
///
/// A naiv SymSpell hosszú magyar összetett szavaknál (20-30 karakter) memóriarobbanást
/// okozna $D=2$ esetén. A `prefix_length = 7` korlátozással csak a szó első 7 karakteréből
/// generálunk törléseket, a végleges távolságot pedig a teljes szón `true_damerau_levenshtein`-nel
/// ellenőrizzük.
pub struct SymSpellIndex {
    prefix_length: usize,
    max_edit_distance: usize,
    /// Szótári szavak listája (`term_id` -> szó)
    terms: Vec<String>,
    /// Dokumentum-gyakoriság (`term_id` -> DF) a holtversenyek klinikai rangsorolásához
    term_freqs: Vec<u32>,
    /// Törlés -> `term_id`-k listája
    deletes: FxHashMap<String, Vec<u32>>,
    /// Pontos szó -> `term_id`
    exact: FxHashMap<String, u32>,
}

#[derive(Debug, Clone)]
pub struct SymSpellSuggestion {
    pub term_id: u32,
    pub term: String,
    pub distance: usize,
    pub doc_freq: u32,
}

impl SymSpellIndex {
    pub fn build(
        vocab: &[String],
        doc_freqs: &[u32],
        max_edit_distance: usize,
        prefix_length: usize,
    ) -> Self {
        let mut exact = FxHashMap::default();
        let mut deletes: FxHashMap<String, Vec<u32>> = FxHashMap::default();
        let mut terms = Vec::with_capacity(vocab.len());
        let mut term_freqs = Vec::with_capacity(vocab.len());

        for (idx, word) in vocab.iter().enumerate() {
            let tid = idx as u32;
            terms.push(word.clone());
            term_freqs.push(doc_freqs.get(idx).copied().unwrap_or(1));
            exact.insert(word.clone(), tid);

            if word.len() < 3 {
                continue;
            }
            let prefix = if word.len() > prefix_length {
                &word[..prefix_length]
            } else {
                word.as_str()
            };

            let mut local_deletes = FxHashSet::default();
            generate_deletes(prefix, max_edit_distance, &mut local_deletes);
            // Magát a prefixet is indexeljük, ha a szó hosszabb volt
            if word.len() > prefix_length {
                local_deletes.insert(prefix.to_string());
            }

            for del in local_deletes {
                deletes.entry(del).or_default().push(tid);
            }
        }

        Self {
            prefix_length,
            max_edit_distance,
            terms,
            term_freqs,
            deletes,
            exact,
        }
    }

    /// Megkeresi a `query` szóhoz `max_dist <= self.max_edit_distance` távolságon belüli szavakat.
    pub fn lookup(&self, query: &str, max_dist: usize) -> Vec<SymSpellSuggestion> {
        let max_dist = max_dist.min(self.max_edit_distance);
        let mut results = Vec::new();
        let mut considered = FxHashSet::default();

        if let Some(&tid) = self.exact.get(query) {
            considered.insert(tid);
            results.push(SymSpellSuggestion {
                term_id: tid,
                term: self.terms[tid as usize].clone(),
                distance: 0,
                doc_freq: self.term_freqs[tid as usize],
            });
            if max_dist == 0 {
                return results;
            }
        }

        if query.len() < 3 {
            return results;
        }

        let q_prefix = if query.len() > self.prefix_length {
            &query[..self.prefix_length]
        } else {
            query
        };

        let mut q_deletes = FxHashSet::default();
        q_deletes.insert(q_prefix.to_string());
        generate_deletes(q_prefix, max_dist, &mut q_deletes);

        for del in &q_deletes {
            // 1. Törlés közvetlenül egy rövidebb szótári szóval egyezik
            if let Some(&tid) = self.exact.get(del) {
                if considered.insert(tid) {
                    let cand = &self.terms[tid as usize];
                    if cand.len().abs_diff(query.len()) <= max_dist {
                        let d = true_damerau_levenshtein(query, cand);
                        if d <= max_dist {
                            results.push(SymSpellSuggestion {
                                term_id: tid,
                                term: cand.clone(),
                                distance: d,
                                doc_freq: self.term_freqs[tid as usize],
                            });
                        }
                    }
                }
            }
            // 2. Törlés megegyezik egy szótári szó törlésével
            if let Some(tids) = self.deletes.get(del) {
                for &tid in tids {
                    if considered.insert(tid) {
                        let cand = &self.terms[tid as usize];
                        if cand.len().abs_diff(query.len()) <= max_dist {
                            let d = true_damerau_levenshtein(query, cand);
                            if d <= max_dist {
                                results.push(SymSpellSuggestion {
                                    term_id: tid,
                                    term: cand.clone(),
                                    distance: d,
                                    doc_freq: self.term_freqs[tid as usize],
                                });
                            }
                        }
                    }
                }
            }
        }

        results.sort_by_key(|s| {
            (
                s.distance,
                std::cmp::Reverse(s.doc_freq),
                s.term.len().abs_diff(query.len()),
                s.term_id,
            )
        });
        results
    }
}

fn generate_deletes(word: &str, max_depth: usize, out: &mut FxHashSet<String>) {
    if max_depth == 0 || word.len() <= 1 {
        return;
    }
    let bytes = word.as_bytes();
    for i in 0..bytes.len() {
        let mut del = String::with_capacity(bytes.len() - 1);
        del.push_str(&word[..i]);
        del.push_str(&word[i + 1..]);
        if out.insert(del.clone()) && max_depth > 1 {
            generate_deletes(&del, max_depth - 1, out);
        }
    }
}
