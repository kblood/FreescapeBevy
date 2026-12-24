//! Navigation graph: how Castle Master areas connect.
//!
//! Verified against CMEDF (2026-12-24):
//! - **No id-254 connection blobs exist** in Castle Master (the mechanism
//!   exists in the parser for other Freescape games, but CM areas have none).
//! - Navigation comes from **geometric objects with COLLIDED GOTO** FCL:
//!   275 objectConnections across the game (obj id → target area/entrance).
//! - **Area-level condition blocks** live at `area_offset + c_ptr`, same
//!   `[numConds][len, bytes]+` format as the global GBCT table: 33 blocks,
//!   205 instructions in CMEDF.
//! - Entrance objects (type 0) are position markers only (objSize 9).

use crate::fcl::{parse_fcl, Condition};

/// One navigation edge derived from a geometric object's COLLIDED GOTO.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectConnection {
    /// The geometric object whose collision triggers the transition.
    pub object_id: u8,
    /// Target area id (GOTO args[0]).
    pub target_area: u8,
    /// Target entrance id (GOTO args[1]).
    pub target_entrance: u8,
}

/// Parse the area-level condition table at `area_offset + c_ptr`.
/// Same block format as the global GBCT table: [numConds u8] then
/// numConds × (len u8, FCL bytes[len]).
pub fn parse_area_conditions(db: &[u8], area_offset: usize, c_ptr: u16) -> Vec<Vec<u8>> {
    let base = area_offset + c_ptr as usize;
    if base >= db.len() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut p = base;
    let num = db[p] as usize;
    p += 1;
    for _ in 0..num {
        if p >= db.len() {
            break;
        }
        let len = db[p] as usize;
        p += 1;
        if len > 0 && p + len <= db.len() {
            out.push(db[p..p + len].to_vec());
            p += len;
        }
    }
    out
}

/// Derive the navigation graph from an area's objects: every geometric
/// object whose FCL contains a COLLIDED GOTO becomes an edge.
///
/// Mirrors parser.js `objectConnections` (first COLLIDED GOTO wins per
/// object; JS keeps only the first — we keep all COLLIDED GOTOs but the
/// engine should use the first per object, matching the JS shortcut).
pub fn object_connections(objects: &[crate::FObject]) -> Vec<ObjectConnection> {
    let mut out = Vec::new();
    for o in objects {
        // Mirror parser.js: only types 1–14 reach its `objects` array.
        // Type 0 (entrances/signs/interactive) is classified separately;
        // type 15 groups `continue` into `groups` with animation opcodes
        // (NOT parsed as FCL — parsing them as FCL hallucinates GOTOs).
        if o.obj_type == 0 || o.obj_type == 15 || o.fcl_bytes.is_empty() {
            continue;
        }
        let instrs = parse_fcl(&o.fcl_bytes);
        // First COLLIDED GOTO per object (JS: gotoTargets.find(COLLIDED)).
        if let Some(g) = instrs.iter().find(|i| {
            i.opcode == 18 && i.condition == Condition::Collided
        }) {
            out.push(ObjectConnection {
                object_id: o.id,
                target_area: g.source as u8,
                target_entrance: g.destination as u8,
            });
        }
    }
    out
}

/// Parse an id-254 connection blob into (key, target_area) pairs.
/// Kept for generality (3DCK games may use it); Castle Master has none.
/// Format: pairs of bytes (key, targetArea); odd trailing byte ignored.
pub fn parse_connection_blob(blob: &[u8]) -> Vec<(u8, u8)> {
    let mut out = Vec::new();
    let mut j = 0;
    while j + 1 < blob.len() {
        out.push((blob[j], blob[j + 1]));
        j += 2;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FObject;

    fn geo_obj(id: u8, fcl: Vec<u8>) -> FObject {
        FObject {
            obj_type: 1,
            flags: 0,
            id,
            pos_units: [0; 3],
            size_units: [0; 3],
            colors: Vec::new(),
            ordinates: Vec::new(),
            child_ids: Vec::new(),
            offset1: [0; 3],
            offset2: [0; 3],
            group_ops: Vec::new(),
            fcl_bytes: fcl,
        }
    }

    #[test]
    fn test_object_connections() {
        // COLLIDED GOTO(26, 3): flag 0x00|18 = 18, args 26, 3
        let objs = vec![
            geo_obj(4, vec![18, 26, 3]),
            geo_obj(5, vec![]),                       // no FCL
            geo_obj(6, vec![0x80 | 18, 9, 1]),        // SHOT GOTO — not COLLIDED
            geo_obj(7, vec![18, 40, 2]),              // second COLLIDED GOTO
        ];
        let conns = object_connections(&objs);
        assert_eq!(conns.len(), 2);
        assert_eq!(conns[0], ObjectConnection { object_id: 4, target_area: 26, target_entrance: 3 });
        assert_eq!(conns[1], ObjectConnection { object_id: 7, target_area: 40, target_entrance: 2 });
    }

    #[test]
    fn test_area_conditions_synthetic() {
        // DB with area at offset 0: header 15 bytes, c_ptr = 20 →
        // conditions at 35: numConds=1, len=2, bytes.
        let mut db = vec![0u8; 64];
        // c_ptr is read by the caller; here we test the function directly:
        // base = 15 + 20 = 35
        db[35] = 1; // numConds
        db[36] = 2; // len
        db[37] = 0x12; // GOTO
        db[38] = 5;    // arg
        let blocks = parse_area_conditions(&db, 15, 20);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0], vec![0x12, 5]);
    }

    #[test]
    fn test_connection_blob() {
        let blob = vec![1, 26, 2, 40, 7]; // pairs + odd trailing byte
        let pairs = parse_connection_blob(&blob);
        assert_eq!(pairs, vec![(1, 26), (2, 40)]);
    }
}