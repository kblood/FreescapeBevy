//! Golden tests: object-level parse vs the JS export data
//! (`C:\Modding\CastleMaster\export_new\area_N.json`, 104 areas, 2125 objects).
//!
//! The golden file `tests/golden_objects.json` was generated from the export
//! with a small Python script (see GOAL.md). It maps ScummVM type names to
//! raw type bytes.

use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

/// Locate the workspace root (the folder containing `tests/`) by walking up
/// from CARGO_MANIFEST_DIR until the asset files are found.
fn workspace_root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut dir = manifest.parent();
    while let Some(d) = dir {
        if d.join("tests/golden_objects.json").exists()
            && d.join("tests/data/CMEDF").exists()
        {
            return d.to_path_buf();
        }
        dir = d.parent();
    }
    panic!("could not locate workspace root with tests/ assets from {:?}", manifest);
}

#[derive(serde::Deserialize)]
struct GoldenObject {
    id: u32,
    #[serde(rename = "type")]
    type_idx: u32,
    origin: [f64; 3],
    size: [f64; 3],
}

#[derive(serde::Deserialize)]
struct GoldenArea {
    area_id: u32,
    scale: u32,
    objects: Vec<GoldenObject>,
}

#[test]
fn test_objects_golden() -> Result<()> {
    let root = workspace_root();

    // Load golden.
    let golden_text = fs::read_to_string(root.join("tests/golden_objects.json"))
        .context("golden_objects.json missing")?;
    let golden: Vec<GoldenArea> = serde_json::from_str(&golden_text)?;

    // Load + decrypt + parse the DB.
    let raw = fs::read(root.join("tests/data/CMEDF"))?;
    let dec = freescape_data::rolling_xor_decrypt(&raw, 24);
    let db = freescape_data::parse_dos_db(&dec).map_err(|e| anyhow::anyhow!(e))?;

    // The export files are ordered by filename, not by DB offset order.
    // Match golden areas to DB areas by area_id.
    let db_by_id: std::collections::HashMap<u8, &freescape_data::AreaHeader> =
        db.areas.iter().map(|a| (a.area_id, a)).collect();

    let mut total_checked = 0usize;
    let mut area_mismatches = 0usize;

    for g_area in golden.iter() {
        let db_area = match db_by_id.get(&(g_area.area_id as u8)) {
            Some(a) => a,
            None => {
                eprintln!("area id {} in golden but not in DB", g_area.area_id);
                area_mismatches += 1;
                continue;
            }
        };

        let objs = freescape_data::parse_area_objects(
            &dec,
            db_area.offset,
            db_area.object_count,
            db_area.scale,
        )
        .map_err(|e| anyhow::anyhow!("area {}: {}", db_area.area_id, e))?;

        // The export only includes drawable/interactive objects; the raw parse
        // includes everything. Compare what the export kept: match by (id, type)
        // and check world origin/size.
        let scale = db_area.scale;
        let mut obj_by_id: std::collections::HashMap<u8, &freescape_data::FObject> =
            objs.iter().map(|o| (o.id, o)).collect();

        for g in &g_area.objects {
            match obj_by_id.get(&(g.id as u8)) {
                None => {
                    eprintln!(
                        "area {}: golden object id={} type={} NOT FOUND in raw parse",
                        db_area.area_id, g.id, g.type_idx
                    );
                    area_mismatches += 1;
                }
                Some(r) => {
                    if r.obj_type as u32 != g.type_idx {
                        eprintln!(
                            "area {}: id={} type mismatch: golden {} vs rust {} ({})",
                            db_area.area_id, g.id, g.type_idx, r.obj_type, r.type_name()
                        );
                        area_mismatches += 1;
                        continue;
                    }
                    // World coords: raw unit * 32 / max(1, scale).
                    for axis in 0..3 {
                        let expect = g.origin[axis];
                        let got = freescape_data::world_coord(r.pos_units[axis], scale);
                        if (got - expect).abs() > 0.5 {
                            eprintln!(
                                "area {}: id={} origin axis {} mismatch: golden {} vs rust {}",
                                db_area.area_id, g.id, axis, expect, got
                            );
                            area_mismatches += 1;
                        }
                        let expect_s = g.size[axis];
                        let got_s = freescape_data::world_coord(r.size_units[axis], scale);
                        if (got_s - expect_s).abs() > 0.5 {
                            eprintln!(
                                "area {}: id={} size axis {} mismatch: golden {} vs rust {}",
                                db_area.area_id, g.id, axis, expect_s, got_s
                            );
                            area_mismatches += 1;
                        }
                    }
                    total_checked += 1;
                }
            }
        }
    }

    println!(
        "✓ objects golden: {} objects checked across {} areas, {} mismatches",
        total_checked,
        golden.len(),
        area_mismatches
    );
    assert_eq!(area_mismatches, 0, "object golden mismatches (see stderr)");
    Ok(())
}