//! Throwaway evidence dump (turn 84): who sets bits 17/30 and who toggles
//! visibility of objects 16/19 across the whole DB (objects + global blocks).
//! Run: cargo run --example fcl_dump (from the freescape-engine crate).

use freescape_data::{
    parse_area_objects, parse_dos_db, parse_fcl, parse_global_conditions, rolling_xor_decrypt,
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