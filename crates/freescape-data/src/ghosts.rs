//! Castle Master ghost/sensor mechanic — data side (JS vr-ghosts.js
//! `addGhosts`; ScummVM CastleEngine::addGhosts).
//!
//! Sensors are type-2 objects. Sensor ids 125/126/127 each cause specific
//! ghost groups (from global area 255) to be imported into the area, along
//! with any of their child objects that are not already present. ScummVM's
//! addObjectFromArea duplicates the object outright (area.cpp:588-607); our
//! render merge dedupes by id, so importing into the LOCAL object list is
//! safe even when a child is already merged.

use crate::objects::FObject;

/// Sensor id → ghost group ids (JS vr-ghosts.js SENSOR_GHOST_MAP).
pub const SENSOR_GHOST_MAP: &[(u8, &[u8])] = &[
    (125, &[195, 212]),
    (126, &[191]),
    (127, &[182]),
];

/// True when the object list carries a sensor whose id maps to ghost groups.
pub fn has_mapped_sensor(objects: &[FObject]) -> bool {
    objects.iter().any(|o| {
        o.obj_type == 2
            && SENSOR_GHOST_MAP.iter().any(|(sid, _)| *sid == o.id)
    })
}

/// Import the ghost groups the area's sensors want from the global pool
/// (area 255's parsed objects). Mutates `objects` (the area's local list);
/// call BEFORE colliders/shot-targets/merge are computed so imported
/// children take part in everything.
pub fn import_ghost_groups(objects: &mut Vec<FObject>, pool: &[FObject]) {
    let mut wanted: Vec<u8> = Vec::new();
    for o in objects.iter().filter(|o| o.obj_type == 2) {
        for &(sid, gids) in SENSOR_GHOST_MAP {
            if sid == o.id {
                for &g in gids {
                    if !wanted.contains(&g) {
                        wanted.push(g);
                    }
                }
            }
        }
    }
    for gid in wanted {
        // The group itself (skip when the area already has it).
        if objects.iter().any(|o| o.obj_type == 15 && o.id == gid) {
            continue;
        }
        let Some(g) = pool.iter().find(|o| o.obj_type == 15 && o.id == gid) else {
            continue;
        };
        let kids = g.child_ids.clone();
        objects.push(g.clone());
        // Any missing children.
        for cid in kids {
            if objects.iter().any(|o| o.id == cid) {
                continue;
            }
            if let Some(c) = pool.iter().find(|o| o.id == cid) {
                objects.push(c.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse_area_objects, rolling_xor_decrypt};

    /// Real-data check: area 62 carries sensor 125 → after import it owns
    /// groups 195 + 212 and their children (192, 194, 193, 141, 186).
    #[test]
    fn import_ghosts_area_62() {
        let dec = rolling_xor_decrypt(
            &std::fs::read("../../tests/data/CMEDF").expect("CMEDF"),
            24,
        );
        let db = crate::dos_db::parse_dos_db(&dec).expect("db");
        let g255 = db.areas.iter().find(|a| a.area_id == 255).expect("area 255");
        let pool =
            parse_area_objects(&dec, g255.offset, g255.object_count, g255.scale)
                .expect("pool");
        let a62 = db.areas.iter().find(|a| a.area_id == 62).expect("area 62");
        let mut objects =
            parse_area_objects(&dec, a62.offset, a62.object_count, a62.scale)
                .expect("objects");
        assert!(has_mapped_sensor(&objects), "area 62 should carry sensor 125");
        import_ghost_groups(&mut objects, &pool);
        for gid in [195u8, 212] {
            assert!(
                objects.iter().any(|o| o.obj_type == 15 && o.id == gid),
                "group {gid} missing after import"
            );
        }
        for cid in [192u8, 194, 193, 141, 186] {
            assert!(
                objects.iter().any(|o| o.id == cid),
                "child {cid} missing after import"
            );
        }
        // Idempotent: a second import adds nothing.
        let n = objects.len();
        import_ghost_groups(&mut objects, &pool);
        assert_eq!(objects.len(), n);
    }
}