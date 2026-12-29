//! Which doorways of a room can be looked through right now, and where the
//! room behind each belongs. A port of the rules in the ThreeJS version
//! (vr-portals.js, vr-render.js assignPortalApertures, castle-ir.js).
//!
//! All positions are in the room's own mesh units with z already flipped.

use bevy::prelude::*;
use freescape_data::{AreaView, FObject, ObjState, ObjectConnection, object_connections, world_coord};
use std::collections::HashMap;

use super::surface::object_tris;
use crate::{AreaData, GameData, GameState};

/// One unit of the original game in mesh units.
pub const UNIT: f32 = 1.0 / 32.0;

/// Raw coordinate byte of an entrance meaning "keep the current one".
const KEEP: u8 = 255;

/// Doorways whose entrance lies exactly in the plane of the way back, so the
/// geometry cannot tell the direction, and where the default is known wrong
/// (vr-portals.js TIE_BREAK_FLIPS).
const TIE_BREAK_FLIPS: [(u8, u8); 2] = [(68, 5), (3, 2)];

/// A doorway one can look through.
#[derive(Debug, Clone, PartialEq)]
pub struct Opening {
    /// The object that takes the player through.
    pub object: u8,
    pub to_area: u8,
    /// Outline of the hole: convex, planar, upright.
    pub shape: Vec<Vec3>,
    /// Centre of the trigger object.
    pub centre: Vec3,
    /// The axis across the doorway: 0 = x, 2 = z.
    pub axis: usize,
    /// The black panel this doorway borrows as its hole, if its own object is
    /// a coloured frame piece.
    pub panel: Option<u8>,
    /// Pose of the far room, seen from the low and from the high side.
    pub place: [Transform; 2],
}

impl Opening {
    /// The side of the doorway `eye` is on, as an index into `place`.
    pub fn side(&self, eye: Vec3) -> usize {
        (eye[self.axis] >= self.centre[self.axis]) as usize
    }

    /// Unit direction through the doorway from that side.
    pub fn through(&self, side: usize) -> Vec3 {
        let mut n = Vec3::ZERO;
        n[self.axis] = if side == 0 { 1.0 } else { -1.0 };
        n
    }
}

pub fn state_of(gs: &GameState, ad: &AreaData, id: u8) -> ObjState {
    gs.object(ad.area_id, id).unwrap_or_else(|| {
        // Shared structures of the global room have no entry of their own.
        gs.obj_states.get(&(ad.area_id, id)).copied().unwrap_or_default()
    })
}

pub fn is_shown(gs: &GameState, ad: &AreaData, o: &FObject) -> bool {
    let st = state_of(gs, ad, o.id);
    !st.invisible && !st.destroyed
}

/// Box of origin and size.
pub fn raw_box(o: &FObject, scale: u8, delta: [f32; 3]) -> (Vec3, Vec3) {
    let w = |raw: [u8; 3]| Vec3::from(raw.map(|r| world_coord(r, scale) as f32 * UNIT));
    let (at, size) = (w(o.pos_units), w(o.size_units));
    let lo = Vec3::new(at.x, at.y, -at.z - size.z) + Vec3::from(delta);
    (lo, lo + size)
}

/// Corners of a polygon object.
fn ordinates(o: &FObject, scale: u8, delta: [f32; 3]) -> Vec<Vec3> {
    let w = |r: u8| world_coord(r, scale) as f32 * UNIT;
    o.ordinates
        .chunks_exact(3)
        .map(|p| Vec3::new(w(p[0]), w(p[1]), -w(p[2])) + Vec3::from(delta))
        .collect()
}

/// The box the player stands on or bumps into (JS solidBox): polygons and
/// lines count by their corners, and no axis is thinner than 4 units.
fn solid_box(o: &FObject, scale: u8, delta: [f32; 3]) -> (Vec3, Vec3) {
    let (mut lo, mut hi) = raw_box(o, scale, delta);
    if (10..=14).contains(&o.obj_type) && o.ordinates.len() >= 6 {
        let p = ordinates(o, scale, delta);
        lo = p.iter().copied().reduce(Vec3::min).unwrap_or(lo);
        hi = p.iter().copied().reduce(Vec3::max).unwrap_or(hi);
        if o.obj_type == 10 && o.size_units.iter().filter(|&&s| s == 0).count() >= 2 {
            let fat = Vec3::from(o.size_units.map(|s| if s == 0 { 2.0 * UNIT } else { 0.0 }));
            lo -= fat;
            hi += fat;
        }
    }
    for a in 0..3 {
        if hi[a] - lo[a] < 1e-5 {
            lo[a] -= 2.0 * UNIT;
            hi[a] += 2.0 * UNIT;
        }
    }
    (lo, hi)
}

/// Height of the highest standing surface under a point, up to a step above
/// `y` (JS floorBelow).
fn floor_below(
    gs: &GameState,
    ad: &AreaData,
    scale: u8,
    deltas: &HashMap<u8, [f32; 3]>,
    at: Vec3,
) -> Option<f32> {
    const RADIUS: f32 = 2.0 * UNIT;
    let top = at.y + 4.0 * UNIT + 1e-4;
    let mut best: Option<f32> = None;
    for o in &ad.render_objects {
        let blocks = match o.obj_type {
            1 | 3..=9 => true,
            10..=14 => !crate::polygon_passes_through(o),
            _ => false,
        };
        if !blocks || !is_shown(gs, ad, o) {
            continue;
        }
        let (lo, hi) = solid_box(o, scale, deltas.get(&o.id).copied().unwrap_or_default());
        let under = at.x + RADIUS > lo.x
            && at.x - RADIUS < hi.x
            && at.z + RADIUS > lo.z
            && at.z - RADIUS < hi.z;
        if under && hi.y <= top && best.is_none_or(|b| hi.y > b) {
            best = Some(hi.y);
        }
    }
    // Only the two outdoor areas have a ground.
    if matches!(ad.area_id, 1 | 2) && top >= 0.0 {
        best = Some(best.unwrap_or(0.0).max(0.0));
    }
    best
}

/// Boxes of the doorways that show something of their own.
pub fn doorway_boxes(
    gs: &GameState,
    ad: &AreaData,
    scale: u8,
    deltas: &HashMap<u8, [f32; 3]>,
) -> Vec<(Vec3, Vec3)> {
    let conns = object_connections(&ad.render_objects);
    ad.render_objects
        .iter()
        .filter(|o| conns.iter().any(|c| c.object_id == o.id) && is_shown(gs, ad, o))
        .map(|o| raw_box(o, scale, deltas.get(&o.id).copied().unwrap_or_default()))
        .collect()
}

/// Heading (degrees) in which the far room is entered, read from the far
/// room's own doorway back: from there towards the arrival point. The
/// entrance's own heading is no guide, the game turns the player aside where
/// there is little space.
fn arrival_heading(dest: &AreaData, dest_scale: u8, src: (u8, u8), ent: &FObject) -> Option<f32> {
    let raw = ent.pos_units;
    let w = |r: u8| world_coord(r, dest_scale) as f32 * UNIT;
    let at = Vec3::new(w(raw[0]), w(raw[1]), -w(raw[2]));
    let conns = object_connections(&dest.render_objects);
    let (_, lo, hi) = dest
        .render_objects
        .iter()
        .filter(|o| o.size_units[1] != 0 && o.flags & 0x20 == 0)
        .filter(|o| conns.iter().any(|c| c.object_id == o.id && c.target_area == src.0))
        .map(|o| {
            let (lo, hi) = solid_box(o, dest_scale, [0.0; 3]);
            let away = (lo + hi) / 2.0 - at;
            let d2: f32 = (0..3).filter(|&a| raw[a] != KEEP).map(|a| away[a] * away[a]).sum();
            (d2, lo, hi)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .filter(|(d2, ..)| d2.sqrt() <= 128.0 * UNIT)?;
    let axis = if hi.x - lo.x <= hi.z - lo.z + 1e-5 { 0 } else { 2 };
    if raw[axis] == KEEP {
        return None;
    }
    let off = at[axis] - (lo[axis] + hi[axis]) / 2.0;
    let mut high = off > 1e-4;
    if off.abs() <= 1e-4 && TIE_BREAK_FLIPS.contains(&src) {
        high = !high;
    }
    Some(match (axis, high) {
        (0, true) => 270.0,
        (0, false) => 90.0,
        (_, true) => 180.0,
        (_, false) => 0.0,
    })
}

/// Turn (degrees) and pose of the far room, for a player going through in the
/// given heading (0 = -z, 90 = -x, 180 = +z, 270 = +x).
fn far_pose(
    gd: &GameData,
    gs: &GameState,
    ad: &AreaData,
    deltas: &HashMap<u8, [f32; 3]>,
    o: &FObject,
    conn: &ObjectConnection,
    heading: f32,
) -> Option<(f32, Transform)> {
    let scale = crate::area_scale(gd, ad.area_id);
    let delta = deltas.get(&o.id).copied().unwrap_or_default();
    let (lo, hi) = raw_box(o, scale, delta);
    let centre = (lo + hi) / 2.0;
    let dest = gs.areas.get(&conn.target_area)?;
    let dest_scale = crate::area_scale(gd, dest.area_id);
    let ent = crate::find_entrance(gd, dest, conn.target_entrance)?;

    let reference = arrival_heading(dest, dest_scale, (ad.area_id, o.id), &ent).unwrap_or(
        if ent.size_units == [255; 3] {
            heading
        } else {
            crate::map_castle_yaw(5.0 * ent.size_units[1] as f32)
        },
    );
    let turn = crate::norm180(heading - reference);

    let w = |r: u8| world_coord(r, dest_scale) as f32 * UNIT;
    let [ex, ey, ez] = ent.pos_units;
    let feet = if ey == KEEP {
        dest.render_objects.iter().map(|o| w(o.pos_units[1])).reduce(f32::min).unwrap_or(0.0)
    } else {
        w(ey)
    };
    let arrival = Vec3::new(
        if ex == KEEP { centre.x } else { w(ex) },
        0.0,
        if ez == KEEP { centre.z } else { -w(ez) },
    );
    let sill = solid_box(o, scale, delta).0.y;
    let at = Vec3::new(centre.x, sill + 4.0 * UNIT, centre.z);
    let floor = floor_below(gs, ad, scale, deltas, at).unwrap_or(sill);
    let rotation = Quat::from_rotation_y(turn.to_radians());
    let mut translation = centre - rotation * arrival;
    translation.y = floor - feet;
    Some((turn, Transform { translation, rotation, ..default() }))
}

/// The thin horizontal axis of an upright flat object.
fn door_axis(o: &FObject) -> Option<usize> {
    let [sx, sy, sz] = o.size_units;
    match (sx, sy, sz) {
        (_, 0, _) => None,
        (0, ..) => Some(0),
        (.., 0) => Some(2),
        _ => None,
    }
}

/// The object standing in an invisible doorway: a door that is shut.
pub fn closed_leaf(
    gs: &GameState,
    ad: &AreaData,
    scale: u8,
    deltas: &HashMap<u8, [f32; 3]>,
    door: &FObject,
) -> Option<u8> {
    let axis = door_axis(door)?;
    let across = 2 - axis;
    let boxed = |o: &FObject| raw_box(o, scale, deltas.get(&o.id).copied().unwrap_or_default());
    let (dlo, dhi) = boxed(door);
    let length = |lo: Vec3, hi: Vec3, a: usize| (hi[a] - lo[a]).max(UNIT);
    let door_size = length(dlo, dhi, across) * length(dlo, dhi, 1);
    let conns = object_connections(&ad.render_objects);
    ad.render_objects
        .iter()
        .filter(|o| (1..=14).contains(&o.obj_type) && o.obj_type != 2)
        .filter(|o| o.id != door.id && o.size_units != [0; 3] && is_shown(gs, ad, o))
        .filter(|o| !conns.iter().any(|c| c.object_id == o.id))
        .find(|o| {
            let (lo, hi) = boxed(o);
            let shared = |a: usize| (dhi[a].min(hi[a]) - dlo[a].max(lo[a])).max(0.0);
            (dlo[axis] + dhi[axis] - lo[axis] - hi[axis]).abs() / 2.0 <= 6.0 * UNIT + 1e-5
                && shared(across) * shared(1) >= 0.6 * door_size
                && length(lo, hi, across) * length(lo, hi, 1) <= 3.0 * door_size
        })
        .map(|o| o.id)
}

/// Outline of an upright flat object.
fn outline(o: &FObject, scale: u8, delta: [f32; 3]) -> Option<(usize, Vec<Vec3>)> {
    let axis = door_axis(o)?;
    if (11..=14).contains(&o.obj_type) {
        let p = ordinates(o, scale, delta);
        return (p.len() >= 3).then_some((axis, p));
    }
    let (lo, hi) = raw_box(o, scale, delta);
    let across = 2 - axis;
    let mut shape = vec![lo; 4];
    shape[1][across] = hi[across];
    shape[2] = hi;
    shape[2][axis] = lo[axis];
    shape[3].y = hi.y;
    Some((axis, shape))
}

/// Every doorway of a room that is open now.
pub fn openings(
    gd: &GameData,
    gs: &GameState,
    ad: &AreaData,
    deltas: &HashMap<u8, [f32; 3]>,
) -> Vec<Opening> {
    let scale = crate::area_scale(gd, ad.area_id);
    let delta = |o: &FObject| deltas.get(&o.id).copied().unwrap_or_default();
    let black = |o: &FObject| {
        object_tris(gd, ad, o, [0.0; 3]).all(|t| t.colour == 0 && t.colour2 == 0)
    };
    let conns = object_connections(&ad.render_objects);
    let mut lent: Vec<u8> = Vec::new();
    let mut out = Vec::new();
    for conn in &conns {
        // A link inside one room (the well, the shrine) is a jump, not a view.
        if conn.target_area == ad.area_id {
            continue;
        }
        let Some(o) = ad.render_objects.iter().find(|o| o.id == conn.object_id) else { continue };
        let state = state_of(gs, ad, o.id);
        if state.destroyed {
            continue;
        }
        let mut panel = None;
        if state.invisible {
            if closed_leaf(gs, ad, scale, deltas, o).is_some() {
                continue;
            }
        } else if !black(o) {
            let (lo, hi) = solid_box(o, scale, delta(o));
            let slack = Vec3::splat(8.0 * UNIT);
            panel = ad.render_objects.iter().find(|p| {
                matches!(p.obj_type, 3 | 11..=14)
                    && p.id != o.id
                    && door_axis(p).is_some()
                    && !lent.contains(&p.id)
                    && !conns.iter().any(|c| c.object_id == p.id)
                    && is_shown(gs, ad, p)
                    && object_tris(gd, ad, p, [0.0; 3]).next().is_some()
                    && black(p)
                    && {
                        let (plo, phi) = solid_box(p, scale, delta(p));
                        (phi.cmpge(lo - slack) & plo.cmple(hi + slack)).all()
                    }
            });
            lent.extend(panel.map(|p| p.id));
        }
        let hole = panel.unwrap_or(o);
        // Floor plates, shafts and solids have no upright opening.
        let Some((axis, shape)) = outline(hole, scale, delta(hole)) else { continue };
        let headings = if axis == 0 { [270.0, 90.0] } else { [180.0, 0.0] };
        let place = headings.map(|h| far_pose(gd, gs, ad, deltas, o, conn, h));
        let [Some((_, from_low)), Some((_, from_high))] = place else { continue };
        // The plane is that of the hole; across it the trigger's centre may be
        // some units off.
        let mut centre = { let (lo, hi) = raw_box(o, scale, delta(o)); (lo + hi) / 2.0 };
        centre[axis] = shape[0][axis];
        out.push(Opening {
            object: o.id,
            to_area: conn.target_area,
            shape,
            centre,
            axis,
            panel: panel.map(|p| p.id),
            place: [from_low, from_high],
        });
    }
    out
}

/// Turn and pose behind any upright doorway, open or not.
#[cfg(test)]
pub fn pose_through(
    gd: &GameData,
    gs: &GameState,
    area: u8,
    object: u8,
    heading: f32,
) -> Option<(f32, Vec3)> {
    let ad = gs.areas.get(&area)?;
    let conns = object_connections(&ad.render_objects);
    let conn = conns.iter().find(|c| c.object_id == object)?;
    let o = ad.render_objects.iter().find(|o| o.id == object)?;
    let deltas = crate::group_delta_map(gs, ad);
    far_pose(gd, gs, ad, &deltas, o, conn, heading).map(|(turn, t)| (turn, t.translation))
}
