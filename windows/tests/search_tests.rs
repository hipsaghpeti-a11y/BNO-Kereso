use bno_search::dataset::load_records;
use bno_search::engine::SearchEngine;
use bno_search::models::{AlgorithmKind, SearchOptions};
use std::sync::OnceLock;

fn shared_engine() -> &'static SearchEngine {
    static ENGINE: OnceLock<SearchEngine> = OnceLock::new();
    ENGINE.get_or_init(|| {
        let (records, _) = load_records(None).expect("BNO adatállomány betöltése sikertelen");
        SearchEngine::build(records)
    })
}

fn assert_code3_in_top(query: &str, expected_prefixes: &[&str], top_n: usize) {
    let engine = shared_engine();
    let resp = engine.search(
        query,
        &SearchOptions {
            algorithm: AlgorithmKind::HybridEnsemble,
            limit: top_n,
            chapter_filter: None,
        },
    );
    let found = resp.hits.iter().take(top_n).any(|h| {
        expected_prefixes
            .iter()
            .any(|&p| h.record.code3.eq_ignore_ascii_case(p))
    });
    let got: Vec<String> = resp
        .hits
        .iter()
        .take(top_n)
        .map(|h| format!("{} ({})", h.record.display_code, h.record.official_name))
        .collect();
    assert!(
        found,
        "A '{}' lekérdezésnél várt {:?} egyik sem szerepel a Top-{}-ban! Kapott: {:?}",
        query, expected_prefixes, top_n, got
    );
}

#[test]
fn test_typos_and_phonetics() {
    assert_code3_in_top("vakbélgyúlladás", &["K35"], 3);
    assert_code3_in_top("apendicitisz", &["K35"], 3);
    assert_code3_in_top("Appendicitis acuta", &["K35"], 3);
    assert_code3_in_top("szívinfarkus", &["I21"], 5);
    assert_code3_in_top("tudogyuladas", &["J18", "J12", "J15"], 5);
}

#[test]
fn test_qwertz_and_transpositions() {
    assert_code3_in_top("syivroham", &["I21"], 5);
    assert_code3_in_top("vakbégl", &["K35", "C18", "D12"], 5);
    assert_code3_in_top("diabtesz", &["E10", "E11", "E14"], 5);
    assert_code3_in_top("infleunza", &["J10", "J11", "J09"], 5);
}

#[test]
fn test_hungarian_inflections_and_assimilations() {
    assert_code3_in_top("vesegörccsel", &["N23", "N20"], 5);
    assert_code3_in_top("vakbélgyulladásban", &["K35"], 5);
    assert_code3_in_top("szívinfarktusban", &["I21"], 5);
    assert_code3_in_top("cukorbetegségre", &["E10", "E11", "E14"], 5);
}

#[test]
fn test_exact_codes_and_who_hierarchical_fallback() {
    let engine = shared_engine();
    let exact = engine.search("K35.90", &SearchOptions::default());
    assert_eq!(exact.hits[0].record.code, "K3590");

    let compact = engine.search("k3590", &SearchOptions::default());
    assert_eq!(compact.hits[0].record.code, "K3590");

    // WHO ICD-10 kód (K35.8), ami nem létezik a magyar NEAK törzsben -> K35 csoport fallback!
    let fallback = engine.search("K35.8", &SearchOptions::default());
    assert!(!fallback.hits.is_empty());
    assert_eq!(fallback.hits[0].record.code3, "K35");
}

#[test]
fn test_all_12_algorithms_execute_cleanly() {
    let engine = shared_engine();
    for &algo in AlgorithmKind::ALL {
        let resp = engine.search(
            "vakbelgyulladas",
            &SearchOptions {
                algorithm: algo,
                limit: 10,
                chapter_filter: None,
            },
        );
        // ExactCode szöveges keresésre jogosan üres; minden más adjon találatot
        if algo != AlgorithmKind::ExactCode {
            assert!(
                !resp.hits.is_empty(),
                "Az {:?} algoritmus nem adott találatot 'vakbelgyulladas'-ra",
                algo
            );
        }
    }
}

#[test]
fn test_primary_kmn_diagnosis_ranks_first() {
    let engine = shared_engine();

    // "migrén" -> G43.90 (Migrén k.m.n.) legyen az 1. találat, ne az "Egyéb migrén" (G43.80)
    let migren = engine.search("migrén", &SearchOptions::default());
    assert_eq!(
        migren.hits[0].record.code, "G4390",
        "Várt: G4390 (Migrén k.m.n.), kapott: {} ({})",
        migren.hits[0].record.display_code, migren.hits[0].record.official_name
    );

    // "tüdőgyulladás" -> J18.90 (Tüdőgyulladás, k.m.n.) legyen az 1. találat
    let tudo = engine.search("tüdőgyulladás", &SearchOptions::default());
    assert_eq!(
        tudo.hits[0].record.code, "J1890",
        "Várt: J1890 (Tüdőgyulladás, k.m.n.), kapott: {} ({})",
        tudo.hits[0].record.display_code, tudo.hits[0].record.official_name
    );

    // "herpesz" -> B00.90 (Herpesvirus fertőzés, k.m.n.), ne B00.80 ("egyéb formái")
    let herpesz = engine.search("herpesz", &SearchOptions::default());
    assert_eq!(
        herpesz.hits[0].record.code, "B0090",
        "Várt: B0090 (Herpesvirus fertőzés, k.m.n.), kapott: {} ({})",
        herpesz.hits[0].record.display_code, herpesz.hits[0].record.official_name
    );

    // "szívroham" -> I21.90 (Heveny szívizomelhalás, k.m.n.)
    let szivroham = engine.search("szívroham", &SearchOptions::default());
    assert_eq!(
        szivroham.hits[0].record.code, "I2190",
        "Várt: I2190 (Heveny szívizomelhalás, k.m.n.), kapott: {} ({})",
        szivroham.hits[0].record.display_code, szivroham.hits[0].record.official_name
    );
}

#[test]
fn test_hungarian_neak_alphanumeric_bno_codes() {
    let engine = shared_engine();

    for q in ["I10.H0", "I10H0", "I10.H"] {
        let resp = engine.search(q, &SearchOptions::default());
        assert!(
            !resp.hits.is_empty() && resp.hits[0].record.code == "I10H0",
            "A '{}' NEAK kódra I10H0 az elvárt #1 találat, kapott: {:?}",
            q,
            resp.hits.first().map(|h| (&h.record.code, &h.record.official_name))
        );
    }

    let a15 = engine.search("A15.0A", &SearchOptions::default());
    assert!(
        !a15.hits.is_empty() && a15.hits[0].record.code == "A150A",
        "Az 'A15.0A' NEAK kódra A150A az elvárt #1 találat, kapott: {:?}",
        a15.hits.first().map(|h| (&h.record.code, &h.record.official_name))
    );
}

#[test]
fn test_abbreviation_boundary_no_szoveteles_corruption() {
    let engine = shared_engine();
    let resp = engine.search("szoveteles", &SearchOptions::default());
    assert!(
        !resp.hits.is_empty(),
        "A 'szoveteles' lekérdezésnek adnia kell találatot"
    );
    assert!(
        !resp.hits[0].record.code3.eq_ignore_ascii_case("A16"),
        "A 'szoveteles' ne korrumpált A16 tüdőgümőkór rekordokat hozzon fel! Kapott: {} ({})",
        resp.hits[0].record.display_code,
        resp.hits[0].record.official_name
    );
}

#[test]
fn test_mixed_code_and_text_query() {
    let engine = shared_engine();
    let resp = engine.search("K35 vakbél", &SearchOptions::default());
    assert!(!resp.hits.is_empty());
    assert_eq!(resp.hits[0].record.code3, "K35");
    assert!(
        !resp.corrections.iter().any(|(orig, _)| orig == "k35"),
        "A 'k35' BNO kódot ne javítsa elírásként a SymSpell: {:?}",
        resp.corrections
    );
}

#[test]
fn test_split_compound_with_typo_and_symspell_gating() {
    assert_code3_in_top("vakbél gyuladás", &["K35"], 3);
    assert_code3_in_top("infleunza", &["J10", "J11", "J09"], 1);
    assert_code3_in_top("pneumonia", &["J18", "J12", "J15"], 1);
    assert_code3_in_top("agyvérzés", &["I61", "I60", "I64"], 1);
}

#[test]
fn test_chapter_filter_prefilters_before_truncation() {
    let engine = shared_engine();
    let urogenital_chapter = engine
        .chapters()
        .iter()
        .find(|c| c.contains("XIV.") || c.to_lowercase().contains("urogenit"))
        .expect("XIV. urogenitális fejezet létezik a törzsben")
        .clone();

    let resp = engine.search(
        "gyulladás",
        &SearchOptions {
            algorithm: AlgorithmKind::HybridEnsemble,
            limit: 15,
            chapter_filter: Some(urogenital_chapter.clone()),
        },
    );
    assert!(
        resp.hits.len() >= 5,
        "A fejezetszűrt 'gyulladás' keresésnek a XIV. fejezetből bőven kell találatot adnia, kapott: {}",
        resp.hits.len()
    );
    assert!(
        resp.hits
            .iter()
            .all(|h| h.record.chapter == urogenital_chapter),
        "Minden találatnak a szűrt fejezetbe kell tartoznia"
    );
}
