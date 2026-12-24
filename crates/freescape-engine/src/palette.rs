//! Standard EGA 16-colour palette (as RGB floats), indexed by the EGA colour
//! number. Freescape stores 4-bit EGA indices per face; `map_ega_color` in
//! freescape-data maps file indices onto these.
pub const EGA_PALETTE: [[f32; 3]; 16] = [
    [0.000, 0.000, 0.000], //  0 black
    [0.000, 0.000, 0.668], //  1 blue
    [0.000, 0.668, 0.000], //  2 green
    [0.000, 0.668, 0.668], //  3 cyan
    [0.668, 0.000, 0.000], //  4 red
    [0.668, 0.000, 0.668], //  5 magenta
    [0.668, 0.329, 0.000], //  6 brown
    [0.668, 0.668, 0.668], //  7 light grey
    [0.329, 0.329, 0.329], //  8 dark grey
    [0.000, 0.000, 1.000], //  9 bright blue
    [0.000, 1.000, 0.000], // 10 bright green
    [0.000, 1.000, 1.000], // 11 bright cyan
    [1.000, 0.000, 0.000], // 12 bright red
    [1.000, 0.000, 1.000], // 13 bright magenta
    [1.000, 1.000, 0.000], // 14 yellow
    [1.000, 1.000, 1.000], // 15 white
];

/// Sky colour for an area's flags byte (low nibble).
/// Map an arbitrary header colour index (usualBg / underFireBg) through the
/// DB colour map into RGB — same path as sky_colour but from a raw index.
pub fn bg_colour(db_color_map: &[[u8; 4]], idx: u8) -> [f32; 3] {
    let mapped = freescape_data::map_ega_color(db_color_map, idx & 0x0F);
    EGA_PALETTE[mapped as usize % 16]
}

pub fn sky_colour(db_color_map: &[[u8; 4]], flags: u8) -> [f32; 3] {
    let idx = freescape_data::map_ega_color(db_color_map, flags & 0x0F);
    EGA_PALETTE[idx as usize % 16]
}

/// Ground colour from the flags byte (high nibble). ScummVM: 0 maps to 255,
/// which means "use the area's paper colour" — we approximate with black until
/// the paper-colour path lands (milestone 2).
pub fn ground_colour(db_color_map: &[[u8; 4]], flags: u8) -> [f32; 3] {
    let raw = (flags >> 4) & 0x0F;
    if raw == 0 {
        return [0.0, 0.0, 0.0];
    }
    let idx = freescape_data::map_ega_color(db_color_map, raw);
    EGA_PALETTE[idx as usize % 16]
}