use serde::{Deserialize, Serialize};

/// Egyetlen hivatalos magyar BNO-10 rekord (NEAK BNOTORZS2022 + kiegészítések).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BnoRecord {
    pub code: String,
    pub display_code: String,
    pub code3: String,
    pub official_name: String,
    #[serde(default)]
    pub chapter: String,
    #[serde(default)]
    pub block: String,
    #[serde(default)]
    pub desc3: String,
    #[serde(default)]
    pub latin_name: String,
    #[serde(default)]
    pub synonyms: Vec<String>,
    #[serde(default)]
    pub search_text: String,
}

/// Választható keresőalgoritmusok.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlgorithmKind {
    /// 12. Hibrid RRF + kalibrált fúzió (alapértelmezett, leghibatűrőbb)
    HybridEnsemble,
    /// 1. BNO kód, prefix és 3-jegyű hierarchikus fallback
    ExactCode,
    /// 2. Prefix-korlátozott SymSpell (D <= 2)
    SymSpell,
    /// 3. True Damerau-Levenshtein (valódi transzpozícióval)
    DamerauLevenshtein,
    /// 4. Magyar QWERTZ billentyűzet-tudatos súlyozott távolság
    QwertzWeighted,
    /// 5. Jaro-Winkler prefix-súlyozott hasonlóság
    JaroWinkler,
    /// 6. Burkhard-Keller metrikus fa (szigorú Levenshtein metrika)
    BkTree,
    /// 7. Trigram & Bigram invertált index (Sørensen-Dice / Jaccard)
    NGram,
    /// 8. Mező-súlyozott Okapi BM25F
    Bm25f,
    /// 9. Myers Bit-Parallel fuzzy substring (Bitap)
    BitapFuzzy,
    /// 10. Magyar–Latin fonetikai motor
    Phonetic,
    /// 11. Magyar ragozás- és hasonuláskezelő stemmer + rövidítés-feloldó
    HungarianStem,
}

impl AlgorithmKind {
    pub const ALL: &'static [AlgorithmKind] = &[
        AlgorithmKind::HybridEnsemble,
        AlgorithmKind::ExactCode,
        AlgorithmKind::SymSpell,
        AlgorithmKind::DamerauLevenshtein,
        AlgorithmKind::QwertzWeighted,
        AlgorithmKind::JaroWinkler,
        AlgorithmKind::BkTree,
        AlgorithmKind::NGram,
        AlgorithmKind::Bm25f,
        AlgorithmKind::BitapFuzzy,
        AlgorithmKind::Phonetic,
        AlgorithmKind::HungarianStem,
    ];

    pub fn display_name(&self) -> &'static str {
        match self {
            AlgorithmKind::HybridEnsemble => "Hybrid Ensemble (RRF + Összes)",
            AlgorithmKind::ExactCode => "BNO Kód & Hierarchikus Fallback",
            AlgorithmKind::SymSpell => "SymSpell (D≤2 Elírásjavító)",
            AlgorithmKind::DamerauLevenshtein => "True Damerau-Levenshtein",
            AlgorithmKind::QwertzWeighted => "Magyar QWERTZ Billentyűzet-távolság",
            AlgorithmKind::JaroWinkler => "Jaro-Winkler (Prefix Metrika)",
            AlgorithmKind::BkTree => "BK-Tree (Levenshtein Metrikus Fa)",
            AlgorithmKind::NGram => "N-Gram (Trigram + Bigram Dice/Jaccard)",
            AlgorithmKind::Bm25f => "Okapi BM25F (Mező-súlyozott)",
            AlgorithmKind::BitapFuzzy => "Myers Bitap (Bit-Parallel Substring)",
            AlgorithmKind::Phonetic => "Magyar–Latin Fonetikus Motor",
            AlgorithmKind::HungarianStem => "Magyar Stemmer & Rövidítés-feloldó",
        }
    }

    pub fn short_id(&self) -> &'static str {
        match self {
            AlgorithmKind::HybridEnsemble => "ensemble",
            AlgorithmKind::ExactCode => "code",
            AlgorithmKind::SymSpell => "symspell",
            AlgorithmKind::DamerauLevenshtein => "damerau",
            AlgorithmKind::QwertzWeighted => "qwertz",
            AlgorithmKind::JaroWinkler => "jaro_winkler",
            AlgorithmKind::BkTree => "bk_tree",
            AlgorithmKind::NGram => "ngram",
            AlgorithmKind::Bm25f => "bm25f",
            AlgorithmKind::BitapFuzzy => "bitap",
            AlgorithmKind::Phonetic => "phonetic",
            AlgorithmKind::HungarianStem => "stem",
        }
    }

    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "ensemble" | "hybrid" | "hybrid_ensemble" | "all" => Some(Self::HybridEnsemble),
            "code" | "exact" | "exact_code" => Some(Self::ExactCode),
            "symspell" => Some(Self::SymSpell),
            "damerau" | "damerau_levenshtein" => Some(Self::DamerauLevenshtein),
            "qwertz" | "qwertz_weighted" | "keyboard" => Some(Self::QwertzWeighted),
            "jw" | "jaro" | "jaro_winkler" => Some(Self::JaroWinkler),
            "bk" | "bktree" | "bk_tree" => Some(Self::BkTree),
            "ngram" | "trigram" | "n_gram" => Some(Self::NGram),
            "bm25" | "bm25f" => Some(Self::Bm25f),
            "bitap" | "bitap_fuzzy" | "myers" => Some(Self::BitapFuzzy),
            "phonetic" | "fonetika" => Some(Self::Phonetic),
            "stem" | "stemmer" | "hungarian_stem" => Some(Self::HungarianStem),
            _ => None,
        }
    }
}

/// Keresési paraméterek.
#[derive(Debug, Clone)]
pub struct SearchOptions {
    pub algorithm: AlgorithmKind,
    pub limit: usize,
    pub chapter_filter: Option<String>,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            algorithm: AlgorithmKind::HybridEnsemble,
            limit: 30,
            chapter_filter: None,
        }
    }
}

/// Részletes indoklás egy-egy al-algoritmus hozzájárulásáról.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchReason {
    pub signal: String,
    pub detail: String,
    pub contribution: f32,
}

/// Egy találati elem a pontszámmal és magyarázattal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub doc_id: usize,
    pub record: BnoRecord,
    pub score: f32,
    pub reasons: Vec<MatchReason>,
}

/// A keresőmotor teljes válasza metrikákkal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResponse {
    pub query: String,
    pub normalized_query: String,
    pub algorithm: AlgorithmKind,
    pub elapsed_us: u64,
    pub candidates_evaluated: usize,
    pub corrections: Vec<(String, String)>,
    pub hits: Vec<SearchHit>,
}
