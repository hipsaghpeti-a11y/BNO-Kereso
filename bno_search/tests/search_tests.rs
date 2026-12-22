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
}
