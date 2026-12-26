fn main() {
    let d = std::fs::read("tests/data/BG_RAW.bin").unwrap();
    let idx = freescape_data::bin_img::decode_planar_rows(&d, 0, 18, 504).unwrap();
    for r in 0..18 {
        let row: Vec<u32> = idx[r*1008..(r+1)*1008].chunks(63).map(|c| c[0] as u32).collect();
        println!("row {:2}: {}", r, row.iter().map(|v| format!("{:2}", v)).collect::<Vec<_>>().join(" "));
    }
    // Turn 31: full-resolution rows as index chars to see mountain shape.
    for r in [4usize, 8, 12, 16] {
        let chars: String = idx[r*1008..(r+1)*1008]
            .iter()
            .map(|v| match v {
                0 => '.',
                1 => 'b',
                2 => 'g',
                3 => 'c',
                4 => 'r',
                5 => 'm',
                6 => 'o',
                7 => 'w',
                8 => 'd',
                9 => 'l',
                _ => '#',
            })
            .collect();
        println!("full row {:2}: {}", r, chars);
    }
}
