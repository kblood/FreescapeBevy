//! Which rooms are in view through which doorways.

use bevy::prelude::*;

use super::doorway::{Opening, UNIT};
use super::{MAX_DEPTH, MAX_NODES};

/// Where the player looks from and to.
#[derive(Debug, Clone)]
pub struct Viewer {
    /// The head, then points around it that eyes may be at.
    pub eyes: Vec<Vec3>,
    pub forward: Vec3,
    /// Half the opening angle of a cone around everything on the screen.
    pub half_angle: f32,
}

/// One room seen through a doorway.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// Room the doorway is in: 0 = where the player is, else node index + 1.
    pub parent: usize,
    pub area: u8,
    /// The doorway object.
    pub object: u8,
    /// Outline of the hole in the world.
    pub shape: Vec<Vec3>,
    /// Unit direction through the doorway.
    pub normal: Vec3,
    /// Pose of the room in the world.
    pub place: Transform,
}

/// A chosen room with what the search needs to go on from it.
struct Found {
    node: Node,
    path: Vec<u8>,
    /// What each eye sees of the hole.
    seen: Vec<Vec<Vec3>>,
}

/// The part of a convex polygon where `dot(normal, p) >= distance`.
fn clip(shape: &[Vec3], normal: Vec3, distance: f32) -> Vec<Vec3> {
    let side = |p: Vec3| normal.dot(p) - distance;
    let mut out = Vec::with_capacity(shape.len() + 1);
    for (i, &a) in shape.iter().enumerate() {
        let b = shape[(i + 1) % shape.len()];
        let (da, db) = (side(a), side(b));
        if da >= 0.0 {
            out.push(a);
        }
        if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
            out.push(a.lerp(b, da / (da - db)));
        }
    }
    if out.len() < 3 { Vec::new() } else { out }
}

/// The part of `shape` seen from `eye` through the convex hole `through`.
fn clip_to_hole(shape: &[Vec3], eye: Vec3, through: &[Vec3]) -> Vec<Vec3> {
    let middle = through.iter().sum::<Vec3>() / through.len().max(1) as f32;
    let mut out = shape.to_vec();
    for (i, &a) in through.iter().enumerate() {
        let b = through[(i + 1) % through.len()];
        let n = (a - eye).cross(b - eye).normalize_or_zero();
        let n = if n.dot(middle - eye) < 0.0 { -n } else { n };
        out = clip(&out, n, n.dot(eye) - 1e-4);
    }
    out
}

/// Solid angle of a flat convex shape, roughly.
fn apparent_size(shape: &[Vec3], eye: Vec3) -> f32 {
    let Some(&first) = shape.first() else { return 0.0 };
    let area: Vec3 = shape.windows(2).map(|e| (e[0] - first).cross(e[1] - first)).sum();
    let away = shape.iter().sum::<Vec3>() / shape.len() as f32 - eye;
    let d = away.length().max(0.1);
    (area.dot(away) / 2.0).abs() / (d * d * d)
}

fn on_screen(shape: &[Vec3], viewer: &Viewer) -> bool {
    let eye = viewer.eyes[0];
    if viewer.half_angle < std::f32::consts::FRAC_PI_2
        && shape.iter().all(|&p| (p - eye).dot(viewer.forward) <= 0.0)
    {
        return false;
    }
    let middle = shape.iter().sum::<Vec3>() / shape.len() as f32;
    let radius = shape.iter().map(|p| p.distance(middle)).fold(0.0, f32::max);
    let away = middle - eye;
    let d = away.length();
    d <= radius
        || away.angle_between(viewer.forward) - (radius / d).asin() < viewer.half_angle
}

/// Finds the rooms in view, nearest level first, at most [`MAX_NODES`]. A
/// parent always precedes its children, and the order does not depend on
/// where the viewer stands.
pub fn rooms_in_view(
    viewer: &Viewer,
    from_area: u8,
    mut openings: impl FnMut(u8) -> std::sync::Arc<Vec<Opening>>,
) -> Vec<Node> {
    // Smaller than some two pixels across.
    const TOO_SMALL: f32 = 1e-5;
    let mut found: Vec<Found> = Vec::new();
    // Rooms whose doorways are searched on this level; `None` is the first.
    let mut level: Vec<Option<usize>> = vec![None];
    for _ in 0..MAX_DEPTH {
        let mut next: Vec<(f32, Found)> = Vec::new();
        for &at in &level {
            let (area, place) = match at {
                None => (from_area, Transform::IDENTITY),
                Some(i) => (found[i].node.area, found[i].node.place),
            };
            let back = Transform::from_matrix(place.to_matrix().inverse());
            for hole in openings(area).iter() {
                if hole.to_area == from_area
                    || at.is_some_and(|i| found[i].path.contains(&hole.to_area))
                {
                    continue;
                }
                let side = hole.side(back.transform_point(viewer.eyes[0]));
                let normal = place.rotation * hole.through(side);
                let shape: Vec<Vec3> = hole.shape.iter().map(|&p| place.transform_point(p)).collect();
                if !on_screen(&shape, viewer) {
                    continue;
                }
                let seen: Vec<Vec<Vec3>> = viewer
                    .eyes
                    .iter()
                    .enumerate()
                    .map(|(e, &eye)| match at {
                        None => shape.clone(),
                        Some(i) => {
                            let gate = &found[i];
                            let n = gate.node.normal;
                            let beyond = clip(&shape, n, n.dot(gate.node.shape[0]) + UNIT);
                            clip_to_hole(&beyond, eye, &gate.seen[e])
                        }
                    })
                    .collect();
                let size = viewer
                    .eyes
                    .iter()
                    .zip(&seen)
                    .map(|(&eye, s)| apparent_size(s, eye))
                    .fold(0.0, f32::max);
                if size < TOO_SMALL {
                    continue;
                }
                let mut path = at.map_or_else(Vec::new, |i| found[i].path.clone());
                path.push(hole.to_area);
                next.push((size, Found {
                    node: Node {
                        parent: at.map_or(0, |i| i + 1),
                        area: hole.to_area,
                        object: hole.object,
                        shape,
                        normal,
                        place: place * hole.place[side],
                    },
                    path,
                    seen,
                }));
            }
        }
        // The largest win a place; which slot they get must not change with
        // every step the player takes.
        next.sort_by(|a, b| b.0.total_cmp(&a.0));
        next.truncate(MAX_NODES - found.len());
        next.sort_by_key(|(_, f)| (f.node.parent, f.node.object));
        let first = found.len();
        found.extend(next.into_iter().map(|(_, f)| f));
        level = (first..found.len()).map(Some).collect();
        if level.is_empty() || found.len() >= MAX_NODES {
            break;
        }
    }
    found.into_iter().map(|f| f.node).collect()
}
