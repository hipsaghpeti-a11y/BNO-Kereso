use rustc_hash::FxHashMap;

/// Mező-súlyozott Okapi BM25F index.
///
/// Külön súlyozza a BNO mezőket:
/// - `synonyms`: 2.4 (gyakori magyar hétköznapi elnevezések, pl. *vakbélgyulladás*, *szívroham*)
/// - `official_name`: 2.0 (hivatalos magyar diagnózis)
/// - `latin_name`: 1.8 (latin szakkifejezés, pl. *Appendicitis acuta*)
/// - `desc3`: 1.4 (3-jegyű gyűjtőcsoport neve — a rekordok 99.8%-ában kitöltve!)
/// - `block`: 0.7 (csoport)
/// - `chapter`: 0.35 (fejezet)
pub struct Bm25fIndex {
    num_docs: f32,
    avg_weighted_len: f32,
    doc_weighted_len: Vec<f32>,
    /// token -> Vec<(doc_id, weighted_tf)>
    postings: FxHashMap<String, Vec<(u32, f32)>>,
    /// token -> IDF
    idf: FxHashMap<String, f32>,
}

pub struct DocFields<'a> {
    pub official: &'a [String],
    pub desc3: &'a [String],
    pub latin: &'a [String],
    pub synonyms: &'a [String],
    pub block: &'a [String],
    pub chapter: &'a [String],
}

const K1: f32 = 1.2;
const B: f32 = 0.75;

impl Bm25fIndex {
    pub fn build(docs: &[DocFields<'_>]) -> Self {
        let num_docs = docs.len() as f32;
        let mut postings: FxHashMap<String, Vec<(u32, f32)>> = FxHashMap::default();
        let mut doc_weighted_len = Vec::with_capacity(docs.len());
        let mut total_len = 0.0f32;

        let field_weights = [
            (2.0f32, 0usize), // official
            (1.4, 1),         // desc3
            (1.8, 2),         // latin
            (2.4, 3),         // synonyms
            (0.7, 4),         // block
            (0.35, 5),        // chapter
        ];

        for (doc_id, fields) in docs.iter().enumerate() {
            let mut local_tf: FxHashMap<&str, f32> = FxHashMap::default();
            let mut w_len = 0.0f32;

            let lists = [
                fields.official,
                fields.desc3,
                fields.latin,
                fields.synonyms,
                fields.block,
                fields.chapter,
            ];

            for &(weight, f_idx) in &field_weights {
                for tok in lists[f_idx] {
                    *local_tf.entry(tok.as_str()).or_insert(0.0) += weight;
                    w_len += weight;
                }
            }

            doc_weighted_len.push(w_len.max(1.0));
            total_len += w_len.max(1.0);

            for (tok, tf) in local_tf {
                postings
                    .entry(tok.to_string())
                    .or_default()
                    .push((doc_id as u32, tf));
            }
        }

        let avg_weighted_len = (total_len / num_docs.max(1.0)).max(1.0);
        let mut idf = FxHashMap::default();
        for (tok, list) in &postings {
            let df = list.len() as f32;
            let val = ((num_docs - df + 0.5) / (df + 0.5) + 1.0).ln();
            idf.insert(tok.clone(), val.max(0.01));
        }

        Self {
            num_docs,
            avg_weighted_len,
            doc_weighted_len,
            postings,
            idf,
        }
    }

    /// Lekérdezés pontozása BM25F-fel. A `query_tokens` tartalmazhat súlyozott tokeneket is
    /// (pl. eredeti token: 1.0, stemmelt vagy javított token: 0.85).
    pub fn search_weighted(&self, weighted_tokens: &[(String, f32)], top_k: usize) -> Vec<(usize, f32)> {
        if weighted_tokens.is_empty() || self.num_docs == 0.0 {
            return Vec::new();
        }

        let mut scores: FxHashMap<u32, f32> = FxHashMap::default();

        for (tok, q_weight) in weighted_tokens {
            if let (Some(list), Some(&tok_idf)) = (self.postings.get(tok), self.idf.get(tok)) {
                for &(doc_id, tf) in list {
                    let dl = self.doc_weighted_len[doc_id as usize];
                    let denom = tf + K1 * (1.0 - B + B * (dl / self.avg_weighted_len));
                    let s = q_weight * tok_idf * ((tf * (K1 + 1.0)) / denom);
                    *scores.entry(doc_id).or_insert(0.0) += s;
                }
            }
        }

        let mut ranked: Vec<(usize, f32)> = scores
            .into_iter()
            .map(|(doc_id, s)| (doc_id as usize, s))
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.truncate(top_k);
        ranked
    }

    /// Csoportosított BM25F pontozás: egy lekérdezési tokenhez tartozó variánsok
    /// (eredeti alak, stemmelt tő, SymSpell javítás) dokumentumonként `max` művelettel
    /// aggregálódnak, így egyetlen szó ragozott és tőalakja nem duplázza meg a pontszámot.
    /// A különböző lekérdezési tokenek (csoportok) pontjai összeadódnak.
    pub fn search_grouped(
        &self,
        token_groups: &[Vec<(String, f32)>],
        top_k: usize,
    ) -> Vec<(usize, f32)> {
        if token_groups.is_empty() || self.num_docs == 0.0 {
            return Vec::new();
        }

        let mut total_scores: FxHashMap<u32, f32> = FxHashMap::default();
        let mut group_best: FxHashMap<u32, f32> = FxHashMap::default();

        for group in token_groups {
            group_best.clear();
            for (tok, q_weight) in group {
                if let (Some(list), Some(&tok_idf)) = (self.postings.get(tok), self.idf.get(tok)) {
                    for &(doc_id, tf) in list {
                        let dl = self.doc_weighted_len[doc_id as usize];
                        let denom = tf + K1 * (1.0 - B + B * (dl / self.avg_weighted_len));
                        let s = q_weight * tok_idf * ((tf * (K1 + 1.0)) / denom);
                        group_best
                            .entry(doc_id)
                            .and_modify(|cur| {
                                if s > *cur {
                                    *cur = s;
                                }
                            })
                            .or_insert(s);
                    }
                }
            }
            for (doc_id, best_s) in group_best.drain() {
                *total_scores.entry(doc_id).or_insert(0.0) += best_s;
            }
        }

        let mut ranked: Vec<(usize, f32)> = total_scores
            .into_iter()
            .map(|(doc_id, s)| (doc_id as usize, s))
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.truncate(top_k);
        ranked
    }
}
