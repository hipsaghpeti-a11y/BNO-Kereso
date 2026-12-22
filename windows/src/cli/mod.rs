pub mod benchmark;

use crate::engine::SearchEngine;
use crate::models::{AlgorithmKind, SearchOptions};
use std::io::{self, Write};

pub fn run_interactive_cli(engine: &SearchEngine, initial_algo: AlgorithmKind) {
    println!("============================================================");
    println!(" BNO-10 Intelligens Kereső (Interaktív CLI)");
    println!(
        " {} diagnózis | {} szótári szó | indexelés: {} ms",
        engine.record_count(),
        engine.vocab_size(),
        engine.build_time_ms()
    );
    println!(" Parancsok: /algo <nev> | /algos | /quit");
    println!("============================================================");

    let mut algo = initial_algo;
    let stdin = io::stdin();
    let mut line = String::new();

    loop {
        print!("\n[{}]> ", algo.short_id());
        let _ = io::stdout().flush();
        line.clear();
        if stdin.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "/quit" || trimmed == "/exit" {
            break;
        }
        if trimmed == "/algos" {
            for a in AlgorithmKind::ALL {
                println!("  {:14} - {}", a.short_id(), a.display_name());
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("/algo ") {
            if let Some(parsed) = AlgorithmKind::from_str_loose(rest) {
                algo = parsed;
                println!("Aktív algoritmus: {}", algo.display_name());
            } else {
                println!("Ismeretlen algoritmus: '{}'. Használd a /algos parancsot.", rest);
            }
            continue;
        }

        let resp = engine.search(
            trimmed,
            &SearchOptions {
                algorithm: algo,
                limit: 10,
                chapter_filter: None,
            },
        );

        println!(
            "--- {} találat | {} µs ({:.3} ms) | {} jelölt ---",
            resp.hits.len(),
            resp.elapsed_us,
            resp.elapsed_us as f64 / 1000.0,
            resp.candidates_evaluated
        );
        if !resp.corrections.is_empty() {
            let cs: Vec<String> = resp
                .corrections
                .iter()
                .map(|(a, b)| format!("{} -> {}", a, b))
                .collect();
            println!("Javított elírás: {}", cs.join(", "));
        }
        for (idx, h) in resp.hits.iter().enumerate() {
            println!(
                "{:2}. [{}] {} (pont: {:.1})",
                idx + 1,
                h.record.display_code,
                h.record.official_name,
                h.score
            );
            if !h.record.latin_name.is_empty() {
                println!("    Latin: {}", h.record.latin_name);
            }
        }
    }
}
