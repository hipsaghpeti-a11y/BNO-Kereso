use flate2::write::GzEncoder;
use flate2::Compression;
use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let dataset_path = manifest_dir.join("..").join("data").join("bno_dataset.json");

    println!("cargo:rerun-if-changed={}", dataset_path.display());

    let raw_bytes = fs::read(&dataset_path).unwrap_or_else(|e| {
        panic!(
            "Nem sikerült beolvasni a BNO adatállományt ({}): {}",
            dataset_path.display(),
            e
        )
    });

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let gz_path = out_dir.join("bno_dataset.json.gz");

    let out_file = File::create(&gz_path).expect("Nem sikerült létrehozni a tömörített adatfájlt");
    let mut encoder = GzEncoder::new(out_file, Compression::best());
    encoder
        .write_all(&raw_bytes)
        .expect("Hiba a BNO adatállomány tömörítésekor");
    encoder.finish().expect("Hiba a gzip lezárásakor");

    #[cfg(windows)]
    {
        let icon_path = manifest_dir.join("assets").join("icon.ico");
        println!("cargo:rerun-if-changed={}", icon_path.display());
        if icon_path.exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon(icon_path.to_str().unwrap());
            let _ = res.compile();
        }
    }
}
