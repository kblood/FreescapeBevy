//! Castle Master DOS database parser.
//!
//! Format reference:
//! - Rolling-XOR decrypt (seed starts at 24, incrementing; bytes 0–1 untouched)
//! - Header: numberOfAreas (u8), dbSize (u16 LE), startArea (u8), startEntrance (u8)
//! - EGA colour map: 15 entries × 4 bytes starting at offset 0x0A
//! - Area index: at offset 0xC8, numberOfAreas × u16 LE offsets into the DB
//! - Area header at each offset: flags, objectCount, areaId, cPtr (u16 LE),
//!   scale, usualBg, underFireBg, paper, ink, nameIndex, extraColors[4]

use serde::{Deserialize, Serialize};

/// Rolling-XOR decrypt used by Castle Master (DOS).
/// Seed starts at `seed_start` (default 24), increments each byte.
/// Bytes at indices 0 and 1 are NOT XORed.
pub fn rolling_xor_decrypt(data: &[u8], seed_start: u8) -> Vec<u8> {
    let mut out = vec![0u8; data.len()];
    let mut seed = seed_start;
    for (i, &b) in data.iter().enumerate() {
        out[i] = if i > 1 { b ^ seed } else { b };
        seed = seed.wrapping_add(1);
    }
    out
}

/// A single area header from the DOS database.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AreaHeader {
    /// Offset in the decrypted DB where this area's header starts.
    pub offset: usize,
    /// Area flags (low nibble = sky, high nibble = ground; 0 → 255 for ground).
    pub flags: u8,
    /// Number of objects in this area.
    pub object_count: u8,
    /// Area ID (used for name resolution and connections).
    pub area_id: u8,
    /// Pointer to the object data (u16 LE at offset+4 in header).
    pub c_ptr: u16,
    /// Scale factor.
    pub scale: u8,
    /// Usual background colour.
    pub usual_bg: u8,
    /// Background colour when under fire.
    pub under_fire_bg: u8,
    /// Paper colour.
    pub paper: u8,
    /// Ink colour.
    pub ink: u8,
    /// Index into the language strings for the area name.
    pub name_index: u8,
    /// Extra colours (4 bytes, typically used for area-specific palettes).
    pub extra_colors: [u8; 4],
}

impl AreaHeader {
    /// Sky colour from flags (low nibble).
    pub fn sky_color(&self) -> u8 {
        self.flags & 0x0F
    }

    /// Ground colour from flags (high nibble); 0 maps to 255 (ScummVM behaviour).
    pub fn ground_color(&self) -> u8 {
        let g = (self.flags >> 4) & 0x0F;
        if g == 0 { 255 } else { g }
    }
}

/// Parsed Castle Master DOS database.
#[derive(Debug, Clone)]
pub struct CastleDb {
    /// Number of areas.
    pub number_of_areas: u8,
    /// Starting area ID.
    pub start_area: u8,
    /// Starting entrance index.
    pub start_entrance: u8,
    /// EGA colour map (15 entries × 4 bytes), or empty if not present.
    pub color_map: Vec<[u8; 4]>,
    /// Area headers in order of the index table at 0xC8.
    pub areas: Vec<AreaHeader>,
}

/// Parse a Castle Master DOS database from raw bytes.
/// The bytes are expected to be already decrypted (rolling XOR with seed 24).
pub fn parse_dos_db(data: &[u8]) -> Result<CastleDb, String> {
    if data.len() < 0xC8 {
        return Err("CMEDF too small".into());
    }

    let number_of_areas = data[0];
    // dbSize at 1..3 is unused for parsing.
    let start_area = data[3];
    let start_entrance = data[4];

    // EGA colour map at 0x0A: 15 entries × 4 bytes.
    let mut color_map = Vec::new();
    if data.len() >= 0x0A + 15 * 4 {
        for i in 0..15 {
            let base = 0x0A + i * 4;
            color_map.push([
                data[base],
                data[base + 1],
                data[base + 2],
                data[base + 3],
            ]);
        }
    }

    // Area index at 0xC8: numberOfAreas × u16 LE.
    let mut offsets = Vec::with_capacity(number_of_areas as usize);
    let mut pos = 0xC8;
    for _ in 0..number_of_areas {
        if pos + 2 > data.len() {
            break;
        }
        let off = u16::from_le_bytes([data[pos], data[pos + 1]]) as usize;
        offsets.push(off);
        pos += 2;
    }

    // Parse each area header.
    let mut areas = Vec::new();
    for &off in &offsets {
        if off == 0 || off + 12 > data.len() {
            continue;
        }
        let mut p = off;
        let flags = data[p]; p += 1;
        let object_count = data[p]; p += 1;
        let area_id = data[p]; p += 1;
        let c_ptr = u16::from_le_bytes([data[p], data[p + 1]]); p += 2;
        let scale = data[p]; p += 1;
        let usual_bg = data[p]; p += 1;
        let under_fire_bg = data[p]; p += 1;
        let paper = data[p]; p += 1;
        let ink = data[p]; p += 1;
        let name_index = data[p]; p += 1;
        let extra_colors = [data[p], data[p + 1], data[p + 2], data[p + 3]];

        areas.push(AreaHeader {
            offset: off,
            flags,
            object_count,
            area_id,
            c_ptr,
            scale,
            usual_bg,
            under_fire_bg,
            paper,
            ink,
            name_index,
            extra_colors,
        });
    }

    Ok(CastleDb {
        number_of_areas,
        start_area,
        start_entrance,
        color_map,
        areas,
    })
}

/// Map an EGA colour index (0..15) using the colour map from the DB header.
/// Mirrors `mapEGAColor` in the JS parser and ScummVM's implementation.
pub fn map_ega_color(color_map: &[[u8; 4]], idx: u8) -> u8 {
    if idx == 0 {
        return 0;
    }
    if color_map.is_empty() {
        return idx & 0x0F;
    }
    let e = &color_map[((idx - 1) & 0x0F) as usize];
    let mut color = 0u8;
    let mut acc = 1u8;
    for &be in e {
        if be == 0xFF {
            color += acc;
        }
        acc <<= 1;
    }
    color & 0x0F
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rolling_xor_decrypt() {
        // First two bytes are untouched.
        let data = vec![0x41, 0x42, 0x43, 0x44];
        let dec = rolling_xor_decrypt(&data, 24);
        assert_eq!(dec[0], 0x41);
        assert_eq!(dec[1], 0x42);
        // Seed is incremented at EVERY iteration (including i=0,1 where no XOR
        // happens), so byte 2 XORs with 26 and byte 3 with 27:
        // Byte 0: 0x41 (untouched)
        // Byte 1: 0x42 (untouched)
        // Byte 2: 0x43 ^ 26 = 0x59
        // Byte 3: 0x44 ^ 27 = 0x5F
        assert_eq!(dec[2], 0x59);
        assert_eq!(dec[3], 0x5F);
    }

    #[test]
    fn test_parse_empty_db() {
        // Minimal DB with 0 areas.
        let mut data = vec![0u8; 0xC8 + 4]; // enough for header + index
        data[0] = 0; // numberOfAreas = 0
        let db = parse_dos_db(&data).unwrap();
        assert_eq!(db.number_of_areas, 0);
        assert_eq!(db.areas.len(), 0);
    }

    #[test]
    fn test_area_header_colors() {
        let hdr = AreaHeader {
            offset: 0,
            flags: 0x31, // sky=1, ground=3
            object_count: 0,
            area_id: 0,
            c_ptr: 0,
            scale: 1,
            usual_bg: 0,
            under_fire_bg: 0,
            paper: 0,
            ink: 0,
            name_index: 0,
            extra_colors: [0; 4],
        };
        assert_eq!(hdr.sky_color(), 1);
        assert_eq!(hdr.ground_color(), 3);

        let hdr2 = AreaHeader {
            flags: 0x05, // sky=5, ground=0 → 255
            ..hdr.clone()
        };
        assert_eq!(hdr2.ground_color(), 255);
    }
}