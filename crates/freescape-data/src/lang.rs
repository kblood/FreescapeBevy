//! Language file parser for Castle Master (DOS).
//!
//! Reads variable-length ASCII strings from the decrypted language file
//! (`CML*`). Strings start at offset 0x11 and are terminated by bytes ≤ 1.
//! Bytes > 0xF0 are replaced with spaces.
//!
//! Area name resolution: base index 41 + nameIndex. Area 255 is always "GLOBAL".

/// Read variable-length strings from a decrypted language file.
/// `start_offset` is typically 0x11 for DOS.
/// Returns up to `max_strings` strings (empty strings are included).
pub fn read_lang_strings(data: &[u8], start_offset: usize, max_strings: usize) -> Vec<String> {
    let mut strings = Vec::new();
    let mut pos = start_offset;

    for _ in 0..max_strings {
        if pos >= data.len() {
            break;
        }
        let mut buf = Vec::new();
        while pos < data.len() {
            let c = data[pos];
            pos += 1;
            if c <= 1 {
                break; // terminator
            }
            let ch = if c > 0xF0 { 0x20 } else { c }; // replace high bytes with space
            buf.push(ch);
            if buf.len() > 4096 {
                break; // safety limit
            }
        }
        strings.push(String::from_utf8_lossy(&buf).to_string());
        if pos >= data.len() {
            break; // EOF
        }
    }

    strings
}

/// Resolve an area name from the language strings.
/// `area_id` 255 is always "GLOBAL" (the global data section).
/// Otherwise: index = 41 + name_index.
pub fn resolve_area_name(strings: &[String], area_id: u8, name_index: u8) -> Option<String> {
    if area_id == 255 {
        return Some("GLOBAL".to_string());
    }
    let idx = 41 + name_index as usize;
    strings.get(idx).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_lang_strings() {
        // Simple test: two strings separated by 0x01.
        let mut data = vec![0u8; 0x11]; // padding to start_offset
        data.extend_from_slice(b"HELLO");
        data.push(0x01); // terminator
        data.extend_from_slice(b"WORLD");
        data.push(0x00);

        let strings = read_lang_strings(&data, 0x11, 10);
        assert_eq!(strings.len(), 2);
        assert_eq!(strings[0], "HELLO");
        assert_eq!(strings[1], "WORLD");
    }

    #[test]
    fn test_high_bytes_replaced() {
        let mut data = vec![0u8; 0x11];
        data.extend_from_slice(&[0x41, 0xF5, 0x42]); // A, high-byte, B
        data.push(0x01);

        let strings = read_lang_strings(&data, 0x11, 1);
        assert_eq!(strings[0], "A B"); // 0xF5 → space
    }

    #[test]
    fn test_resolve_area_name() {
        // Build a list with 41 dummy strings, then the area names at 41, 42.
        let mut strings: Vec<String> = (0..41).map(|i| format!("dummy{}", i)).collect();
        strings.push("AREA_A".to_string()); // index 41
        strings.push("AREA_B".to_string()); // index 42

        assert_eq!(resolve_area_name(&strings, 1, 0), Some("AREA_A".to_string()));
        assert_eq!(resolve_area_name(&strings, 1, 1), Some("AREA_B".to_string()));
        assert_eq!(resolve_area_name(&strings, 255, 0), Some("GLOBAL".to_string()));
        assert_eq!(resolve_area_name(&strings, 1, 100), None); // out of bounds
    }
}