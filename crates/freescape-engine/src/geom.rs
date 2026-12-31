//! Geometry builder: Freescape objects → triangles with EGA colour indices.
//!
//! Face/colour assignments mirror ScummVM `freescape/gfx.cpp`:
//! - Cube: colours[0..5] = west, east, bottom, top, north, south
//! - Pyramid (types 4–9): colours[0..3] = the four sloped faces around the
//!   base→apex ring, colours[4] = base, colours[5] = apex quad
//! - Rectangle/Line/Polygon: colours[0] front, colours[1] back (two-sided)
//!
//! World coordinates: `raw_unit * 32 / max(1, scale)` (freescape_data::world_coord),
//! divided by 32 again into metres so 1 unit ≈ 1 Freescape pixel-ish tile.

use freescape_data::{FObject, world_coord};

/// One triangle: three positions (x, y, z in metres) + EGA colour index.
#[derive(Clone, Copy, Debug)]
pub struct Tri {
    pub v: [[f32; 3]; 3],
    pub colour: u8,
    /// Second colour of the checker (ScummVM _colorPair), black too; the same as `colour` on a
    /// plain face.
    pub colour2: u8,
    /// True for cube (type 1) faces: after the uniform winding flip they
    /// are outward and render with Face::Front culling.
    pub cube: bool,
    /// True for pyramid (types 4-9) faces: also outward after the flip
    /// (winding_audit), so they cull Face::Front too.
    pub pyramid: bool,
    /// One side of a rectangle or polygon: seen only from where it looks clockwise. The other side
    /// has its own colour, or none and is seen through.
    pub one_way: bool,
}

/// All triangles of one area, grouped by EGA colour index (0..=15).
pub type ColourGroups = Vec<Vec<Tri>>;

fn wc(raw: u8, scale: u8) -> f32 {
    (world_coord(raw, scale) / 32.0) as f32
}

/// Origin/size of an object in metres.
fn origin_size(o: &FObject, scale: u8) -> ([f32; 3], [f32; 3]) {
    let mut o3 = [wc(o.pos_units[0], scale), wc(o.pos_units[1], scale), wc(o.pos_units[2], scale)];
    let s3 = [wc(o.size_units[0], scale), wc(o.size_units[1], scale), wc(o.size_units[2], scale)];
    // World-Z flip (parity with JS flipZAxisCM, vr-game.js:241): every object
    // gets origin[2] = -(origin[2] + size[2]). Done once here at the geometry
    // boundary so the Bevy camera (facing -Z) sees the castle exactly like
    // the JS reference does after its own flip.
    o3[2] = -(o3[2] + s3[2]);
    (o3, s3)
}

/// A quad as two triangles (v0,v1,v2 + v0,v2,v3), CCW winding as seen from
/// the direction Freescape/ScummVM renders it.
fn quad(out: &mut Vec<Tri>, a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3], colour: u8) {
    out.push(Tri { v: [a, b, c], colour, colour2: colour, cube: false, pyramid: false, one_way: false });
    out.push(Tri { v: [a, c, d], colour, colour2: colour, cube: false, pyramid: false, one_way: false });
}

/// Cube (type 1): six faces, one colour each, matching ScummVM renderCube.
fn cube(out: &mut Vec<Tri>, o: &FObject, scale: u8) {
    let first = out.len();
    let ([ox, oy, oz], [sx, sy, sz]) = origin_size(o, scale);
    let x1 = ox + sx;
    let y1 = oy + sy;
    let z1 = oz + sz;
    let c = &o.colors;
    // colours[0]: west face (x = ox)
    quad(out, [ox, oy, oz], [ox, oy, z1], [ox, y1, z1], [ox, y1, oz], c[0]);
    // colours[1]: east face (x = x1)
    quad(out, [x1, y1, oz], [x1, y1, z1], [x1, oy, z1], [x1, oy, oz], c[1]);
    // colours[2]: bottom (y = oy)
    quad(out, [x1, oy, oz], [x1, oy, z1], [ox, oy, z1], [ox, oy, oz], c[2]);
    // colours[3]: top (y = y1)
    quad(out, [ox, y1, oz], [ox, y1, z1], [x1, y1, z1], [x1, y1, oz], c[3]);
    // colours[4]/[5] swap under the z-flip: ScummVM face 4 sits at the
    // raw-z origin (our z1, the near face) and face 5 at raw-z+size
    // (our oz, the far face). Verified turn 101: the wall id 10 rendered
    // its far face (row 21) instead of the near face (row 17).
    // colours[4]: raw north (z = z1)
    quad(out, [ox, y1, z1], [ox, oy, z1], [x1, oy, z1], [x1, y1, z1], c[4]);
    // colours[5]: raw south (z = oz)
    quad(out, [ox, oy, oz], [ox, y1, oz], [x1, y1, oz], [x1, oy, oz], c[5]);
    for t in &mut out[first..] {
        t.cube = true;
    }
}

/// Ordinate access with bounds guard (raw bytes → metres).
fn ord(o: &FObject, i: usize, scale: u8) -> f32 {
    o.ordinates.get(i).map(|v| wc(*v, scale)).unwrap_or(0.0)
}

/// Pyramids (types 4–9), built in the original's own frame as ScummVM's renderPyramid does (base
/// 0-3, top 4-7; sides, base, top), and mirrored in z at the end, which leaves each colour on its
/// side. The mirror also turns the winding, so the corners are taken backwards.
fn pyramid(out: &mut Vec<Tri>, o: &FObject, scale: u8) {
    let at = o.pos_units.map(|r| wc(r, scale));
    let [sx, sy, sz] = o.size_units.map(|r| wc(r, scale));
    let [a, b, c, d] = [0, 1, 2, 3].map(|i| ord(o, i, scale));
    let corners = match o.obj_type {
        4 => [
            [0.0, 0.0, sz], [0.0, sy, sz], [0.0, sy, 0.0], [0.0, 0.0, 0.0],
            [sx, a, d], [sx, c, d], [sx, c, b], [sx, a, b],
        ],
        5 => [
            [sx, 0.0, 0.0], [sx, sy, 0.0], [sx, sy, sz], [sx, 0.0, sz],
            [0.0, a, b], [0.0, c, b], [0.0, c, d], [0.0, a, d],
        ],
        6 => [
            [0.0, 0.0, 0.0], [sx, 0.0, 0.0], [sx, 0.0, sz], [0.0, 0.0, sz],
            [a, sy, b], [c, sy, b], [c, sy, d], [a, sy, d],
        ],
        7 => [
            [sx, sy, 0.0], [0.0, sy, 0.0], [0.0, sy, sz], [sx, sy, sz],
            [c, 0.0, b], [a, 0.0, b], [a, 0.0, d], [c, 0.0, d],
        ],
        8 => [
            [0.0, sy, 0.0], [sx, sy, 0.0], [sx, 0.0, 0.0], [0.0, 0.0, 0.0],
            [a, d, sz], [c, d, sz], [c, b, sz], [a, b, sz],
        ],
        9 => [
            [0.0, 0.0, sz], [sx, 0.0, sz], [sx, sy, sz], [0.0, sy, sz],
            [a, b, 0.0], [c, b, 0.0], [c, d, 0.0], [a, d, 0.0],
        ],
        _ => return,
    };
    let v = corners.map(|p| [at[0] + p[0], at[1] + p[1], -(at[2] + p[2])]);
    let faces = [[4, 5, 1, 0], [5, 6, 2, 1], [6, 7, 3, 2], [7, 4, 0, 3], [0, 1, 2, 3], [7, 6, 5, 4]];
    let first = out.len();
    for (face, &colour) in faces.iter().zip(&o.colors) {
        let [a, b, c, d] = face.map(|i: usize| v[i]);
        quad(out, d, c, b, a, colour);
    }
    for t in &mut out[first..] {
        t.pyramid = true;
    }
}

/// Rectangle (type 3): a flat plane. The zero-size axis picks the plane.
/// Each side has its own colour (ScummVM renderRectangle): colours[0] shows towards the smaller
/// x, y or z of the original, colours[1] towards the larger. Our z runs the other way.
fn rectangle(out: &mut Vec<Tri>, o: &FObject, scale: u8) {
    let first = out.len();
    let ([ox, oy, oz], [sx, sy, sz]) = origin_size(o, scale);
    let x1 = ox + sx;
    let y1 = oy + sy;
    let z1 = oz + sz;
    let (c0, c1) = (o.colors[0], *o.colors.get(1).unwrap_or(&o.colors[0]));
    // Towards the smaller x, y or z of ours.
    let (q, below, above) = if sx == 0.0 {
        ([[ox, oy, oz], [ox, oy, z1], [ox, y1, z1], [ox, y1, oz]], c0, c1)
    } else if sy == 0.0 {
        ([[ox, oy, oz], [x1, oy, oz], [x1, oy, z1], [ox, oy, z1]], c0, c1)
    } else {
        ([[ox, oy, oz], [ox, y1, oz], [x1, y1, oz], [x1, oy, oz]], c1, c0)
    };
    quad(out, q[0], q[1], q[2], q[3], below);
    quad(out, q[3], q[2], q[1], q[0], above);
    for t in &mut out[first..] {
        t.one_way = true;
    }
}

/// Polygons (types 10–14): vertices are absolute ordinates (3 bytes each,
/// in metres after scaling). Fan-triangulated from vertex 0.
/// Line (10) is two-sided like a rectangle: colours[0]/colours[1].
fn polygon(out: &mut Vec<Tri>, o: &FObject, scale: u8) {
    let first = out.len();
    let n = o.ordinates.len() / 3;
    if n < 2 {
        return;
    }
    // World-Z flip parity (JS flipZAxisCM): types 10-14 store ordinates as
    // absolute world triples; JS negates every Z component (indices 2, 5, 8,
    // ...). Absolute coords — no origin coupling here.
    let verts: Vec<[f32; 3]> = (0..n)
        .map(|i| {
            [
                ord(o, i * 3, scale),
                ord(o, i * 3 + 1, scale),
                -ord(o, i * 3 + 2, scale),
            ]
        })
        .collect();
    // A line is one pixel wide in the original. Here: two crossed strips, 0.4 of a cell wide,
    // so that it is seen from every side and has the same look in rooms of every scale.
    if let [from, to] = verts[..] {
        let along = [0, 1, 2].map(|i| (to[i] - from[i]).abs());
        let longest = (0..3).max_by(|&i, &j| along[i].total_cmp(&along[j])).unwrap_or(0);
        for ax in (0..3).filter(|&ax| ax != longest) {
            let by = |mut p: [f32; 3], d: f32| {
                p[ax] += d / scale.max(1) as f32;
                p
            };
            let (a, b, c, d) = (by(from, -0.2), by(from, 0.2), by(to, 0.2), by(to, -0.2));
            quad(out, a, b, c, d, o.colors[0]);
            quad(out, d, c, b, a, *o.colors.get(1).unwrap_or(&o.colors[0]));
        }
        return;
    }
    let c0 = o.colors[0];
    let c1 = *o.colors.get(1).unwrap_or(&o.colors[0]);
    // Front fan
    for i in 1..verts.len() - 1 {
        out.push(Tri { v: [verts[0], verts[i], verts[i + 1]], colour: c0, colour2: c0, cube: false, pyramid: false, one_way: false });
    }
    // Back fan (reversed winding), two-sided objects only when a 2nd colour exists
    if o.colors.len() > 1 {
        for i in 1..verts.len() - 1 {
            out.push(Tri { v: [verts[0], verts[i + 1], verts[i]], colour: c1, colour2: c1, cube: false, pyramid: false, one_way: false });
        }
    }
    for t in &mut out[first..] {
        t.one_way = true;
    }
}

/// Build all triangles of an area, grouped by mapped EGA colour index.
/// Face colours go through the area's DB colour map (`map_ega_color`).
pub fn build_area(
    groups: &mut ColourGroups,
    o: &FObject,
    scale: u8,
    color_map: &[[u8; 4]],
    delta: [f32; 3],
    color_pairs: Option<&[u8; 16]>,
    remaps: &[(u8, u8)],
) {
    // NOTE: no file-flag skip here. Runtime visibility (obj_states, which
    // starts from the file flags) is the caller's filter — portals::surface::area_mesh
    // and the headless raster modes all gate on it. Skipping 0x80 objects
    // inside build_area meant FCL-revealed geometry (drawbridge slab 16 and
    // frame bars 21/22, turn 16) never rendered after its reveal.
    let mut tris: Vec<Tri> = Vec::new();
    match o.obj_type {
        1 => cube(&mut tris, o, scale),
        3 => rectangle(&mut tris, o, scale),
        4..=9 => pyramid(&mut tris, o, scale),
        10..=14 => polygon(&mut tris, o, scale),
        _ => {} // 0 entrance, 2 sensor, 15 group: no direct geometry
    }
    if delta != [0.0; 3] {
        // Group animation: shift every vertex (ScummVM Group::assemble moves
        // the origin for solids and the ordinates for polygons — a uniform
        // vertex shift is equivalent for both).
        for t in &mut tris {
            for v in &mut t.v {
                v[0] += delta[0];
                v[1] += delta[1];
                v[2] += delta[2];
            }
        }
    }
    for t in tris {
        // Key colour (raw index 0) is NEVER drawn — it is the transparency
        // key (field notes §4; the JS port suppresses it via cmKeySuppressed,
        // colorWrite/depthWrite off). Drawing it as black turns mostly-key
        // backdrop walls (e.g. global gid 156 colours [0,0,0,0,0,4]) into
        // black occluders that hide the whole scene.
        if t.colour == 0 {
            continue;
        }
        // ScummVM getRGBAtEGA: when the area's _colorPair for this raw
        // index is nonzero, the face dithers between the two mapped nibble
        // colours instead of using the flat mapped colour.
        if let Some(pairs) = color_pairs {
            let pair = pairs[(t.colour & 0x0F) as usize];
            if pair != 0 {
                let primary = freescape_data::spfx_lookup(remaps, mapped(pair & 0x0F, color_map));
                let secondary = freescape_data::spfx_lookup(remaps, mapped(pair >> 4, color_map));
                groups[(primary as usize) % 16].push(Tri {
                    // Uniform winding flip: the z-reflection in
                    // origin_size reverses every face relative to
                    // ScummVM's CW-front convention.
                    v: [t.v[0], t.v[2], t.v[1]],
                    colour: primary,
                    colour2: secondary,
                    cube: t.cube,
                    pyramid: t.pyramid,
                    one_way: t.one_way,
                });
                continue;
            }
        }
        let mc = freescape_data::spfx_lookup(remaps, mapped(t.colour, color_map));
        groups[(mc as usize) % 16].push(Tri { v: [t.v[0], t.v[2], t.v[1]], colour: mc, colour2: mc, cube: t.cube, pyramid: t.pyramid, one_way: t.one_way });
    }
}

/// Map a face colour index through the area's DB colour map into 0..=15.
pub fn mapped(colour: u8, color_map: &[[u8; 4]]) -> u8 {
    freescape_data::map_ega_color(color_map, colour & 0x0F)
}
#[cfg(test)]
mod winding_audit {
    use super::*;
    use freescape_data::objects::FObject;

    fn mk(t: u8, pos: [u8; 3], size: [u8; 3], colors: Vec<u8>, ords: Vec<u8>) -> FObject {
        FObject {
            obj_type: t,
            flags: 0,
            id: 1,
            pos_units: pos,
            size_units: size,
            colors,
            ordinates: ords,
            child_ids: Vec::new(),
            offset1: [0; 3],
            offset2: [0; 3],
            group_ops: Vec::new(),
            fcl_bytes: Vec::new(),
        }
    }

    // Count tris whose winding normal points away from the tri centroid
    // relative to the object centre (outward) vs into it (inward).
    fn counts(o: &FObject) -> (usize, usize) {
        let color_map: [[u8; 4]; 15] = [[0, 0, 0, 0]; 15];
        let mut groups: Vec<Vec<Tri>> = vec![Vec::new(); 16];
        build_area(&mut groups, o, 1, &color_map, [0.0; 3], None, &[]);
        let mut all: Vec<&Tri> = groups.iter().flat_map(|g| g.iter()).collect();
        if all.is_empty() {
            return (0, 0);
        }
        // Reference centre: mean of all tri centroids (flip-invariant).
        let mut oc = [0.0; 3];
        for t in &all {
            oc[0] += (t.v[0][0] + t.v[1][0] + t.v[2][0]) / 3.0;
            oc[1] += (t.v[0][1] + t.v[1][1] + t.v[2][1]) / 3.0;
            oc[2] += (t.v[0][2] + t.v[1][2] + t.v[2][2]) / 3.0;
        }
        let n_all = all.len() as f32;
        oc = [oc[0] / n_all, oc[1] / n_all, oc[2] / n_all];
        let (mut out, mut inn) = (0, 0);
        for t in &all {
            let c = [(t.v[0][0] + t.v[1][0] + t.v[2][0]) / 3.0,
                     (t.v[0][1] + t.v[1][1] + t.v[2][1]) / 3.0,
                     (t.v[0][2] + t.v[1][2] + t.v[2][2]) / 3.0];
            let e1 = [t.v[1][0] - t.v[0][0], t.v[1][1] - t.v[0][1], t.v[1][2] - t.v[0][2]];
            let e2 = [t.v[2][0] - t.v[0][0], t.v[2][1] - t.v[0][1], t.v[2][2] - t.v[0][2]];
            let n = [e1[1] * e2[2] - e1[2] * e2[1],
                     e1[2] * e2[0] - e1[0] * e2[2],
                     e1[0] * e2[1] - e1[1] * e2[0]];
            let dot = n[0] * (c[0] - oc[0]) + n[1] * (c[1] - oc[1]) + n[2] * (c[2] - oc[2]);
            if dot > 0.0 { out += 1; } else if dot < 0.0 { inn += 1; }
        }
        (out, inn)
    }

    #[test]
    fn all_cube_faces_wind_the_same_way() {
        let cube = mk(1, [10, 10, 10], [4, 4, 4], vec![1, 2, 3, 4, 5, 6], vec![]);
        // Clockwise from outside, so Face::Front is the side to cull.
        assert_eq!(counts(&cube), (0, 12));
    }

    /// The direction a triangle is seen from.
    fn seen_from(t: &Tri) -> [f32; 3] {
        let [a, b, c] = t.v;
        let (e, f) = ([0, 1, 2].map(|i| c[i] - a[i]), [0, 1, 2].map(|i| b[i] - a[i]));
        [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]]
    }

    /// Each colour with the direction it is seen from.
    fn sides(o: &FObject) -> Vec<(u8, [f32; 3])> {
        let mut groups: Vec<Vec<Tri>> = vec![Vec::new(); 16];
        build_area(&mut groups, o, 1, &[], [0.0; 3], None, &[]);
        let mut all: Vec<_> = groups
            .iter()
            .flatten()
            .map(|t| {
                assert!(t.one_way);
                (t.colour, seen_from(t).map(|x| if x == 0.0 { 0.0 } else { x.signum() }))
            })
            .collect();
        all.sort_by_key(|(c, _)| *c);
        all.dedup();
        all
    }

    #[test]
    fn each_side_of_a_flat_object_has_its_own_colour() {
        let (one, two) = (1, 2);
        let rect = |size| sides(&mk(3, [10, 10, 10], size, vec![1, 2], vec![]));
        assert_eq!(rect([0, 4, 4]), [(one, [-1.0, 0.0, 0.0]), (two, [1.0, 0.0, 0.0])]);
        assert_eq!(rect([4, 0, 4]), [(one, [0.0, -1.0, 0.0]), (two, [0.0, 1.0, 0.0])]);
        assert_eq!(rect([4, 4, 0]), [(one, [0.0, 0.0, 1.0]), (two, [0.0, 0.0, -1.0])]);
        let polygon = mk(12, [1, 1, 5], [4, 4, 0], vec![1, 2], vec![1, 1, 5, 5, 1, 5, 5, 5, 5, 1, 5, 5]);
        assert_eq!(sides(&polygon), [(one, [0.0, 0.0, 1.0]), (two, [0.0, 0.0, -1.0])]);
        // Without a colour a side is seen through.
        assert_eq!(sides(&mk(3, [10, 10, 10], [0, 4, 4], vec![0, 2], vec![])), [(two, [1.0, 0.0, 0.0])]);
    }

    /// Every pyramid shows its six colours where the original does, all of them outwards.
    #[test]
    fn pyramid_colours_are_on_their_sides() {
        // Axis and direction of sides 0-3, base and top in the original's frame.
        type Sides = [(usize, f32); 6];
        let (x, y, z) = (0, 1, 2);
        let all: [(u8, Sides); 6] = [
            (4, [(z, 1.0), (y, 1.0), (z, -1.0), (y, -1.0), (x, -1.0), (x, 1.0)]),
            (5, [(z, -1.0), (y, 1.0), (z, 1.0), (y, -1.0), (x, 1.0), (x, -1.0)]),
            (6, [(z, -1.0), (x, 1.0), (z, 1.0), (x, -1.0), (y, -1.0), (y, 1.0)]),
            (7, [(z, -1.0), (x, -1.0), (z, 1.0), (x, 1.0), (y, 1.0), (y, -1.0)]),
            (8, [(y, 1.0), (x, 1.0), (y, -1.0), (x, -1.0), (z, -1.0), (z, 1.0)]),
            (9, [(y, -1.0), (x, 1.0), (y, 1.0), (x, -1.0), (z, 1.0), (z, -1.0)]),
        ];
        for (kind, order) in all {
            let o = mk(kind, [10, 10, 10], [9, 9, 9], vec![1, 2, 3, 4, 5, 6], vec![1, 1, 8, 8]);
            let mut groups: Vec<Vec<Tri>> = vec![Vec::new(); 16];
            build_area(&mut groups, &o, 1, &[], [0.0; 3], None, &[]);
            for (i, (axis, way)) in order.into_iter().enumerate() {
                assert_eq!(groups[i + 1].len(), 2, "type {kind} colour {i}");
                for t in &groups[i + 1] {
                    let n = seen_from(t);
                    let way = if axis == 2 { -way } else { way };
                    let largest = n.iter().fold(0.0f32, |m, v| m.max(v.abs()));
                    assert!(n[axis] * way > 0.99 * largest, "type {kind} colour {i}: {n:?}");
                }
            }
        }
    }

    #[test]
    fn winding_audit_report() {
        println!("cube {:?}", counts(&mk(1, [10, 10, 10], [4, 4, 4], vec![1, 2, 3, 4, 5, 6], vec![])));
        println!("rect {:?}", counts(&mk(3, [10, 10, 10], [4, 4, 4], vec![1, 1], vec![])));
        println!("pyr4 {:?}", counts(&mk(4, [10, 10, 10], [4, 4, 4], vec![1, 2, 3, 4, 5, 6], vec![1, 1, 2, 2])));
        println!("pyr8 {:?}", counts(&mk(8, [10, 10, 10], [4, 4, 4], vec![1, 2, 3, 4, 5, 6], vec![1, 1, 2, 2])));
        println!("poly10 {:?}", counts(&mk(10, [0, 0, 0], [0, 0, 0], vec![1, 2], vec![32, 32, 32, 96, 32, 32, 96, 96, 32, 32, 96, 32])));
    }
}
