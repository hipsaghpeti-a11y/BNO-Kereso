#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

fn main() {
    let explicit_data = std::env::args().nth(1).map(PathBuf::from);
    if let Err(e) = bno_search::gui::run_gui(explicit_data) {
        eprintln!("Hiba: {}", e);
        std::process::exit(1);
    }
}
