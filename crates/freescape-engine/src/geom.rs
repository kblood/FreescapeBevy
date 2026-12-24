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
}

/// All triangles of one area, grouped by EGA colour index (0..=15).
pub type ColourGroups = Vec<Vec<Tri>>;

fn wc(raw: u8, scale: u8) -> f32 {
    (world_coord(raw, scale) / 32.0) as f32
}

/// Origin/size of an object in metres.
fn origin_size(o: &FObject, scale: u8) -> ([f32; 3], [f32; 3]) {
    let o3 = [wc(o.pos_units[0], scale), wc(o.pos_units[1], scale), wc(o.pos_units[2], scale)];
    let s3 = [wc(o.size_units[0], scale), wc(o.size_units[1], scale), wc(o.size_units[2], scale)];
    (o3, s3)
}

/// A quad as two triangles (v0,v1,v2 + v0,v2,v3), CCW winding as seen from
/// the direction Freescape/ScummVM renders it.
fn quad(out: &mut Vec<Tri>, a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3], colour: u8) {
    out.push(Tri { v: [a, b, c], colour });
    out.push(Tri { v: [a, c, d], colour });
}

/// Cube (type 1): six faces, one colour each, matching ScummVM renderCube.
fn cube(out: &mut Vec<Tri>, o: &FObject, scale: u8) {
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
    // colours[4]: north (z = oz)
    quad(out, [ox, y1, oz], [x1, y1, oz], [x1, oy, oz], [ox, oy, oz], c[4]);
    // colours[5]: south (z = z1)
    quad(out, [ox, oy, z1], [x1, oy, z1], [x1, y1, z1], [ox, y1, z1], c[5]);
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
    let ([ox, oy, oz], [sx, sy, sz]) = origin_size(o, scale);
    let x1 = ox + sx;
    let y1 = oy + sy;
    let z1 = oz + sz;

    // Base quad vertices 0–3 and apex vertices 4–7, per ScummVM type switch.
    // All six types: base on one side, apex rectangle on the other.
    let (base, apex): ([[f32; 3]; 4], [[f32; 3]; 4]) = match o.obj_type {
        4 => {
            // East: base on x=ox plane, apex at x=x1 with (y,z) from ordinates
            (
                [[ox, oy, oz], [ox, oy, z1], [ox, y1, z1], [ox, y1, oz]],
                [
                    [x1, oy + ord(o, 0, scale), oz + ord(o, 3, scale)],
                    [x1, oy + ord(o, 2, scale), oz + ord(o, 3, scale)],
                    [x1, oy + ord(o, 2, scale), oz + ord(o, 1, scale)],
                    [x1, oy + ord(o, 0, scale), oz + ord(o, 1, scale)],
                ],
            )
        }
        5 => {
            // West: base on x=x1, apex at x=ox
            (
                [[x1, oy, oz], [x1, y1, oz], [x1, y1, z1], [x1, oy, z1]],
                [
                    [ox, oy + ord(o, 0, scale), oz + ord(o, 1, scale)],
                    [ox, oy + ord(o, 2, scale), oz + ord(o, 1, scale)],
                    [ox, oy + ord(o, 2, scale), oz + ord(o, 3, scale)],
                    [ox, oy + ord(o, 0, scale), oz + ord(o, 3, scale)],
                ],
            )
        }
        6 => {
            // Up: base on y=oy, apex at y=y1
            (
                [[ox, oy, oz], [x1, oy, oz], [x1, oy, z1], [ox, oy, z1]],
                [
                    [ox + ord(o, 0, scale), y1, oz + ord(o, 1, scale)],
                    [ox + ord(o, 2, scale), y1, oz + ord(o, 1, scale)],
                    [ox + ord(o, 2, scale), y1, oz + ord(o, 3, scale)],
                    [ox + ord(o, 0, scale), y1, oz + ord(o, 3, scale)],
                ],
            )
        }
        7 => {
            // Down: base on y=y1, apex at y=oy
            (
                [[x1, y1, oz], [ox, y1, oz], [ox, y1, z1], [x1, y1, z1]],
                [
                    [ox + ord(o, 2, scale), oy, oz + ord(o, 1, scale)],
                    [ox + ord(o, 0, scale), oy, oz + ord(o, 1, scale)],
                    [ox + ord(o, 0, scale), oy, oz + ord(o, 3, scale)],
                    [ox + ord(o, 2, scale), oy, oz + ord(o, 3, scale)],
                ],
            )
        }
        8 => {
            // North: base on z=oz, apex at z=z1
            (
                [[ox, y1, oz], [x1, y1, oz], [x1, oy, oz], [ox, oy, oz]],
                [
                    [ox + ord(o, 0, scale), oy + ord(o, 3, scale), z1],
                    [ox + ord(o, 2, scale), oy + ord(o, 3, scale), z1],
                    [ox + ord(o, 2, scale), oy + ord(o, 1, scale), z1],
                    [ox + ord(o, 0, scale), oy + ord(o, 1, scale), z1],
                ],
            )
        }
        9 => {
            // South: base on z=z1, apex at z=oz
            (
                [[ox, oy, z1], [x1, oy, z1], [x1, y1, z1], [ox, y1, z1]],
                [
                    [ox + ord(o, 0, scale), oy + ord(o, 1, scale), oz],
                    [ox + ord(o, 2, scale), oy + ord(o, 1, scale), oz],
                    [ox + ord(o, 2, scale), oy + ord(o, 3, scale), oz],
                    [ox + ord(o, 0, scale), oy + ord(o, 3, scale), oz],
                ],
            )
        }
        _ => return,
    };

    let c = &o.colors;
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
        // XZ plane (floor/ceiling)
        quad(out, [ox, oy, oz], [x1, oy, oz], [x1, oy, z1], [ox, oy, z1], c0);
        quad(out, [ox, oy, z1], [x1, oy, z1], [x1, oy, oz], [ox, oy, oz], c1);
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
    if n < 3 {
        return;
    }
    let verts: Vec<[f32; 3]> = (0..n)
        .map(|i| [ord(o, i * 3, scale), ord(o, i * 3 + 1, scale), ord(o, i * 3 + 2, scale)])
        .collect();
    let c0 = o.colors[0];
    let c1 = *o.colors.get(1).unwrap_or(&o.colors[0]);
    // Front fan
    for i in 1..verts.len() - 1 {
        out.push(Tri { v: [verts[0], verts[i], verts[i + 1]], colour: c0 });
    }
    // Back fan (reversed winding), two-sided objects only when a 2nd colour exists
    if o.obj_type == 10 || o.colors.len() > 1 {
        for i in 1..verts.len() - 1 {
            out.push(Tri { v: [verts[0], verts[i + 1], verts[i]], colour: c1 });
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
) {
    // Skip objects that are invisible at runtime but visible in the file
    // (0x80 = initially invisible: rendered only after FCL reveals them —
    // milestone 2 handles that; for now they stay hidden).
    if o.initially_invisible() {
        return;
    }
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
        let mc = mapped(t.colour, color_map);
        groups[(mc as usize) % 16].push(Tri { v: t.v, colour: mc });
    }
}

/// Map a face colour index through the area's DB colour map into 0..=15.
pub fn mapped(colour: u8, color_map: &[[u8; 4]]) -> u8 {
    freescape_data::map_ega_color(color_map, colour & 0x0F)
}