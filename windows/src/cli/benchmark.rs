use crate::engine::SearchEngine;
use crate::models::{AlgorithmKind, SearchOptions};
use std::time::Instant;

struct BenchCase {
    query: &'static str,
    expected_code3_prefixes: &'static [&'static str],
    category: &'static str,
}

/// Valós magyar NEAK BNO-10 tesztkészlet (elírások, transzpozíciók, QWERTZ, fonetika,
/// ragozás, ékezetmentes, összetett szó, WHO kód fallback).
const BENCH_CASES: &[BenchCase] = &[
    BenchCase { query: "vakbélgyúlladás", expected_code3_prefixes: &["K35"], category: "elírás" },
    BenchCase { query: "apendicitisz", expected_code3_prefixes: &["K35"], category: "fonetika" },
    BenchCase { query: "Appendicitis acuta", expected_code3_prefixes: &["K35"], category: "latin" },
    BenchCase { query: "vakbégl", expected_code3_prefixes: &["K35", "C18", "D12"], category: "transzpozíció" },
    BenchCase { query: "vakbélgyulladásban", expected_code3_prefixes: &["K35"], category: "ragozás" },
    BenchCase { query: "szivroham", expected_code3_prefixes: &["I21"], category: "ékezetmentes" },
    BenchCase { query: "syivroham", expected_code3_prefixes: &["I21"], category: "QWERTZ z/y" },
    BenchCase { query: "szívinfarkus", expected_code3_prefixes: &["I21"], category: "elírás" },
    BenchCase { query: "szívinfarktusban", expected_code3_prefixes: &["I21"], category: "ragozás" },
    BenchCase { query: "cukorbetegség", expected_code3_prefixes: &["E10", "E11", "E14"], category: "szinonima" },
    BenchCase { query: "cukorbetegsegre", expected_code3_prefixes: &["E10", "E11", "E14"], category: "ragozás" },
    BenchCase { query: "diabtesz", expected_code3_prefixes: &["E10", "E11", "E14"], category: "transzpozíció" },
    BenchCase { query: "magas vérnyomás", expected_code3_prefixes: &["I10"], category: "szinonima" },
    BenchCase { query: "magas vernyomas", expected_code3_prefixes: &["I10"], category: "ékezetmentes" },
    BenchCase { query: "hipertonia", expected_code3_prefixes: &["I10"], category: "fonetika" },
    BenchCase { query: "vesegörcs", expected_code3_prefixes: &["N23", "N20"], category: "szinonima" },
    BenchCase { query: "vesegörccsel", expected_code3_prefixes: &["N23", "N20"], category: "hasonulás" },
    BenchCase { query: "tüdőgyulladás", expected_code3_prefixes: &["J18", "J12", "J15"], category: "pontos" },
    BenchCase { query: "tudogyuladas", expected_code3_prefixes: &["J18", "J12", "J15"], category: "elírás" },
    BenchCase { query: "pneumonia", expected_code3_prefixes: &["J18", "J12", "J15"], category: "latin" },
    BenchCase { query: "K35.90", expected_code3_prefixes: &["K35"], category: "pontos kód" },
    BenchCase { query: "k3590", expected_code3_prefixes: &["K35"], category: "kód norm" },
    BenchCase { query: "K 35", expected_code3_prefixes: &["K35"], category: "kód prefix" },
    BenchCase { query: "K35.8", expected_code3_prefixes: &["K35"], category: "WHO fallback" },
    BenchCase { query: "I2190", expected_code3_prefixes: &["I21"], category: "pontos kód" },
    BenchCase { query: "herpesz", expected_code3_prefixes: &["B00"], category: "szinonima" },
    BenchCase { query: "ajakherpesz", expected_code3_prefixes: &["B00"], category: "szinonima" },
    BenchCase { query: "kolera", expected_code3_prefixes: &["A00"], category: "desc3" },
    BenchCase { query: "cholera", expected_code3_prefixes: &["A00"], category: "latin" },
    BenchCase { query: "agyvérzés", expected_code3_prefixes: &["I61", "I60", "I64"], category: "szinonima" },
    BenchCase { query: "agyverzes", expected_code3_prefixes: &["I61", "I60", "I64"], category: "ékezetmentes" },
    BenchCase { query: "infleunza", expected_code3_prefixes: &["J10", "J11", "J09"], category: "transzpozíció" },
];

pub fn run_benchmark(engine: &SearchEngine, rounds: usize) {
    println!("==========================================================================================");
    println!(
        " BNO-10 Rust Benchmark ({} rekord, {} szótári szó, index: {} ms, {} teszt × {} kör)",
        engine.record_count(),
        engine.vocab_size(),
        engine.build_time_ms(),
        BENCH_CASES.len(),
        rounds
    );
    println!("==========================================================================================");
    println!(
        "{:<34} | {:>7} | {:>7} | {:>7} | {:>7} | {:>7} | {:>5}",
        "Algoritmus", "Átl µs", "p50 µs", "p95 µs", "Rec@1", "Rec@5", "MRR"
    );
    println!("{}", "-".repeat(90));

    for &algo in AlgorithmKind::ALL {
        let mut latencies_us = Vec::with_capacity(BENCH_CASES.len() * rounds);
        let mut r1 = 0usize;
        let mut r5 = 0usize;
        let mut rr_sum = 0.0f64;

        for round in 0..rounds {
            for case in BENCH_CASES {
                let t0 = Instant::now();
                let resp = engine.search(
                    case.query,
                    &SearchOptions {
                        algorithm: algo,
                        limit: 10,
                        chapter_filter: None,
                    },
                );
                latencies_us.push(t0.elapsed().as_micros() as u64);

                if round == 0 {
                    let first_rank = resp.hits.iter().position(|h| {
                        case.expected_code3_prefixes
                            .iter()
                            .any(|&p| h.record.code3.eq_ignore_ascii_case(p))
                    });
                    if let Some(rank) = first_rank {
                        if rank == 0 {
                            r1 += 1;
                        }
                        if rank < 5 {
                            r5 += 1;
                        }
                        rr_sum += 1.0 / (rank as f64 + 1.0);
                    }
                }
            }
        }

        latencies_us.sort_unstable();
        let n = latencies_us.len().max(1);
        let avg = latencies_us.iter().sum::<u64>() as f64 / n as f64;
        let p50 = latencies_us[n / 2];
        let p95 = latencies_us[(n * 95) / 100];

        let total = BENCH_CASES.len() as f64;
        println!(
            "{:<34} | {:>7.0} | {:>7} | {:>7} | {:>6.1}% | {:>6.1}% | {:>5.3}",
            algo.display_name(),
            avg,
            p50,
            p95,
            (r1 as f64 / total) * 100.0,
            (r5 as f64 / total) * 100.0,
            rr_sum / total
        );
    }
    println!("==========================================================================================");

    // Részletes Hybrid Ensemble hibaelemzés (ha van nem-Top1 találat)
    println!("\nHybrid Ensemble részletes esetellenőrzés:");
    for case in BENCH_CASES {
        let resp = engine.search(
            case.query,
            &SearchOptions {
                algorithm: AlgorithmKind::HybridEnsemble,
                limit: 5,
                chapter_filter: None,
            },
        );
        let top = resp
            .hits
            .first()
            .map(|h| format!("{} ({})", h.record.display_code, h.record.official_name))
            .unwrap_or_else(|| "NINCS TALÁLAT".into());
        let ok = resp.hits.iter().take(5).any(|h| {
            case.expected_code3_prefixes
                .iter()
                .any(|&p| h.record.code3.eq_ignore_ascii_case(p))
        });
        println!(
            "  [{}] {:<20} ({:<13}) -> {:>4} µs | Top1: {}",
            if ok { "OK" } else { "!!" },
            case.query,
            case.category,
            resp.elapsed_us,
            top
        );
    }
}
