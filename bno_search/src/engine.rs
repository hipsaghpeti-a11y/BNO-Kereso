use crate::algorithms::bitap::bitap_substring_score;
use crate::algorithms::bk_tree::BkTree;
use crate::algorithms::bm25f::{Bm25fIndex, DocFields};
use crate::algorithms::damerau::damerau_similarity;
use crate::algorithms::exact_code::{CodeMatchKind, ExactCodeIndex};
use crate::algorithms::jaro_winkler::jaro_winkler_similarity;
use crate::algorithms::ngram::NGramIndex;
use crate::algorithms::qwertz::qwertz_similarity;
use crate::algorithms::symspell::SymSpellIndex;
use crate::models::{
    AlgorithmKind, BnoRecord, MatchReason, SearchHit, SearchOptions, SearchResponse,
};
use crate::text::normalize::{
    looks_like_bno_code, normalize_text, strip_kmn_suffix, tokenize, tokenize_with_stems,
};
use crate::text::{phonetic_loose, phonetic_strict, stem_hungarian};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::time::Instant;

struct IndexedDoc {
    official_norm: String,
    official_core: String,
    is_kmn: bool,
    desc3_norm: String,
    latin_norm: String,
    synonyms_norm: Vec<String>,
    blob_norm: String,
    words: Vec<String>,
    stems: Vec<String>,
    phonetics_strict: Vec<String>,
    phonetics_loose: Vec<String>,
}

/// A teljes BNO-10 keresőmotor, amely 12 algoritmust és hibrid RRF fúziót foglal magában.
pub struct SearchEngine {
    records: Vec<BnoRecord>,
    docs: Vec<IndexedDoc>,
    chapters: Vec<String>,
    vocab: Vec<String>,
    term_to_docs: Vec<Vec<u32>>,
    stem_postings: FxHashMap<String, Vec<u32>>,
    phonetic_strict_postings: FxHashMap<String, Vec<u32>>,
    phonetic_loose_postings: FxHashMap<String, Vec<u32>>,
    code_index: ExactCodeIndex,
    symspell: SymSpellIndex,
    bk_tree: BkTree,
    ngram: NGramIndex,
    bm25f: Bm25fIndex,
    build_time_ms: u64,
}

impl SearchEngine {
    /// Felépíti az összes indexet a BNO-10 rekordokból (párhuzamosított előfeldolgozással).
    pub fn build(records: Vec<BnoRecord>) -> Self {
        let start = Instant::now();

        // 1. Párhuzamos normalizálás, tokenizálás, stemmelés és fonetikai kódolás (Rayon)
        struct RawPrep {
            doc: IndexedDoc,
            official_toks: Vec<String>,
            desc3_toks: Vec<String>,
            latin_toks: Vec<String>,
            syn_toks: Vec<String>,
            block_toks: Vec<String>,
            chapter_toks: Vec<String>,
        }

        let prepped: Vec<RawPrep> = records
            .par_iter()
            .map(|r| {
                let official_norm = normalize_text(&r.official_name);
                let (core_slice, is_kmn) = strip_kmn_suffix(&official_norm);
                let official_core = core_slice.to_string();
                let desc3_norm = normalize_text(&r.desc3);
                let latin_norm = normalize_text(&r.latin_name);
                let synonyms_norm: Vec<String> =
                    r.synonyms.iter().map(|s| normalize_text(s)).collect();
                let block_norm = normalize_text(&r.block);
                let chapter_norm = normalize_text(&r.chapter);

                let syn_joined = synonyms_norm.join(" ");
                let blob_norm = format!(
                    "{} {} {} {} {} {}",
                    r.code.to_ascii_lowercase(),
                    official_norm,
                    desc3_norm,
                    latin_norm,
                    syn_joined,
                    block_norm
                );

                let official_toks = tokenize_with_stems(&official_norm);
                let desc3_toks = tokenize_with_stems(&desc3_norm);
                let latin_toks = tokenize_with_stems(&latin_norm);
                let syn_toks = tokenize_with_stems(&syn_joined);
                let block_toks = tokenize_with_stems(&block_norm);
                let chapter_toks = tokenize_with_stems(&chapter_norm);

                let mut word_set = FxHashSet::default();
                let mut words = Vec::new();
                for w in tokenize(&blob_norm) {
                    if w.len() >= 2 && word_set.insert(w.clone()) {
                        words.push(w);
                    }
                }

                let mut stem_set = FxHashSet::default();
                let mut stems = Vec::new();
                for w in &words {
                    let st = stem_hungarian(w);
                    if st.len() >= 2 && stem_set.insert(st.clone()) {
                        stems.push(st);
                    }
                }

                let mut ps_set = FxHashSet::default();
                let mut phonetics_strict = Vec::new();
                let mut pl_set = FxHashSet::default();
                let mut phonetics_loose = Vec::new();
                for w in &words {
                    if w.len() >= 3 && w.bytes().any(|b| b.is_ascii_alphabetic()) {
                        let ps = phonetic_strict(w);
                        if ps.len() >= 3 && ps_set.insert(ps.clone()) {
                            phonetics_strict.push(ps);
                        }
                        let pl = phonetic_loose(w);
                        if pl.len() >= 3 && pl_set.insert(pl.clone()) {
                            phonetics_loose.push(pl);
                        }
                    }
                }

                RawPrep {
                    doc: IndexedDoc {
                        official_norm,
                        official_core,
                        is_kmn,
                        desc3_norm,
                        latin_norm,
                        synonyms_norm,
                        blob_norm,
                        words,
                        stems,
                        phonetics_strict,
                        phonetics_loose,
                    },
                    official_toks,
                    desc3_toks,
                    latin_toks,
                    syn_toks,
                    block_toks,
                    chapter_toks,
                }
            })
            .collect();

        // 2. Fejezetek, szótár, invertált listák és BM25F felépítése
        let mut chapters = Vec::new();
        let mut chapter_seen = FxHashSet::default();
        for r in &records {
            if !r.chapter.is_empty() && chapter_seen.insert(r.chapter.clone()) {
                chapters.push(r.chapter.clone());
            }
        }

        let mut vocab_map: FxHashMap<String, u32> = FxHashMap::default();
        let mut vocab: Vec<String> = Vec::new();
        let mut term_to_docs: Vec<Vec<u32>> = Vec::new();
        let mut stem_postings: FxHashMap<String, Vec<u32>> = FxHashMap::default();
        let mut phonetic_strict_postings: FxHashMap<String, Vec<u32>> = FxHashMap::default();
        let mut phonetic_loose_postings: FxHashMap<String, Vec<u32>> = FxHashMap::default();

        for (doc_id, prep) in prepped.iter().enumerate() {
            let d = doc_id as u32;
            for w in &prep.doc.words {
                let tid = if let Some(&id) = vocab_map.get(w) {
                    id
                } else {
                    let id = vocab.len() as u32;
                    vocab_map.insert(w.clone(), id);
                    vocab.push(w.clone());
                    term_to_docs.push(Vec::new());
                    id
                };
                term_to_docs[tid as usize].push(d);
            }
            for st in &prep.doc.stems {
                stem_postings.entry(st.clone()).or_default().push(d);
            }
            for ps in &prep.doc.phonetics_strict {
                phonetic_strict_postings
                    .entry(ps.clone())
                    .or_default()
                    .push(d);
            }
            for pl in &prep.doc.phonetics_loose {
                phonetic_loose_postings
                    .entry(pl.clone())
                    .or_default()
                    .push(d);
            }
        }

        let bm25_docs: Vec<DocFields<'_>> = prepped
            .iter()
            .map(|p| DocFields {
                official: &p.official_toks,
                desc3: &p.desc3_toks,
                latin: &p.latin_toks,
                synonyms: &p.syn_toks,
                block: &p.block_toks,
                chapter: &p.chapter_toks,
            })
            .collect();
        let bm25f = Bm25fIndex::build(&bm25_docs);

        let docs: Vec<IndexedDoc> = prepped.into_iter().map(|p| p.doc).collect();
        let blobs: Vec<String> = docs.iter().map(|d| d.blob_norm.clone()).collect();

        // 3. Indexstruktúrák párhuzamos építése (Rayon join)
        let code_index = ExactCodeIndex::build(&records);
        let ((symspell, bk_tree), ngram) = rayon::join(
            || {
                rayon::join(
                    || SymSpellIndex::build(&vocab, 2, 7),
                    || BkTree::build(&vocab),
                )
            },
            || NGramIndex::build(&blobs),
        );

        let build_time_ms = start.elapsed().as_millis() as u64;

        Self {
            records,
            docs,
            chapters,
            vocab,
            term_to_docs,
            stem_postings,
            phonetic_strict_postings,
            phonetic_loose_postings,
            code_index,
            symspell,
            bk_tree,
            ngram,
            bm25f,
            build_time_ms,
        }
    }

    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    pub fn vocab_size(&self) -> usize {
        self.vocab.len()
    }

    pub fn build_time_ms(&self) -> u64 {
        self.build_time_ms
    }

    pub fn chapters(&self) -> &[String] {
        &self.chapters
    }

    pub fn find_by_display_code(&self, code: &str) -> Option<&BnoRecord> {
        let trimmed = code.trim();
        if trimmed.is_empty() {
            return None;
        }
        // 1. Pontos display_code egyezés
        if let Some(r) = self
            .records
            .iter()
            .find(|r| r.display_code.eq_ignore_ascii_case(trimmed))
        {
            return Some(r);
        }
        // 2. Pontos NEAK kód egyezés (pont és szóköz nélkül)
        let compact: String = trimmed
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_uppercase())
            .collect();
        if compact.is_empty() {
            return None;
        }
        if let Some(r) = self
            .records
            .iter()
            .find(|r| r.code.eq_ignore_ascii_case(&compact))
        {
            return Some(r);
        }
        // 3. Prefix egyezés (pl. J06.9 -> J0690, I10.H -> I10H0, E11.9 -> E1190)
        if let Some(r) = self
            .records
            .iter()
            .find(|r| r.code.to_ascii_uppercase().starts_with(&compact))
        {
            return Some(r);
        }
        // 4. 3-jegyű BNO csoport fallback (pl. K35.8 -> K35.90 / első K35 tétel)
        if compact.len() >= 3 {
            let group3 = &compact[..3];
            let preferred = format!("{}90", group3);
            if let Some(r) = self
                .records
                .iter()
                .find(|r| r.code.eq_ignore_ascii_case(&preferred))
            {
                return Some(r);
            }
            if let Some(r) = self
                .records
                .iter()
                .find(|r| r.code3.eq_ignore_ascii_case(group3))
            {
                return Some(r);
            }
        }
        None
    }

    pub fn related_in_group(
        &self,
        code3: &str,
        exclude_display_code: &str,
        limit: usize,
    ) -> Vec<&BnoRecord> {
        if code3.is_empty() {
            return Vec::new();
        }
        self.records
            .iter()
            .filter(|r| {
                r.code3.eq_ignore_ascii_case(code3)
                    && !r.display_code.eq_ignore_ascii_case(exclude_display_code)
            })
            .take(limit)
            .collect()
    }

    pub fn records_in_chapter(&self, chapter: &str, limit: usize) -> Vec<SearchHit> {
        self.records
            .iter()
            .enumerate()
            .filter(|(_, r)| r.chapter == chapter)
            .take(limit)
            .map(|(doc_id, r)| SearchHit {
                doc_id,
                record: r.clone(),
                score: 100.0,
                reasons: Vec::new(),
            })
            .collect()
    }

    /// Keresés végrehajtása a megadott algoritmussal és opciókkal.
    pub fn search(&self, raw_query: &str, opts: &SearchOptions) -> SearchResponse {
        let start = Instant::now();
        let trimmed = raw_query.trim();
        let norm_query = normalize_text(trimmed);

        if norm_query.is_empty() {
            return SearchResponse {
                query: trimmed.to_string(),
                normalized_query: String::new(),
                algorithm: opts.algorithm,
                elapsed_us: start.elapsed().as_micros() as u64,
                candidates_evaluated: 0,
                corrections: Vec::new(),
                hits: Vec::new(),
            };
        }

        let (mut hits, candidates_evaluated, corrections) = match opts.algorithm {
            AlgorithmKind::HybridEnsemble => self.search_hybrid(trimmed, &norm_query, opts),
            AlgorithmKind::ExactCode => self.search_exact_code(trimmed, opts),
            AlgorithmKind::SymSpell => self.search_symspell(&norm_query, opts),
            AlgorithmKind::DamerauLevenshtein => self.search_damerau(&norm_query, opts),
            AlgorithmKind::QwertzWeighted => self.search_qwertz(&norm_query, opts),
            AlgorithmKind::JaroWinkler => self.search_jaro_winkler(&norm_query, opts),
            AlgorithmKind::BkTree => self.search_bk_tree(&norm_query, opts),
            AlgorithmKind::NGram => self.search_ngram(&norm_query, opts),
            AlgorithmKind::Bm25f => self.search_bm25f(&norm_query, opts),
            AlgorithmKind::BitapFuzzy => self.search_bitap(&norm_query, opts),
            AlgorithmKind::Phonetic => self.search_phonetic(&norm_query, opts),
            AlgorithmKind::HungarianStem => self.search_hungarian_stem(&norm_query, opts),
        };

        if let Some(ref ch) = opts.chapter_filter {
            if !ch.is_empty() {
                hits.retain(|h| h.record.chapter == *ch);
            }
        }
        hits.truncate(opts.limit);

        SearchResponse {
            query: trimmed.to_string(),
            normalized_query: norm_query,
            algorithm: opts.algorithm,
            elapsed_us: start.elapsed().as_micros() as u64,
            candidates_evaluated,
            corrections,
            hits,
        }
    }

    // -------------------------------------------------------------------------
    // 1. Exact Code & Hierarchical Fallback
    // -------------------------------------------------------------------------
    fn search_exact_code(
        &self,
        raw_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let matches = self.code_index.search(raw_query, opts.limit.max(50));
        let eval = matches.len();
        let hits = matches
            .into_iter()
            .map(|(doc_id, score, kind)| {
                let detail = match kind {
                    CodeMatchKind::Exact => "Pontos BNO kód egyezés".to_string(),
                    CodeMatchKind::Prefix => "BNO kód prefix egyezés".to_string(),
                    CodeMatchKind::HierarchicalFallback => {
                        "Hierarchikus 3-jegyű BNO csoport fallback".to_string()
                    }
                };
                self.make_hit(doc_id, score * 100.0, vec![MatchReason {
                    signal: "BNO Kód".into(),
                    detail,
                    contribution: score * 100.0,
                }])
            })
            .collect();
        (hits, eval, Vec::new())
    }

    // -------------------------------------------------------------------------
    // 2. SymSpell (D <= 2)
    // -------------------------------------------------------------------------
    fn search_symspell(
        &self,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let tokens = tokenize(norm_query);
        let mut doc_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut corrections = Vec::new();
        let mut evaluated = 0usize;

        for tok in &tokens {
            let max_d = if tok.len() >= 5 { 2 } else { 1 };
            let suggs = self.symspell.lookup(tok, max_d);
            evaluated += suggs.len();
            if let Some(best) = suggs.first() {
                if best.distance > 0 {
                    corrections.push((tok.clone(), best.term.clone()));
                }
            }
            for s in suggs.into_iter().take(20) {
                let w = match s.distance {
                    0 => 1.0,
                    1 => 0.78,
                    _ => 0.52,
                };
                for &doc_id in &self.term_to_docs[s.term_id as usize] {
                    *doc_scores.entry(doc_id as usize).or_insert(0.0) += w;
                }
            }
        }

        let hits = self.finalize_simple_scores(doc_scores, "SymSpell", opts.limit.max(50));
        (hits, evaluated, corrections)
    }

    // -------------------------------------------------------------------------
    // 3. True Damerau-Levenshtein
    // -------------------------------------------------------------------------
    fn search_damerau(
        &self,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let tokens = tokenize(norm_query);
        let candidates = self.gather_fast_candidates(norm_query, &tokens, 260);
        let eval = candidates.len();
        let mut scored = Vec::new();

        for doc_id in candidates {
            let doc = &self.docs[doc_id];
            let mut sum = 0.0f32;
            for qt in &tokens {
                let mut best = 0.0f32;
                for dw in &doc.words {
                    if dw.len().abs_diff(qt.len()) <= 3 {
                        let sim = damerau_similarity(qt, dw);
                        if sim > best {
                            best = sim;
                        }
                    }
                }
                sum += best;
            }
            let avg = sum / tokens.len().max(1) as f32;
            if avg > 0.45 {
                scored.push(self.make_hit(
                    doc_id,
                    avg * 100.0,
                    vec![MatchReason {
                        signal: "Damerau-Levenshtein".into(),
                        detail: format!("Átlagos hasonlóság: {:.1}%", avg * 100.0),
                        contribution: avg * 100.0,
                    }],
                ));
            }
        }

        scored.sort_by(|a, b| b.score.total_cmp(&a.score));
        scored.truncate(opts.limit.max(50));
        (scored, eval, Vec::new())
    }

    // -------------------------------------------------------------------------
    // 4. Magyar QWERTZ Weighted Edit Distance
    // -------------------------------------------------------------------------
    fn search_qwertz(
        &self,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let tokens = tokenize(norm_query);
        let candidates = self.gather_fast_candidates(norm_query, &tokens, 260);
        let eval = candidates.len();
        let mut scored = Vec::new();

        for doc_id in candidates {
            let doc = &self.docs[doc_id];
            let mut sum = 0.0f32;
            for qt in &tokens {
                let mut best = 0.0f32;
                for dw in &doc.words {
                    if dw.len().abs_diff(qt.len()) <= 3 {
                        let sim = qwertz_similarity(qt, dw);
                        if sim > best {
                            best = sim;
                        }
                    }
                }
                sum += best;
            }
            let avg = sum / tokens.len().max(1) as f32;
            if avg > 0.48 {
                scored.push(self.make_hit(
                    doc_id,
                    avg * 100.0,
                    vec![MatchReason {
                        signal: "Magyar QWERTZ".into(),
                        detail: format!("Billentyűzet-tudatos egyezés: {:.1}%", avg * 100.0),
                        contribution: avg * 100.0,
                    }],
                ));
            }
        }

        scored.sort_by(|a, b| b.score.total_cmp(&a.score));
        scored.truncate(opts.limit.max(50));
        (scored, eval, Vec::new())
    }

    // -------------------------------------------------------------------------
    // 5. Jaro-Winkler
    // -------------------------------------------------------------------------
    fn search_jaro_winkler(
        &self,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let tokens = tokenize(norm_query);
        let candidates = self.gather_fast_candidates(norm_query, &tokens, 260);
        let eval = candidates.len();
        let mut scored = Vec::new();

        for doc_id in candidates {
            let doc = &self.docs[doc_id];
            let mut sum = 0.0f32;
            for qt in &tokens {
                let mut best = 0.0f32;
                for dw in &doc.words {
                    let sim = jaro_winkler_similarity(qt, dw);
                    if sim > best {
                        best = sim;
                    }
                }
                sum += best;
            }
            let avg = sum / tokens.len().max(1) as f32;
            if avg > 0.65 {
                scored.push(self.make_hit(
                    doc_id,
                    avg * 100.0,
                    vec![MatchReason {
                        signal: "Jaro-Winkler".into(),
                        detail: format!("Prefix-súlyozott egyezés: {:.1}%", avg * 100.0),
                        contribution: avg * 100.0,
                    }],
                ));
            }
        }

        scored.sort_by(|a, b| b.score.total_cmp(&a.score));
        scored.truncate(opts.limit.max(50));
        (scored, eval, Vec::new())
    }

    // -------------------------------------------------------------------------
    // 6. BK-Tree (Levenshtein Metric Tree)
    // -------------------------------------------------------------------------
    fn search_bk_tree(
        &self,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let tokens = tokenize(norm_query);
        let mut doc_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut corrections = Vec::new();
        let mut evaluated = 0usize;

        for tok in &tokens {
            let max_d = if tok.len() >= 6 { 2 } else { 1 };
            let matches = self.bk_tree.search(tok, max_d);
            evaluated += matches.len();
            if let Some(&(tid, d)) = matches.first() {
                if d > 0 {
                    corrections.push((tok.clone(), self.vocab[tid as usize].clone()));
                }
            }
            for (tid, dist) in matches.into_iter().take(25) {
                let w = match dist {
                    0 => 1.0,
                    1 => 0.75,
                    _ => 0.45,
                };
                for &doc_id in &self.term_to_docs[tid as usize] {
                    *doc_scores.entry(doc_id as usize).or_insert(0.0) += w;
                }
            }
        }

        let hits = self.finalize_simple_scores(doc_scores, "BK-Tree", opts.limit.max(50));
        (hits, evaluated, corrections)
    }

    // -------------------------------------------------------------------------
    // 7. N-Gram (Trigram + Bigram)
    // -------------------------------------------------------------------------
    fn search_ngram(
        &self,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let matches = self.ngram.search(norm_query, opts.limit.max(50));
        let eval = matches.len();
        let hits = matches
            .into_iter()
            .map(|(doc_id, sim)| {
                self.make_hit(
                    doc_id,
                    sim * 100.0,
                    vec![MatchReason {
                        signal: "N-Gram".into(),
                        detail: format!("Trigram/Bigram Dice+lefedettség: {:.1}%", sim * 100.0),
                        contribution: sim * 100.0,
                    }],
                )
            })
            .collect();
        (hits, eval, Vec::new())
    }

    // -------------------------------------------------------------------------
    // 8. Okapi BM25F
    // -------------------------------------------------------------------------
    fn search_bm25f(
        &self,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let weighted: Vec<(String, f32)> = tokenize(norm_query)
            .into_iter()
            .map(|t| (t, 1.0))
            .collect();
        let matches = self.bm25f.search_weighted(&weighted, opts.limit.max(50));
        let eval = matches.len();
        let hits = matches
            .into_iter()
            .map(|(doc_id, score)| {
                self.make_hit(
                    doc_id,
                    score * 10.0,
                    vec![MatchReason {
                        signal: "BM25F".into(),
                        detail: format!("Mező-súlyozott relevancia: {:.2}", score),
                        contribution: score * 10.0,
                    }],
                )
            })
            .collect();
        (hits, eval, Vec::new())
    }

    // -------------------------------------------------------------------------
    // 9. Myers Bit-Parallel Fuzzy Substring (Bitap)
    // -------------------------------------------------------------------------
    fn search_bitap(
        &self,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let tokens = tokenize(norm_query);
        let candidates = self.gather_fast_candidates(norm_query, &tokens, 260);
        let eval = candidates.len();
        let mut scored = Vec::new();

        for doc_id in candidates {
            let doc = &self.docs[doc_id];
            let mut sum = 0.0f32;
            for qt in &tokens {
                sum += bitap_substring_score(&doc.blob_norm, qt);
            }
            let avg = sum / tokens.len().max(1) as f32;
            if avg > 0.35 {
                scored.push(self.make_hit(
                    doc_id,
                    avg * 100.0,
                    vec![MatchReason {
                        signal: "Myers Bitap".into(),
                        detail: format!("Bit-párhuzamos részszó egyezés: {:.1}%", avg * 100.0),
                        contribution: avg * 100.0,
                    }],
                ));
            }
        }

        scored.sort_by(|a, b| b.score.total_cmp(&a.score));
        scored.truncate(opts.limit.max(50));
        (scored, eval, Vec::new())
    }

    // -------------------------------------------------------------------------
    // 10. Magyar–Latin Fonetikus Motor
    // -------------------------------------------------------------------------
    fn search_phonetic(
        &self,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let tokens = tokenize(norm_query);
        let mut doc_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut eval = 0usize;

        for tok in &tokens {
            let ps = phonetic_strict(tok);
            if let Some(docs) = self.phonetic_strict_postings.get(&ps) {
                eval += docs.len();
                for &d in docs {
                    *doc_scores.entry(d as usize).or_insert(0.0) += 1.0;
                }
            }
            let pl = phonetic_loose(tok);
            if let Some(docs) = self.phonetic_loose_postings.get(&pl) {
                eval += docs.len();
                for &d in docs {
                    *doc_scores.entry(d as usize).or_insert(0.0) += 0.45;
                }
            }
        }

        let hits = self.finalize_simple_scores(doc_scores, "Fonetika", opts.limit.max(50));
        (hits, eval, Vec::new())
    }

    // -------------------------------------------------------------------------
    // 11. Magyar Stemmer & Rövidítés-feloldó
    // -------------------------------------------------------------------------
    fn search_hungarian_stem(
        &self,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let tokens = tokenize(norm_query);
        let mut doc_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut eval = 0usize;

        for tok in &tokens {
            let st = stem_hungarian(tok);
            if let Some(docs) = self.stem_postings.get(&st) {
                eval += docs.len();
                for &d in docs {
                    *doc_scores.entry(d as usize).or_insert(0.0) += 1.0;
                }
            }
        }

        let hits = self.finalize_simple_scores(doc_scores, "Magyar Stemmer", opts.limit.max(50));
        (hits, eval, Vec::new())
    }

    // -------------------------------------------------------------------------
    // 12. Hybrid Multi-Algorithm Ensemble (RRF + Kalibrált Mezőfúzió)
    // -------------------------------------------------------------------------
    fn search_hybrid(
        &self,
        raw_query: &str,
        norm_query: &str,
        opts: &SearchOptions,
    ) -> (Vec<SearchHit>, usize, Vec<(String, String)>) {
        let tokens = tokenize(norm_query);
        let mut corrections = Vec::new();
        let mut candidates: FxHashSet<usize> = FxHashSet::default();

        // A. BNO kód jelöltek — gyors út (fast-path < 5 µs), ha egyértelmű BNO kód!
        let code_matches = if looks_like_bno_code(raw_query) {
            self.code_index.search(raw_query, opts.limit.max(60))
        } else {
            Vec::new()
        };
        if !code_matches.is_empty() {
            let eval = code_matches.len();
            let hits = code_matches
                .into_iter()
                .map(|(doc_id, score, kind)| {
                    let (pts, detail) = match kind {
                        CodeMatchKind::Exact => (180.0, "Pontos BNO kód egyezés"),
                        CodeMatchKind::Prefix => (115.0 * score, "BNO kód prefix egyezés"),
                        CodeMatchKind::HierarchicalFallback => {
                            (92.0 * score, "Hierarchikus 3-jegyű BNO csoport fallback")
                        }
                    };
                    self.make_hit(
                        doc_id,
                        pts,
                        vec![MatchReason {
                            signal: "BNO Kód".into(),
                            detail: detail.into(),
                            contribution: pts,
                        }],
                    )
                })
                .collect();
            return (hits, eval, Vec::new());
        }
        let code_map: FxHashMap<usize, (f32, CodeMatchKind)> = FxHashMap::default();

        // B. Lekérdezés bővítése: Eredeti tokenek + Magyar Stemmer + SymSpell (D<=2) + Fonetika
        let mut bm25_query_terms: Vec<(String, f32)> = Vec::new();
        let mut phonetic_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut symspell_doc_scores: FxHashMap<usize, f32> = FxHashMap::default();

        for tok in &tokens {
            bm25_query_terms.push((tok.clone(), 1.0));

            let st = stem_hungarian(tok);
            if st != *tok && st.len() >= 3 {
                bm25_query_terms.push((st.clone(), 0.90));
            }
            if let Some(docs) = self.stem_postings.get(&st) {
                for &d in docs.iter().take(120) {
                    candidates.insert(d as usize);
                }
            }

            // SymSpell elírásjavítás (eredeti és stemmelt alakra is!)
            if tok.len() >= 3 {
                let max_d = if tok.len() >= 5 { 2 } else { 1 };
                let mut suggs = self.symspell.lookup(tok, max_d);
                if suggs.is_empty() && st != *tok && st.len() >= 3 {
                    suggs = self.symspell.lookup(&st, max_d);
                }
                if let Some(best) = suggs.first() {
                    if best.distance > 0 && best.term != *tok {
                        corrections.push((tok.clone(), best.term.clone()));
                    }
                }
                for s in suggs.into_iter().take(8) {
                    let w = match s.distance {
                        0 => 1.0,
                        1 => 0.78,
                        _ => 0.50,
                    };
                    if s.distance > 0 {
                        bm25_query_terms.push((s.term.clone(), w * 0.85));
                    }
                    for &d in self.term_to_docs[s.term_id as usize].iter().take(100) {
                        candidates.insert(d as usize);
                        *symspell_doc_scores.entry(d as usize).or_insert(0.0) += w;
                    }
                }
            }

            // Fonetikai illesztés (szigorú + laza)
            let ps = phonetic_strict(tok);
            if let Some(docs) = self.phonetic_strict_postings.get(&ps) {
                for &d in docs.iter().take(120) {
                    candidates.insert(d as usize);
                    *phonetic_scores.entry(d as usize).or_insert(0.0) += 1.0;
                }
            }
            let pl = phonetic_loose(tok);
            if let Some(docs) = self.phonetic_loose_postings.get(&pl) {
                for &d in docs.iter().take(80) {
                    candidates.insert(d as usize);
                    *phonetic_scores.entry(d as usize).or_insert(0.0) += 0.35;
                }
            }
        }

        // C. BM25F rangsor
        let bm25_ranked = self.bm25f.search_weighted(&bm25_query_terms, 200);
        for &(doc_id, _) in &bm25_ranked {
            candidates.insert(doc_id);
        }

        // D. N-Gram (Trigram + Bigram) rangsor (összetett szavakhoz és szóközhibákhoz kiváló)
        let ngram_ranked = self.ngram.search(norm_query, 180);
        let mut ngram_map: FxHashMap<usize, f32> = FxHashMap::default();
        for &(doc_id, sim) in &ngram_ranked {
            candidates.insert(doc_id);
            ngram_map.insert(doc_id, sim);
        }

        // E. Ha a gyors jelöltek száma nagyon kevés (< 15), BK-Tree fallback
        if candidates.len() < 15 {
            for tok in &tokens {
                if tok.len() >= 4 {
                    for (tid, _) in self.bk_tree.search(tok, 2).into_iter().take(15) {
                        for &d in &self.term_to_docs[tid as usize] {
                            candidates.insert(d as usize);
                        }
                    }
                }
            }
        }

        // F. Reciprocal Rank Fusion (RRF) rangsor-táblák összeállítása (k = 40)
        const RRF_K: f32 = 40.0;
        let mut rrf_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut bm25_rank_map: FxHashMap<usize, (usize, f32)> = FxHashMap::default();
        for (rank, &(doc_id, s)) in bm25_ranked.iter().enumerate() {
            bm25_rank_map.insert(doc_id, (rank, s));
            *rrf_scores.entry(doc_id).or_insert(0.0) += 1.4 / (RRF_K + rank as f32 + 1.0);
        }
        for (rank, &(doc_id, _)) in ngram_ranked.iter().enumerate() {
            *rrf_scores.entry(doc_id).or_insert(0.0) += 1.0 / (RRF_K + rank as f32 + 1.0);
        }

        let mut sym_vec: Vec<(usize, f32)> = symspell_doc_scores.into_iter().collect();
        sym_vec.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (rank, &(doc_id, _)) in sym_vec.iter().take(150).enumerate() {
            *rrf_scores.entry(doc_id).or_insert(0.0) += 1.0 / (RRF_K + rank as f32 + 1.0);
        }

        let mut phon_vec: Vec<(usize, f32)> = phonetic_scores.iter().map(|(&k, &v)| (k, v)).collect();
        phon_vec.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (rank, &(doc_id, _)) in phon_vec.iter().take(150).enumerate() {
            *rrf_scores.entry(doc_id).or_insert(0.0) += 0.85 / (RRF_K + rank as f32 + 1.0);
        }

        // Szűkítés a legígéretesebb ~90 jelöltre a finom (Damerau / QWERTZ / JW / Bitap) pontozáshoz
        let mut cand_list: Vec<usize> = candidates.into_iter().collect();
        cand_list.sort_by(|a, b| {
            let sa = rrf_scores.get(a).copied().unwrap_or(0.0)
                + if code_map.contains_key(a) { 10.0 } else { 0.0 };
            let sb = rrf_scores.get(b).copied().unwrap_or(0.0)
                + if code_map.contains_key(b) { 10.0 } else { 0.0 };
            sb.total_cmp(&sa)
        });
        cand_list.truncate(90);
        let evaluated = cand_list.len();

        // G. 2. Fázis: Szekvenciális, cache-barát finompontozás és indoklás
        let q_stems: Vec<String> = tokens.iter().map(|t| stem_hungarian(t)).collect();
        let q_phon_strict: Vec<String> = tokens.iter().map(|t| phonetic_strict(t)).collect();
        let q_compact = norm_query.replace(' ', "");

        let mut hits = Vec::with_capacity(cand_list.len());

        for doc_id in cand_list {
            let doc = &self.docs[doc_id];
            let mut total_score = 0.0f32;
            let mut reasons = Vec::new();

            // 1. BNO kód egyezés
            if let Some(&(cs, kind)) = code_map.get(&doc_id) {
                let pts = match kind {
                    CodeMatchKind::Exact => 180.0,
                    CodeMatchKind::Prefix => 115.0 * cs,
                    CodeMatchKind::HierarchicalFallback => 92.0 * cs,
                };
                total_score += pts;
                reasons.push(MatchReason {
                    signal: "BNO Kód".into(),
                    detail: match kind {
                        CodeMatchKind::Exact => "Pontos kód egyezés".into(),
                        CodeMatchKind::Prefix => "Kód prefix egyezés".into(),
                        CodeMatchKind::HierarchicalFallback => "3-jegyű kódcsoport fallback".into(),
                    },
                    contribution: pts,
                });
            }

            // 2. Mező-szintű pontos / alapdiagnózis / kifejezés egyezések
            let mut phrase_pts = 0.0f32;
            let mut phrase_detail = String::new();

            if doc.official_norm == norm_query {
                phrase_pts += 98.0;
                phrase_detail = "Pontos hivatalos diagnózis".into();
            } else if doc.is_kmn && doc.official_core == norm_query {
                // pl. "migrén" -> "Migrén k.m.n." (G43.90), "tüdőgyulladás" -> "Tüdőgyulladás, k.m.n." (J18.90)
                phrase_pts += 92.0;
                phrase_detail = "Alapdiagnózis (k.m.n.) egyezés".into();
            } else if doc.official_norm.starts_with(norm_query) {
                phrase_pts += 74.0;
                phrase_detail = "Hivatalos név eleji egyezés".into();
            } else if doc.official_norm.contains(norm_query) {
                phrase_pts += 54.0;
                phrase_detail = "Hivatalos név kifejezés egyezés".into();
            }

            if doc.synonyms_norm.iter().any(|s| s == norm_query) {
                phrase_pts += 68.0;
                if phrase_detail.is_empty() {
                    phrase_detail = "Pontos szinonima egyezés".into();
                }
            } else if doc.synonyms_norm.iter().any(|s| s.contains(norm_query)) {
                phrase_pts += 46.0;
                if phrase_detail.is_empty() {
                    phrase_detail = "Szinonima részlet egyezés".into();
                }
            }

            if !doc.latin_norm.is_empty() && doc.latin_norm.contains(norm_query) {
                phrase_pts += 50.0;
                if phrase_detail.is_empty() {
                    phrase_detail = "Latin név egyezés".into();
                }
            }
            if !doc.desc3_norm.is_empty() && doc.desc3_norm.contains(norm_query) {
                phrase_pts += 30.0;
                if phrase_detail.is_empty() {
                    phrase_detail = "3-jegyű csoportnév (desc3) egyezés".into();
                }
            }
            // Összetett szó szóköz-független egyezése (pl. "vakbel gyulladas" <-> "vakbelgyulladas")
            if tokens.len() > 1 && q_compact.len() >= 6 && doc.blob_norm.contains(&q_compact) {
                phrase_pts += 42.0;
                if phrase_detail.is_empty() {
                    phrase_detail = "Összetett szó összevont egyezés".into();
                }
            }

            // Klinikai finomhangolás: ha a felhasználó nem keresett az "egyéb" szóra,
            // az "Egyéb ..." gyűjtőkategória (.80) ne előzze meg a fő/általános diagnózist!
            if doc.official_norm.starts_with("egyeb ") && !norm_query.contains("egyeb") {
                phrase_pts -= 12.0;
            }

            if phrase_pts > 0.0 {
                total_score += phrase_pts;
                reasons.push(MatchReason {
                    signal: "Kifejezés".into(),
                    detail: phrase_detail,
                    contribution: phrase_pts,
                });
            }

            // 3. RRF fúziós alappontszám (skálázva)
            let rrf_pts = rrf_scores.get(&doc_id).copied().unwrap_or(0.0) * 900.0;
            if rrf_pts > 1.0 {
                total_score += rrf_pts;
                if let Some(&(rank, raw_bm25)) = bm25_rank_map.get(&doc_id) {
                    reasons.push(MatchReason {
                        signal: "BM25F + RRF".into(),
                        detail: format!("BM25F #{}, nyers={:.2}", rank + 1, raw_bm25),
                        contribution: rrf_pts,
                    });
                }
            }

            // 4. N-Gram hasonlóság
            if let Some(&ng) = ngram_map.get(&doc_id) {
                let ng_pts = ng * 28.0;
                total_score += ng_pts;
                if ng_pts >= 6.0 {
                    reasons.push(MatchReason {
                        signal: "N-Gram".into(),
                        detail: format!("Trigram/Bigram: {:.0}%", ng * 100.0),
                        contribution: ng_pts,
                    });
                }
            }

            // 5. Token-szintű hibatűrő egyezések: Damerau-Levenshtein + QWERTZ + Jaro-Winkler + Bitap + Stem + Fonetika
            let mut fuzzy_sum = 0.0f32;
            let mut matched_tokens = 0usize;
            let mut best_fuzzy_label = "";

            for (i, qt) in tokens.iter().enumerate() {
                let q_stem = &q_stems[i];
                let q_ps = &q_phon_strict[i];

                if doc.words.iter().any(|w| w == qt) {
                    fuzzy_sum += 1.0;
                    matched_tokens += 1;
                    continue;
                }
                if doc.stems.iter().any(|s| s == q_stem) {
                    fuzzy_sum += 0.92;
                    matched_tokens += 1;
                    best_fuzzy_label = "Magyar stemmer";
                    continue;
                }
                if doc.phonetics_strict.iter().any(|p| p == q_ps) {
                    fuzzy_sum += 0.88;
                    matched_tokens += 1;
                    best_fuzzy_label = "Magyar–Latin fonetika";
                    continue;
                }

                // Finom karakterszintű metrikák a legjobb dokumentum-szóhoz (gyors előszűréssel)
                let mut best_tok_sim = 0.0f32;
                for dw in &doc.words {
                    if dw.len().abs_diff(qt.len()) <= 2 {
                        let jw = jaro_winkler_similarity(qt, dw);
                        if jw >= 0.65 {
                            let dl = damerau_similarity(qt, dw);
                            let qw = qwertz_similarity(qt, dw);
                            let comb = 0.40 * dl + 0.35 * qw + 0.25 * jw;
                            if comb > best_tok_sim {
                                best_tok_sim = comb;
                            }
                        }
                    }
                }

                // Myers Bitap fuzzy substring (csak ha a szószintű egyezés < 0.78)
                let bitap_sim = if qt.len() >= 4 && best_tok_sim < 0.78 {
                    bitap_substring_score(&doc.blob_norm, qt) * 0.88
                } else {
                    0.0
                };

                let tok_final = best_tok_sim.max(bitap_sim);
                if tok_final >= 0.62 {
                    fuzzy_sum += tok_final;
                    matched_tokens += 1;
                    if best_fuzzy_label.is_empty() {
                        best_fuzzy_label = if bitap_sim > best_tok_sim {
                            "Bitap részszó"
                        } else {
                            "Damerau/QWERTZ/JW"
                        };
                    }
                }
            }

            if fuzzy_sum > 0.0 {
                let coverage = matched_tokens as f32 / tokens.len().max(1) as f32;
                let fuzzy_pts = (fuzzy_sum / tokens.len().max(1) as f32) * 48.0 * (0.5 + 0.5 * coverage);
                total_score += fuzzy_pts;
                reasons.push(MatchReason {
                    signal: if best_fuzzy_label.is_empty() {
                        "Token Egyezés".into()
                    } else {
                        best_fuzzy_label.into()
                    },
                    detail: format!(
                        "{}/{} kifejezés illeszkedik",
                        matched_tokens,
                        tokens.len()
                    ),
                    contribution: fuzzy_pts,
                });
            }

            if total_score > 6.0 {
                reasons.sort_by(|a, b| b.contribution.total_cmp(&a.contribution));
                hits.push(self.make_hit(doc_id, total_score, reasons));
            }
        }

        hits.sort_by(|a, b| b.score.total_cmp(&a.score));
        hits.truncate(opts.limit.max(60));
        (hits, evaluated, corrections)
    }

    // -------------------------------------------------------------------------
    // Segédfüggvények
    // -------------------------------------------------------------------------
    fn gather_fast_candidates(
        &self,
        norm_query: &str,
        tokens: &[String],
        max_cands: usize,
    ) -> Vec<usize> {
        let mut counts: FxHashMap<usize, f32> = FxHashMap::default();

        for (doc_id, sim) in self.ngram.search(norm_query, max_cands) {
            *counts.entry(doc_id).or_insert(0.0) += sim * 2.0;
        }
        for tok in tokens {
            let st = stem_hungarian(tok);
            if let Some(docs) = self.stem_postings.get(&st) {
                for &d in docs.iter().take(100) {
                    *counts.entry(d as usize).or_insert(0.0) += 1.5;
                }
            }
            if tok.len() >= 3 {
                let max_d = if tok.len() >= 5 { 2 } else { 1 };
                for s in self.symspell.lookup(tok, max_d).into_iter().take(6) {
                    for &d in self.term_to_docs[s.term_id as usize].iter().take(80) {
                        *counts.entry(d as usize).or_insert(0.0) += 1.2;
                    }
                }
            }
        }

        let mut list: Vec<(usize, f32)> = counts.into_iter().collect();
        list.sort_by(|a, b| b.1.total_cmp(&a.1));
        list.truncate(max_cands);
        list.into_iter().map(|(id, _)| id).collect()
    }

    fn finalize_simple_scores(
        &self,
        doc_scores: FxHashMap<usize, f32>,
        signal_name: &str,
        limit: usize,
    ) -> Vec<SearchHit> {
        let mut list: Vec<(usize, f32)> = doc_scores.into_iter().collect();
        list.sort_by(|a, b| b.1.total_cmp(&a.1));
        list.truncate(limit);
        list.into_iter()
            .map(|(doc_id, s)| {
                self.make_hit(
                    doc_id,
                    s * 50.0,
                    vec![MatchReason {
                        signal: signal_name.into(),
                        detail: format!("Algoritmus pontszám: {:.2}", s),
                        contribution: s * 50.0,
                    }],
                )
            })
            .collect()
    }

    fn make_hit(&self, doc_id: usize, score: f32, reasons: Vec<MatchReason>) -> SearchHit {
        SearchHit {
            doc_id,
            record: self.records[doc_id].clone(),
            score,
            reasons,
        }
    }
}
