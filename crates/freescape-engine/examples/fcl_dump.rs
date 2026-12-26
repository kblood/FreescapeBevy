//! Throwaway evidence dump (turn 84): who sets bits 17/30 and who toggles
//! visibility of objects 16/19 across the whole DB (objects + global blocks).
//! Run: cargo run --example fcl_dump (from the freescape-engine crate).

use freescape_data::{
    parse_area_conditions, parse_area_objects, parse_dos_db, parse_fcl, parse_global_conditions,
    rolling_xor_decrypt,
};

fn fmt(i: &freescape_data::FclInstruction) -> String {
    format!(
        "{}[{:?} {},{}]",
        i.token, i.condition, i.source, i.destination
    )
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data");
    let raw = std::fs::read(dir.join("CMEDF")).expect("CMEDF missing");
    let dec = rolling_xor_decrypt(&raw, 24);
    let db = parse_dos_db(&dec).expect("db parse");

    // Optional: dump one object's full FCL stream (turn 86):
    //   cargo run --example fcl_dump -- stream <area> <id>
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|s| s.as_str()) == Some("stream") {
        let area: u8 = args[1].parse().unwrap();
        let id: u8 = args[2].parse().unwrap();
        for a in &db.areas {
            if a.area_id != area {
                continue;
            }
            let objs = parse_area_objects(&dec, a.offset, a.object_count, a.scale).unwrap();
            let o = objs.iter().find(|o| o.id == id).expect("object missing");
            println!(
                "area {} id {} type {} flags {:#04x} size {:?}:",
                area, id, o.obj_type, o.flags, o.size_units
            );
            for (i, ins) in parse_fcl(&o.fcl_bytes).iter().enumerate() {
                println!("  {:2} {}", i, fmt(ins));
            }
            let hex: Vec<String> = o.fcl_bytes.iter().map(|b| format!("{:02x}", b)).collect();
            println!("  raw: {}", hex.join(" "));
            return;
        }
    }

    // Stats mode (turn 87): SETVAR histogram over the whole DB, mirrors the
    // golden_fcl scan but prints instead of asserting.
    if args.first().map(|s| s.as_str()) == Some("stats") {
        use std::collections::HashMap;
        let mut pairs: HashMap<(u16, i32), usize> = Default::default();
        let mut total_setvar = 0usize;
        let mut max_var = 0u16;
        let mut max_bit = 0u16;
        let mut scan = |bytes: &Vec<u8>, object_mode: bool| {
            for i in parse_fcl(bytes) {
                let src = i.source as u16;
                match i.opcode {
                    20 => {
                        total_setvar += 1;
                        if object_mode {
                            *pairs.entry((src, i.destination)).or_default() += 1;
                        }
                    }
                    1 | 2 | 9 | 10 | 11 | 19 | 20 | 46 | 47 => max_var = max_var.max(src),
                    12 | 13 | 14 | 29 => max_bit = max_bit.max(src),
                    _ => {}
                }
            }
        };
        for a in &db.areas {
            if let Ok(objs) =
                parse_area_objects(&dec, a.offset, a.object_count, a.scale)
            {
                for o in objs.iter() {
                    scan(&o.fcl_bytes, true);
                }
            }
            for blk in parse_area_conditions(&dec, a.offset, a.c_ptr) {
                scan(&blk, false);
            }
        }
        for blk in parse_global_conditions(&dec) {
            scan(&blk, false);
        }
        let mut hist: Vec<_> = pairs.iter().collect();
        hist.sort();
        println!("total_setvar {}", total_setvar);
        println!("max_var {}", max_var);
        println!("max_bit {}", max_bit);
        for (k, v) in hist {
            println!("hist ({},{}) {}", k.0, k.1, v);
        }
        return;
    }

    // Hex/norm modes (turn 87): per-object raw FCL bytes + our parse, for
    // diffing against the JS parser (parseFCLCondition).
    if args.first().map(|s| s.as_str()) == Some("hexdump") {
        let all = args.get(1).map(|s| s.as_str()) == Some("all");
        let area: u8 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        println!("[");
        let mut first = true;
        for a in &db.areas {
            if !all && a.area_id != area {
                continue;
            }
            let objs = parse_area_objects(&dec, a.offset, a.object_count, a.scale).unwrap();
            for o in &objs {
                if o.fcl_bytes.is_empty() {
                    continue;
                }
                if !first {
                    println!(",");
                }
                first = false;
                let hex: String = o.fcl_bytes.iter().map(|b| format!("{:02x}", b)).collect();
                println!("  {{\"id\": \"a{}.{}\", \"hex\": \"{}\"}}", a.area_id, o.id, hex);
            }
            for (bi, blk) in parse_area_conditions(&dec, a.offset, a.c_ptr).iter().enumerate() {
                if blk.is_empty() {
                    continue;
                }
                if !first {
                    println!(",");
                }
                first = false;
                let hex: String = blk.iter().map(|b| format!("{:02x}", b)).collect();
                println!("  {{\"id\": \"a{}.b{}\", \"hex\": \"{}\", \"obj\": false}}", a.area_id, bi, hex);
            }
        }
        for (bi, blk) in parse_global_conditions(&dec).iter().enumerate() {
            if blk.is_empty() {
                continue;
            }
            if !first {
                println!(",");
            }
            first = false;
            let hex: String = blk.iter().map(|b| format!("{:02x}", b)).collect();
            println!("  {{\"id\": \"g{}\", \"hex\": \"{}\", \"obj\": false}}", bi, hex);
        }
        println!("]");
        return;
    }
    if args.first().map(|s| s.as_str()) == Some("norm") {
        let area: u8 = args[1].parse().unwrap();
        for a in &db.areas {
            if a.area_id != area {
                continue;
            }
            let objs = parse_area_objects(&dec, a.offset, a.object_count, a.scale).unwrap();
            for o in &objs {
                if o.fcl_bytes.is_empty() {
                    continue;
                }
                for i in parse_fcl(&o.fcl_bytes) {
                    println!(
                        "obj {}|{}|{}|{},{}",
                        o.id,
                        format!("{:?}", i.condition).to_lowercase(),
                        i.opcode,
                        i.source,
                        i.destination
                    );
                }
            }
            return;
        }
    }

    // Trace mode (turn 87): who touches area-1 object 36 (visibility/destroy)
    // or sets bit 30 anywhere? Objects + per-area condition blocks + global.
    if args.first().map(|s| s.as_str()) == Some("trace") {
        let touches36 = |i: &freescape_data::FclInstruction| -> bool {
            matches!(i.opcode, 3 | 4 | 5 | 16 | 17) && i.source as u8 == 36
                || matches!(i.opcode, 6 | 7 | 8) && i.source == 1 && i.destination as u8 == 36
        };
        let sets30 = |i: &freescape_data::FclInstruction| -> bool {
            i.opcode == 12 && i.source == 30
        };
        for a in &db.areas {
            let Ok(objs) = parse_area_objects(&dec, a.offset, a.object_count, a.scale) else {
                continue;
            };
            for o in &objs {
                if o.fcl_bytes.is_empty() {
                    continue;
                }
                for i in parse_fcl(&o.fcl_bytes) {
                    if touches36(&i) || sets30(&i) {
                        println!("obj a{} o{}: {}", a.area_id, o.id, fmt(&i));
                    }
                }
            }
            let blocks = freescape_data::parse_area_conditions(&dec, a.offset, a.c_ptr);
            for (bi, blk) in blocks.iter().enumerate() {
                for i in parse_fcl(blk) {
                    if touches36(&i) || sets30(&i) {
                        println!("cond a{} block {}: {}", a.area_id, bi, fmt(&i));
                    }
                }
                if a.area_id == 1 {
                    println!(
                        "cond a1 block {}: {}",
                        bi,
                        parse_fcl(blk).iter().map(fmt).collect::<Vec<_>>().join(" ")
                    );
                }
            }
        }
        for (bi, blk) in parse_global_conditions(&dec).iter().enumerate() {
            for i in parse_fcl(blk) {
                if touches36(&i) || sets30(&i) {
                    println!("global {}: {}", bi, fmt(&i));
                }
            }
        }
        println!("== trace done ==");
        return;
    }

    println!("== GLOBAL blocks ==");
    for (bi, blk) in parse_global_conditions(&dec).iter().enumerate() {
        println!("GLOBAL {}: {}", bi, parse_fcl(blk).iter().map(fmt).collect::<Vec<_>>().join(" "));
    }

    println!("== objects touching bits 17/30 or objs 16/19 ==");
    for a in &db.areas {
        let Ok(objs) = parse_area_objects(&dec, a.offset, a.object_count, a.scale) else {
            continue;
        };
        for o in &objs {
            if o.fcl_bytes.is_empty() {
                continue;
            }
            let hits: Vec<String> = parse_fcl(&o.fcl_bytes)
                .iter()
                .filter(|i| {
                    matches!(i.token, "SETBIT" | "CLEARBIT" | "TOGVIS" | "VIS" | "INVIS" | "INVISQ")
                        && ((i.token == "SETBIT" || i.token == "CLEARBIT")
                            && (i.source == 17 || i.source == 30 || i.destination == 17
                                || i.destination == 30)
                            || ((i.token == "TOGVIS" || i.token == "VIS" || i.token == "INVIS"
                                    || i.token == "INVISQ")
                                && (i.source == 16 || i.source == 19 || i.destination == 16
                                    || i.destination == 19)))
                })
                .map(fmt)
                .collect();
            if !hits.is_empty() {
                println!("area {} obj {}: {}", a.area_id, o.id, hits.join(" "));
            }
        }
    }
}