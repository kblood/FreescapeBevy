//! EXEPACK unpacker, ported from ScummVM `engines/freescape/unpack.cpp`
//! (itself derived from unEXEPACK). Castle Master's DOS assets live inside
//! the packed CME.EXE; `unpack_exe` rebuilds the unpacked executable image
//! exactly as ScummVM's `unpackEXE` does (new DOS header + relocation
//! table + padding + decompressed data), so the stream offsets used by
//! `games/castle/dos.cpp` (background at 0x1C700, font at 0x29696, ...)
//! apply unchanged.

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
struct DosHeader {
    e_magic: u16,
    e_cblp: u16,
    e_cp: u16,
    e_crlc: u16,
    e_cparhdr: u16,
    e_minalloc: u16,
    e_maxalloc: u16,
    e_ss: u16,
    e_sp: u16,
    e_csum: u16,
    e_ip: u16,
    e_cs: u16,
    e_lfarlc: u16,
    e_ovno: u16,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
struct ExepackHeader {
    real_ip: u16,
    real_cs: u16,
    mem_start: u16,
    exepack_size: u16,
    real_sp: u16,
    real_ss: u16,
    dest_len: u16,
    skip_len: u16,
    signature: u16,
}

const DOS_SIGNATURE: u16 = 0x5A4D;
const EXEPACK_SIGNATURE: u16 = 0x4252;

fn read_u16(data: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([data[off], data[off + 1]])
}

fn write_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn reverse(buf: &mut [u8]) {
    buf.reverse();
}

/// Decompress the EXEPACK payload. `buf` must already be reversed (EXEPACK
/// processes backwards). Returns the decompressed bytes.
fn unpack_data(buf: &mut [u8], packed_len: usize) -> Option<Vec<u8>> {
    // Output size is bounded by the caller; grow dynamically here.
    let mut out: Vec<u8> = Vec::new();
    let mut pos = 0usize;
    while pos < packed_len && buf[pos] == 0xFF {
        pos += 1;
    }
    loop {
        if pos + 3 > packed_len {
            return None;
        }
        let opcode = buf[pos];
        let count = (buf[pos + 1] as usize) * 0x100 + buf[pos + 2] as usize;
        pos += 3;
        if (opcode & 0xFE) == 0xB0 {
            if pos >= packed_len {
                return None;
            }
            let fill = buf[pos];
            pos += 1;
            out.resize(out.len() + count, fill);
        } else if (opcode & 0xFE) == 0xB2 {
            if pos + count > packed_len {
                return None;
            }
            out.extend_from_slice(&buf[pos..pos + count]);
            pos += count;
        } else {
            return None;
        }
        if (opcode & 1) == 1 {
            break;
        }
        if pos >= packed_len {
            break;
        }
    }
    if pos < packed_len {
        out.extend_from_slice(&buf[pos..packed_len]);
    }
    Some(out)
}

fn memmem(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn create_reloc_table(
    file: &[u8],
    dh: &DosHeader,
    eh: &ExepackHeader,
) -> Option<Vec<u8>> {
    let exepack_offset = ((dh.e_cparhdr as usize) + dh.e_cs as usize) * 16;
    let reloc = memmem(&file[exepack_offset..], b"Packed file is corrupt")?
        + exepack_offset;
    let reloc_length = eh.exepack_size as usize
        - (reloc - exepack_offset)
        + b"Packed file is corrupt".len();
    let nb_reloc = (reloc_length - 16 * 2) / 2;
    let mut buf_reloc = vec![0u8; nb_reloc * 4];
    let mut pos = reloc + b"Packed file is corrupt".len();
    let mut reloc_position = 0usize;
    for i in 0..16u16 {
        let count = read_u16(file, pos);
        pos += 2;
        for _ in 0..count {
            let entry = read_u16(file, pos);
            pos += 2;
            if reloc_position + 4 > buf_reloc.len() {
                break;
            }
            buf_reloc[reloc_position..reloc_position + 2].copy_from_slice(&entry.to_le_bytes());
            reloc_position += 2;
            buf_reloc[reloc_position..reloc_position + 2]
                .copy_from_slice(&((i * 0x1000) & 0xFFFF).to_le_bytes());
            reloc_position += 2;
        }
    }
    buf_reloc.truncate(reloc_position);
    Some(buf_reloc)
}

fn craftexec(
    dh: &DosHeader,
    eh: &ExepackHeader,
    unpacked_data: &[u8],
    reloc: &[u8],
) -> Vec<u8> {
    let mut dhead = DosHeader::default();
    let header_size = std::mem::size_of::<DosHeader>() + reloc.len();
    dhead.e_magic = DOS_SIGNATURE;
    dhead.e_cparhdr = ((header_size / 16) & 0xFFFF) as u16;
    dhead.e_cparhdr = ((dhead.e_cparhdr as usize / 32 + 1) * 32) as u16;
    let padding_length = dhead.e_cparhdr as usize * 16 - header_size;
    let total_length = header_size + padding_length + unpacked_data.len();
    dhead.e_ss = eh.real_ss;
    dhead.e_sp = eh.real_sp;
    dhead.e_ip = eh.real_ip;
    dhead.e_cs = eh.real_cs;
    dhead.e_minalloc = dh.e_minalloc;
    dhead.e_maxalloc = 0xFFFF;
    dhead.e_lfarlc = std::mem::size_of::<DosHeader>() as u16;
    dhead.e_crlc = (reloc.len() / 4) as u16;
    dhead.e_cblp = (total_length % 512) as u16;
    dhead.e_cp = (total_length / 512 + 1) as u16;

    let mut out = Vec::with_capacity(total_length);
    // DOS header (packed struct: field order as defined).
    out.extend_from_slice(&dhead.e_magic.to_le_bytes());
    out.extend_from_slice(&dhead.e_cblp.to_le_bytes());
    out.extend_from_slice(&dhead.e_cp.to_le_bytes());
    out.extend_from_slice(&dhead.e_crlc.to_le_bytes());
    out.extend_from_slice(&dhead.e_cparhdr.to_le_bytes());
    out.extend_from_slice(&dhead.e_minalloc.to_le_bytes());
    out.extend_from_slice(&dhead.e_maxalloc.to_le_bytes());
    out.extend_from_slice(&dhead.e_ss.to_le_bytes());
    out.extend_from_slice(&dhead.e_sp.to_le_bytes());
    out.extend_from_slice(&dhead.e_csum.to_le_bytes());
    out.extend_from_slice(&dhead.e_ip.to_le_bytes());
    out.extend_from_slice(&dhead.e_cs.to_le_bytes());
    out.extend_from_slice(&dhead.e_lfarlc.to_le_bytes());
    out.extend_from_slice(&dhead.e_ovno.to_le_bytes());
    out.extend_from_slice(reloc);
    out.resize(out.len() + padding_length, 0);
    out.extend_from_slice(unpacked_data);
    out
}

/// Unpack a packed DOS EXE, returning the rebuilt executable image.
/// `None` if the file is not a valid EXEPACK executable.
pub fn unpack_exe(file: &[u8]) -> Option<Vec<u8>> {
    if file.len() < std::mem::size_of::<DosHeader>() {
        return None;
    }
    let dh = DosHeader {
        e_magic: read_u16(file, 0),
        e_cblp: read_u16(file, 2),
        e_cp: read_u16(file, 4),
        e_crlc: read_u16(file, 6),
        e_cparhdr: read_u16(file, 8),
        e_minalloc: read_u16(file, 10),
        e_maxalloc: read_u16(file, 12),
        e_ss: read_u16(file, 14),
        e_sp: read_u16(file, 16),
        e_csum: read_u16(file, 18),
        e_ip: read_u16(file, 20),
        e_cs: read_u16(file, 22),
        e_lfarlc: read_u16(file, 24),
        e_ovno: read_u16(file, 26),
    };
    if dh.e_magic != DOS_SIGNATURE || dh.e_cp == 0 || dh.e_cblp == 0 || dh.e_cparhdr % 2 != 0 {
        return None;
    }
    let exepack_offset = ((dh.e_cparhdr as usize) + dh.e_cs as usize) * 16;
    let eh_off = exepack_offset;
    if eh_off + std::mem::size_of::<ExepackHeader>() > file.len() {
        return None;
    }
    let eh = ExepackHeader {
        real_ip: read_u16(file, eh_off),
        real_cs: read_u16(file, eh_off + 2),
        mem_start: read_u16(file, eh_off + 4),
        exepack_size: read_u16(file, eh_off + 6),
        real_sp: read_u16(file, eh_off + 8),
        real_ss: read_u16(file, eh_off + 10),
        dest_len: read_u16(file, eh_off + 12),
        skip_len: read_u16(file, eh_off + 14),
        signature: read_u16(file, eh_off + 16),
    };
    if (eh.signature != EXEPACK_SIGNATURE && eh.skip_len != EXEPACK_SIGNATURE)
        || eh.exepack_size == 0
    {
        return None;
    }
    let packed_data_start = dh.e_cparhdr as usize * 16;
    let packed_data_end = exepack_offset;
    if packed_data_end <= packed_data_start || packed_data_end > file.len() {
        return None;
    }
    let packed_len = packed_data_end - packed_data_start;
    let mut packed = file[packed_data_start..packed_data_end].to_vec();
    reverse(&mut packed);
    let mut unpacked = unpack_data(&mut packed, packed_len)?;
    reverse(&mut unpacked);
    let reloc = create_reloc_table(file, &dh, &eh)?;
    Some(craftexec(&dh, &eh, &unpacked, &reloc))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpack_cme_exe_matches_bg_raw_dump() {
        // tests/data/CME.EXE is the original game file (not in git);
        // the test is skipped when it is absent.
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/CME.EXE");
        let Ok(exe) = std::fs::read(path) else {
            eprintln!("skip: {path} not present");
            return;
        };
        let stream = unpack_exe(&exe).expect("CME.EXE unpacks");
        // The dump made with ScummVM is not in git either.
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/BG_RAW.bin");
        let Ok(bg) = std::fs::read(path) else {
            eprintln!("skip: {path} not present");
            return;
        };
        assert_eq!(
            &stream[0x1C700..0x1C700 + bg.len()],
            bg.as_slice(),
            "unpacked stream background frame must match the ScummVM dump"
        );
        assert_eq!(load_background(&exe), Some(bg));
    }
}

/// The mountains around the castle (504 x 18, planar) out of the packed CME.EXE, dos.cpp:323.
pub fn load_background(exe: &[u8]) -> Option<Vec<u8>> {
    Some(unpack_exe(exe)?.get(0x1C700..0x1C700 + 504 * 18)?.to_vec())
}

/// Decode the Castle Master DOS text font: 90 glyphs of 8x8 planar data
/// (widthInBytes 8 -> 16 px surfaces, drawn clipped to the leftmost 9 px)
/// at stream offset 0x29696 of the unpacked CME.EXE (dos.cpp:334).
/// Index = char_code - 32, matching ScummVM Font::drawChar.
pub fn load_font_glyphs(exe: &[u8]) -> Option<Vec<Vec<u8>>> {
    let stream = unpack_exe(exe)?;
    let mut glyphs = Vec::with_capacity(90);
    let mut off = 0x29696usize;
    for _ in 0..90 {
        glyphs.push(crate::bin_img::decode_planar_rows(&stream, off, 8, 8)?);
        off += 8 * 8;
    }
    Some(glyphs)
}
