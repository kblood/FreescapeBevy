//! 8-bit binary image decoder (turn 18, P1 border presentation).
//!
//! Port of ScummVM `loaders/8bitImage.cpp` (load8bitBinImage / Row /
//! RowIteration / execute8bitBinImageCommand). Castle Master DOS ships its
//! border, title and option screens as RLE-packed 4-bit planes in CME.DAT
//! / CMLE.DAT; EGA render mode decodes four bit-planes per row (bit = 1,2,4,8
//! OR-ed into a zeroed CLUT8 surface) giving a 16-colour index image.

/// EGA default palette, 16 entries, from ScummVM games/palettes.cpp.
pub const EGA_PALETTE: [[u8; 3]; 16] = [
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0xaa],
    [0x00, 0xaa, 0x00],
    [0x00, 0xaa, 0xaa],
    [0xaa, 0x00, 0x00],
    [0xaa, 0x00, 0xaa],
    [0xaa, 0x55, 0x00],
    [0xaa, 0xaa, 0xaa],
    [0x55, 0x55, 0x55],
    [0x55, 0x55, 0xff],
    [0x55, 0xff, 0x55],
    [0x55, 0xff, 0xff],
    [0xff, 0x55, 0x55],
    [0xff, 0x55, 0xff],
    [0xff, 0xff, 0x55],
    [0xff, 0xff, 0xff],
];

/// Freescape screen size the border/title images are decoded at.
pub const SCREEN_W: usize = 320;
pub const SCREEN_H: usize = 200;

/// One RLE command; returns how many pixels were emitted.
fn exec_command(
    data: &[u8],
    pos: &mut usize,
    out: &mut [u8],
    row: usize,
    column: usize,
    bit: u8,
) -> Option<usize> {
    let u = *data.get(*pos)?;
    *pos += 1;
    // ScummVM: code >= 0x80 -> run of ONE pixel byte repeated `count` times
    // (count = 257 - code); else `count = code + 1` separate pixel bytes.
    let (count, single) = if u >= 0x80 {
        (257 - (u as i32), true)
    } else {
        ((u as i32) + 1, false)
    };
    let mut col = column;
    for i in 0..count {
        let pixel = *data.get(*pos)?;
        *pos += 1;
        for k in 0..8 {
            let x = col + k as usize;
            if x >= out.len() / SCREEN_H {
                break;
            }
            if (pixel & (0x80 >> k)) > 0 {
                out[row * (out.len() / SCREEN_H) + x] |= bit;
            }
        }
        if single {
            break;
        }
        col += 8;
    }
    Some(8 * count as usize)
}

/// Decode one row: four bit-planes (EGA), RLE commands per plane.
fn decode_row(data: &[u8], pos: &mut usize, out: &mut [u8], row: usize) -> Option<()> {
    let mut bit = 1u8;
    for _ in 0..4 {
        let mut pixels = 0usize;
        while pixels < SCREEN_W {
            let n = exec_command(data, pos, out, row, pixels, bit)?;
            pixels += n;
        }
        bit <<= 1;
    }
    Some(())
}

/// Decode a full 320x200 8-bit binary image at `offset` into 16-colour
/// indices. Mirrors ScummVM: a BE uint16 image size follows the offset, then
/// `SCREEN_H` RLE rows; the decoder must land exactly on size end.
pub fn decode_8bit_bin_image(data: &[u8], offset: usize) -> Option<Vec<u8>> {
    let mut pos = offset;
    let _image_size = u16::from_be_bytes([*data.get(pos)?, *data.get(pos + 1)?]) as usize;
    pos += 2;
    let mut out = vec![0u8; SCREEN_W * SCREEN_H];
    for row in 0..SCREEN_H {
        decode_row(data, &mut pos, &mut out, row)?;
    }
    if pos - offset - 2 != _image_size {
        return None; // size mismatch: not a well-formed image
    }
    Some(out)
}

/// Castle Master DOS border: CME.DAT at offset 0, EGA palette.
pub fn decode_castle_border(cme_dat: &[u8]) -> Option<Vec<u8>> {
    decode_8bit_bin_image(cme_dat, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rle_round_trip_small() {
        // Hand-built single-row stream: 4 EGA planes, each tiled to >= 320 px.
        let mut d = Vec::new();
        let payload_start = 2;
        d.push(0x00); // size hi (patched below)
        d.push(0x00); // size lo (patched below)
        // plane bit=1: run count 2 (same pixel at col 0 and col 8) + multi 40
        d.push(0xff);
        d.push(0b10000000);
        d.push(0x27); // multi count 40
        d.push(0b10000000);
        for _ in 0..39 {
            d.push(0);
        }
        // plane bit=2: multi 128, first two pixels carry the bit
        d.push(0x7f);
        d.push(0b01000000);
        d.push(0b00000001);
        for _ in 0..126 {
            d.push(0);
        }
        // plane bit=4
        d.push(0x7f);
        d.push(0b00100000);
        for _ in 0..127 {
            d.push(0);
        }
        // plane bit=8
        d.push(0x7f);
        d.push(0b00010000);
        for _ in 0..127 {
            d.push(0);
        }
        let payload = d.len() - payload_start;
        d[0] = (payload >> 8) as u8;
        d[1] = (payload & 0xff) as u8;
        let img = decode_8bit_bin_image(&d, 0).expect("decode");
        assert_eq!(img[0], 1); // plane bit=1 (run)
        assert_eq!(img[1], 2); // plane bit=2 (multi)
        assert_eq!(img[2], 4); // plane bit=4
        assert_eq!(img[3], 8); // plane bit=8
        assert_eq!(img[7], 2);
        assert_eq!(img[8], 1); // run repeats the same pixel at col 8
    }

    #[test]
    fn castle_border_decodes_when_data_present() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let path = root.join("tests/data/CME.DAT");
        if !path.exists() {
            eprintln!("CME.DAT not fetched (run tools/fetch-cm-data.sh); skipping");
            return;
        }
        let data = std::fs::read(&path).unwrap();
        let img = decode_castle_border(&data).expect("border decode");
        let nonzero = img.iter().filter(|&&p| p != 0).count();
        assert!(nonzero > 1000, "border should have ink, got {}", nonzero);
    }
}