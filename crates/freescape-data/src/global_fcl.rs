//! Global FCL condition table (GBCT) — the Castle Master DOS game's
//! interactive logic. Verified 2026-12-24: per-area type-0 entrance objects
//! in CMEDF all have objSize 9 (no inline FCL); navigation lives in the
//! id-254 connection blobs, and the FCL lives here.
//!
//! Layout (mirrors parser.js + ScummVM executeLocalGlobalConditions):
//! - GBCT: u16 LE at DB offset 0x48 → offset of the table
//! - At GBCT: numConds (u8), then numConds × (len u8, FCL bytes[len])

/// Parse the global condition table. Returns one raw FCL byte block per
/// condition. Empty vec if GBCT is 0 or out of bounds.
pub fn parse_global_conditions(db: &[u8]) -> Vec<Vec<u8>> {
    if db.len() < 0x4A {
        return Vec::new();
    }
    let gbct = u16::from_le_bytes([db[0x48], db[0x49]]) as usize;
    if gbct == 0 || gbct >= db.len() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut gp = gbct;
    let num = db[gp] as usize;
    gp += 1;
    for _ in 0..num {
        if gp >= db.len() {
            break;
        }
        let len = db[gp] as usize;
        gp += 1;
        if len > 0 && gp + len <= db.len() {
            out.push(db[gp..gp + len].to_vec());
            gp += len;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_global_conditions_synthetic() {
        // Build a tiny DB: header padding to 0x4A, GBCT at 0x48 = 0x50,
        // table at 0x50: numConds=2, then (len=3, bytes) × 2.
        let mut db = vec![0u8; 0x60];
        db[0x48] = 0x50;
        db[0x49] = 0x00;
        db[0x50] = 2; // numConds
        db[0x51] = 3; // len
        db[0x52..0x55].copy_from_slice(&[0x00, 0x12, 0x05]); // NOP, GOTO 5...
        db[0x55] = 2; // len
        db[0x56..0x58].copy_from_slice(&[0x81, 0x0A]); // shot|ADDVAR energy 10

        let blocks = parse_global_conditions(&db);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0], vec![0x00, 0x12, 0x05]);
        assert_eq!(blocks[1], vec![0x81, 0x0A]);
    }

    #[test]
    fn test_gbct_zero() {
        let db = vec![0u8; 0x60];
        assert!(parse_global_conditions(&db).is_empty());
    }

    #[test]
    fn test_gbct_out_of_bounds() {
        let mut db = vec![0u8; 0x60];
        db[0x48] = 0xFF;
        db[0x49] = 0x01; // 0x1FF > len
        assert!(parse_global_conditions(&db).is_empty());
    }
}