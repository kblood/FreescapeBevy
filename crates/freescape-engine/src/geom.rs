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
    /// Second dither colour (ScummVM _colorPair): 0 = flat face. When set,
    /// `colour` is the primary EGA index and this is the secondary.
    pub colour2: u8,
    /// True for cube (type 1) faces: after the uniform winding flip they
    /// are outward and render with Face::Front culling.
    pub cube: bool,
    /// True for pyramid (types 4-9) faces: also outward after the flip
    /// (winding_audit), so they cull Face::Front too; polygons and
    /// rectangles are double-sided in both engines and stay unculled.
    pub pyramid: bool,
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
    out.push(Tri { v: [a, b, c], colour, colour2: 0, cube: false, pyramid: false });
    out.push(Tri { v: [a, c, d], colour, colour2: 0, cube: false, pyramid: false });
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

/// Pyramids (types 4–9). ScummVM builds 8 vertices: base quad (0–3) on one
/// face of the box, apex quad (4–7) offset on the opposite side. Faces:
/// sides 0–3, base 4, apex 5.
///
/// NOTE: ordinate interpretation per ScummVM renderPyramid. The ordinate
/// bytes are raw units in the plane perpendicular to the pyramid direction.
fn pyramid(out: &mut Vec<Tri>, o: &FObject, scale: u8) {
    let first = out.len();
    let ([ox, oy, oz], [sx, sy, sz]) = origin_size(o, scale);
    let x1 = ox + sx;
    let y1 = oy + sy;
    let z1 = oz + sz;

    // World-Z flip parity (JS flipZAxisCM): north/south apex pyramids swap
    // type — 8 (base on the min-z face) becomes 9 and vice versa — so the
    // apex still points along the same physical CM direction in the flipped
    // frame. The JS side does exactly this swap, plus a colors[0] <->
    // colors[2] swap (the renderer's side-index convention renumbers the
    // +/-Y faces; see the colour buffer below).
    let t = match o.obj_type {
        8 => 9,
        9 => 8,
        t => t,
    };
    // JS flipZAxisCM mirrors the top-quad Z ordinates for types 4-7 within
    // the box, SIMULTANEOUSLY (JS uses temp vars): ord[1] = sz - ord[3],
    // ord[3] = sz - ord[1]. The swap restores the ord[1]=back / ord[3]=front
    // edge convention the renderer's side numbering assumes; mirroring alone
    // twists sides 0/2 into non-planar quads (the JS field notes' "wrong
    // base shape" reports for well tops, wizard roofs, hay-barn lean-tos).
    // The type check is POST-swap: original 8/9 are now 9/8 and skip it.
    let szw = wc(o.size_units[2], scale);
    let mirror = (4..=7).contains(&t) && o.ordinates.len() >= 4;
    let om = |i: usize| -> f32 {
        if mirror {
            match i {
                1 => szw - ord(o, 3, scale),
                3 => szw - ord(o, 1, scale),
                _ => ord(o, i, scale),
            }
        } else {
            ord(o, i, scale)
        }
    };

    // Base quad vertices 0–3 and apex vertices 4–7, per ScummVM type switch.
    // All six types: base on one side, apex rectangle on the other.
    let (base, apex): ([[f32; 3]; 4], [[f32; 3]; 4]) = match t {
        4 => {
            // East: base on x=ox plane, apex at x=x1 with (y,z) from ordinates
            (
                [[ox, oy, oz], [ox, oy, z1], [ox, y1, z1], [ox, y1, oz]],
                [
                    [x1, oy + om(0), oz + om(3)],
                    [x1, oy + om(2), oz + om(3)],
                    [x1, oy + om(2), oz + om(1)],
                    [x1, oy + om(0), oz + om(1)],
                ],
            )
        }
        5 => {
            // West: base on x=x1, apex at x=ox
            (
                [[x1, oy, oz], [x1, y1, oz], [x1, y1, z1], [x1, oy, z1]],
                [
                    [ox, oy + om(0), oz + om(1)],
                    [ox, oy + om(2), oz + om(1)],
                    [ox, oy + om(2), oz + om(3)],
                    [ox, oy + om(0), oz + om(3)],
                ],
            )
        }
        6 => {
            // Up: base on y=oy, apex at y=y1
            (
                [[ox, oy, oz], [x1, oy, oz], [x1, oy, z1], [ox, oy, z1]],
                [
                    [ox + om(0), y1, oz + om(1)],
                    [ox + om(2), y1, oz + om(1)],
                    [ox + om(2), y1, oz + om(3)],
                    [ox + om(0), y1, oz + om(3)],
                ],
            )
        }
        7 => {
            // Down: base on y=y1, apex at y=oy
            (
                [[x1, y1, oz], [ox, y1, oz], [ox, y1, z1], [x1, y1, z1]],
                [
                    [ox + om(2), oy, oz + om(1)],
                    [ox + om(0), oy, oz + om(1)],
                    [ox + om(0), oy, oz + om(3)],
                    [ox + om(2), oy, oz + om(3)],
                ],
            )
        }
        8 => {
            // North: base on z=oz, apex at z=z1
            (
                [[ox, y1, oz], [x1, y1, oz], [x1, oy, oz], [ox, oy, oz]],
                [
                    [ox + om(0), oy + om(3), z1],
                    [ox + om(2), oy + om(3), z1],
                    [ox + om(2), oy + om(1), z1],
                    [ox + om(0), oy + om(1), z1],
                ],
            )
        }
        9 => {
            // South: base on z=z1, apex at z=oz
            (
                [[ox, oy, z1], [x1, oy, z1], [x1, y1, z1], [ox, y1, z1]],
                [
                    [ox + om(0), oy + om(1), oz],
                    [ox + om(2), oy + om(1), oz],
                    [ox + om(2), oy + om(3), oz],
                    [ox + om(0), oy + om(3), oz],
                ],
            )
        }
        _ => return,
    };

    // World-Z flip parity: for the ORIGINAL N/S pyramids (8/9) JS swaps
    // colors[0] <-> colors[2] — after the type swap the renderer's side-index
    // convention renumbers the +/-Y faces, and the swap keeps the artist's
    // "top face colour" on the +Y face.
    let mut cbuf = [0u8; 6];
    for (i, v) in o.colors.iter().enumerate().take(6) {
        cbuf[i] = *v;
    }
    if o.obj_type == 8 || o.obj_type == 9 {
        cbuf.swap(0, 2);
    }
    let c = &cbuf;
    let (b, a) = (base, apex);
    // Four sloped sides, each connecting base edge i → apex edge i.
    for i in 0..4 {
        let j = (i + 1) % 4;
        quad(out, a[i], a[j], b[j], b[i], c[i]);
    }
    // colours[4]: base quad
    quad(out, b[0], b[1], b[2], b[3], c[4]);
    // colours[5]: apex quad
    quad(out, a[3], a[2], a[1], a[0], c[5]);
    for t in &mut out[first..] {
        t.pyramid = true;
    }
}

/// Rectangle (type 3): a flat plane. The zero-size axis picks the plane.
/// Two-sided: colours[0] front, colours[1] back.
fn rectangle(out: &mut Vec<Tri>, o: &FObject, scale: u8) {
    let ([ox, oy, oz], [sx, sy, sz]) = origin_size(o, scale);
    let x1 = ox + sx;
    let y1 = oy + sy;
    let z1 = oz + sz;
    let (c0, c1) = (o.colors[0], *o.colors.get(1).unwrap_or(&o.colors[0]));
    if sx == 0.0 {
        // YZ plane
        quad(out, [ox, oy, oz], [ox, oy, z1], [ox, y1, z1], [ox, y1, oz], c0);
        quad(out, [ox, y1, oz], [ox, y1, z1], [ox, oy, z1], [ox, oy, oz], c1);
    } else if sy == 0.0 {
        // XZ plane (floor/ceiling). ScummVM renderRectangle draws both
        // faces coplanar with opposite winding and face-culls, so from
        // above the i==1 quad (colours[1]) is the visible one - the
        // area-1 water plate shows blue (colours[1]=14 -> EGA blue),
        // not black (colours[0]). Our unculled quads resolve by draw
        // order (first wins at equal depth), and the first quad is the
        // up-facing one after build_area's flip, so colours[1] must go
        // on the first quad (turn 93).
        quad(out, [ox, oy, oz], [x1, oy, oz], [x1, oy, z1], [ox, oy, z1], c1);
        quad(out, [ox, oy, z1], [x1, oy, z1], [x1, oy, oz], [ox, oy, z1], c0);
    } else {
        // XY plane
        quad(out, [ox, oy, oz], [ox, y1, oz], [x1, y1, oz], [x1, oy, oz], c0);
        quad(out, [x1, oy, oz], [x1, y1, oz], [ox, y1, oz], [ox, oy, oz], c1);
    }
}

/// Polygons (types 10–14): vertices are absolute ordinates (3 bytes each,
/// in metres after scaling). Fan-triangulated from vertex 0.
/// Line (10) is two-sided like a rectangle: colours[0]/colours[1].
fn polygon(out: &mut Vec<Tri>, o: &FObject, scale: u8) {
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
    // Line (type 10) with exactly two ordinates: a fan needs >= 3 vertices,
    // so extrude the segment into a thin quad along the zero-thickness axis
    // (size_units == 0, else x). Without this the drawbridge frame bars
    // (ids 21/22 — the stage-2 "open gate" look) rendered as NOTHING: the
    // plaque shot hid panel 19 and the user saw the gate simply vanish
    // (turn 16 playtest).
    let mut verts = verts;
    if verts.len() == 2 {
        let ax = o.size_units.iter().position(|s| *s == 0).unwrap_or(0);
        // Chain diameter parity: JS vr-render.js renders type-10 lines (the
        // drawbridge CHAINS, ids 21/22) as a TubeGeometry with tubeRad 1
        // game unit ~ 7 cm thick; 1 m = 8.26 world units here, so 7 cm
        // = 0.58. The first extrusion used 2.0 (~24 cm) and read as
        // "too wide chains" in playtest (turn 16).
        let w = 0.58f32;
        let (v0, v1) = (verts[0], verts[1]);
        let mut v0w = v0;
        let mut v1w = v1;
        v0w[ax] += w;
        v1w[ax] += w;
        verts = vec![v0, v0w, v1w, v1];
    }
    let c0 = o.colors[0];
    let c1 = *o.colors.get(1).unwrap_or(&o.colors[0]);
    // Front fan
    for i in 1..verts.len() - 1 {
        out.push(Tri { v: [verts[0], verts[i], verts[i + 1]], colour: c0, colour2: 0, cube: false, pyramid: false });
    }
    // Back fan (reversed winding), two-sided objects only when a 2nd colour exists
    if o.obj_type == 10 || o.colors.len() > 1 {
        for i in 1..verts.len() - 1 {
            out.push(Tri { v: [verts[0], verts[i + 1], verts[i]], colour: c1, colour2: 0, cube: false, pyramid: false });
        }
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
                });
                continue;
            }
        }
        let mc = freescape_data::spfx_lookup(remaps, mapped(t.colour, color_map));
        groups[(mc as usize) % 16].push(Tri { v: [t.v[0], t.v[2], t.v[1]], colour: mc, colour2: 0, cube: t.cube, pyramid: t.pyramid });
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

    #[test]
    fn winding_audit_report() {
        println!("cube {:?}", counts(&mk(1, [10, 10, 10], [4, 4, 4], vec![1, 2, 3, 4, 5, 6], vec![])));
        println!("rect {:?}", counts(&mk(3, [10, 10, 10], [4, 4, 4], vec![1, 1], vec![])));
        println!("pyr4 {:?}", counts(&mk(4, [10, 10, 10], [4, 4, 4], vec![1, 2, 3, 4, 5, 6], vec![1, 1, 2, 2])));
        println!("pyr8 {:?}", counts(&mk(8, [10, 10, 10], [4, 4, 4], vec![1, 2, 3, 4, 5, 6], vec![1, 1, 2, 2])));
        println!("poly10 {:?}", counts(&mk(10, [0, 0, 0], [0, 0, 0], vec![1, 2], vec![32, 32, 32, 96, 32, 32, 96, 96, 32, 32, 96, 32])));
    }
}
