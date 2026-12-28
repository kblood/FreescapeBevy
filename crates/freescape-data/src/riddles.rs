//! Castle Master riddles — port of `parseCastleRiddles` (parser.js), which
//! mirrors ScummVM `CastleEngine::loadRiddles` in
//! freescape/games/castle/castle.cpp.
//!
//! DOS English riddles live in CMLE at offset 0xa80 (= 0xaae - 2 - 22*2),
//! 22 of them. An FCL PRINT with msgIdx >= 129 is a fullscreen riddle:
//! riddle = msgIdx - 129.
//!
//! Format per riddle: `numberLines u8`, then per line
//! `dx i8, dy i8, size u8` where size 255 means a filler line of 19 '*'
//! (no text bytes), size 0 or > 28 ends the riddle's lines, otherwise one
//! skipped "extra" byte then `size` text bytes (c > 0x7F ends the line,
//! 0 bytes are dropped).

/// One text line of a riddle with its per-line offset (dx, dy).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiddleLine {
    pub dx: i8,
    pub dy: i8,
    pub text: String,
}

/// One riddle: screen origin (x, y) + its text lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Riddle {
    pub origin: (i8, i8),
    pub lines: Vec<RiddleLine>,
}

pub const RIDDLE_OFFSET: usize = 0xa80;
pub const RIDDLE_COUNT: usize = 22;

/// Parse the riddle table from a decrypted CMLE/CMLF/CMLG/CMLS stream.
pub fn parse_castle_riddles(dec: &[u8]) -> Vec<Riddle> {
    let mut out = Vec::new();
    if RIDDLE_OFFSET + RIDDLE_COUNT * 2 > dec.len() {
        return out;
    }
    let mut pos = RIDDLE_OFFSET;
    let mut origins: Vec<(i8, i8)> = Vec::with_capacity(RIDDLE_COUNT);
    for _ in 0..RIDDLE_COUNT {
        let x = dec[pos] as i8;
        let y = dec[pos + 1] as i8;
        pos += 2;
        origins.push((x, y));
    }
    let max_line_size = 24usize;
    for i in 0..RIDDLE_COUNT {
        if pos >= dec.len() {
            break;
        }
        let number_lines = dec[pos];
        pos += 1;
        let mut lines = Vec::new();
        for _ in 0..number_lines {
            if pos + 2 >= dec.len() {
                break;
            }
            let dx = dec[pos] as i8;
            let dy = dec[pos + 1] as i8;
            pos += 2;
            let size = dec[pos];
            pos += 1;
            if size == 255 {
                lines.push(RiddleLine {
                    dx,
                    dy,
                    text: "*".repeat(19),
                });
                continue;
            }
            if size == 0 || size as usize > max_line_size + 4 {
                break;
            }
            pos += 1; // skip the per-line "extra byte"
            let mut bytes: Vec<u8> = Vec::new();
            let mut remaining = size;
            while remaining > 0 && pos < dec.len() {
                remaining -= 1;
                let c = dec[pos];
                pos += 1;
                if c > 0x7F {
                    pos -= 1; // parser.js: pos-- then break
                    break;
                }
                if c != 0 {
                    bytes.push(c);
                }
            }
            // All bytes are <= 0x7F → plain ASCII.
            let text = String::from_utf8_lossy(&bytes).into_owned();
            lines.push(RiddleLine { dx, dy, text });
        }
        out.push(Riddle {
            origin: origins[i],
            lines,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_stream_is_empty() {
        assert!(parse_castle_riddles(&[0u8; 100]).is_empty());
    }

    #[test]
    fn filler_line_and_termination() {
        // Build a minimal stream: 22 origins + one riddle with a 255 line,
        // a normal line, then a size-0 terminator.
        let mut d = vec![0u8; RIDDLE_OFFSET];
        d.extend_from_slice(&[0i8 as u8; RIDDLE_COUNT * 2]);
        d.push(3); // numberLines
        d.extend_from_slice(&[1, 2, 255]); // filler line
        d.extend_from_slice(&[3, 4, 5, 99, /*extra*/ b'H', b'I', 0, 0]); // "HI"
        d.push(0); // size 0 ends the lines
        d.extend_from_slice(&[0u8; RIDDLE_COUNT + 4]); // room for the remaining empty riddles
        let r = parse_castle_riddles(&d);
        assert_eq!(r.len(), 22);
        assert_eq!(r[0].lines.len(), 2);
        assert_eq!(r[0].lines[0].text, "*".repeat(19));
        assert_eq!(r[0].lines[1].text, "HI");
        assert_eq!(r[0].lines[1].dx, 3);
        assert_eq!(r[1].lines.len(), 0);
    }
}

/// Where a PRINT message id resolves to: a plain message (id < 129) or a
/// fullscreen riddle (id >= 129, riddle = id - 129).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintTarget<'a> {
    Message(u8),
    Riddle(&'a Riddle),
}

/// First PRINT msgIdx that means "riddle" (ScummVM castle.cpp).
pub const RIDDLE_MSG_BASE: u8 = 129;

/// Resolve a PRINT message id. Ids >= 129 with no matching riddle (index
/// beyond `riddles`) return None rather than silently falling back.
pub fn resolve_print(msg: u8, riddles: &[Riddle]) -> Option<PrintTarget<'_>> {
    if msg < RIDDLE_MSG_BASE {
        return Some(PrintTarget::Message(msg));
    }
    let idx = (msg - RIDDLE_MSG_BASE) as usize;
    riddles.get(idx).map(PrintTarget::Riddle)
}

#[cfg(test)]
mod print_tests {
    use super::*;

    fn riddles(n: usize) -> Vec<Riddle> {
        (0..n)
            .map(|i| Riddle { origin: (0, 0), lines: vec![RiddleLine { dx: 0, dy: 0, text: format!("r{i}") }] })
            .collect()
    }

    #[test]
    fn plain_message_below_129() {
        let r = riddles(RIDDLE_COUNT);
        assert_eq!(resolve_print(0, &r), Some(PrintTarget::Message(0)));
        assert_eq!(resolve_print(127, &r), Some(PrintTarget::Message(127))); // "RECUPERATION"
        assert_eq!(resolve_print(128, &r), Some(PrintTarget::Message(128)));
    }

    #[test]
    fn riddle_index_is_id_minus_129() {
        let r = riddles(RIDDLE_COUNT);
        match resolve_print(129, &r) {
            Some(PrintTarget::Riddle(x)) => assert_eq!(x.lines[0].text, "r0"),
            other => panic!("expected riddle 0, got {other:?}"),
        }
        match resolve_print(129 + 21, &r) {
            Some(PrintTarget::Riddle(x)) => assert_eq!(x.lines[0].text, "r21"),
            other => panic!("expected riddle 21, got {other:?}"),
        }
    }

    #[test]
    fn riddle_out_of_range_is_none() {
        let r = riddles(RIDDLE_COUNT);
        assert_eq!(resolve_print(129 + 22, &r), None);
        assert_eq!(resolve_print(255, &r), None);
        assert_eq!(resolve_print(200, &[]), None);
    }
}
