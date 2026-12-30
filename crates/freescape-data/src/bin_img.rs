//! 8-bit binary image decoder (turn 18, P1 border presentation).
//!
//! Port of ScummVM `loaders/8bitImage.cpp` (load8bitBinImage / Row /
//! RowIteration / execute8bitBinImageCommand). Castle Master DOS ships its
//! border, title and option screens as RLE-packed 4-bit planes in CME.DAT
//! / CMLE.DAT; EGA render mode decodes four bit-planes per row (bit = 1,2,4,8
//! OR-ed into a zeroed CLUT8 surface) giving a 16-colour index image.

/// EGA default palette, 16 entries, from ScummVM games/palettes.cpp.
// ScummVM renders into a 16-bit (RGB565) surface; the captured BMP
// shows the 5/6-bit round-trip: r/b 0xaa->172, 0x55->82, g unchanged.
pub const EGA_PALETTE: [[u8; 3]; 16] = [
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0xac],
    [0x00, 0xaa, 0x00],
    [0x00, 0xaa, 0xac],
    [0xac, 0x00, 0x00],
    [0xac, 0x00, 0xac],
    [0xac, 0x55, 0x00],
    [0xac, 0xaa, 0xac],
    [0x52, 0x55, 0x52],
    [0x52, 0x55, 0xff],
    [0x52, 0xff, 0x52],
    [0x52, 0xff, 0xff],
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
    w: usize,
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
    // Single-command repeats ONE pixel byte `count` times; multi reads one
    // byte per iteration (ScummVM execute8bitBinImageSingle/MultiCommand).
    let first = *data.get(*pos)?;
    *pos += 1;
    let mut col = column;
    for i in 0..count {
        let pixel = if single || i == 0 {
            first
        } else {
            let b = *data.get(*pos)?;
            *pos += 1;
            b
        };
        for k in 0..8 {
            let x = col + k as usize;
            if x >= w {
                break;
            }
            if (pixel & (0x80 >> k)) > 0 {
                out[row * w + x] |= bit;
            }
        }
        col += 8;
    }
    Some(8 * count as usize)
}

/// Decode one row: four bit-planes (EGA), RLE commands per plane.
fn decode_row(data: &[u8], pos: &mut usize, out: &mut [u8], w: usize, row: usize) -> Option<()> {
    let mut bit = 1u8;
    for _plane in 0..4 {
        let mut pixels = 0usize;
        while pixels < w {
            let n = exec_command(data, pos, out, w, row, pixels, bit)?;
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
    decode_8bit_bin_image_rows(data, offset, SCREEN_H)
}

/// Same decoder with an explicit row count (unit tests decode one row).
pub fn decode_8bit_bin_image_rows(data: &[u8], offset: usize, rows: usize) -> Option<Vec<u8>> {
    decode_rows_w(data, offset, rows, SCREEN_W)
}

/// Turn 24: decoder with an explicit pixel width. The DOS Castle Master
/// mountain panorama is a 1008x18 frame at CME.DAT offset 0x1C700
/// (ScummVM `loadFrameFromPlanes(stream, 504, 18)` - 504 bytes/row = 1008
/// 4-bit px). Same RLE/4-plane semantics as the border, only the width
/// differs.
pub fn decode_rows_w(
    data: &[u8],
    offset: usize,
    rows: usize,
    w: usize,
) -> Option<Vec<u8>> {
    let mut pos = offset;
    let raw_size = u16::from_be_bytes([*data.get(pos)?, *data.get(pos + 1)?]) as usize;
    // Turn 24: the mountain-panorama frame carries a zero size field (ScummVM
    // loadFrameFromPlanes never reads one). Treat zero as "no size field".
    let has_size = raw_size != 0;
    if has_size {
        pos += 2;
    }
    let mut out = vec![0u8; w * rows];
    for row in 0..rows {
        decode_row(data, &mut pos, &mut out, w, row)?;
    }
    let consumed = pos - offset - if has_size { 2 } else { 0 };
    if has_size && consumed != raw_size {
        return None; // size mismatch: not a well-formed image
    }
    Some(out)
}

/// Turn 31 (P3): Castle Master DOS planar frames are RAW bit planes, not RLE.
/// Port of `CastleEngine::loadFrameFromPlanesInternal` (dos.cpp:83-105):
/// `rows * width_in_bytes` raw bytes; for plane p (0..4) each byte i whose
/// column offset falls in plane p's window contributes bit n to pixel
/// col = (i%wib - 126*p)*8 + (7-n) with value (colors[i]>>n)&1 << p.
/// width_in_bytes = 504 and rows = 18 give the 1008x18 mountain panorama.
pub fn decode_planar_rows(data: &[u8], offset: usize, rows: usize, wib: usize) -> Option<Vec<u8>> {
    let w = wib * 2; // widthInBytes * 8 / 4
    let need = rows * wib;
    let mut colors = vec![0u8; need];
    colors.copy_from_slice(data.get(offset..offset + need)?);
    let mut out = vec![0u8; w * rows];
    for p in 0..4u8 {
        for i in 0..need {
            let color = colors[i];
            for n in 0..8usize {
                let x = (i % wib) * 8 + (7 - n);
                if x < wib * 2 * p as usize || x >= wib * 2 * (p as usize + 1) {
                    continue;
                }
                let bit = ((color >> n) & 1) << p;
                let y = i / wib;
                let col = x % w;
                out[y * w + col] |= bit;
            }
        }
    }
    Some(out)
}

/// Title screen (CMLE.DAT offset 0): attempted 8-bit bin-image RLE
/// decode (same shape as the border). UNSOLVED: the stored stream
/// covers only ~171 of 200 rows at width 320 and decodes to noise, so
/// CMLE uses a different layout than CME.DAT. Kept as a documented
/// starting point; do not use for rendering yet.
pub fn decode_title_image(data: &[u8]) -> Option<Vec<u8>> {
    let mut pos = 0usize;
    let _raw_size = u16::from_be_bytes([*data.get(pos)?, *data.get(pos + 1)?]);
    pos += 2;
    let mut out = vec![0u8; SCREEN_W * SCREEN_H];
    for row in 0..SCREEN_H {
        if pos >= data.len() {
            break;
        }
        if decode_row(data, &mut pos, &mut out, SCREEN_W, row).is_none() {
            break;
        }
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
        let img = decode_8bit_bin_image_rows(&d, 0, 1).expect("decode");
        assert_eq!(img[0], 1); // plane bit=1: run at column 0
        assert_eq!(img[8], 1); // run repeats the same pixel at column 8
        assert_eq!(img[16], 1); // same plane: multi chains at column 16
        // Each plane starts its own command chain at column 0.
        assert_eq!(img[1], 2); // plane bit=2 multi pixel i=0 bit k=1
        assert_eq!(img[15], 2); // plane bit=2 multi pixel i=1 bit k=7
        assert_eq!(img[2], 4); // plane bit=4
        assert_eq!(img[3], 8); // plane bit=8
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
/// View-area rectangle inside the 320x200 border bitmap (turn 19 probe:
/// stone frame cols 0-39 / 280-319, banner rows 0-31, HUD rows 152-199;
/// the 3D view shows through the inner rectangle).
pub const VIEW_RECT: (usize, usize, usize, usize) = (40, 32, 280, 152);

/// Decode the Castle Master DOS border into RGBA8 (EGA palette applied,
/// alpha 0 inside VIEW_RECT and for palette index 0). Returns (w, h, rgba).
pub fn border_rgba(cme_dat: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    let idx = decode_castle_border(cme_dat)?;
    let (vx0, vy0, vx1, vy1) = VIEW_RECT;
    let mut rgba = vec![0u8; SCREEN_W * SCREEN_H * 4];
    for y in 0..SCREEN_H {
        for x in 0..SCREEN_W {
            let p = idx[y * SCREEN_W + x];
            let o = (y * SCREEN_W + x) * 4;
            let inside_view = x >= vx0 && x < vx1 && y >= vy0 && y < vy1;
            if inside_view {
                // Only the view rect is transparent: the scene renders
                // into the full frame (ScummVM drawFrame -> drawBorder)
                // and the border bitmap is composited over it.
                rgba[o + 3] = 0;
                continue;
            }
            if p == 0 {
                // Palette-0 border pixels are opaque black in ScummVM.
                rgba[o] = 0;
                rgba[o + 1] = 0;
                rgba[o + 2] = 0;
                rgba[o + 3] = 255;
                continue;
            }
            let c = EGA_PALETTE[(p & 0x0f) as usize];
            rgba[o] = c[0];
            rgba[o + 1] = c[1];
            rgba[o + 2] = c[2];
            rgba[o + 3] = 255;
        }
    }
    Some((SCREEN_W, SCREEN_H, rgba))
}

#[cfg(test)]
mod bg_tests {
    use super::*;

    /// Turn 24: the DOS mountain panorama decodes at CME.DAT 0x1C700 with
    /// width 1008 (ScummVM loadFrameFromPlanes(504, 18) = 504 bytes/row).
    #[test]
    fn castle_background_frame_decodes() {
        // From the unpacked CME.EXE stream at 0x1C700 (turn 24):
        // the raw 0x2370 bytes of the 1008x18 mountain panorama frame.
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/CME.EXE");
        let Ok(exe) = std::fs::read(path) else {
            eprintln!("skip: {path} not present");
            return;
        };
        let data = crate::unpack::load_background(&exe).expect("CME.EXE has the mountains");
        let idx = decode_planar_rows(&data, 0, 18, 504).expect("bg frame decodes");
        assert_eq!(idx.len(), 1008 * 18);
        // Turn 31: correct planar decode shows the mountain palette:
        // black sky (0), grey body (8) and white highlights (7); the last
        // row is mostly mountain (7/8), the first rows are mostly sky.
        let mut seen = [false; 16];
        for &p in &idx {
            seen[(p & 0x0f) as usize] = true;
        }
        assert!(seen[0] && seen[7] && seen[8], "bg frame missing mountain palette");
        let last: Vec<u8> = idx[17 * 1008..18 * 1008].to_vec();
        let mtn = last.iter().filter(|&&v| v == 7 || v == 8).count();
        assert!(mtn > last.len() / 2, "bg last row not mountain");
    }
}
