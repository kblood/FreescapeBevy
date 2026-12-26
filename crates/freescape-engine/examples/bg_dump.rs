fn main() {
    let d = std::fs::read("tests/data/BG_RAW.bin").unwrap();
    let idx = freescape_data::bin_img::decode_rows_w(&d, 0, 18, 1008).unwrap();
    for r in 0..18 {
        let row: Vec<u32> = idx[r*1008..(r+1)*1008].chunks(63).map(|c| c[0] as u32).collect();
        println!("row {:2}: {}", r, row.iter().map(|v| format!("{:2}", v)).collect::<Vec<_>>().join(" "));
    }
}
