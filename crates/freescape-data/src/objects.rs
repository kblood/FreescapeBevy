//! Object-level parse of Castle Master areas.
//!
//! Mirrors `parseCastleDosDB` in
//! `C:\Modding\CastleMaster\web-release\castlemaster-vr\parser.js` and the
//! ScummVM `ObjectType` enum in `freescape/objects/object.h`:
//!
//! ```text
//! 0 Entrance   1 Cube      2 Sensor    3 Rectangle
//! 4 EastPyr   5 WestPyr   6 UpPyr     7 DownPyr
//! 8 NorthPyr  9 SouthPyr 10 Line     11 Triangle
//! 12 Quad     13 Pentagon 14 Hexagon 15 Group
//! ```
//!
//! Object header (9 bytes): flagsAndType, pos[3], size[3], id, objSize.
//! `remaining = objSize - 9` bytes follow, interpreted per type:
//! - type 15 (Group): child ids in pos, offset1 in size, offset2 + anim ops after
//! - type 0 (Entrance): special ids 254 (connections) / 255 (global structures),
//!   otherwise FCL condition bytes
//! - geometry types: packed face colours, ordinates, then FCL bytes

/// ScummVM `ObjectType` names (index = raw type byte).
pub const TYPE_NAMES: [&str; 16] = [
    "Entrance", "Cube", "Sensor", "Rectangle",
    "EastPyramid", "WestPyramid", "UpPyramid", "DownPyramid",
    "NorthPyramid", "SouthPyramid", "Line", "Triangle",
    "Quadrilateral", "Pentagon", "Hexagon", "Group",
];

/// A parsed Freescape object. Positions/sizes are kept as raw file units;
/// world coordinates are `unit * raw` with `unit = 32 / max(1, area.scale)`
/// (see `world_coord`).
#[derive(Debug, Clone)]
pub struct FObject {
    /// Raw type byte 0..=15.
    pub obj_type: u8,
    /// Raw flags bits 5-7: 0x20 destroyed, 0x40 runtime-invisible,
    /// 0x80 initially invisible (the only one that survives load).
    pub flags: u8,
    /// Object id within the area.
    pub id: u8,
    /// Raw position units (file bytes).
    pub pos_units: [u8; 3],
    /// Raw size units (file bytes).
    pub size_units: [u8; 3],
    /// Packed face colours (2 per byte, low nibble first); empty if type has none.
    pub colors: Vec<u8>,
    /// Raw ordinate bytes (pyramid apex / polygon vertices); empty if none.
    pub ordinates: Vec<u8>,
    /// Group child ids (type 15 only).
    pub child_ids: Vec<u8>,
    /// Group offset1 (signed, from size units).
    pub offset1: [i8; 3],
    /// Group offset2 (signed, from next 3 bytes).
    pub offset2: [i8; 3],
    /// Animation operations (type 15 only) — parser.js type-15 branch:
    /// 0x80/0xFF = rewind, 0x01 = condition (len + FCL bytes),
    /// anything else = move (opcode + 3 position bytes).
    pub group_ops: Vec<GroupOp>,
    /// Trailing FCL condition bytes (raw; parsed by the FCL VM in milestone 2).
    pub fcl_bytes: Vec<u8>,
}

/// One animation step of a type-15 group (parser.js `operations` entry).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupOp {
    pub opcode: u8,
    /// Move target position (raw units; zero for rewind/condition ops).
    pub position: [u8; 3],
    /// FCL condition bytes for opcode 0x01 ops (empty otherwise).
    pub condition: Vec<u8>,
}

impl FObject {
    /// Type name per the ScummVM enum.
    pub fn type_name(&self) -> &'static str {
        TYPE_NAMES.get(self.obj_type as usize).copied().unwrap_or("?")
    }

    /// True if this object was initially invisible in the file (bit 0x80).
    pub fn initially_invisible(&self) -> bool {
        self.flags & 0x80 != 0
    }
}

/// World coordinate from a raw unit: `raw * 32 / max(1, scale)` (f64, as in
/// the JS reference).
pub fn world_coord(raw: u8, scale: u8) -> f64 {
    let unit = 32.0 / (scale.max(1) as f64);
    raw as f64 * unit
}

/// Number of colours for an object type (ScummVM numberOfColoursForObjectOfType).
fn num_colours_for_type(t: u8) -> usize {
    match t {
        1 | 4..=9 => 6,             // cube, pyramids/wedges
        3 | 10..=14 => 2,           // rectangle, line, polygons
        _ => 0,                     // entrance(0), sensor(2), group(15)
    }
}

/// Number of ordinate bytes for an object type (ScummVM numberOfOrdinatesForType).
fn num_ordinates_for_type(t: u8) -> usize {
    match t {
        4..=9 => 4,                       // pyramids
        10..=14 => 3 * (2 + (t - 10) as usize), // line..hexagon
        _ => 0,
    }
}

/// Signed conversion matching the JS reference (`v > 127 ? v - 255 : v`).
/// NOTE: this is NOT two's-complement i8 (128 maps to -127, not -128); the
/// JS/ScummVM group code uses this exact quirk, so we keep it for parity.
fn js_signed(v: u8) -> i8 {
    if v > 127 { (v as i16 - 255) as i8 } else { v as i8 }
}

/// Parse all objects of one area. `db` is the decrypted database,
/// `area_offset` the area header offset, `object_count` the header's count,
/// `scale` the area scale.
pub fn parse_area_objects(
    db: &[u8],
    area_offset: usize,
    object_count: u8,
    scale: u8,
) -> Result<Vec<FObject>, String> {
    // Area header is 15 bytes: flags, objCount, areaId, cPtr(2), scale,
    // 4 colours, nameIndex, 4 extra colours.
    let hdr_end = area_offset
        .checked_add(15)
        .ok_or("area header overflows database")?;
    if hdr_end > db.len() {
        return Err("area header beyond end of database".into());
    }
    let mut ap = hdr_end;
    let mut objects = Vec::new();

    for _ in 0..object_count {
        if ap + 9 > db.len() {
            break;
        }
        let raw_flags_and_type = db[ap]; ap += 1;
        let obj_type = raw_flags_and_type & 0x1F;
        let flags = raw_flags_and_type & 0xE0;
        let pos_units = [db[ap], db[ap + 1], db[ap + 2]]; ap += 3;
        let size_units = [db[ap], db[ap + 1], db[ap + 2]]; ap += 3;
        let id = db[ap]; ap += 1;
        let obj_size = db[ap]; ap += 1;

        let mut remaining = (obj_size as i32 - 9).max(0) as usize;
        if ap + remaining > db.len() {
            remaining = db.len() - ap;
        }

        let mut obj = FObject {
            obj_type,
            flags,
            id,
            pos_units,
            size_units,
            colors: Vec::new(),
            ordinates: Vec::new(),
            child_ids: Vec::new(),
            offset1: [0; 3],
            offset2: [0; 3],
            group_ops: Vec::new(),
            fcl_bytes: Vec::new(),
        };

        if obj_type == 15 {
            // Group: children from pos units (skip 0 and 0xFF).
            obj.child_ids = pos_units
                .iter()
                .copied()
                .filter(|v| *v != 0 && *v != 0xFF)
                .collect();
            obj.offset1 = size_units.map(js_signed);
            // offset2: next 3 bytes if present.
            if remaining >= 3 {
                obj.offset2 = [
                    js_signed(db[ap]),
                    js_signed(db[ap + 1]),
                    js_signed(db[ap + 2]),
                ];
                ap += 3;
                remaining -= 3;
            }
            // Remaining bytes: animation operations (parser.js type-15
            // branch). NOT FCL — every FCL consumer gates on type 0/15,
            // and parsing these as FCL would hallucinate instructions.
            while remaining > 0 {
                let opcode = db[ap];
                ap += 1;
                remaining -= 1;
                if opcode == 0x80 || opcode == 0xFF {
                    obj.group_ops.push(GroupOp {
                        opcode,
                        position: [0, 0, 0],
                        condition: Vec::new(),
                    });
                } else if opcode == 0x01 && remaining > 0 {
                    let len = db[ap];
                    ap += 1;
                    remaining -= 1;
                    let mut condition = Vec::new();
                    for _ in 0..len {
                        if remaining == 0 {
                            break;
                        }
                        condition.push(db[ap]);
                        ap += 1;
                        remaining -= 1;
                    }
                    obj.group_ops.push(GroupOp {
                        opcode,
                        position: [0, 0, 0],
                        condition,
                    });
                } else if remaining >= 3 {
                    let position = [db[ap], db[ap + 1], db[ap + 2]];
                    ap += 3;
                    remaining -= 3;
                    obj.group_ops.push(GroupOp {
                        opcode,
                        position,
                        condition: Vec::new(),
                    });
                } else {
                    // Incomplete trailing op: JS skips the rest.
                    ap += remaining;
                    remaining = 0;
                }
            }
            objects.push(obj);
            continue;
        }

        if obj_type == 0 {
            // Entrance/interactive: everything remaining is FCL data.
            // Special ids 254 (connection blob) and 255 (global structures)
            // are also kept raw here; classification happens with the FCL VM.
            obj.fcl_bytes = db[ap..ap + remaining].to_vec();
            ap += remaining;
            objects.push(obj);
            continue;
        }

        // Geometry types: colours then ordinates then FCL.
        let need_colors = num_colours_for_type(obj_type);
        if need_colors > 0 && remaining > 0 {
            let bytes_needed = ((need_colors + 1) / 2).min(remaining);
            for b in 0..bytes_needed {
                let v = db[ap + b];
                obj.colors.push(v & 0x0F);
                if obj.colors.len() < need_colors {
                    obj.colors.push((v >> 4) & 0x0F);
                }
            }
            // Pad with the last colour if the type needs more (ScummVM does).
            if let Some(&pad) = obj.colors.last() {
                while obj.colors.len() < need_colors {
                    obj.colors.push(pad);
                }
            }
            ap += bytes_needed;
            remaining -= bytes_needed;
        }

        let need_ord = num_ordinates_for_type(obj_type);
        if need_ord > 0 && remaining >= need_ord {
            obj.ordinates = db[ap..ap + need_ord].to_vec();
            ap += need_ord;
            remaining -= need_ord;
        }

        obj.fcl_bytes = db[ap..ap + remaining].to_vec();
        ap += remaining;
        objects.push(obj);
    }

    // Silence unused warning for scale (world_coord uses it at render time).
    let _ = scale;
    Ok(objects)
}

/// IDs CM-DOS force-imports into EVERY area from the global room (255),
/// regardless of the area's GlobalStructure list (ScummVM castle.cpp:952-959).
/// In Castle Master these five are global *entrances* (used for GOTO arrival
/// positioning), not geometry — merging them as objects is a harmless no-op
/// because none of them appear in area 255's object pool.
pub const FORCED_GLOBAL_IDS: [u8; 5] = [227, 228, 229, 242, 139];

/// Extract an area's GlobalStructure import list: the object-id bytes carried
/// by its type-0 id-255 "GlobalStructure blob" (pos + size + remaining bytes,
/// zeros dropped). Mirrors parser.js:308-313. Empty if the area has no blob.
pub fn global_structure_ids(objects: &[FObject]) -> Vec<u8> {
    objects
        .iter()
        .find(|o| o.obj_type == 0 && o.id == 255)
        .map(|o| {
            o.pos_units
                .iter()
                .chain(o.size_units.iter())
                .chain(o.fcl_bytes.iter())
                .copied()
                .filter(|v| *v != 0)
                .collect()
        })
        .unwrap_or_default()
}

/// Merge global-room objects into an area: for each id in `struct_ids` (plus
/// the forced ids), if the area does not already have an object with that id
/// and the global pool has one, append a clone. Global objects keep their raw
/// units; since area 255 has scale 1, building geometry with the target area's
/// scale matches the JS `origin * (1 / max(1, area.scale))` rescale (verified:
/// area 255 scale == 1). Mirrors vr-game.js:167-207, object half — entrance
/// merging is separate game-side GOTO-arrival work.
pub fn merge_global_objects(
    local: &[FObject],
    pool: &[FObject],
    struct_ids: &[u8],
) -> Vec<FObject> {
    let mut result = local.to_vec();
    let mut seen: std::collections::HashSet<u8> = result.iter().map(|o| o.id).collect();
    for &gid in struct_ids.iter().chain(FORCED_GLOBAL_IDS.iter()) {
        if seen.contains(&gid) {
            continue;
        }
        if let Some(g) = pool.iter().find(|o| o.id == gid) {
            result.push(g.clone());
            seen.insert(gid);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type_names() {
        assert_eq!(TYPE_NAMES[1], "Cube");
        assert_eq!(TYPE_NAMES[13], "Pentagon");
        assert_eq!(TYPE_NAMES[15], "Group");
    }

    #[test]
    fn test_js_signed_quirk() {
        assert_eq!(js_signed(127), 127);
        assert_eq!(js_signed(128), -127); // NOT -128: matches JS `v - 255`
        assert_eq!(js_signed(255), 0);
        assert_eq!(js_signed(0), 0);
    }

    #[test]
    fn test_world_coord() {
        assert_eq!(world_coord(26, 1), 832.0); // 26 * 32
        assert_eq!(world_coord(26, 2), 416.0); // 26 * 16
        assert_eq!(world_coord(26, 0), 832.0); // scale 0 → max(1)
    }

    #[test]
    fn test_colour_counts() {
        assert_eq!(num_colours_for_type(1), 6); // cube
        assert_eq!(num_colours_for_type(6), 6); // up pyramid
        assert_eq!(num_colours_for_type(3), 2); // rectangle
        assert_eq!(num_colours_for_type(10), 2); // line
        assert_eq!(num_colours_for_type(0), 0); // entrance
        assert_eq!(num_colours_for_type(15), 0); // group
    }

    fn obj(id: u8, t: u8) -> FObject {
        FObject {
            obj_type: t, flags: 0, id,
            pos_units: [0; 3], size_units: [0; 3],
            colors: vec![], ordinates: vec![], child_ids: vec![],
            offset1: [0; 3], offset2: [0; 3], group_ops: vec![], fcl_bytes: vec![],
        }
    }

    #[test]
    fn test_global_structure_ids() {
        // A type-0 id-255 blob: pos+size+remaining bytes, zeros dropped.
        let mut blob = obj(255, 0);
        blob.pos_units = [200, 201, 0];
        blob.size_units = [202, 0, 203];
        blob.fcl_bytes = vec![204, 0, 0];
        let ids = global_structure_ids(&[obj(5, 1), blob]);
        assert_eq!(ids, vec![200, 201, 202, 203, 204]);
        // No blob -> empty.
        assert!(global_structure_ids(&[obj(5, 1)]).is_empty());
    }

    #[test]
    fn test_merge_global_objects() {
        let local = vec![obj(5, 1), obj(200, 3)]; // area already has id 200
        let pool = vec![obj(200, 1), obj(201, 3), obj(227, 1)]; // 200 dup, 201 new, 227 forced
        let merged = merge_global_objects(&local, &pool, &[200, 201]);
        let ids: Vec<u8> = merged.iter().map(|o| o.id).collect();
        // 5, 200 (local), 201 (merged), 227 (forced). 200 not double-added.
        assert_eq!(ids, vec![5, 200, 201, 227]);
    }

    /// Cross-check against parser.js probe output: Group 212 (area 255
    /// GLOBAL) has children [192,141,186] and 19 animation ops.
    #[test]
    fn group_ops_global_212() {
        let dec = crate::rolling_xor_decrypt(
            &std::fs::read("../../tests/data/CMEDF").expect("CMEDF"),
            24,
        );
        let db = crate::dos_db::parse_dos_db(&dec).expect("db");
        let area = db.areas.iter().find(|a| a.area_id == 255).expect("area 255");
        let objects = parse_area_objects(
            &dec, area.offset, area.object_count, area.scale,
        ).expect("objects");
        let g = objects.iter().find(|o| o.id == 212 && o.obj_type == 15)
            .expect("group 212");
        assert_eq!(g.child_ids, vec![192, 141, 186]);
        assert_eq!(g.group_ops.len(), 19, "ops mismatch vs parser.js probe");
        // Ops must be well-formed: rewind 0x80/0xFF, condition 0x01, or move.
        for op in &g.group_ops {
            assert!(op.opcode == 0x80 || op.opcode == 0xFF || op.opcode == 0x01
                || (op.opcode != 0x01 && op.condition.is_empty()));
        }
        // fcl_bytes must stay EMPTY for type 15 — animation bytes are not FCL.
        assert!(g.fcl_bytes.is_empty());
    }
}