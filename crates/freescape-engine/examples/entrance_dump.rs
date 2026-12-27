// Dump a global (area 255) entrance's raw bytes + converted spawn for a
// target area, to debug start/GOTO poses.
use freescape_data::*;

fn main() {
    let dir = std::path::Path::new("tests/data");
    let raw = std::fs::read(dir.join("CMEDF")).unwrap();
    let dec = rolling_xor_decrypt(&raw, 24);
    let db = parse_dos_db(&dec).unwrap();
    println!("start_area={} start_entrance={}", db.start_area, db.start_entrance);
    let g = db.areas.iter().find(|a| a.area_id == 255).unwrap();
    let pool = parse_area_objects(&dec, g.offset, g.object_count, g.scale).unwrap();
    // Local objects of the start area (entrances can live there too).
    let target = db.areas.iter().find(|a| a.area_id == db.start_area).unwrap();
    println!("start area scale={}", target.scale);
    let local = parse_area_objects(&dec, target.offset, target.object_count, target.scale).unwrap();
    for o in &local {
        if o.obj_type == 0 {
            println!("LOCAL entrance id={} pos_units={:?} size_units(rot)={:?}", o.id, o.pos_units, o.size_units);
        }
    }
    for o in &pool {
        if o.obj_type == 0 && o.id == db.start_entrance {
            println!("GLOBAL entrance id={} pos={:?} rot={:?}", o.id, o.pos_units, o.size_units);
        }
    }
}
