//! Bot M1 diagnostic: group children and collider geometry for an area.
//! Run: cargo run --example bot_diag -- <area> [id...]
//! Defaults to area 2 and ids 27 28 41 43 (the wedge / plan edges).

use freescape_data::*;

fn aabb(o: &FObject, scale: u8) -> ([f32; 3], [f32; 3]) {
    let w = |r: u8| world_coord(r, scale) as f32 / 32.0;
    let mn = [w(o.pos_units[0]), w(o.pos_units[1]), w(o.pos_units[2])];
    let mx = [
        mn[0] + w(o.size_units[0]),
        mn[1] + w(o.size_units[1]),
        mn[2] + w(o.size_units[2]),
    ];
    // World-Z flip (engine coords).
    ([mn[0], mn[1], -mx[2]], [mx[0], mx[1], -mn[2]])
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let area_id: u8 = args.first().map(|s| s.parse().unwrap()).unwrap_or(2);
    let want: Vec<u8> = args[1..]
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect::<Vec<_>>();
    let want = if want.is_empty() { vec![27, 28, 41, 43] } else { want };

    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data");
    let raw = std::fs::read(dir.join("CMEDF")).expect("CMEDF missing");
    let dec = rolling_xor_decrypt(&raw, 24);
    let db = parse_dos_db(&dec).expect("db parse");
    let area = db.areas.iter().find(|a| a.area_id == area_id).expect("area");
    let mut objects = parse_area_objects(&dec, area.offset, area.object_count, area.scale).unwrap();
    // Ghost import, parity with area_data().
    if has_mapped_sensor(&objects) {
        if let Some(g) = db.areas.iter().find(|a| a.area_id == 255) {
            if let Ok(pool) = parse_area_objects(&dec, g.offset, g.object_count, g.scale) {
                import_ghost_groups(&mut objects, &pool);
            }
        }
    }
    let sids = global_structure_ids(&objects);
    let render_objects = match db.areas.iter().find(|a| a.area_id == 255) {
        Some(g) => match parse_area_objects(&dec, g.offset, g.object_count, g.scale) {
            Ok(pool) => merge_global_objects(&objects, &pool, &sids),
            Err(_) => objects.clone(),
        },
        None => objects.clone(),
    };
    println!(
        "area {} scale={} objects={} render_objects={}",
        area_id,
        area.scale,
        objects.len(),
        render_objects.len()
    );

    // Groups and their resolved children.
    for g in objects.iter().filter(|o| o.obj_type == 15) {
        let kids: Vec<u8> = g
            .child_ids
            .iter()
            .filter_map(|cid| render_objects.iter().find(|o| o.id == *cid).map(|o| o.id))
            .collect();
        println!(
            "group id={} child_ids={:?} resolved={:?} offset1={:?} offset2={:?} group_ops={} fcl={}B",
            g.id,
            g.child_ids,
            kids,
            g.offset1,
            g.offset2,
            g.group_ops.len(),
            g.fcl_bytes.len()
        );
        for &ki in &kids {
            if let Some(k) = render_objects.iter().find(|o| o.id == ki) {
                let (mn, mx) = aabb(k, area.scale);
                println!(
                    "  child id={} type={} flags={:#04x} pos={:?} size={:?} ordinates={} aabb mn={:?} mx={:?}",
                    k.id, k.obj_type, k.flags, k.pos_units, k.size_units, k.ordinates.len(), mn, mx
                );
            }
        }
    }

    for id in &want {
        if let Some(o) = objects.iter().find(|o| o.id == *id) {
            let (mn, mx) = aabb(o, area.scale);
            let ops: Vec<&str> = parse_fcl(&o.fcl_bytes)
                .iter()
                .map(|i| i.token)
                .collect();
            println!(
                "obj {} type={} flags={:#04x} pos={:?} size={:?} ordinates={} aabb mn={:?} mx={:?} fcl_ops={:?}",
                o.id, o.obj_type, o.flags, o.pos_units, o.size_units, o.ordinates.len(), mn, mx, ops
            );
        } else if let Some(o) = render_objects.iter().find(|o| o.id == *id) {
            let (mn, mx) = aabb(o, area.scale);
            println!(
                "obj {} (render-only/ghost) type={} flags={:#04x} pos={:?} size={:?} aabb mn={:?} mx={:?}",
                o.id, o.obj_type, o.flags, o.pos_units, o.size_units, mn, mx
            );
        } else {
            println!("obj {} not found", id);
        }
    }
}
