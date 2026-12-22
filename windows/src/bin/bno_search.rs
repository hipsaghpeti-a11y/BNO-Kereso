use bno_search::cli::{benchmark::run_benchmark, run_interactive_cli};
use bno_search::dataset::{load_records, DatasetSource};
use bno_search::engine::SearchEngine;
use bno_search::models::{AlgorithmKind, SearchOptions};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser)]
#[command(
    name = "bno_search",
    version,
    about = "Nagy sebességű, maximálisan hibatűrő magyar BNO-10 keresőmotor (Rust)"
)]
struct Cli {
    /// Opcionális külső bno_dataset.json fájl elérési útja
    #[arg(long, global = true)]
    data: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Natív Windows asztali GUI indítása
    Gui,
    /// 100% offline beépített Web UI és REST API indítása
    Web {
        #[arg(long, default_value_t = 8080)]
        port: u16,
    },
    /// Interaktív parancssori kereső
    Cli {
        #[arg(long, default_value = "ensemble")]
        algo: String,
    },
    /// Sebesség- (µs) és pontossági (Recall@K, MRR) benchmark mind a 12 algoritmuson
    Bench {
        #[arg(long, default_value_t = 10)]
        rounds: usize,
    },
    /// Egyszeri keresés parancssorból
    Query {
        text: String,
        #[arg(long, default_value = "ensemble")]
        algo: String,
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
}

fn load_engine(data: Option<PathBuf>) -> Arc<SearchEngine> {
    let (records, source) = load_records(data.as_deref()).unwrap_or_else(|e| {
        eprintln!("Adatbetöltési hiba: {}", e);
        std::process::exit(1);
    });
    match source {
        DatasetSource::ExternalFile(p) => eprintln!("Adatforrás: külső fájl ({})", p),
        DatasetSource::EmbeddedCompressed => {
            eprintln!("Adatforrás: beágyazott tömörített BNO-10 törzs")
        }
    }
    Arc::new(SearchEngine::build(records))
}

fn main() {
    let cli = Cli::parse();

    match cli.command.unwrap_or(Commands::Cli {
        algo: "ensemble".to_string(),
    }) {
        Commands::Gui => {
            if let Err(e) = bno_search::gui::run_gui(cli.data) {
                eprintln!("GUI hiba: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Web { port } => {
            let engine = load_engine(cli.data);
            let rt = tokio::runtime::Runtime::new().expect("Tokio runtime hiba");
            if let Err(e) = rt.block_on(bno_search::web::run_web_server(engine, port)) {
                eprintln!("Webszerver hiba: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Cli { algo } => {
            let engine = load_engine(cli.data);
            let kind =
                AlgorithmKind::from_str_loose(&algo).unwrap_or(AlgorithmKind::HybridEnsemble);
            run_interactive_cli(&engine, kind);
        }
        Commands::Bench { rounds } => {
            let engine = load_engine(cli.data);
            run_benchmark(&engine, rounds.max(1));
        }
        Commands::Query { text, algo, limit } => {
            let engine = load_engine(cli.data);
            let kind =
                AlgorithmKind::from_str_loose(&algo).unwrap_or(AlgorithmKind::HybridEnsemble);
            let resp = engine.search(
                &text,
                &SearchOptions {
                    algorithm: kind,
                    limit,
                    chapter_filter: None,
                },
            );
            println!(
                "Találatok: {} | {} µs ({:.3} ms) | algoritmus: {}",
                resp.hits.len(),
                resp.elapsed_us,
                resp.elapsed_us as f64 / 1000.0,
                kind.display_name()
            );
            for (i, h) in resp.hits.iter().enumerate() {
                println!(
                    "{:2}. [{}] {} ({:.1} pt)",
                    i + 1,
                    h.record.display_code,
                    h.record.official_name,
                    h.score
                );
            }
        }
    }
}
