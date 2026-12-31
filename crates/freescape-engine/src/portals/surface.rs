//! Meshes of rooms and of the backdrop. One mesh per room, with palette
//! indices and flags per triangle for `world.wesl`; the same mesh serves the
//! room the player is in and the room seen through a doorway.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use freescape_data::{FObject, map_ega_color};
use std::collections::{BTreeMap, HashMap, HashSet};

use super::doorway;
use crate::{AreaData, GameData, GameState, geom, palette};

/// Black face of an upright flat object: the hole of a doorway or window.
const PANEL: u32 = 1;
/// Frames and bars standing in front of a doorway.
const TRIM: u32 = 2;
/// Dithered outdoor ground.
const GROUND: u32 = 4;
/// Black side of a wall block: its outside, which is never seen in the room.
const SKIN: u32 = 8;
/// Filled with the sky colour of the room.
const SKY: u32 = 16;
/// Seen from one side only, as all but lines and the ground.
const ONE_WAY: u32 = 32;
/// Two colours in a fine checker.
const DITHER: u32 = 64;
/// Coloured trigger in front of the black panel that is its real opening.
const LENDER: u32 = 128;

/// Offsets into the shader's palette: plain, stipple and panorama colours.
const STIPPLE: u32 = 16;
const PANORAMA: u32 = 32;

/// The 48 linear colours the shader looks up.
pub fn palette_colours() -> [Vec4; 48] {
    let linear = |[r, g, b]: [f32; 3]| Color::srgb(r, g, b).to_linear().to_vec4();
    std::array::from_fn(|i| {
        let ega = palette::EGA_PALETTE[i % 16];
        match i / 16 {
            0 => linear(ega),
            1 => linear(palette::stipple_quirk_565(ega[0], ega[1], ega[2])),
            _ => linear(freescape_data::bin_img::EGA_PALETTE[i % 16].map(|c| c as f32 / 255.0)),
        }
    })
}

/// Towards the side a triangle is seen from: closed solids and one-way sides are wound clockwise.
fn normal(v: [[f32; 3]; 3]) -> Vec3 {
    let [a, b, c] = v.map(Vec3::from);
    (c - a).cross(b - a).normalize_or_zero()
}

#[derive(Default)]
struct Builder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    codes: Vec<[f32; 2]>,
}

impl Builder {
    /// `colour` and `second` index the shader's palette.
    fn push(&mut self, v: [[f32; 3]; 3], colour: u32, second: u32, flags: u32) {
        let n = normal(v);
        let m = n.abs();
        for p in v {
            self.positions.push(p);
            self.normals.push(n.to_array());
            // Projected along the dominant axis, 10 dither tiles per unit.
            self.uvs.push(if flags & GROUND != 0 {
                [p[0], p[2]]
            } else if m.y >= m.x && m.y >= m.z {
                [p[0] * 10.0, p[2] * 10.0]
            } else if m.x >= m.z {
                [p[2] * 10.0, p[1] * 10.0]
            } else {
                [p[0] * 10.0, p[1] * 10.0]
            });
            self.codes.push([(colour + 64 * second) as f32, flags as f32]);
        }
    }

    fn quad(&mut self, q: [[f32; 3]; 4], colour: u32, second: u32, flags: u32) {
        self.push([q[0], q[1], q[2]], colour, second, flags);
        self.push([q[0], q[2], q[3]], colour, second, flags);
    }

    fn mesh(mut self) -> Mesh {
        if self.positions.is_empty() {
            self.push([[0.0; 3]; 3], 0, 0, 0);
        }
        // Kept in the main world: room entities change meshes, and their
        // bounds are read again each time.
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.codes)
    }
}

/// ScummVM _colorPair (castle.cpp:723-726): the four header colours
/// (underFire/usual/paper/ink) dither between the two nibbles of the matching
/// extraColor byte, keyed by the raw face colour index. Later ones win.
fn colour_pairs(hdr: &freescape_data::AreaHeader) -> [u8; 16] {
    let mut pairs = [0; 16];
    for (field, extra) in [
        (hdr.under_fire_bg, hdr.extra_colors[1]),
        (hdr.usual_bg, hdr.extra_colors[0]),
        (hdr.paper, hdr.extra_colors[2]),
        (hdr.ink, hdr.extra_colors[3]),
    ] {
        pairs[(field & 0x0F) as usize] = extra;
    }
    pairs
}

/// The coloured triangles of one object as the room shows it now.
pub fn object_tris(
    gd: &GameData,
    ad: &AreaData,
    o: &FObject,
    delta: [f32; 3],
) -> impl Iterator<Item = geom::Tri> + use<> {
    let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
    if let Some(hdr) = gd.db.areas.iter().find(|a| a.area_id == ad.area_id) {
        let pairs = colour_pairs(hdr);
        let map = &gd.db.color_map;
        geom::build_area(&mut groups, o, hdr.scale, map, delta, Some(&pairs), &ad.color_remaps);
    }
    groups.into_iter().flatten()
}

/// The mesh of a room in its present state.
pub fn area_mesh(
    gd: &GameData,
    gs: &GameState,
    ad: &AreaData,
    deltas: &HashMap<u8, [f32; 3]>,
    lenders: &HashSet<u8>,
) -> Mesh {
    let mut out = Builder::default();
    let Some(hdr) = gd.db.areas.iter().find(|a| a.area_id == ad.area_id) else {
        return out.mesh();
    };
    // Diagnostic: FREESCAPE_ONLY_OBJS="18,19" renders only those objects.
    let only: Option<Vec<u8>> = std::env::var("FREESCAPE_ONLY_OBJS")
        .ok()
        .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect());
    let scale = hdr.scale;
    let trimmed = doorway::doorway_boxes(gs, ad, scale, deltas);

    // Triangles grouped by primary colour; the order of the groups decides
    // which of two coplanar faces shows (the later one).
    let mut groups: Vec<Vec<(geom::Tri, u32)>> = vec![Vec::new(); 16];
    // Flat objects drawn so far: axis and box.
    let mut plates: Vec<(usize, Vec3, Vec3)> = Vec::new();
    for o in &ad.render_objects {
        if only.as_ref().is_some_and(|ids| !ids.contains(&o.id)) || !doorway::is_shown(gs, ad, o) {
            continue;
        }
        let delta = deltas.get(&o.id).copied().unwrap_or_default();
        // Flat objects sit exactly on the faces of walls and tables and would flicker, or vanish:
        // lift each side 2 cm towards those who see it, and a little more on top of an earlier
        // one, as a coat of arms on its banner.
        let thin = (0..3).find(|&a| o.size_units[a] == 0);
        let mut lift = 0.02f32;
        if let Some(ax) = thin {
            let (lo, hi) = doorway::raw_box(o, scale, delta);
            let below = plates.iter().filter(|(axis, a, b)| {
                *axis == ax
                    && (a[ax] - lo[ax]).abs() < 1e-3
                    && (0..3).all(|i| i == ax || (a[i] < hi[i] - 1e-4 && b[i] > lo[i] + 1e-4))
            });
            lift += 0.004 * below.count() as f32;
            plates.push((ax, lo, hi));
        }
        let flat = matches!(o.obj_type, 3 | 11..=14) && o.size_units[1] != 0;
        let trim = o.obj_type != 1 && {
            let (lo, hi) = doorway::raw_box(o, scale, delta);
            let slack = Vec3::splat(6.0 * doorway::UNIT);
            trimmed.iter().any(|&(a, b)| (hi.cmpge(a - slack) & lo.cmple(b + slack)).all())
        };
        for mut t in object_tris(gd, ad, o, delta) {
            if let Some(ax) = thin.filter(|_| t.one_way) {
                let out = normal(t.v)[ax];
                // Outdoors nothing goes down into the ground, which lies just below the lowest.
                if ax != 1 || out > 0.0 || !matches!(ad.area_id, 1 | 2) {
                    t.v.iter_mut().for_each(|v| v[ax] += lift.copysign(out));
                }
            }
            let black = t.colour == 0 && t.colour2 == 0;
            let mut flags = 0;
            if flat && black {
                flags |= PANEL;
            } else if trim {
                flags |= TRIM;
            }
            if t.cube && black && t.v[0][1].max(t.v[1][1]).max(t.v[2][1])
                - t.v[0][1].min(t.v[1][1]).min(t.v[2][1]) > 1e-4
            {
                flags |= SKIN;
            }
            if t.cube || t.pyramid || t.one_way {
                flags |= ONE_WAY;
            }
            if lenders.contains(&o.id) {
                flags |= LENDER;
            }
            groups[t.colour as usize % 16].push((t, flags));
        }
    }

    let mut min_y = f32::INFINITY;
    for (primary, tris) in groups.into_iter().enumerate() {
        let kind = |t: &geom::Tri| if t.cube { 0 } else if t.pyramid { 1 } else { 2 };
        // Dithered faces first, by second colour; within each solids first.
        let mut layers: BTreeMap<(bool, u8, u8), Vec<(geom::Tri, u32)>> = BTreeMap::new();
        for (t, flags) in tris {
            layers.entry((t.colour2 == t.colour, t.colour2, kind(&t))).or_default().push((t, flags));
        }
        for ((plain, second, _), tris) in layers {
            for (t, flags) in tris {
                if plain {
                    out.push(t.v, primary as u32, 0, flags);
                    min_y = t.v.iter().fold(min_y, |m, v| m.min(v[1]));
                } else {
                    out.push(t.v, primary as u32, STIPPLE + second as u32 % 16, flags | DITHER);
                }
            }
        }
    }

    // Ground: ScummVM calls Area::addFloor() only for areas 1 and 2
    // (castle.cpp:1774-1775). When the ground nibble is one of the special
    // area colours, its pair byte dithers two colour-map indices, the low
    // nibble first (gfx.cpp getRGBAtEGA). It lies just below the lowest
    // geometry, so plates at that level stay visible.
    if matches!(ad.area_id, 1 | 2) {
        let gnib = (hdr.flags >> 4) & 0x0F;
        let pair = if gnib == hdr.ink {
            hdr.extra_colors[3]
        } else if gnib == hdr.paper {
            hdr.extra_colors[2]
        } else if gnib == hdr.usual_bg {
            hdr.extra_colors[0]
        } else if gnib == hdr.under_fire_bg {
            hdr.extra_colors[1]
        } else {
            0
        };
        let ega = |c: u8| map_ega_color(&gd.db.color_map, c & 0x0F) as u32 % 16;
        let (a, b) = if pair > 0 { (ega(pair), ega(pair >> 4)) } else { (ega(gnib), 0) };
        let y = if min_y.is_finite() { min_y - 0.01 } else { -0.49 };
        const HALF: f32 = 1024.0;
        out.quad(
            [[-HALF, y, -HALF], [-HALF, y, HALF], [HALF, y, HALF], [HALF, y, -HALF]],
            a,
            STIPPLE + b,
            GROUND,
        );
    }
    out.mesh()
}

/// The mountain panorama around the camera, and behind it a box in the room's
/// sky colour if `sky` is set.
///
/// The panorama is the 1008x18 picture of CME.EXE (stream offset 0x1C700,
/// dumped in tests/data/BG_RAW.bin) on four walls, u 0..0.4 across each like
/// ScummVM's sky cube. Only the bottom rows hold mountains.
pub fn backdrop_mesh(panorama: Option<&[u8]>, sky: bool) -> Mesh {
    let mut out = Builder::default();
    if sky {
        const FAR: f32 = 3000.0;
        let corner = |i: usize| {
            [i & 1, i >> 1 & 1, i >> 2 & 1].map(|b| if b == 1 { FAR } else { -FAR })
        };
        for q in [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]] {
            out.quad(q.map(corner), 0, 0, SKY);
        }
    }
    const WALL: f32 = 900.0;
    // Puts the mountain band at the same angular height as ScummVM.
    const HT: f32 = 90.0;
    const ROWS: usize = 18;
    const STRIDE: usize = 1008;
    const UW: usize = 403;
    let Some(idx) = panorama else { return out.mesh() };
    for (r, row) in idx.chunks_exact(STRIDE).take(ROWS).enumerate() {
        let y0 = (ROWS - r) as f32 * HT / ROWS as f32;
        let y1 = y0 - HT / ROWS as f32;
        let mut x = 0;
        while x < UW {
            let c = row[x] & 0x0F;
            let run = row[x..UW].iter().take_while(|&&p| p & 0x0F == c).count();
            if c != 0 {
                let u0 = (x as f32 / UW as f32 - 0.5) * 2.0 * WALL;
                let u1 = ((x + run) as f32 / UW as f32 - 0.5) * 2.0 * WALL;
                for q in [
                    [[u0, y0, -WALL], [u1, y0, -WALL], [u1, y1, -WALL], [u0, y1, -WALL]],
                    [[u1, y0, WALL], [u0, y0, WALL], [u0, y1, WALL], [u1, y1, WALL]],
                    [[-WALL, y0, u1], [-WALL, y0, u0], [-WALL, y1, u0], [-WALL, y1, u1]],
                    [[WALL, y0, u0], [WALL, y0, u1], [WALL, y1, u1], [WALL, y1, u0]],
                ] {
                    out.quad(q, PANORAMA + c as u32, 0, 0);
                }
            }
            x += run;
        }
    }
    out.mesh()
}
