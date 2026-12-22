use crate::models::BnoRecord;
use crate::text::normalize_code;
use rustc_hash::FxHashMap;

/// BNO kód, prefix és hierarchikus 3-jegyű fallback index.
///
/// Kezeli:
/// - Pontos kód (`"K3590"`, `"K35.90"`, `"k 35.90"`) -> $O(1)$
/// - Prefix kód (`"K35"`, `"K35.0"`) -> az összes alá tartozó BNO-10 kód
/// - **Hierarchikus WHO ICD-10 fallback**: ha egy nemzetközi/régebbi kód (pl. `"K35.8"`)
///   nem szerepel a magyar NEAK törzsben, automatikusan visszaesik a 3-jegyű `K35` csoportra!
pub struct ExactCodeIndex {
    /// normalizált 5-jegyű kód (pl. `"k3590"`) -> `doc_id`
    exact_map: FxHashMap<String, usize>,
    /// 3-jegyű kódcsoport (pl. `"k35"`) -> `doc_id`-k listája
    code3_map: FxHashMap<String, Vec<usize>>,
    /// Minden rekord normalizált kódja
    norm_codes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeMatchKind {
    Exact,
    Prefix,
    HierarchicalFallback,
}

impl ExactCodeIndex {
    pub fn build(records: &[BnoRecord]) -> Self {
        let mut exact_map = FxHashMap::default();
        let mut code3_map: FxHashMap<String, Vec<usize>> = FxHashMap::default();
        let mut norm_codes = Vec::with_capacity(records.len());

        for (idx, r) in records.iter().enumerate() {
            let c = normalize_code(&r.code);
            let c3 = normalize_code(&r.code3);
            exact_map.insert(c.clone(), idx);
            code3_map.entry(c3).or_default().push(idx);
            norm_codes.push(c);
        }

        Self {
            exact_map,
            code3_map,
            norm_codes,
        }
    }

    /// Keresés BNO kódra. Visszaadja a `(doc_id, score, CodeMatchKind)` hármasokat.
    pub fn search(&self, raw_query: &str, limit: usize) -> Vec<(usize, f32, CodeMatchKind)> {
        let q = normalize_code(raw_query);
        if q.len() < 2 {
            return Vec::new();
        }

        let mut results: Vec<(usize, f32, CodeMatchKind)> = Vec::new();

        // 1. Pontos egyezés (O(1))
        if let Some(&doc_id) = self.exact_map.get(&q) {
            results.push((doc_id, 1.0, CodeMatchKind::Exact));
        }

        // 2. Prefix egyezés (pl. "k35" vagy "k359")
        if q.len() >= 3 {
            let c3 = &q[..3];
            if let Some(group) = self.code3_map.get(c3) {
                for &doc_id in group {
                    if results.iter().any(|&(id, _, _)| id == doc_id) {
                        continue;
                    }
                    if self.norm_codes[doc_id].starts_with(&q) {
                        let is_primary = self.norm_codes[doc_id].ends_with("90")
                            || self.norm_codes[doc_id].ends_with("h0");
                        let score = if is_primary { 0.92 } else { 0.90 };
                        results.push((doc_id, score, CodeMatchKind::Prefix));
                    }
                }

                // 3. Hierarchikus fallback (pl. "K35.8" -> nincs pontos/prefix a magyar törzsben,
                // de a K35 csoport létezik!)
                if results.is_empty() && q.len() >= 4 {
                    for &doc_id in group {
                        // A .90 ("k.m.n.") és H0 (nem-bontott NEAK fődiagnózis) prioritást kap fallback esetén
                        let is_primary = self.norm_codes[doc_id].ends_with("90")
                            || self.norm_codes[doc_id].ends_with("h0");
                        let score = if is_primary { 0.78 } else { 0.72 };
                        results.push((doc_id, score, CodeMatchKind::HierarchicalFallback));
                    }
                }
            }
        } else {
            // 2 karakteres prefix (pl. "k3")
            for (idx, code) in self.norm_codes.iter().enumerate() {
                if code.starts_with(&q) {
                    results.push((idx, 0.80, CodeMatchKind::Prefix));
                    if results.len() >= limit {
                        break;
                    }
                }
            }
        }

        results.sort_by(|a, b| b.1.total_cmp(&a.1));
        results.truncate(limit);
        results
    }
}
