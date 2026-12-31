//! The moving parts of the panel around the view: the weights that show the strength, the marker of
//! the spirits, the keys and the flag. The pictures come from the unpacked CME.EXE.
//! ScummVM: `CastleEngine::drawDOSUI` and `loadAssetsDOSFullGame` (dos.cpp), `drawEnergyMeter`
//! (castle.cpp).

use crate::bin_img::decode_planar_rows;

pub const SCREEN: (usize, usize) = (320, 200);

/// Palette indices, row by row.
struct Picture {
    width: usize,
    pixels: Vec<u8>,
}

pub struct Panel {
    keys: Vec<Picture>,
    strength_back: Picture,
    bar: Picture,
    /// A full weight, then one with 3, 2 and 1 quarters.
    weights: Vec<Picture>,
    spirits_back: Picture,
    marker: Picture,
    marker_side: Picture,
    flags: Vec<Picture>,
}

/// What the panel shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub strength: usize,
    /// Of the marker, `Game::spirits_position`.
    pub spirits: usize,
    pub keys: usize,
    /// Any number; the flag has four pictures.
    pub flag: usize,
}

/// `count` pictures of `width` bytes a row, four planes side by side.
fn plain(exe: &[u8], at: &mut usize, count: usize, width: usize, height: usize) -> Option<Vec<Picture>> {
    (0..count)
        .map(|_| {
            let pixels = decode_planar_rows(exe, *at, height, width)?;
            *at += width * height;
            Some(Picture { width: width * 2, pixels })
        })
        .collect()
}

/// The same after a header: two unknown bytes, the height, a mask, and the size of one picture.
fn headed(exe: &[u8], at: &mut usize, count: usize) -> Option<Vec<Picture>> {
    let head = exe.get(*at..*at + 6)?;
    let (height, size) = (head[2] as usize, u16::from_le_bytes([head[4], head[5]]) as usize);
    if height == 0 || size == 0 || size % height != 0 {
        return None;
    }
    *at += 6;
    plain(exe, at, count, size / height, height)
}

impl Panel {
    /// From the packed CME.EXE.
    pub fn load(exe: &[u8]) -> Option<Panel> {
        let exe = crate::unpack::unpack_exe(exe)?;
        let one = |at: &mut usize| headed(&exe, at, 1)?.pop();
        // After six bytes of a header and one more.
        let keys = plain(&exe, &mut 0x1f4ea, 10, 8, 14)?;
        let at = &mut 0x20262;
        let strength_back = one(at)?;
        let bar = one(at)?;
        let weights = headed(&exe, at, 4)?;
        let (spirits_back, marker, marker_side) = (one(at)?, one(at)?, one(at)?);
        // The menu and its five marks come before the flags.
        let at = &mut (0x221ae + 112 * 115);
        headed(&exe, at, 5)?;
        let flags = headed(&exe, at, 4)?;
        Some(Panel { keys, strength_back, bar, weights, spirits_back, marker, marker_side, flags })
    }

    /// Palette indices of the whole screen, None where the panel's fixed picture shows.
    pub fn draw(&self, shown: Shown) -> Vec<Option<u8>> {
        let mut screen = vec![None; SCREEN.0 * SCREEN.1];
        // At most `width` columns; `solid` also draws the black pixels.
        let mut put = |p: &Picture, x: usize, y: usize, width: usize, solid: bool| {
            for (dy, row) in p.pixels.chunks(p.width).enumerate() {
                for (dx, &c) in row.iter().take(width).enumerate() {
                    if (solid || c != 0) && x + dx < SCREEN.0 && y + dy < SCREEN.1 {
                        screen[(y + dy) * SCREEN.0 + x + dx] = Some(c);
                    }
                }
            }
        };
        for (k, key) in self.keys.iter().take(shown.keys).enumerate() {
            put(key, 76 - k * 3, 179, 6, false);
        }

        let (x, y) = (39, 157);
        put(&self.strength_back, x, y, usize::MAX, true);
        put(&self.bar, x + 5, y + 8, usize::MAX, false);
        // From the ends of the bar inwards, the broken weight first.
        let broken = (shown.strength % 4 != 0).then_some(4 - shown.strength % 4);
        let full = std::iter::repeat_n(0, shown.strength / 4);
        for (i, weight) in broken.into_iter().chain(full).enumerate().take(17) {
            put(&self.weights[weight], x + 10 + 3 * i, y, 3, false);
            put(&self.weights[weight], x + 62 - 3 * i, y, 3, false);
        }

        put(&self.spirits_back, 136, 162, usize::MAX, true);
        put(&self.marker, 131 + shown.spirits, 161, usize::MAX, false);
        put(&self.marker_side, 128, 161, self.marker_side.width / 2, true);

        put(&self.flags[shown.flag % self.flags.len()], 285, 5, usize::MAX, true);
        screen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel() -> Option<Panel> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/CME.EXE");
        let Ok(exe) = std::fs::read(path) else {
            eprintln!("skip: {path} not present");
            return None;
        };
        Some(Panel::load(&exe).expect("CME.EXE has the panel"))
    }

    const START: Shown = Shown { strength: 16, spirits: 10, keys: 0, flag: 0 };

    /// Columns and rows, first and last, in which two pictures differ.
    fn differ(a: &[Option<u8>], b: &[Option<u8>]) -> Option<[usize; 4]> {
        let all: Vec<_> = (0..a.len()).filter(|&i| a[i] != b[i]).map(|i| (i % SCREEN.0, i / SCREEN.0)).collect();
        Some([
            all.iter().map(|p| p.0).min()?,
            all.iter().map(|p| p.0).max()?,
            all.iter().map(|p| p.1).min()?,
            all.iter().map(|p| p.1).max()?,
        ])
    }

    #[test]
    fn each_part_moves_only_its_own_place() {
        let Some(p) = panel() else { return };
        let start = p.draw(START);
        let within = |shown: Shown, [x0, x1, y0, y1]: [usize; 4]| {
            let [a, b, c, d] = differ(&start, &p.draw(shown)).expect("something changes");
            assert!(a >= x0 && b <= x1 && c >= y0 && d <= y1, "{shown:?} changes {a}-{b}, {c}-{d}");
        };
        for strength in (0..=24).filter(|s| *s != START.strength) {
            within(Shown { strength, ..START }, [39, 115, 157, 176]);
        }
        for spirits in (0..=64).filter(|s| *s != START.spirits) {
            within(Shown { spirits, ..START }, [128, 215, 157, 175]);
        }
        for keys in 1..=10 {
            within(Shown { keys, ..START }, [49, 81, 179, 192]);
        }
        for flag in 1..4 {
            within(Shown { flag, ..START }, [285, 319, 5, 31]);
        }
    }

    #[test]
    fn numbers_the_game_never_has_do_no_harm() {
        let Some(p) = panel() else { return };
        p.draw(Shown { strength: 1000, spirits: 1000, keys: 1000, flag: 1000 });
    }
}
