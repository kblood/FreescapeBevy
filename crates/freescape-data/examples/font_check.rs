use freescape_data::{bin_img::decode_planar_rows, unpack::unpack_exe};
fn main() {
    let exe = std::fs::read("tests/data/CME.EXE").expect("CME.EXE");
    let stream = unpack_exe(&exe).expect("unpack");
    let mut off = 0x29696usize;
    let mut glyphs = Vec::new();
    for _ in 0..90 {
        let rows = decode_planar_rows(&stream, off, 8, 8).expect("glyph");
        off += 8 * 8;
        glyphs.push(rows);
    }
    for ch in ['W','I','L','D','E','R','N','E','S','S'] {
        let g = &glyphs[(ch as usize) - 32];
        println!("{ch}:");
        for r in 0..8 {
            let line: String = (0..9).map(|c| if g[r * 16 + c] != 0 { '#' } else { '.' }).collect();
            println!("  {line}");
        }
    }
}
