use std::fs;
use std::path::Path;

#[test]
fn gui_sources_avoid_missing_arrow_and_replacement_glyphs() {
    let gui_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("gui");
    let forbidden = ['→', '←', '↑', '↓', '\u{FFFD}', '尋'];

    for entry in fs::read_dir(&gui_dir).expect("read src/gui dir") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let content = fs::read_to_string(&path).expect("read gui source");
        for (line_no, line) in content.lines().enumerate() {
            // Skip line comments
            let code = line.split("//").next().unwrap_or("");
            for ch in forbidden {
                assert!(
                    !code.contains(ch),
                    "Unrenderable glyph U+{:04X} ('{}') found in {}:{}",
                    ch as u32,
                    ch,
                    path.display(),
                    line_no + 1
                );
            }
        }
    }
}

#[test]
fn dataset_contains_no_corrupted_cjk_or_replacement_chars() {
    let ds_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("data")
        .join("bno_dataset.json");
    let content = fs::read_to_string(&ds_path).expect("read bno_dataset.json");
    assert!(
        !content.contains('\u{FFFD}'),
        "Dataset contains replacement char U+FFFD"
    );
    assert!(
        !content.contains('尋'),
        "Dataset contains corrupted CJK char U+5C0B"
    );
    assert!(
        content.contains("gyomorrák"),
        "Dataset should contain corrected synonym 'gyomorrák'"
    );
}
