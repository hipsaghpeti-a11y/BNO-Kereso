use crate::models::BnoRecord;
use flate2::read::GzDecoder;
use std::fs;
use std::io::Read;
use std::path::Path;

/// A fordításkor tömörítve beágyazott BNO-10 adatállomány.
static EMBEDDED_DATASET_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bno_dataset.json.gz"));

/// Adatbetöltési forrás leírása.
#[derive(Debug, Clone)]
pub enum DatasetSource {
    ExternalFile(String),
    EmbeddedCompressed,
}

/// Betölti a BNO-10 rekordokat.
/// Prioritás:
/// 1. Explicit megadott fájlútvonal (`--data`)
/// 2. Az `.exe` melletti vagy aktuális mappában lévő `bno_dataset.json` (ha létezik)
/// 3. A binárisba gzip-pel beágyazott adatállomány (100% önálló működés)
pub fn load_records(explicit_path: Option<&Path>) -> Result<(Vec<BnoRecord>, DatasetSource), String> {
    if let Some(p) = explicit_path {
        let content = fs::read_to_string(p)
            .map_err(|e| format!("Nem sikerült olvasni a fájlt ({}): {}", p.display(), e))?;
        let records: Vec<BnoRecord> = serde_json::from_str(&content)
            .map_err(|e| format!("Hibás JSON formátum ({}): {}", p.display(), e))?;
        return Ok((records, DatasetSource::ExternalFile(p.display().to_string())));
    }

    // Külső override keresése az aktuális könyvtárban vagy az exe mellett
    let mut candidate_paths = vec![Path::new("bno_dataset.json").to_path_buf()];
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            candidate_paths.push(exe_dir.join("bno_dataset.json"));
        }
    }

    for path in candidate_paths {
        if path.is_file() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(records) = serde_json::from_str::<Vec<BnoRecord>>(&content) {
                    return Ok((
                        records,
                        DatasetSource::ExternalFile(path.display().to_string()),
                    ));
                }
            }
        }
    }

    // Alapértelmezett: beágyazott tömörített adatállomány
    let mut decoder = GzDecoder::new(EMBEDDED_DATASET_GZ);
    let mut json_str = String::with_capacity(8 * 1024 * 1024);
    decoder
        .read_to_string(&mut json_str)
        .map_err(|e| format!("Hiba a beágyazott adatállomány kibontásakor: {}", e))?;
    let records: Vec<BnoRecord> = serde_json::from_str(&json_str)
        .map_err(|e| format!("Hiba a beágyazott JSON feldolgozásakor: {}", e))?;

    Ok((records, DatasetSource::EmbeddedCompressed))
}
