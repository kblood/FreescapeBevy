use freescape_data::unpack::unpack_exe;
fn main() {
    let exe = std::fs::read("tests/data/CME.EXE").expect("CME.EXE");
    let stream = unpack_exe(&exe).expect("unpack");
    std::fs::write("tests/data/CME_UNPACKED.EXE", &stream).expect("write");
    println!("{} bytes", stream.len());
}
