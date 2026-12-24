//! Golden tests for the Castle Master DOS database parser.
//! Compares Rust output against the Python prober's JSON output.

use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

#[test]
fn test_dos_db_golden() -> Result<()> {
    // Tests run with the crate dir as CWD, but the data lives in the workspace
    // root `tests/` folder.
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .find(|p| p.join("tests").join("golden_dos_db.json").exists())
        .expect("workspace root with tests/golden_dos_db.json not found");

    // Load the golden JSON from the Python prober.
    let golden_path = workspace_root.join("tests/golden_dos_db.json");
    let golden_text = fs::read_to_string(golden_path)
        .context("golden_dos_db.json not found; run the Python prober first")?;
    let golden: serde_json::Value =
        serde_json::from_str(&golden_text).context("failed to parse golden JSON")?;

    // Load and decrypt the DOS database.
    let db_path = workspace_root.join("tests/data/CMEDF");
    let raw = fs::read(db_path).context("tests/data/CMEDF not found")?;
    let decrypted = freescape_data::rolling_xor_decrypt(&raw, 24);

    // Parse the database.
    let db = freescape_data::parse_dos_db(&decrypted)
        .map_err(|e| anyhow::anyhow!("failed to parse CMEDF: {}", e))?;

    // Load language strings.
    let lang_path = workspace_root.join("tests/data/CMLE");
    let lang_raw = fs::read(lang_path).context("tests/data/CMLE not found")?;
    let lang_dec = freescape_data::rolling_xor_decrypt(&lang_raw, 24);
    let strings = freescape_data::read_lang_strings(&lang_dec, 0x11, 400);

    // Check basic counts.
    assert_eq!(
        db.number_of_areas as usize,
        golden["area_count"].as_u64().unwrap() as usize,
        "area count mismatch"
    );
    assert_eq!(db.start_area, golden["start_area"].as_u64().unwrap() as u8);
    assert_eq!(
        db.start_entrance,
        golden["start_entrance"].as_u64().unwrap() as u8
    );

    // Check each area.
    let golden_areas = golden["areas"].as_array().context("golden areas not an array")?;
    assert_eq!(
        db.areas.len(),
        golden_areas.len(),
        "area header count mismatch"
    );

    for (i, (rust_area, golden_area)) in db.areas.iter().zip(golden_areas.iter()).enumerate() {
        assert_eq!(
            rust_area.area_id,
            golden_area["id"].as_u64().unwrap() as u8,
            "area {} id mismatch",
            i
        );
        assert_eq!(
            rust_area.offset,
            golden_area["offset"].as_u64().unwrap() as usize,
            "area {} offset mismatch",
            i
        );
        assert_eq!(
            rust_area.name_index,
            golden_area["name_index"].as_u64().unwrap() as u8,
            "area {} nameIndex mismatch",
            i
        );

        // Resolve the area name and compare.
        let rust_name = freescape_data::resolve_area_name(&strings, rust_area.area_id, rust_area.name_index)
            .unwrap_or_else(|| "(no name)".to_string());
        let golden_name = golden_area["name"].as_str().unwrap_or("(no name)");
        assert_eq!(
            rust_name.trim(),
            golden_name.trim(),
            "area {} name mismatch: rust='{}' golden='{}'",
            i,
            rust_name,
            golden_name
        );
    }

    println!("✓ {} areas verified against golden", db.areas.len());
    Ok(())
}

#[test]
fn test_ega_color_map() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .find(|p| p.join("tests").join("data").join("CMEDF").exists())
        .expect("workspace root with tests/data/CMEDF not found");
    let db_path = workspace_root.join("tests/data/CMEDF");
    let raw = fs::read(db_path).unwrap();
    let dec = freescape_data::rolling_xor_decrypt(&raw, 24);
    let db = freescape_data::parse_dos_db(&dec).unwrap();

    // The colour map should have 15 entries.
    assert_eq!(db.color_map.len(), 15);

    // Map some indices and verify they're in range.
    for i in 0..=15 {
        let mapped = freescape_data::map_ega_color(&db.color_map, i);
        assert!(mapped <= 15, "mapped colour {} out of range", mapped);
    }
}