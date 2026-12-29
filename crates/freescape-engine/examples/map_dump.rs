//! Game-map dump: every area, its entrances, objects, key sites and
//! GOTO edges (exits), straight from CMEDF/CMLE.
//!
//! Run: cargo run --example map_dump
//! Writes docs/game-map.json; tools/make_game_map.py renders
//! docs/game-map.md and docs/game-map.html from it.

use freescape_data::*;
use std::collections::BTreeMap;

fn fmt_instr(i: &FclInstruction) -> String {
    format!("{}[{:?} {},{}]", i.token, i.condition, i.source, i.destination)
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data");
    let raw = std::fs::read(dir.join("CMEDF")).expect("CMEDF missing");
    let dec = rolling_xor_decrypt(&raw, 24);
    let db = parse_dos_db(&dec).expect("db parse");
    let lang_raw = std::fs::read(dir.join("CMLE")).expect("CMLE missing");
    let lang_dec = rolling_xor_decrypt(&lang_raw, 24);
    let strings = read_lang_strings(&lang_dec, 0x11, 400);

    let mut areas = Vec::new();
    for h in &db.areas {
        // ScummVM 8bitBinaryLoader.cpp (DOS): name = _messagesList[idx + 41].
        let name = strings.get(h.name_index as usize + 41).cloned().unwrap_or_default();
        let Ok(objs) = parse_area_objects(&dec, h.offset, h.object_count, h.scale) else {
            continue;
        };
        let mut by_type: BTreeMap<String, usize> = BTreeMap::new();
        let mut entrances_local = Vec::new();
        let mut sensors = Vec::new();
        let mut groups = Vec::new();
        let mut keys = Vec::new();
        let mut edges_out = Vec::new();
        let mut fcl_objects = 0usize;
        for o in &objs {
            *by_type.entry(o.obj_type.to_string()).or_default() += 1;
            if o.obj_type == 0 {
                entrances_local.push(serde_json::json!({
                    "id": o.id, "pos": o.pos_units, "rot": o.size_units,
                }));
            }
            if o.obj_type == 2 {
                sensors.push(o.id);
            }
            if o.obj_type == 15 {
                groups.push(serde_json::json!({
                    "id": o.id, "children": o.child_ids, "ops": o.group_ops.len(),
                }));
            }
            if o.fcl_bytes.is_empty() {
                continue;
            }
            fcl_objects += 1;
            let instrs = parse_fcl(&o.fcl_bytes);
            // Key pickup: opcode 20 (SETVAR), source var 32, id 1..=10.
            // A stream may set var 32 several times (e.g. area 1 obj 55:
            // SETVAR 32,1 … 32,10 in sequence) — only the LAST write
            // survives when the stream runs, so only that key is granted.
            let mut last_key: Option<i32> = None;
            for i in &instrs {
                if i.opcode == 20 && i.source == 32 && (1..=10).contains(&i.destination) {
                    last_key = Some(i.destination);
                }
            }
            if let Some(k) = last_key {
                keys.push(serde_json::json!({"obj": o.id, "key": k}));
            }
            for (idx, i) in instrs.iter().enumerate() {
                // Navigation edge: opcode 18 (GOTO), any condition.
                if i.opcode == 18 {
                    let guarded = instrs[..idx].iter().any(|p| {
                        p.token.contains("NOTEQ") || p.token.starts_with("IF")
                    });
                    edges_out.push(serde_json::json!({
                        "obj": o.id,
                        "condition": format!("{:?}", i.condition),
                        "to": i.source,
                        "entrance": i.destination,
                        "guarded": guarded,
                        "stream": instrs.iter().map(fmt_instr).collect::<Vec<_>>().join(" "),
                    }));
                }
            }
        }
        areas.push(serde_json::json!({
            "id": h.area_id, "name": name, "scale": h.scale,
            "objects": objs.len(), "by_type": by_type,
            "entrances_local": entrances_local,
            "sensors": sensors, "groups": groups, "keys": keys,
            "edges_out": edges_out, "fcl_objects": fcl_objects,
        }));
    }

    // Global (area 255) entrance pool: the entrances most GOTO targets
    // point at live here, not in the target area's local object list.
    let mut global_entrances = Vec::new();
    if let Some(g) = db.areas.iter().find(|a| a.area_id == 255) {
        if let Ok(pool) = parse_area_objects(&dec, g.offset, g.object_count, g.scale) {
            for o in pool.iter().filter(|o| o.obj_type == 0) {
                global_entrances.push(serde_json::json!({
                    "id": o.id, "pos": o.pos_units, "rot": o.size_units,
                }));
            }
        }
    }

    let out = serde_json::json!({
        "start_area": db.start_area,
        "start_entrance": db.start_entrance,
        "areas": areas,
        "global_entrances": global_entrances,
    });
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/game-map.json");
    std::fs::write(&path, serde_json::to_string_pretty(&out).unwrap()).unwrap();
    println!("wrote {} ({} areas)", path.display(), areas.len());
}
