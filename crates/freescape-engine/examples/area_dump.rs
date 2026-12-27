use freescape_data::*;
fn main() {
    let raw = std::fs::read("tests/data/CMEDF").unwrap();
    let dec = rolling_xor_decrypt(&raw, 24);
    let db = parse_dos_db(&dec).unwrap();
    let area_id: u8 = std::env::args().nth(1).unwrap().parse().unwrap();
    let area = db.areas.iter().find(|a| a.area_id == area_id).unwrap();
    let objs = parse_area_objects(&dec, area.offset, area.object_count, area.scale).unwrap();
    println!("area {} scale={} n={}", area_id, area.scale, objs.len());
    for o in &objs {
        println!("id={} type={} flags={:#04x} pos={:?} size={:?} colors={:?}", o.id, o.obj_type, o.flags, o.pos_units, o.size_units, o.colors);
    }
}
