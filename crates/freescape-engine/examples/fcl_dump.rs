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