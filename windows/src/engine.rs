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
    contains_whole_phrase, contains_word_prefix, looks_like_bno_code, normalize_code,
    normalize_text, strip_kmn_suffix, tokenize, tokenize_with_stems,
};
use crate::text::{phonetic_loose, phonetic_strict, stem_hungarian};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::time::Instant;

struct IndexedDoc {
    official_norm: String,
    official_core: String,
    is_kmn: bool,
    is_primary_code: bool,
    has_egyeb: bool,
    desc3_norm: String,
    latin_norm: String,
    synonyms_norm: Vec<String>,
    blob_norm: String,
    primary_words: Vec<String>,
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
    term_idf: Vec<f32>,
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
                let norm_code = normalize_code(&r.code);
                let is_primary_code = norm_code.ends_with("90") || norm_code.ends_with("h0");
                let has_egyeb = contains_whole_phrase(&official_norm, "egyeb");
                let desc3_norm = normalize_text(&r.desc3);
                let latin_norm = normalize_text(&r.latin_name);
                let synonyms_norm: Vec<String> =
                    r.synonyms.iter().map(|s| normalize_text(s)).collect();
                let block_norm = normalize_text(&r.block);
                let chapter_norm = normalize_text(&r.chapter);

                let syn_joined = synonyms_norm.join(" ");
                let primary_blob = format!(
                    "{} {} {} {}",
                    official_norm, desc3_norm, latin_norm, syn_joined
                );
                let blob_norm = format!(
                    "{} {} {}",
                    r.code.to_ascii_lowercase(),
                    primary_blob,
                    block_norm
                );

                let official_toks = tokenize_with_stems(&official_norm);
                let desc3_toks = tokenize_with_stems(&desc3_norm);
                let latin_toks = tokenize_with_stems(&latin_norm);
                let syn_toks = tokenize_with_stems(&syn_joined);
                let block_toks = tokenize_with_stems(&block_norm);
                let chapter_toks = tokenize_with_stems(&chapter_norm);

                let mut primary_word_set = FxHashSet::default();
                let mut primary_words = Vec::new();
                for w in tokenize(&primary_blob) {
                    if w.len() >= 2 && primary_word_set.insert(w.clone()) {
                        primary_words.push(w);
                    }
                }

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
                        is_primary_code,
                        has_egyeb,
                        desc3_norm,
                        latin_norm,
                        synonyms_norm,
                        blob_norm,
                        primary_words,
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
        let num_docs_f = records.len().max(1) as f32;
        let doc_freqs: Vec<u32> = term_to_docs.iter().map(|v| v.len() as u32).collect();
        let max_idf = (num_docs_f + 1.0).ln().max(1.0);
        let term_idf: Vec<f32> = doc_freqs
            .iter()
            .map(|&df| {
                let raw = ((num_docs_f + 1.0) / (df as f32 + 1.0)).ln();
                (raw / max_idf).clamp(0.22, 1.0)
            })
            .collect();

        // 3. Indexstruktúrák párhuzamos építése (Rayon join)
        let code_index = ExactCodeIndex::build(&records);
        let ((symspell, bk_tree), ngram) = rayon::join(
            || {
                rayon::join(
                    || SymSpellIndex::build(&vocab, &doc_freqs, 2, 7),
                    || BkTree::build(&vocab, &doc_freqs),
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
            term_idf,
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
        // 4. 3-jegyű BNO csoport fallback (pl. K35.8 -> K35.90 / H0 / első K35 tétel)
        if compact.len() >= 3 {
            let group3 = &compact[..3];
            let preferred90 = format!("{}90", group3);
            if let Some(r) = self
                .records
                .iter()
                .find(|r| r.code.eq_ignore_ascii_case(&preferred90))
            {
                return Some(r);
            }
            let preferred_h0 = format!("{}H0", group3);
            if let Some(r) = self
                .records
                .iter()
                .find(|r| r.code.eq_ignore_ascii_case(&preferred_h0))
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
        let ch = Self::chapter_filter_str(opts);
        let fetch = if ch.is_some() { 500 } else { opts.limit.max(50) };
        let matches: Vec<_> = self
            .code_index
            .search(raw_query, fetch)
            .into_iter()
            .filter(|&(doc_id, _, _)| self.matches_chapter(doc_id, ch))
            .take(opts.limit.max(50))
            .collect();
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
        let ch = Self::chapter_filter_str(opts);
        let tokens = tokenize(norm_query);
        let mut doc_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut corrections = Vec::new();
        let mut evaluated = 0usize;

        for tok in &tokens {
            let max_d = if tok.len() >= 5 { 2 } else { 1 };
            let suggs = self.symspell.lookup(tok, max_d);
            evaluated += suggs.len();
            let Some(best) = suggs.first() else {
                continue;
            };
            let best_dist = best.distance;
            let best_df = best.doc_freq;
            if best_dist > 0 {
                corrections.push((tok.clone(), best.term.clone()));
            }
            let max_use_dist = if best_dist == 0 && best_df >= 3 {
                0
            } else if best_dist == 0 {
                1
            } else {
                best_dist
            };
            let mut per_tok: FxHashMap<usize, f32> = FxHashMap::default();
            for s in suggs.into_iter().filter(|s| s.distance <= max_use_dist).take(20) {
                let base_w = match s.distance {
                    0 => 1.0,
                    1 => if best_dist == 0 { 0.40 } else { 0.78 },
                    _ => 0.52,
                };
                let w = base_w * self.term_idf[s.term_id as usize];
                for &doc_id in &self.term_to_docs[s.term_id as usize] {
                    let d = doc_id as usize;
                    if self.matches_chapter(d, ch) {
                        per_tok
                            .entry(d)
                            .and_modify(|cur| {
                                if w > *cur {
                                    *cur = w;
                                }
                            })
                            .or_insert(w);
                    }
                }
            }
            for (d, w) in per_tok {
                *doc_scores.entry(d).or_insert(0.0) += w;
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
        let ch = Self::chapter_filter_str(opts);
        let tokens = tokenize(norm_query);
        let candidates = self.gather_fast_candidates(norm_query, &tokens, 260, ch);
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

        scored.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.doc_id.cmp(&b.doc_id)));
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
        let ch = Self::chapter_filter_str(opts);
        let tokens = tokenize(norm_query);
        let candidates = self.gather_fast_candidates(norm_query, &tokens, 260, ch);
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

        scored.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.doc_id.cmp(&b.doc_id)));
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
        let ch = Self::chapter_filter_str(opts);
        let tokens = tokenize(norm_query);
        let candidates = self.gather_fast_candidates(norm_query, &tokens, 260, ch);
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

        scored.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.doc_id.cmp(&b.doc_id)));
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
        let ch = Self::chapter_filter_str(opts);
        let tokens = tokenize(norm_query);
        let mut doc_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut corrections = Vec::new();
        let mut evaluated = 0usize;

        for tok in &tokens {
            let max_d = if tok.len() >= 6 { 2 } else { 1 };
            let matches = self.bk_tree.search(tok, max_d);
            evaluated += matches.len();
            let Some(&(best_tid, best_d)) = matches.first() else {
                continue;
            };
            if best_d > 0 {
                corrections.push((tok.clone(), self.vocab[best_tid as usize].clone()));
            }
            let max_use_dist = if best_d == 0 && self.term_to_docs[best_tid as usize].len() >= 3 {
                0
            } else if best_d == 0 {
                1
            } else {
                best_d
            };
            let mut per_tok: FxHashMap<usize, f32> = FxHashMap::default();
            for (tid, dist) in matches
                .into_iter()
                .filter(|&(_, d)| d <= max_use_dist)
                .take(25)
            {
                let base_w = match dist {
                    0 => 1.0,
                    1 => if best_d == 0 { 0.35 } else { 0.75 },
                    _ => 0.45,
                };
                let w = base_w * self.term_idf[tid as usize];
                for &doc_id in &self.term_to_docs[tid as usize] {
                    let d = doc_id as usize;
                    if self.matches_chapter(d, ch) {
                        per_tok
                            .entry(d)
                            .and_modify(|cur| {
                                if w > *cur {
                                    *cur = w;
                                }
                            })
                            .or_insert(w);
                    }
                }
            }
            for (d, w) in per_tok {
                *doc_scores.entry(d).or_insert(0.0) += w;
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
        let ch = Self::chapter_filter_str(opts);
        let fetch = if ch.is_some() { 1500 } else { opts.limit.max(50) };
        let matches: Vec<_> = self
            .ngram
            .search(norm_query, fetch)
            .into_iter()
            .filter(|&(doc_id, _)| self.matches_chapter(doc_id, ch))
            .take(opts.limit.max(50))
            .collect();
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
        let ch = Self::chapter_filter_str(opts);
        let fetch = if ch.is_some() { 1500 } else { opts.limit.max(50) };
        let weighted: Vec<(String, f32)> = tokenize(norm_query)
            .into_iter()
            .map(|t| (t, 1.0))
            .collect();
        let matches: Vec<_> = self
            .bm25f
            .search_weighted(&weighted, fetch)
            .into_iter()
            .filter(|&(doc_id, _)| self.matches_chapter(doc_id, ch))
            .take(opts.limit.max(50))
            .collect();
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
        let ch = Self::chapter_filter_str(opts);
        let tokens = tokenize(norm_query);
        let candidates = self.gather_fast_candidates(norm_query, &tokens, 260, ch);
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

        scored.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.doc_id.cmp(&b.doc_id)));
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
        let ch = Self::chapter_filter_str(opts);
        let tokens = tokenize(norm_query);
        let mut doc_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut eval = 0usize;

        for tok in &tokens {
            let mut per_tok: FxHashMap<usize, f32> = FxHashMap::default();
            let ps = phonetic_strict(tok);
            if let Some(docs) = self.phonetic_strict_postings.get(&ps) {
                eval += docs.len();
                for &d in docs {
                    let doc_id = d as usize;
                    if self.matches_chapter(doc_id, ch) {
                        per_tok.insert(doc_id, 1.0);
                    }
                }
            }
            let pl = phonetic_loose(tok);
            if let Some(docs) = self.phonetic_loose_postings.get(&pl) {
                eval += docs.len();
                for &d in docs {
                    let doc_id = d as usize;
                    if self.matches_chapter(doc_id, ch) {
                        per_tok.entry(doc_id).or_insert(0.45);
                    }
                }
            }
            for (d, w) in per_tok {
                *doc_scores.entry(d).or_insert(0.0) += w;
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
        let ch = Self::chapter_filter_str(opts);
        let tokens = tokenize(norm_query);
        let mut doc_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut eval = 0usize;

        for tok in &tokens {
            let st = stem_hungarian(tok);
            if let Some(docs) = self.stem_postings.get(&st) {
                eval += docs.len();
                for &d in docs {
                    let doc_id = d as usize;
                    if self.matches_chapter(doc_id, ch) {
                        *doc_scores.entry(doc_id).or_insert(0.0) += 1.0;
                    }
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
        let ch = Self::chapter_filter_str(opts);
        let tokens = tokenize(norm_query);
        let mut corrections = Vec::new();
        let mut candidates: FxHashSet<usize> = FxHashSet::default();

        // A. BNO kód jelöltek — gyors út (fast-path < 5 µs), ha egyértelmű BNO kód
        // (beleértve a magyar NEAK alfanumerikus kódokat, pl. I10.H0, A15.0A, K37H0)
        if looks_like_bno_code(raw_query) {
            let fetch = if ch.is_some() { 500 } else { opts.limit.max(60) };
            let code_matches: Vec<_> = self
                .code_index
                .search(raw_query, fetch)
                .into_iter()
                .filter(|&(doc_id, _, _)| self.matches_chapter(doc_id, ch))
                .take(opts.limit.max(60))
                .collect();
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
        }

        // Vegyes kód + szöveg lekérdezés támogatása (pl. "K35 vakbél", "I10 magas vérnyomás")
        let mut code_map: FxHashMap<usize, (f32, CodeMatchKind)> = FxHashMap::default();
        let mut code_norm_tokens: FxHashSet<String> = FxHashSet::default();
        let raw_parts: Vec<&str> = raw_query.split_whitespace().collect();
        if raw_parts.len() > 1 {
            for part in &raw_parts {
                if looks_like_bno_code(part) {
                    let matches = self.code_index.search(part, 120);
                    if !matches.is_empty() {
                        for nt in tokenize(&normalize_text(part)) {
                            code_norm_tokens.insert(nt);
                        }
                        for (doc_id, score, kind) in matches {
                            if self.matches_chapter(doc_id, ch) {
                                candidates.insert(doc_id);
                                code_map
                                    .entry(doc_id)
                                    .and_modify(|cur| {
                                        if score > cur.0 {
                                            *cur = (score, kind);
                                        }
                                    })
                                    .or_insert((score, kind));
                            }
                        }
                    }
                }
            }
        }

        let text_tokens: Vec<String> = if code_norm_tokens.is_empty() {
            tokens.clone()
        } else {
            let filtered: Vec<String> = tokens
                .iter()
                .filter(|t| !code_norm_tokens.contains(*t))
                .cloned()
                .collect();
            if filtered.is_empty() {
                tokens.clone()
            } else {
                filtered
            }
        };
        let text_query = text_tokens.join(" ");
        let q_compact = text_query.replace(' ', "");

        // B. Lekérdezés bővítése: Eredeti tokenek + Magyar Stemmer + SymSpell (D<=2) + Fonetika
        // Csoportosított BM25F tokenekkel (egy szó variánsai nem duplázódnak),
        // min-distance szűréssel (pontos szó nem hígul D=1..2 szomszédokkal) és A..Z torzítás nélkül.
        const MAX_DIRECT_POSTINGS: usize = 600;
        let mut bm25_groups: Vec<Vec<(String, f32)>> = Vec::with_capacity(text_tokens.len() + 1);
        let mut phonetic_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut symspell_doc_scores: FxHashMap<usize, f32> = FxHashMap::default();

        for tok in &text_tokens {
            let mut group: Vec<(String, f32)> = vec![(tok.clone(), 1.0)];

            let st = stem_hungarian(tok);
            if st != *tok && st.len() >= 3 {
                group.push((st.clone(), 0.92));
            }
            if let Some(docs) = self.stem_postings.get(&st) {
                if ch.is_some() || docs.len() <= MAX_DIRECT_POSTINGS {
                    for &d in docs {
                        let doc_id = d as usize;
                        if self.matches_chapter(doc_id, ch) {
                            candidates.insert(doc_id);
                        }
                    }
                }
            }

            // SymSpell elírásjavítás (eredeti és stemmelt alakra is, min-distance kapuzással)
            if tok.len() >= 3 {
                let max_d = if tok.len() >= 5 { 2 } else { 1 };
                let mut suggs = self.symspell.lookup(tok, max_d);
                if suggs.is_empty() && st != *tok && st.len() >= 3 {
                    suggs = self.symspell.lookup(&st, max_d);
                }
                if let Some(best) = suggs.first() {
                    let best_dist = best.distance;
                    if best_dist > 0 && best.term != *tok {
                        corrections.push((tok.clone(), best.term.clone()));
                    }
                    // Ha pontos gyakori szótári szó (d=0, DF>=3), ne szennyezzük D=1..2 szomszédokkal!
                    // Ha d=1 elírásjavítás van, ne vegyük fel a D=2 távolabbi rokonokat (pl. influenzae)!
                    let max_expand_dist = if best_dist == 0 && best.doc_freq >= 3 {
                        0
                    } else if best_dist == 0 {
                        1
                    } else {
                        best_dist
                    };

                    let mut per_tok_sym: FxHashMap<usize, f32> = FxHashMap::default();
                    for s in suggs
                        .into_iter()
                        .filter(|s| s.distance <= max_expand_dist)
                        .take(8)
                    {
                        let base_w = match s.distance {
                            0 => 1.0,
                            1 => if best_dist == 0 { 0.35 } else { 0.80 },
                            _ => 0.52,
                        };
                        if s.distance > 0 {
                            group.push((s.term.clone(), base_w * 0.85));
                        }
                        let w = base_w * self.term_idf[s.term_id as usize];
                        let postings = &self.term_to_docs[s.term_id as usize];
                        if ch.is_some() || postings.len() <= MAX_DIRECT_POSTINGS {
                            for &d in postings {
                                let doc_id = d as usize;
                                if self.matches_chapter(doc_id, ch) {
                                    candidates.insert(doc_id);
                                    per_tok_sym
                                        .entry(doc_id)
                                        .and_modify(|cur| {
                                            if w > *cur {
                                                *cur = w;
                                            }
                                        })
                                        .or_insert(w);
                                }
                            }
                        }
                    }
                    for (doc_id, w) in per_tok_sym {
                        *symspell_doc_scores.entry(doc_id).or_insert(0.0) += w;
                    }
                }
            }

            // Fonetikai illesztés (szigorú + stem szigorú + laza, tokenenként max aggregációval)
            let mut per_tok_phon: FxHashMap<usize, f32> = FxHashMap::default();
            let ps = phonetic_strict(tok);
            if let Some(docs) = self.phonetic_strict_postings.get(&ps) {
                if ch.is_some() || docs.len() <= MAX_DIRECT_POSTINGS {
                    for &d in docs {
                        let doc_id = d as usize;
                        if self.matches_chapter(doc_id, ch) {
                            candidates.insert(doc_id);
                            per_tok_phon.insert(doc_id, 1.0);
                        }
                    }
                }
            }
            if st != *tok && st.len() >= 4 {
                let ps_st = phonetic_strict(&st);
                if ps_st != ps {
                    if let Some(docs) = self.phonetic_strict_postings.get(&ps_st) {
                        if ch.is_some() || docs.len() <= MAX_DIRECT_POSTINGS {
                            for &d in docs {
                                let doc_id = d as usize;
                                if self.matches_chapter(doc_id, ch) {
                                    candidates.insert(doc_id);
                                    per_tok_phon
                                        .entry(doc_id)
                                        .and_modify(|cur| {
                                            if 0.85 > *cur {
                                                *cur = 0.85;
                                            }
                                        })
                                        .or_insert(0.85);
                                }
                            }
                        }
                    }
                }
            }
            let pl = phonetic_loose(tok);
            if let Some(docs) = self.phonetic_loose_postings.get(&pl) {
                if ch.is_some() || docs.len() <= MAX_DIRECT_POSTINGS {
                    for &d in docs {
                        let doc_id = d as usize;
                        if self.matches_chapter(doc_id, ch) {
                            candidates.insert(doc_id);
                            per_tok_phon.entry(doc_id).or_insert(0.35);
                        }
                    }
                }
            }
            for (doc_id, w) in per_tok_phon {
                *phonetic_scores.entry(doc_id).or_insert(0.0) += w;
            }

            bm25_groups.push(group);
        }

        // Különírt magyar összetett szó + elírás támogatása (pl. "vakbél gyuladás" -> "vakbelgyulladas")
        let mut compound_sym_word: Option<String> = None;
        if text_tokens.len() >= 2 && text_tokens.len() <= 3 && q_compact.len() >= 6 {
            let max_d = if q_compact.len() >= 8 { 2 } else { 1 };
            let comp_suggs = self.symspell.lookup(&q_compact, max_d);
            if let Some(best) = comp_suggs.first() {
                if best.distance <= 1 || (best.distance == 2 && q_compact.len() >= 10) {
                    compound_sym_word = Some(best.term.clone());
                    let cw = if best.distance == 0 { 1.0 } else { 0.88 };
                    bm25_groups.push(vec![(best.term.clone(), cw)]);
                    for &d in &self.term_to_docs[best.term_id as usize] {
                        let doc_id = d as usize;
                        if self.matches_chapter(doc_id, ch) {
                            candidates.insert(doc_id);
                            *symspell_doc_scores.entry(doc_id).or_insert(0.0) +=
                                cw * self.term_idf[best.term_id as usize];
                        }
                    }
                }
            }
        }

        // C. Csoportosított BM25F rangsor (chapter_filter esetén bővített lekéréssel)
        let fetch_k = if ch.is_some() { 1500 } else { 200 };
        let bm25_ranked: Vec<(usize, f32)> = self
            .bm25f
            .search_grouped(&bm25_groups, fetch_k)
            .into_iter()
            .filter(|&(doc_id, _)| self.matches_chapter(doc_id, ch))
            .take(200)
            .collect();
        for &(doc_id, _) in &bm25_ranked {
            candidates.insert(doc_id);
        }

        // D. N-Gram (Trigram + Bigram) rangsor
        let ngram_query = if code_map.is_empty() {
            norm_query
        } else {
            text_query.as_str()
        };
        let ngram_ranked: Vec<(usize, f32)> = self
            .ngram
            .search(ngram_query, fetch_k)
            .into_iter()
            .filter(|&(doc_id, _)| self.matches_chapter(doc_id, ch))
            .take(180)
            .collect();
        let mut ngram_map: FxHashMap<usize, f32> = FxHashMap::default();
        for &(doc_id, sim) in &ngram_ranked {
            candidates.insert(doc_id);
            ngram_map.insert(doc_id, sim);
        }

        // E. Ha a gyors jelöltek száma nagyon kevés (< 15), BK-Tree fallback (RRF részvétellel!)
        let mut bk_doc_scores: FxHashMap<usize, f32> = FxHashMap::default();
        if candidates.len() < 15 {
            for tok in &text_tokens {
                if tok.len() >= 4 {
                    for (tid, dist) in self.bk_tree.search(tok, 2).into_iter().take(15) {
                        let w = match dist {
                            0 => 1.0,
                            1 => 0.75,
                            _ => 0.45,
                        } * self.term_idf[tid as usize];
                        for &d in &self.term_to_docs[tid as usize] {
                            let doc_id = d as usize;
                            if self.matches_chapter(doc_id, ch) {
                                candidates.insert(doc_id);
                                bk_doc_scores
                                    .entry(doc_id)
                                    .and_modify(|cur| {
                                        if w > *cur {
                                            *cur = w;
                                        }
                                    })
                                    .or_insert(w);
                            }
                        }
                    }
                }
            }
        }

        // F. Determinisztikus, holtverseny-tudatos Reciprocal Rank Fusion (RRF, k = 40)
        // Azonos pontszámú jelöltek azonos rangot kapnak (nincs FxHashMap hash-sorrend torzítás!).
        const RRF_K: f32 = 40.0;
        let mut rrf_scores: FxHashMap<usize, f32> = FxHashMap::default();
        let mut bm25_rank_map: FxHashMap<usize, (usize, f32)> = FxHashMap::default();
        for (rank, &(doc_id, s)) in bm25_ranked.iter().enumerate() {
            bm25_rank_map.insert(doc_id, (rank, s));
        }

        Self::add_tied_rrf(&mut rrf_scores, bm25_ranked, 1.4, RRF_K, 200);
        Self::add_tied_rrf(&mut rrf_scores, ngram_ranked, 1.0, RRF_K, 180);
        Self::add_tied_rrf(
            &mut rrf_scores,
            symspell_doc_scores.into_iter().collect(),
            1.0,
            RRF_K,
            180,
        );
        Self::add_tied_rrf(
            &mut rrf_scores,
            phonetic_scores.into_iter().collect(),
            0.85,
            RRF_K,
            180,
        );
        if !bk_doc_scores.is_empty() {
            Self::add_tied_rrf(
                &mut rrf_scores,
                bk_doc_scores.into_iter().collect(),
                0.80,
                RRF_K,
                100,
            );
        }

        // Szűkítés a legígéretesebb ~90 jelöltre a finom (Damerau / QWERTZ / JW / Bitap) pontozáshoz
        let mut cand_list: Vec<usize> = candidates.into_iter().collect();
        cand_list.sort_by(|a, b| {
            let sa = rrf_scores.get(a).copied().unwrap_or(0.0)
                + if code_map.contains_key(a) { 10.0 } else { 0.0 };
            let sb = rrf_scores.get(b).copied().unwrap_or(0.0)
                + if code_map.contains_key(b) { 10.0 } else { 0.0 };
            sb.total_cmp(&sa).then_with(|| a.cmp(b))
        });
        cand_list.truncate(90);
        let evaluated = cand_list.len();

        // G. 2. Fázis: Kalibrált mező-, kifejezés-, karakterszintű és klinikai finompontozás
        let q_stems: Vec<String> = text_tokens.iter().map(|t| stem_hungarian(t)).collect();
        let q_phon_strict: Vec<String> = text_tokens.iter().map(|t| phonetic_strict(t)).collect();
        let query_asks_egyeb = contains_whole_phrase(&text_query, "egyeb");
        let corrected_query: Option<String> = if corrections.is_empty() {
            None
        } else {
            let corr_map: FxHashMap<&str, &str> = corrections
                .iter()
                .map(|(a, b)| (a.as_str(), b.as_str()))
                .collect();
            let cq = text_tokens
                .iter()
                .map(|t| corr_map.get(t.as_str()).copied().unwrap_or(t.as_str()))
                .collect::<Vec<_>>()
                .join(" ");
            if cq != text_query { Some(cq) } else { None }
        };

        let mut hits = Vec::with_capacity(cand_list.len());

        for doc_id in cand_list {
            let doc = &self.docs[doc_id];
            let mut total_score = 0.0f32;
            let mut reasons = Vec::new();

            // 1. Vegyes lekérdezés BNO kód egyezés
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
            // Szóhatár-érzékeny illesztés, lefedettséggel arányos starts_with és tetőzött többmezős kombináció!
            let (raw_phrase_pts, raw_phrase_detail) = Self::score_doc_phrase(
                doc,
                &text_query,
                text_tokens.len(),
                &q_compact,
                compound_sym_word.as_deref(),
            );
            let (mut phrase_pts, phrase_detail) = if let Some(ref cq) = corrected_query {
                let (corr_pts, corr_detail) =
                    Self::score_doc_phrase(doc, cq, text_tokens.len(), &q_compact, compound_sym_word.as_deref());
                let discounted = corr_pts * 0.82;
                if discounted > raw_phrase_pts {
                    (discounted, corr_detail)
                } else {
                    (raw_phrase_pts, raw_phrase_detail)
                }
            } else {
                (raw_phrase_pts, raw_phrase_detail)
            };

            // Klinikai finomhangolás: ha a felhasználó nem keresett az "egyéb" szóra,
            // az "Egyéb ..." / "... egyéb formái" gyűjtőkategóriák (.80) ne előzzék meg az alapdiagnózist!
            if !query_asks_egyeb {
                if doc.official_norm.starts_with("egyeb ") {
                    phrase_pts -= 12.0;
                } else if doc.has_egyeb {
                    phrase_pts -= 7.0;
                }
            }

            if phrase_pts > 0.0 {
                total_score += phrase_pts;
                reasons.push(MatchReason {
                    signal: "Kifejezés".into(),
                    detail: phrase_detail.into(),
                    contribution: phrase_pts,
                });
            } else if phrase_pts < 0.0 {
                // Negatív "egyéb" büntetés akkor is érvényesüljön, ha nem volt pontos kifejezés-találat
                total_score += phrase_pts;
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

            for (i, qt) in text_tokens.iter().enumerate() {
                let q_stem = &q_stems[i];
                let q_ps = &q_phon_strict[i];

                if doc.primary_words.iter().any(|w| w == qt) {
                    fuzzy_sum += 1.0;
                    matched_tokens += 1;
                    continue;
                }
                if doc.words.iter().any(|w| w == qt) {
                    fuzzy_sum += 0.60;
                    matched_tokens += 1;
                    continue;
                }
                if doc.stems.iter().any(|s| s == q_stem) {
                    fuzzy_sum += 0.92;
                    matched_tokens += 1;
                    if best_fuzzy_label.is_empty() {
                        best_fuzzy_label = "Magyar stemmer";
                    }
                    continue;
                }
                if doc.phonetics_strict.iter().any(|p| p == q_ps) {
                    fuzzy_sum += 0.88;
                    matched_tokens += 1;
                    if best_fuzzy_label.is_empty() {
                        best_fuzzy_label = "Magyar–Latin fonetika";
                    }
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
                let coverage = matched_tokens as f32 / text_tokens.len().max(1) as f32;
                let fuzzy_pts =
                    (fuzzy_sum / text_tokens.len().max(1) as f32) * 48.0 * (0.5 + 0.5 * coverage);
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
                        text_tokens.len()
                    ),
                    contribution: fuzzy_pts,
                });
            }

            // 6. Klinikai alapdiagnózis-preferencia (.90 / H0 / k.m.n.):
            // Holtversenyben a nem specifikált/elsődleges alapdiagnózis kerüljön a szövődményes alkódok elé.
            if total_score > 6.0 && (doc.is_kmn || doc.is_primary_code) {
                let base_bonus = if doc.is_kmn && doc.is_primary_code {
                    6.0
                } else {
                    4.5
                };
                total_score += base_bonus;
            }

            if total_score > 6.0 {
                reasons.sort_by(|a, b| b.contribution.total_cmp(&a.contribution));
                hits.push(self.make_hit(doc_id, total_score, reasons));
            }
        }

        hits.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.doc_id.cmp(&b.doc_id)));
        hits.truncate(opts.limit.max(60));
        (hits, evaluated, corrections)
    }

    // -------------------------------------------------------------------------
    // Segédfüggvények
    // -------------------------------------------------------------------------
    #[inline]
    fn chapter_filter_str(opts: &SearchOptions) -> Option<&str> {
        opts.chapter_filter.as_deref().filter(|s| !s.is_empty())
    }

    #[inline]
    fn matches_chapter(&self, doc_id: usize, chapter: Option<&str>) -> bool {
        chapter.map_or(true, |ch| self.records[doc_id].chapter == ch)
    }

    fn score_doc_phrase(
        doc: &IndexedDoc,
        query: &str,
        num_tokens: usize,
        q_compact: &str,
        compound_sym_word: Option<&str>,
    ) -> (f32, &'static str) {
        if query.is_empty() {
            return (0.0, "");
        }

        let mut official_pts = 0.0f32;
        let mut official_detail = "";
        if doc.official_norm == query {
            official_pts = 115.0;
            official_detail = "Pontos hivatalos diagnózis";
        } else if doc.is_kmn && doc.official_core == query {
            official_pts = 108.0;
            official_detail = "Alapdiagnózis (k.m.n.) egyezés";
        } else if doc.official_norm.starts_with(query)
            && (contains_whole_phrase(&doc.official_norm, query) || query.len() >= 3)
        {
            let ratio = (query.len() as f32 / doc.official_core.len().max(1) as f32).min(1.0);
            official_pts = 50.0 + 28.0 * ratio;
            official_detail = "Hivatalos név eleji egyezés";
        } else if contains_whole_phrase(&doc.official_norm, query) {
            official_pts = 54.0;
            official_detail = "Hivatalos név kifejezés egyezés";
        } else if query.len() >= 3 && contains_word_prefix(&doc.official_norm, query) {
            official_pts = 44.0;
            official_detail = "Hivatalos név szóeleji egyezés";
        }

        let mut syn_pts = 0.0f32;
        let mut syn_detail = "";
        if doc.synonyms_norm.iter().any(|s| s == query) {
            syn_pts = 74.0;
            syn_detail = "Pontos szinonima egyezés";
        } else if doc
            .synonyms_norm
            .iter()
            .any(|s| contains_whole_phrase(s, query))
        {
            syn_pts = 48.0;
            syn_detail = "Szinonima kifejezés egyezés";
        } else if query.len() >= 3
            && doc
                .synonyms_norm
                .iter()
                .any(|s| contains_word_prefix(s, query))
        {
            syn_pts = 38.0;
            syn_detail = "Szinonima részlet egyezés";
        }

        let mut latin_pts = 0.0f32;
        let mut latin_detail = "";
        if !doc.latin_norm.is_empty() {
            if doc.latin_norm == query {
                latin_pts = 68.0;
                latin_detail = "Pontos latin név egyezés";
            } else if contains_whole_phrase(&doc.latin_norm, query) {
                latin_pts = 50.0;
                latin_detail = "Latin név egyezés";
            } else if query.len() >= 4 && contains_word_prefix(&doc.latin_norm, query) {
                latin_pts = 36.0;
                latin_detail = "Latin név szóeleji egyezés";
            }
        }

        let mut desc3_pts = 0.0f32;
        let mut desc3_detail = "";
        if !doc.desc3_norm.is_empty() {
            if doc.desc3_norm == query {
                desc3_pts = 48.0;
                desc3_detail = "Pontos 3-jegyű csoportnév egyezés";
            } else if contains_whole_phrase(&doc.desc3_norm, query) {
                desc3_pts = 32.0;
                desc3_detail = "3-jegyű csoportnév (desc3) egyezés";
            } else if query.len() >= 4 && contains_word_prefix(&doc.desc3_norm, query) {
                desc3_pts = 22.0;
                desc3_detail = "3-jegyű csoportnév szóeleji egyezés";
            }
        }

        let mut compound_pts = 0.0f32;
        let mut compound_detail = "";
        if num_tokens > 1 && q_compact.len() >= 6 {
            if doc.blob_norm.contains(q_compact) {
                compound_pts = 46.0;
                compound_detail = "Összetett szó összevont egyezés";
            } else if let Some(cw) = compound_sym_word {
                if doc.primary_words.iter().any(|w| w == cw) {
                    compound_pts = 40.0;
                    compound_detail = "Összetett szó elírásjavított egyezés";
                }
            }
        }

        let fields = [
            (official_pts, official_detail),
            (syn_pts, syn_detail),
            (latin_pts, latin_detail),
            (desc3_pts, desc3_detail),
            (compound_pts, compound_detail),
        ];
        let mut best_field_pts = 0.0f32;
        let mut phrase_detail = "";
        let mut field_sum = 0.0f32;
        for &(pts, detail) in &fields {
            field_sum += pts;
            if pts > best_field_pts {
                best_field_pts = pts;
                phrase_detail = detail;
            }
        }
        let secondary_bonus = ((field_sum - best_field_pts) * 0.28).min(36.0);
        (best_field_pts + secondary_bonus, phrase_detail)
    }

    /// Determinisztikus, holtverseny-tudatos RRF rangsor-összeadás:
    /// azonos pontszámú dokumentumok azonos (megosztott) rangot kapnak.
    fn add_tied_rrf(
        rrf_scores: &mut FxHashMap<usize, f32>,
        mut items: Vec<(usize, f32)>,
        weight: f32,
        rrf_k: f32,
        max_items: usize,
    ) {
        items.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut current_rank = 0usize;
        let mut prev_score: Option<f32> = None;
        for (idx, &(doc_id, score)) in items.iter().take(max_items).enumerate() {
            if prev_score.map_or(true, |ps| (ps - score).abs() > 1e-5) {
                current_rank = idx;
                prev_score = Some(score);
            }
            *rrf_scores.entry(doc_id).or_insert(0.0) += weight / (rrf_k + current_rank as f32 + 1.0);
        }
    }

    fn gather_fast_candidates(
        &self,
        norm_query: &str,
        tokens: &[String],
        max_cands: usize,
        chapter: Option<&str>,
    ) -> Vec<usize> {
        let mut counts: FxHashMap<usize, f32> = FxHashMap::default();
        let ngram_fetch = if chapter.is_some() { 1500 } else { max_cands };

        for (doc_id, sim) in self.ngram.search(norm_query, ngram_fetch) {
            if self.matches_chapter(doc_id, chapter) {
                *counts.entry(doc_id).or_insert(0.0) += sim * 2.0;
            }
        }
        for tok in tokens {
            let st = stem_hungarian(tok);
            if let Some(docs) = self.stem_postings.get(&st) {
                if chapter.is_some() || docs.len() <= 600 {
                    for &d in docs {
                        let doc_id = d as usize;
                        if self.matches_chapter(doc_id, chapter) {
                            *counts.entry(doc_id).or_insert(0.0) += 1.5;
                        }
                    }
                }
            }
            if tok.len() >= 3 {
                let max_d = if tok.len() >= 5 { 2 } else { 1 };
                for s in self.symspell.lookup(tok, max_d).into_iter().take(6) {
                    let postings = &self.term_to_docs[s.term_id as usize];
                    if chapter.is_some() || postings.len() <= 600 {
                        for &d in postings {
                            let doc_id = d as usize;
                            if self.matches_chapter(doc_id, chapter) {
                                *counts.entry(doc_id).or_insert(0.0) += 1.2;
                            }
                        }
                    }
                }
            }
        }

        let mut list: Vec<(usize, f32)> = counts.into_iter().collect();
        list.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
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
        list.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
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
