// Verify the ScummVM title screen decodes: CMLE.DAT offset 0 via the
// same 8-bit bin-image decoder as the border (CME.DAT). Reports the
// decoded 320x200 palette-index frame stats so the intro backdrop can
// be rendered as a mesh like spawn_border_meshes.
use std::collections::BTreeMap;

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data");
    let data = std::fs::read(dir.join("CMLE")).expect("CMLE missing");
    let idx = freescape_data::bin_img::decode_title_image(&data).expect("decode failed");
    println!("decoded {} px ({}x{})", idx.len(), 320, 200);
    let mut counts: BTreeMap<u8, usize> = BTreeMap::new();
    for &p in &idx {
        *counts.entry(p).or_insert(0) += 1;
    }
    for (k, v) in counts {
        println!("palette {k:2}: {v:6} px ({:.1}%)", v as f64 / idx.len() as f64 * 100.0);
    }
    // Write a PNG via a minimal BMP-free path: reuse PIL from python by
    // dumping raw palette indices next to the example output.
    std::fs::write("shots/title_idx.bin", &idx).unwrap();
    // ASCII preview: sample every 8th pixel, map palette -> chars.
    let chars = ['.', 'b', 'g', 'c', 'r', 'm', 'o', 'L', 'D', 'B', 'G', 'C', 'R', 'M', 'Y', '#'];
    for row in (0..200).step_by(8) {
        let mut line = String::new();
        for col in (0..320).step_by(4) {
            line.push(chars[(idx[row * 320 + col] & 0x0f) as usize]);
        }
        println!("{line}");
    }
}
