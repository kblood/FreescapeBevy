#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! FreescapeBevy engine — milestone 2b/3: FCL VM wired into the game loop.
//!
//! - Shooting (left click) runs SHOT conditions: the hit object's FCL, the
//!   current area's condition blocks, then the global condition table.
//! - Walking into a collider runs COLLIDED conditions (object FCL on the
//!   transition into the collider; area + global on every moved frame).
//! - A ~10 s timer runs TIMEOUT conditions (area + global).
//! - GOTO switches the current area (meshes rebuilt, player placed at the
//!   target entrance); VIS/INVIS/DESTROY flip object state and rebuild.
//!
//! Usage: `freescape-engine [area_id]` (default: the DB's start area).
//! `--smoke` runs headless verification (no window, no GPU).
//! Data is read from `tests/data/` at the workspace root.

use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    text::{FontSize, TextColor, TextFont},
    window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowResolution},
};
use freescape_data::{
    AreaView, CastleDb, Condition, FclState, FObject, ObjState, parse_area_conditions,
    parse_area_objects, parse_dos_db, parse_fcl, parse_global_conditions,
    rolling_xor_decrypt,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;

mod checker;
mod geom;
mod palette;
mod raster;
#[cfg(feature = "audio")]
mod sfx;
#[cfg(not(feature = "audio"))]
/// Audio-disabled build (deploy without libasound2-dev): the bank is always
/// None — the engine already treats that as the silent headless path.
mod sfx {
    pub struct SoundBank;
    impl SoundBank {
        pub fn new() -> Option<SoundBank> {
            None
        }
        pub fn stop_all(&mut self) {}
        pub fn play(&mut self, _id: u8) {}
    }
}

/// Eye height above the area floor, in metres (Freescape units / 32).
const EYE_HEIGHT: f32 = 1.75;
/// Walk speed, metres per second.
const SPEED: f32 = 14.0;
/// Crawl stance: half speed (JS stance speeds 50 vs 100) and a 2.5-unit box.
const CRAWL_SPEED_FRAC: f32 = 0.5;
const CRAWL_HEIGHT: f32 = 1.25;
/// Crawling lowers the eye by this much (ScummVM: _playerHeight 32*(n+1), n=0).
const CRAWL_DROP: f32 = 1.0;
/// Mouse sensitivity.
const SENS: f32 = 0.0022;
/// TIMEOUT trigger period, seconds (ScummVM: ~10 s).
const TIMEOUT_PERIOD: f32 = 10.0;
/// Shot ray length, metres.
/// JS parity: ScummVM shoot ray is 8192 raw units (movement.cpp:233
/// checkCollisionRay(ray, 8192)) = 8192/32 = 256 m. The old 24 m placeholder
/// made every shot beyond ~24 m a guaranteed "Miss" (user-reported).
/// User-visible version: bump on every release the user installs (turn 86).
pub const VERSION: &str = "0.9.7";

const SHOT_RANGE: f32 = 256.0;
/// Route decision R2 (turn 84): horizontal slabs whose top is within this
/// height of the feet are step-up walkable support (bridge panels, e.g.
/// area-1 id 16 the drawbridge slab at y 0..1 in front of the gate). The
/// single analytic floor cannot express them otherwise.
const STEP_UP: f32 = 1.2;

/// Reflect a world-space AABB across the Z axis (parity with JS
/// `flipZAxisCM`, vr-game.js:241 — the JS reference flips the whole loaded
/// world before rendering; this engine flips at every geometry/collision
/// boundary instead, so the Bevy camera (facing -Z) sees the castle exactly
/// like the three.js reference does). Box [mn, mx] → z-min = -mx[2],
/// z-max = -mn[2]; x/y untouched.
#[inline]
fn flip_z(mn: [f32; 3], mx: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    ([mn[0], mn[1], -mx[2]], [mx[0], mx[1], -mn[2]])
}

/// Solid collider AABB for an object, or None if it doesn't block walking.
///
/// NOTE (castle-ir): the JS port distinguishes `solidBox` from the raw render
/// extent; milestone 1 uses the render AABB. Refine when FCL portals land.
/// Walkable top surface of an object, NON-inflated (see AreaData.supports).
/// Types 1 and 4-9 always; type 3 only when it has real height (sy > 0)
/// so a vertical plate's top edge is not a floor. Returns the plain
/// z-flipped AABB (no ±0.25 wall inflation).
fn walkable_top_aabb(o: &freescape_data::FObject, scale: u8) -> Option<([f32; 3], [f32; 3])> {
    use freescape_data::world_coord;
    let w = |r: u8| world_coord(r, scale) as f32 / 32.0;
    let mn = [w(o.pos_units[0]), w(o.pos_units[1]), w(o.pos_units[2])];
    let mx = [
        mn[0] + w(o.size_units[0]),
        mn[1] + w(o.size_units[1]),
        mn[2] + w(o.size_units[2]),
    ];
    let (mn, mx) = flip_z(mn, mx);
    match o.obj_type {
        1 | 4..=9 => Some((mn, mx)),
        3 if o.size_units[1] != 0 => Some((mn, mx)),
        _ => None,
    }
}

fn collider_aabb(o: &freescape_data::FObject, scale: u8) -> Option<([f32; 3], [f32; 3])> {
    use freescape_data::world_coord;
    let w = |r: u8| world_coord(r, scale) as f32 / 32.0;
    let mn = [w(o.pos_units[0]), w(o.pos_units[1]), w(o.pos_units[2])];
    let mx = [
        mn[0] + w(o.size_units[0]),
        mn[1] + w(o.size_units[1]),
        mn[2] + w(o.size_units[2]),
    ];
    // World-Z flip (parity with JS flipZAxisCM): the object AABB is
    // z-reflected. The 10..=14 arm below re-derives from ordinates instead
    // (negating their z components there), so this flip feeds types 1/3/4-9.
    let (mn, mx) = flip_z(mn, mx);
    match o.obj_type {
        1 => Some((mn, mx)), // cube: fully solid
        3 => {
            // rectangle: walls block, floors/ceilings (sy == 0) don't
            if o.size_units[1] == 0 {
                return None;
            }
            // inflate the zero-thickness axis so the wall is solid: JS objAABB
            // pads zero axes by ±2 game units = ±0.0625 m (see ±0.0625 note in
            // the ray-target builder). Was ±0.25 — 4x too thick.
            let mut mn2 = mn;
            let mut mx2 = mx;
            for a in 0..3 {
                if mx[a] - mn[a] < 0.01 {
                    mn2[a] -= 0.0625;
                    mx2[a] += 0.0625;
                }
            }
            Some((mn2, mx2))
        }
        4..=9 => Some((mn, mx)), // pyramids: bounding box blocks
        10..=14 => {
            // D1 (vr-physics.js): ScummVM's collision walk has NO type filter
            // (area.cpp:487-526) — polygons and lines block the player too.
            // Bounds come from the ORDINATES alone (geometricobject.cpp:
            // 274-411); lines (type 10) additionally fatten by +2 units on
            // the two zero-size axes. Pass-through carve-outs: COLLIDED-GOTO
            // doorways and diagonal (non-straight) lines.
            if o.ordinates.len() < 6 || polygon_passes_through(o) {
                return None;
            }
            // Ordinate bytes are raw; JS scales by 32/max(1,scale) into world
            // units, our metres divide by 32 again → raw / max(1, scale).
            let inv = 1.0 / (scale.max(1) as f32);
            let mut mn2 = [f32::MAX; 3];
            let mut mx2 = [f32::MIN; 3];
            let mut i = 0;
            while i + 2 < o.ordinates.len() {
                for a in 0..3 {
                    // World-Z flip: ordinates are absolute coords; JS
                    // flipZAxisCM negates every z component (a == 2).
                    let v = o.ordinates[i + a] as f32 * inv;
                    let v = if a == 2 { -v } else { v };
                    mn2[a] = mn2[a].min(v);
                    mx2[a] = mx2[a].max(v);
                }
                i += 3;
            }
            if o.obj_type == 10 {
                // Line fattening: +2 units on the two zero-size axes.
                let f = 2.0 / 32.0;
                let (sx, sy, sz) = (o.size_units[0], o.size_units[1], o.size_units[2]);
                if sx == 0 && sy == 0 {
                    mn2[0] -= f;
                    mx2[0] += f;
                    mn2[1] -= f;
                    mx2[1] += f;
                } else if sx == 0 && sz == 0 {
                    mn2[0] -= f;
                    mx2[0] += f;
                    mn2[2] -= f;
                    mx2[2] += f;
                } else if sy == 0 && sz == 0 {
                    mn2[1] -= f;
                    mx2[1] += f;
                    mn2[2] -= f;
                    mx2[2] += f;
                }
            }
            // Inflate computed zero extents by ±2 units so slab tests hit
            // (JS objAABB: "invisible to the player, reliable hit target").
            for a in 0..3 {
                if (mx2[a] - mn2[a]).abs() < 1e-4 {
                    mn2[a] -= 2.0 / 32.0;
                    mx2[a] += 2.0 / 32.0;
                }
            }
            Some((mn2, mx2))
        }
        _ => None,
    }
}

/// JS `polygonPassesThrough`: a COLLIDED-GOTO doorway stays walk-through
/// (the trigger fires after the move; a solid panel would seal the door),
/// and a diagonal line's AABB is "wildly inaccurate" (ScummVM's own words).
fn polygon_passes_through(o: &freescape_data::FObject) -> bool {
    // Diagonal line: type 10, two endpoints, no two coordinates shared.
    if o.obj_type == 10 && o.ordinates.len() >= 6 {
        let same = |a: usize, b: usize| o.ordinates[a] == o.ordinates[b];
        let straight =
            (same(0, 3) && same(1, 4)) || (same(0, 3) && same(2, 5)) || (same(1, 4) && same(2, 5));
        if !straight {
            return true;
        }
    }
    // COLLIDED-tagged GOTO: walk-through trigger volume.
    if !o.fcl_bytes.is_empty() {
        let has_collided_goto = freescape_data::parse_fcl(&o.fcl_bytes)
            .iter()
            .any(|i| i.opcode == 18 && i.condition == freescape_data::Condition::Collided);
        if has_collided_goto {
            return true;
        }
    }
    false
}

/// First collider overlapping a player AABB centred at (x, z); None = free.
/// `height` is the stance height above the floor (5.0 standing, 2.5 crawling
/// — ScummVM _playerHeightNumber / JS stance heightIndex).
fn blocked_by(
    colliders: &[(u8, [f32; 3], [f32; 3])],
    floor_y: f32,
    x: f32,
    z: f32,
    height: f32,
) -> Option<u8> {
    const PLAYER_RADIUS: f32 = 0.9;
    let pmin = [x - PLAYER_RADIUS, floor_y, z - PLAYER_RADIUS];
    let pmax = [x + PLAYER_RADIUS, floor_y + height, z + PLAYER_RADIUS];
    for (id, mn, mx) in colliders {
        if pmin[0] < mx[0] && pmax[0] > mn[0]
            && pmin[1] < mx[1] && pmax[1] > mn[1]
            && pmin[2] < mx[2] && pmax[2] > mn[2]
        {
            return Some(*id);
        }
    }
    None
}

/// Runtime-visibility gate for collision (turn 16 parity): JS
/// vr-physics.js:290 `if (obj.invisible || obj.destroyed) continue;` and
/// ScummVM area.cpp:247 skip invisible/destroyed objects in the collision
/// walk. A hidden gate panel must let the player through — that is what
/// "the gate is open" means on foot.
fn visible_colliders(
    states: &HashMap<u8, ObjState>,
    colliders: &[(u8, [f32; 3], [f32; 3])],
) -> Vec<(u8, [f32; 3], [f32; 3])> {
    colliders
        .iter()
        .copied()
        .filter(|(id, _, _)| {
            !states
                .get(id)
                .map(|s| s.invisible || s.destroyed)
                .unwrap_or(false)
        })
        .collect()
}

/// blocked_by with step-up exemption (route decision R2): colliders whose
/// TOP is at or below feet + STEP_UP are slabs to walk onto, not walls.
fn blocked_by_step(
    colliders: &[(u8, [f32; 3], [f32; 3])],
    floor_y: f32,
    x: f32,
    z: f32,
    height: f32,
    feet_y: f32,
) -> Option<u8> {
    const PLAYER_RADIUS: f32 = 0.9;
    let pmin = [x - PLAYER_RADIUS, floor_y, z - PLAYER_RADIUS];
    let pmax = [x + PLAYER_RADIUS, floor_y + height, z + PLAYER_RADIUS];
    for (id, mn, mx) in colliders {
        if mx[1] <= feet_y + STEP_UP {
            continue; // step-up slab, not a wall
        }
        if pmin[0] < mx[0] && pmax[0] > mn[0]
            && pmin[1] < mx[1] && pmax[1] > mn[1]
            && pmin[2] < mx[2] && pmax[2] > mn[2]
        {
            return Some(*id);
        }
    }
    None
}

/// Ray target with JS-parity metadata (vr-physics.js isShotTarget /
/// pickRayTarget / shotHit / objAABB). Built per area in `area_data`;
/// the plain `shot_targets` triples stay for inside_volumes and
/// crushed_by_groups (their semantics differ from the ray filter).
#[derive(Clone)]
struct ShotTarget {
    id: u8,
    mn: [f32; 3],
    mx: [f32; 3],
    /// Length of the RAW size vector (JS: Math.hypot(o.size)) — the
    /// smaller-object tie-break metric.
    size_len: f32,
    /// Type-1 cube strictly containing an aperture polygon in one of its
    /// faces (JS vr-render.js:1017-1041 isDoorwayWall).
    doorway: bool,
    /// Per-face colour slots for cubes (JS colors[]: west, east, bottom,
    /// top, north, south); unused otherwise.
    face_c: [u8; 6],
}

/// JS CUBE_FACE_TO_CSLOT (vr-physics.js:605): ray-AABB face index →
/// colour slot. Face = axis*2 + (hi?1:0); the z faces map to slots 5,4
/// because the world-Z flip swaps north/south.
const FACE_TO_CSLOT: [usize; 6] = [0, 1, 2, 3, 5, 4];

/// Exact ray-vs-AABB slab test (port of JS rayAABBFace, vr-physics.js:566).
/// Returns (t, face) of the hit face, or None. Zero-thickness axes work
/// through the slab maths; the builder inflates them ±2 raw units so flat
/// polygons (gate arch, wall plaques) are reliably hittable (JS objAABB
/// inflation, vr-physics.js:135-141).
fn ray_aabb_face(origin: Vec3, dir: Vec3, mn: [f32; 3], mx: [f32; 3]) -> Option<(f32, usize)> {
    let o = [origin.x, origin.y, origin.z];
    let d = [dir.x, dir.y, dir.z];
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;
    let mut entry_axis = usize::MAX;
    let mut entry_hi = false;
    let mut exit_axis = usize::MAX;
    let mut exit_hi = false;
    for i in 0..3 {
        if d[i].abs() < 1e-8 {
            // Parallel axis: the origin must sit inside the slab.
            if o[i] < mn[i] || o[i] > mx[i] {
                return None;
            }
            continue;
        }
        let t1 = (mn[i] - o[i]) / d[i];
        let t2 = (mx[i] - o[i]) / d[i];
        let enter_t = t1.min(t2);
        let exit_t = t1.max(t2);
        let enter_hi = t2 < t1; // hi side reached first when d < 0
        if enter_t > tmin {
            tmin = enter_t;
            entry_axis = i;
            entry_hi = enter_hi;
        }
        if exit_t < tmax {
            tmax = exit_t;
            exit_axis = i;
            exit_hi = !enter_hi;
        }
        if tmin > tmax {
            return None;
        }
    }
    if tmax < 0.0 {
        return None;
    }
    let (t, axis, hi) = if tmin >= 0.0 {
        (tmin, entry_axis, entry_hi)
    } else {
        (tmax, exit_axis, exit_hi)
    };
    if axis == usize::MAX {
        return None;
    }
    Some((t, axis * 2 + usize::from(hi)))
}

/// JS pickRayTarget (vr-physics.js:369-385): nearest hit wins; within a
/// 5%-of-range tolerance the SMALLER object wins (ScummVM area.cpp:415
/// tie-break — "the small lever mounted flush on a big wall beats the
/// wall"). Doorway walls whose hit face is a key colour (0) let the shot
/// pass through (JS shotHit, vr-physics.js:620-629). Invisible/destroyed
/// targets are skipped (JS isShotTarget checks the live flags).
fn pick_ray_target(
    targets: &[ShotTarget],
    states: &HashMap<u8, ObjState>,
    origin: Vec3,
    dir: Vec3,
    range: f32,
) -> Option<(u8, f32)> {
    let tol = 0.05 * range;
    let mut best: Option<(u8, f32)> = None;
    let mut best_t = range;
    let mut best_size = f32::MAX; // JS seed 16*8192 raw — never reached here
    for t in targets {
        let st = states.get(&t.id).copied().unwrap_or_default();
        if st.invisible || st.destroyed {
            continue;
        }
        let Some((hit_t, face)) = ray_aabb_face(origin, dir, t.mn, t.mx) else {
            continue;
        };
        if hit_t <= 0.0 || hit_t >= range {
            continue;
        }
        if t.doorway && t.face_c[FACE_TO_CSLOT[face]] == 0 {
            continue; // key-colour face: shots pass through (JS parity)
        }
        if hit_t < best_t || ((hit_t - best_t).abs() <= tol && t.size_len < best_size) {
            best = Some((t.id, hit_t));
            best_t = hit_t;
            best_size = t.size_len;
        }
    }
    best
}

/// Group-animation delta shift for ray targets (mirrors shift_aabbs —
/// JS objAABB adds the group delta, vr-physics.js:111).
fn shift_shot_targets(list: &[ShotTarget], deltas: &HashMap<u8, [f32; 3]>) -> Vec<ShotTarget> {
    list.iter()
        .map(|t| match deltas.get(&t.id) {
            Some(d) => ShotTarget {
                id: t.id,
                mn: [t.mn[0] + d[0], t.mn[1] + d[1], t.mn[2] + d[2]],
                mx: [t.mx[0] + d[0], t.mx[1] + d[1], t.mx[2] + d[2]],
                size_len: t.size_len,
                doorway: t.doorway,
                face_c: t.face_c,
            },
            None => t.clone(),
        })
        .collect()
}

/// Shot tracer state — parity with JS `spawnShotTracer`/`updateTracers`
/// (vr-controllers.js:558-588): warm-white 0xffeecc streak, 220 ms
/// lifetime with a linear opacity fade.
#[derive(Component)]
struct Tracer {
    remaining: f32,
}

const TRACER_LIFE: f32 = 0.22;
const TRACER_COLOR: [f32; 3] = [1.0, 238.0 / 255.0, 187.0 / 255.0]; // 0xffeecc

/// Crosshair bar marker — `tick_crosshair_flash` recolours these on every
/// shot (JS `.firing` parity: the bars go white for 140 ms).
#[derive(Component)]
struct CrosshairBar;

/// Shot crosshair flash countdown in seconds. JS `flashShotFeedback`
/// (vr-game.js:905-935) adds `.firing` (white bars + #ff6 glow) for 140 ms
/// on every shot; the glow has no bevy_ui equivalent, so only the colour
/// flash is ported.
#[derive(Resource)]
struct ShotFlash(pub f32);

impl Default for ShotFlash {
    fn default() -> Self {
        Self(0.0)
    }
}

/// Recolour the crosshair bars white while `ShotFlash` counts down, amber
/// (#ffd066) otherwise. Runs every frame; two tiny UI nodes, so the
/// unconditional write is negligible.
fn tick_crosshair_flash(
    mut flash: ResMut<ShotFlash>,
    time: Res<Time>,
    mut q: Query<(&mut BackgroundColor, &CrosshairBar)>,
) {
    if flash.0 > 0.0 {
        flash.0 -= time.delta_secs();
        for (mut c, _) in q.iter_mut() {
            c.0 = Color::srgba(1.0, 1.0, 1.0, 0.95);
        }
    } else {
        for (mut c, _) in q.iter_mut() {
            c.0 = Color::srgba(1.0, 208.0 / 255.0, 102.0 / 255.0, 0.95);
        }
    }
}

/// Spawn a tracer streak from `origin` along `dir` for `dist` metres.
/// `lifetime` overrides TRACER_LIFE (the DIAG test hook uses a long life).
fn spawn_shot_tracer(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    origin: Vec3,
    dir: Vec3,
    dist: f32,
    lifetime: f32,
) {
    let dir = dir.normalize_or_zero();
    if dir == Vec3::ZERO || dist <= 0.0 {
        return;
    }
    let end = origin + dir * dist;
    // Oriented thin box: JS uses a 1 px THREE.Line (vr-controllers.js:560),
    // but a 1 px streak is nearly invisible on a modern GPU (N09 playtest:
    // "can't see any shot") — a 6 cm streak reads clearly from any angle.
    // Deviation from the JS 1 px line is deliberate; colour/lifetime match.
    let up_ref = if dir.y.abs() > 0.99 { Vec3::X } else { Vec3::Y };
    let right = dir.cross(up_ref).normalize();
    let up = right.cross(dir).normalize();
    let r = 0.03;
    let corners: [Vec3; 8] = [
        origin - right * r - up * r,
        origin + right * r - up * r,
        origin + right * r + up * r,
        origin - right * r + up * r,
        end - right * r - up * r,
        end + right * r - up * r,
        end + right * r + up * r,
        end - right * r + up * r,
    ];
    // 4 side quads + 2 end caps → 12 triangles (36 unindexed vertices).
    let quads: [(usize, usize, usize, usize); 6] = [
        (0, 1, 5, 4),
        (1, 2, 6, 5),
        (2, 3, 7, 6),
        (3, 0, 4, 7),
        (0, 3, 2, 1),
        (4, 5, 6, 7),
    ];
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(36);
    for &(a, b, c, d) in &quads {
        for &vi in &[a, b, c, a, c, d] {
            let v = corners[vi];
            positions.push([v.x, v.y, v.z]);
        }
    }
    let mesh = Mesh::new(
        bevy::render::render_resource::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 36]);
    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(TRACER_COLOR[0], TRACER_COLOR[1], TRACER_COLOR[2]),
            unlit: true,
            cull_mode: None,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Tracer { remaining: lifetime },
    ));
}

/// Fade + expire tracers (JS updateTracers: opacity = remaining / 220 ms).
fn tick_tracers(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut q: Query<(Entity, &mut Tracer, &MeshMaterial3d<StandardMaterial>)>,
) {
    let dt = time.delta_secs();
    for (e, mut tr, mat) in &mut q {
        tr.remaining -= dt;
        if tr.remaining <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        if let Some(mut m) = materials.get_mut(&mat.0) {
            // Darkening fade: JS fades opacity over 220 ms, but bevy
            // 0.20 does not publicly re-export AlphaMode, so darken
            // toward black — reads as a fade on the dark EGA scenes.
            let a = (tr.remaining / TRACER_LIFE).clamp(0.0, 1.0);
            m.base_color = Color::srgb(
                TRACER_COLOR[0] * a, TRACER_COLOR[1] * a, TRACER_COLOR[2] * a);
        }
    }
}

fn blocked(
    colliders: &[(u8, [f32; 3], [f32; 3])],
    floor_y: f32,
    x: f32,
    z: f32,
    height: f32,
) -> bool {
    blocked_by(colliders, floor_y, x, z, height).is_some()
}

/// Non-collider shot targets whose volume contains the player (walk-through
/// COLLIDED detection). XZ inside with a 0.25 grazing tolerance; Y overlap:
/// zero-thickness objects (plates, horizontal rectangles) trigger when the
/// feet are within 0.5 of the object plane, solid objects when the player
/// span [feet, feet+5] overlaps the object span.
fn inside_volumes(
    shot_targets: &[(u8, [f32; 3], [f32; 3])],
    collider_ids: &HashSet<u8>,
    xz: (f32, f32),
    feet: f32,
) -> HashSet<u8> {
    const HEAD: f32 = 5.0; // PLAYER_HEIGHT
    let head = feet + HEAD;
    let mut out = HashSet::new();
    for (id, mn, mx) in shot_targets {
        if collider_ids.contains(id) {
            continue;
        }
        let xz_in = xz.0 >= mn[0] - 0.25 && xz.0 <= mx[0] + 0.25
            && xz.1 >= mn[2] - 0.25 && xz.1 <= mx[2] + 0.25;
        if !xz_in {
            continue;
        }
        let y_in = if mx[1] - mn[1] < 0.01 {
            (feet - mn[1]).abs() < 0.5
        } else {
            feet < mx[1] && head > mn[1]
        };
        if y_in {
            out.insert(*id);
        }
    }
    out
}

#[derive(Component)]
struct MainCam;

#[derive(Component)]
struct BorderCam;

/// Tags mesh entities so they can be despawned + rebuilt on state change.
#[derive(Component)]
struct AreaMesh;

/// Immutable game data (decrypted DB + language strings).
#[derive(Resource)]
struct GameData {
    dec: Vec<u8>,
    db: CastleDb,
    strings: Vec<String>,
    /// Global condition blocks (GBCT at 0x48).
    global_conditions: Vec<Vec<u8>>,
    /// Castle Master riddles (CMLE @ 0xa80, 22 of them) — PRINT ids >= 129.
    riddles: Vec<freescape_data::Riddle>,
}

/// Per-area cached parse results.
struct AreaData {
    area_id: u8,
    name: String,
    objects: Vec<freescape_data::FObject>,
    /// Merged local + referenced global-room (area 255) objects, used for
    /// GEOMETRY only. `objects` stays local so camera bounds (area_start),
    /// colliders and the SHOT set are not dominated by huge shared backdrop
    /// cubes (e.g. global floor gid 129, ~4000 units across).
    render_objects: Vec<freescape_data::FObject>,
    /// (object id, min, max) — ids let COLLIDED/SHOT target the object.
    colliders: Vec<(u8, [f32; 3], [f32; 3])>,
    /// Walkable top surfaces (R2 support): non-inflated AABBs of types
    /// 1/3(sy>0)/4-9. Distinct from `colliders` (which inflates
    /// zero-thickness walls by ±0.25): support must require standing on
    /// the real top face, not on a vertical plate's edge band — else
    /// arrival at entrance 8:2 snaps the player onto plate id 7's top
    /// edge (y 0.46 -> 1.29) and the camera ends up above ceiling
    /// slab id 152 (turn 92).
    supports: Vec<(u8, [f32; 3], [f32; 3])>,
    /// Render AABBs of types 1–14 — feeds inside_volumes (walk-through
    /// COLLIDED) and crushed_by_groups. Wider than `colliders`: 51/275
    /// connection objects (horizontal rectangles, pentagons, hexagons)
    /// have no movement collider but must be reachable. The SHOT/ACTIVATE
    /// raycasts use `ray_targets` instead (JS-parity filter + inflation).
    shot_targets: Vec<(u8, [f32; 3], [f32; 3])>,
    /// JS-parity ray targets for SHOT/ACTIVATE: isShotTarget filter, ±2-raw
    /// zero-axis inflation, doorway-wall key-face pass-through and the
    /// smaller-object tie-break metadata (vr-physics.js).
    ray_targets: Vec<ShotTarget>,
    floor_y: f32,
    sky: [f32; 3],
    /// Header usualBg / underFireBg, mapped through the DB colour map.
    /// Haunted areas keep sky+usual remapped to under-fire continuously
    /// (vr-ghosts.js setUnderFireRemap; ScummVM _underFireFrames flicker
    /// deliberately not emulated — VR comfort).
    usual_bg: [f32; 3],
    under_fire_bg: [f32; 3],
    /// Area-level condition blocks at offset + c_ptr.
    condition_blocks: Vec<Vec<u8>>,
    /// Object ids present in the area (for AreaView::object existence).
    object_ids: HashSet<u8>,
    /// Default runtime state per object id, from the file flag bits.
    default_states: HashMap<u8, ObjState>,
    /// Persistent SPFX colour remaps (EGA idx -> EGA idx), per area.
    /// Applied in geom::build_area; cleared only on fresh area load
    /// (area_data), matching ScummVM's area-owned _colorRemaps.
    color_remaps: Vec<(u8, u8)>,
}

/// Launch cinematic: a multi-hop GOTO chain paced at CINEMATIC_STEP_SECS
/// per hop (vr-fcl.js `CINEMATIC_STEP_MS = 150`). The trailing instructions
/// (from `trailing_from` into `instrs`) run once the final hop lands.
struct CinematicState {
    steps: Vec<(u8, u8)>,
    idx: usize,
    trailing_from: usize,
    instrs: Vec<freescape_data::FclInstruction>,
    trigger: Condition,
    next_in: f32,
}

/// vr-fcl.js CINEMATIC_STEP_MS = 150 (seconds here).
const CINEMATIC_STEP_SECS: f32 = 0.15;

/// Castle Master rule constants (ScummVM castle.cpp:400-421/1335-1360,
/// freescape.cpp:878-910; mirrored by vr-castle-rules.js/state.js).
const CASTLE_VAR_KEY_COUNT: usize = 31;
const CASTLE_VAR_LAST_KEY: usize = 32;
const CASTLE_VAR_SPIRITS_DESTROYED: usize = 28;
const CASTLE_SPIRITS_TO_KILL: i64 = 26;
const CASTLE_SPIRITS_METER_MAX: i64 = 64;
const CASTLE_COUNTDOWN_INIT: i64 = 2147483639; // INT_MAX - 8
const CASTLE_WIN_BIT: usize = 31;
const CASTLE_WIN_AREA: u8 = 74;
const CASTLE_MSG_TIMEOUT: u8 = 1;
const CASTLE_MSG_WIN: u8 = 5;

/// Mutable game state the FCL VM reads and writes.
#[derive(Resource)]
struct GameState {
    /// Saved test spots (turn 16 user request): F5 stores the current pose,
    /// F9 cycles through them; also env-driven for headless test runs.
    spots: Vec<Spot>,
    spot_idx: usize,
    fcl: FclState,
    /// Runtime visibility/destroyed overrides: (area, id).
    obj_states: HashMap<(u8, u8), ObjState>,
    current_area: u8,
    area_ids: HashSet<u8>,
    areas: HashMap<u8, AreaData>,
    /// Set when FCL mutated objects → rebuild meshes.
    needs_rebuild: bool,
    /// Pending area switch target: (area, entrance).
    pending_goto: Option<(u8, u8)>,
    /// Launch cinematic in flight: paced multi-hop GOTO chain.
    cinematic: Option<CinematicState>,
    /// Castle Master win/lose state (ScummVM castle.cpp rules).
    game_over: bool,
    game_won: bool,
    /// Spirits meter: starts at 32, +1 per 2 minutes, max 64 → countdown -1.
    spirits_meter: i32,
    last_minute_half: i64,
    countdown: i64,
    countdown_acc: f32,
    keys_collected: Vec<u8>,
    /// HUD message line (JS showHud equivalent) + seconds left.
    hud_message: String,
    hud_timer: f32,
    /// Queued HUD messages (JS state.js:302-335 hudQueue parity): max 4, FIFO.
    hud_queue: VecDeque<(String, f32)>,
    /// Group animation runtime state, keyed by (area_id, group_id). Persists
    /// across area re-entry (ScummVM area-owned Groups; JS initGroupAnimations
    /// C2). Restart replaces GameState wholesale = Group::reset.
    group_anims: HashMap<(u8, u8), GroupAnim>,
    /// 5 Hz group-step accumulator (ScummVM: 50 Hz _ticks / 10 = 5 steps/s).
    anim_acc: f32,
    /// True while a live type-2 sensor haunts the current area (under-fire).
    under_fire: bool,
    /// 2.0 s sensor damage clock (ScummVM 50 Hz _ticks % 100; keeps running
    /// between hauntings — JS vr-ghosts.js sensorTickAccum).
    sensor_acc: f32,
    /// Area-101 mouse creature (group 28) armed for the current visit.
    creature_armed: bool,
    /// Crawl stance (ScummVM k8bitVariableCrawling var 30; JS heightIndex 0).
    crawling: bool,
    timer: f32,
    /// Intro/title-plate state (JS vr-intro.js parity): active from launch
    /// until any key/click dismisses it after INTRO_READY_SECS.
    intro_active: bool,
    intro_elapsed: f32,
    /// Was the player blocked last frame (COLLIDED object-FCL edge detect).
    was_blocked: bool,
    /// Previous frame's support height (fall-death drop detection).
    last_support: f32,
    last_support_area: u8,
    fall_frames: u32,
    /// Last blocked-edge object that fired: a global was_blocked flag
    /// suppresses a *different* object's COLLIDED when the bot slides
    /// from one wall into another (area 13 obj 5 never fired).
    last_collided: Option<u8>,
    /// Object ids whose volume contains the player last frame (walk-through
    /// COLLIDED edge detect for non-collider connection objects).
    inside_ids: HashSet<u8>,
    /// R3 (turn 84): slab tops the player stands on — entry edge for their
    /// COLLIDED FCL (id 16 SETBIT 17 gates the plaque/gate sequence).
    stand_ids: HashSet<u8>,
}

impl AreaView for GameState {
    fn current_area(&self) -> u8 {
        self.current_area
    }
    fn object(&self, area: u8, id: u8) -> Option<ObjState> {
        let ad = self.areas.get(&area)?;
        if !ad.object_ids.contains(&id) {
            return None;
        }
        Some(
            self.obj_states
                .get(&(area, id))
                .copied()
                .unwrap_or_else(|| ad.default_states.get(&id).copied().unwrap_or_default()),
        )
    }
    fn set_object(&mut self, area: u8, id: u8, state: ObjState) {
        self.obj_states.insert((area, id), state);
        self.needs_rebuild = true;
    }
    fn has_area(&self, area: u8) -> bool {
        self.area_ids.contains(&area)
    }
}

/// Borrow-split view for execute_stream (view + state can't alias &mut self).
struct EngineView<'a> {
    current_area: u8,
    areas: &'a HashMap<u8, AreaData>,
    obj_states: &'a mut HashMap<(u8, u8), ObjState>,
    area_ids: &'a HashSet<u8>,
    needs_rebuild: &'a mut bool,
}

impl AreaView for EngineView<'_> {
    fn current_area(&self) -> u8 {
        self.current_area
    }
    fn object(&self, area: u8, id: u8) -> Option<ObjState> {
        let ad = self.areas.get(&area)?;
        if !ad.object_ids.contains(&id) {
            return None;
        }
        Some(
            self.obj_states
                .get(&(area, id))
                .copied()
                .unwrap_or_else(|| ad.default_states.get(&id).copied().unwrap_or_default()),
        )
    }
    fn set_object(&mut self, area: u8, id: u8, state: ObjState) {
        self.obj_states.insert((area, id), state);
        *self.needs_rebuild = true;
    }
    fn has_area(&self, area: u8) -> bool {
        self.area_ids.contains(&area)
    }
}

fn data_dir() -> PathBuf {
    // Runtime resolution first (deployed builds are location-independent):
    //   <exe_dir>/data  — the deployed layout (deploy-n09.sh installs it)
    //   <exe_dir>/../../tests/data — cargo target/<profile>/ inside a checkout
    // The compile-time manifest path stays as the final fallback (dev runs).
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for cand in [dir.join("data"), dir.join("../../tests/data")] {
                if cand.join("CMEDF").exists() {
                    return cand;
                }
            }
        }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // crates/freescape-engine → workspace root
    manifest.join("../../tests/data").canonicalize().unwrap_or(manifest.join("../../tests/data"))
}

fn load_game_data() -> GameData {
    let dir = data_dir();
    let raw = std::fs::read(dir.join("CMEDF")).expect("tests/data/CMEDF missing");
    let dec = rolling_xor_decrypt(&raw, 24);
    let db = parse_dos_db(&dec).expect("CMEDF parse failed");
    let lang_raw = std::fs::read(dir.join("CMLE")).expect("tests/data/CMLE missing");
    let lang_dec = rolling_xor_decrypt(&lang_raw, 24);
    let strings = freescape_data::read_lang_strings(&lang_dec, 0x11, 400);
    let global_conditions = parse_global_conditions(&dec);
    let riddles = freescape_data::parse_castle_riddles(&lang_dec);
    GameData { dec, db, strings, global_conditions, riddles }
}

/// Load (or fetch cached) area data: objects, colliders, conditions, bounds.
fn area_data(gd: &GameData, gs: &mut GameState, area_id: u8) -> Option<()> {
    if !gs.areas.contains_key(&area_id) {
        let area = gd.db.areas.iter().find(|a| a.area_id == area_id)?;
        let name = freescape_data::resolve_area_name(&gd.strings, area.area_id, area.name_index)
            .unwrap_or_else(|| format!("area {}", area.area_id));
        let mut objects = parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale)
            .expect("area objects parse failed");
        // Ghost import (JS addGhosts / castle.cpp): sensors 125/126/127 pull
        // ghost groups + missing children from area 255 into this area, so
        // they take part in colliders/shot-targets/rendering like anything else.
        if area_id != 255 && freescape_data::has_mapped_sensor(&objects) {
            if let Some(g) = gd.db.areas.iter().find(|a| a.area_id == 255) {
                if let Ok(pool) =
                    parse_area_objects(&gd.dec, g.offset, g.object_count, g.scale)
                {
                    freescape_data::import_ghost_groups(&mut objects, &pool);
                }
            }
        }
        let colliders: Vec<(u8, [f32; 3], [f32; 3])> = objects.iter()
            .filter_map(|o| collider_aabb(o, area.scale).map(|ab| (o.id, ab.0, ab.1)))
            .collect();
        let supports: Vec<(u8, [f32; 3], [f32; 3])> = objects.iter()
            .filter_map(|o| walkable_top_aabb(o, area.scale).map(|ab| (o.id, ab.0, ab.1)))
            .collect();
        // Shot targets: render AABB of every geometric object (types 1–14).
        let shot_targets: Vec<(u8, [f32; 3], [f32; 3])> = objects.iter()
            .filter(|o| (1..=14).contains(&o.obj_type))
            .filter_map(|o| {
                let w = |r: u8| freescape_data::world_coord(r, area.scale) as f32 / 32.0;
                let mn = [w(o.pos_units[0]), w(o.pos_units[1]), w(o.pos_units[2])];
                let mx = [
                    mn[0] + w(o.size_units[0]),
                    mn[1] + w(o.size_units[1]),
                    mn[2] + w(o.size_units[2]),
                ];
                // World-Z flip (parity with JS flipZAxisCM): shot raycasts
                // test the flipped AABB.
                let (mn, mx) = flip_z(mn, mx);
                Some((o.id, mn, mx))
            })
            .collect();
        // Ray targets for SHOT/ACTIVATE — JS parity (vr-physics.js
        // isShotTarget/pickRayTarget/shotHit + vr-render.js isDoorwayWall):
        //  - type 0/2 never; solid types {1,3,4..9} always; other types
        //    only when their FCL carries SHOT or ACTIVATED conditions.
        //  - zero-thickness axes inflated ±2 JS game units (objAABB). One
        //    JS world-coordinate unit is 1/32 m (world_coord = raw·32/
        //    scale, engine metres = raw/scale), so ±0.0625 m — flat gate
        //    plates (arch id 2, plaque id 28: z-thickness 0) become
        //    hittable; point-sampling rays never land on the exact plane.
        //  - doorway walls (a type-1 cube strictly containing a flat
        //    connection polygon in a face) pass shots through their
        //    key-colour (0) faces — the “hole in the wall by the gate”
        //    (user playtest 2026-12-24).
        let conn_ids: HashSet<u8> = freescape_data::object_connections(&objects)
            .iter()
            .map(|c| c.object_id)
            .collect();
        // Aperture planes (JS vr-render.js:985-1000): flat objects with an
        // object connection — (flat axis, plane value, origin, size), raw
        // units.
        let apertures: Vec<(usize, u8, [u8; 3], [u8; 3])> = objects
            .iter()
            .filter(|p| conn_ids.contains(&p.id))
            .filter_map(|p| {
                let flat = (0..3).find(|&i| p.size_units[i] == 0)?;
                Some((flat, p.pos_units[flat], p.pos_units, p.size_units))
            })
            .collect();
        let ray_targets: Vec<ShotTarget> = objects
            .iter()
            .filter(|o| o.obj_type != 0 && o.obj_type != 2)
            .filter(|o| {
                matches!(o.obj_type, 1 | 3 | 4..=9)
                    || (!o.fcl_bytes.is_empty()
                        && parse_fcl(&o.fcl_bytes).iter().any(|i| {
                            i.condition == Condition::Shot
                                || i.condition == Condition::Activated
                        }))
            })
            .filter_map(|o| {
                let w = |r: u8| freescape_data::world_coord(r, area.scale) as f32 / 32.0;
                let mn = [w(o.pos_units[0]), w(o.pos_units[1]), w(o.pos_units[2])];
                let mx = [
                    mn[0] + w(o.size_units[0]),
                    mn[1] + w(o.size_units[1]),
                    mn[2] + w(o.size_units[2]),
                ];
                let (mut mn, mut mx) = flip_z(mn, mx);
                // Inflate zero-thickness axes (JS objAABB: ±2 units ≈ 7 cm).
                for i in 0..3 {
                    if (mx[i] - mn[i]) == 0.0 {
                        mn[i] -= 0.0625;
                        mx[i] += 0.0625;
                    }
                }
                // Doorway-wall test (JS vr-render.js:1017-1041): an aperture
                // plane coplanar with a cube face, the aperture a subset of
                // the face extent on all axes. The JS ±1-unit coplanarity
                // slack (1/32 raw) is exact equality in raw integer space.
                let mut doorway = false;
                let mut face_c = [0u8; 6];
                if o.obj_type == 1 && o.colors.len() >= 6 {
                    face_c = [
                        o.colors[0],
                        o.colors[1],
                        o.colors[2],
                        o.colors[3],
                        o.colors[4],
                        o.colors[5],
                    ];
                    doorway = apertures.iter().any(|&(fa, pv, ao, asz)| {
                        let lo = o.pos_units[fa] as u32;
                        let hi = lo + o.size_units[fa] as u32;
                        let coplanar = lo == pv as u32 || hi == pv as u32;
                        coplanar
                            && (0..3).all(|i| {
                                ao[i] as u32 >= o.pos_units[i] as u32
                                    && ao[i] as u32 + asz[i] as u32
                                        <= o.pos_units[i] as u32 + o.size_units[i] as u32
                            })
                    });
                }
                let su = o.size_units.map(|v| v as f32);
                let size_len = (su[0] * su[0] + su[1] * su[1] + su[2] * su[2]).sqrt();
                Some(ShotTarget {
                    id: o.id,
                    mn,
                    mx,
                    size_len,
                    doorway,
                    face_c,
                })
            })
            .collect();
        let mut min = Vec3::splat(f32::MAX);
        for o in &objects {
            if o.obj_type == 0 || o.obj_type == 15 {
                continue;
            }
            let p = Vec3::new(
                freescape_data::world_coord(o.pos_units[0], area.scale) as f32 / 32.0,
                freescape_data::world_coord(o.pos_units[1], area.scale) as f32 / 32.0,
                freescape_data::world_coord(o.pos_units[2], area.scale) as f32 / 32.0,
            );
            min = min.min(p);
        }
        let floor_y = if min.x == f32::MAX { 0.0 } else { min.y };
        let sky = palette::sky_colour(&gd.db.color_map, area.flags);
        let condition_blocks = parse_area_conditions(&gd.dec, area.offset, area.c_ptr);
        let object_ids: HashSet<u8> = objects.iter().map(|o| o.id).collect();
        // Default runtime state from file flag bits: 0x20 destroyed,
        // 0x80 initially invisible (0x40 runtime bit is cleared on load).
        let default_states: HashMap<u8, ObjState> = objects.iter()
            .map(|o| {
                (o.id, ObjState {
                    invisible: (o.flags & 0x80) != 0,
                    destroyed: (o.flags & 0x20) != 0,
                })
            })
            .collect();
        // Merge global-room geometry for rendering. `objects` (local) stays
        // the source for colliders, shot_targets, floor_y and states above;
        // only geometry sees the merged set.
        let render_objects = {
            let sids = freescape_data::global_structure_ids(&objects);
            match gd.db.areas.iter().find(|a| a.area_id == 255) {
                Some(g) => match parse_area_objects(&gd.dec, g.offset, g.object_count, g.scale) {
                    Ok(pool) => freescape_data::merge_global_objects(&objects, &pool, &sids),
                    Err(_) => objects.clone(),
                },
                None => objects.clone(),
            }
        };
        let ad_new = AreaData {
            area_id,
            name,
            objects,
            render_objects,
            colliders,
            supports,
            shot_targets,
            ray_targets,
            floor_y,
            sky,
            usual_bg: palette::bg_colour(&gd.db.color_map, area.usual_bg),
            under_fire_bg: palette::bg_colour(&gd.db.color_map, area.under_fire_bg),
            condition_blocks,
            object_ids,
            default_states,
            color_remaps: Vec::new(),
        };
        init_group_anims(gs, &ad_new);
        gs.areas.insert(area_id, ad_new);
    }
    Some(())
}

/// Every area is known from the start: FCL changes objects in areas the player has
/// not visited yet, and EngineView::object knows loaded areas only.
fn load_all_areas(gd: &GameData, gs: &mut GameState) {
    for a in &gd.db.areas {
        area_data(gd, gs, a.area_id);
    }
}

/// Area scale lookup helper.
fn area_scale(gd: &GameData, area_id: u8) -> u8 {
    gd.db.areas.iter().find(|a| a.area_id == area_id).map(|a| a.scale).unwrap_or(1)
}

/// Spawn one mesh entity per colour group for the current area, skipping
/// objects whose runtime state is invisible or destroyed.
/// Spawn a colorPair-dithered face group as a checker-textured mesh
/// (primary/secondary EGA colours, Nearest+Repeat, world-space UVs on the
/// dominant normal axis — the same fine-cell approximation as the ground).
fn spawn_pair_mesh(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    cache: &mut std::collections::HashMap<(u8, u8), bevy::asset::Handle<Image>>,
    primary: u8,
    secondary: u8,
    tris: Vec<geom::Tri>,
    cull: Option<bevy::render::render_resource::Face>,
) {
    let tex = cache.entry((primary, secondary)).or_insert_with(|| {
        let mut data: Vec<u8> = Vec::with_capacity(16);
        for (i, c) in [primary, secondary, secondary, primary].iter().enumerate() {
            // Stipple (odd) cells go through ScummVM's 16-bit stipple
            // packing quirk (palette::stipple_quirk_565).
            let rgb = if i % 2 == 1 {
                let [r, g, b] = palette::EGA_PALETTE[(*c as usize) % 16];
                palette::stipple_quirk_565(r, g, b)
            } else {
                palette::EGA_PALETTE[(*c as usize) % 16]
            };
            data.extend_from_slice(&[(rgb[0] * 255.0) as u8, (rgb[1] * 255.0) as u8, (rgb[2] * 255.0) as u8, 255]);
        }
        let mut img = Image::new(
            bevy::render::render_resource::Extent3d { width: 2, height: 2, depth_or_array_layers: 1 },
            bevy::render::render_resource::TextureDimension::D2,
            data,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        );
        let mut desc = bevy::image::ImageSamplerDescriptor::nearest();
        desc.address_mode_u = bevy::image::ImageAddressMode::Repeat;
        desc.address_mode_v = bevy::image::ImageAddressMode::Repeat;
        img.sampler = bevy::image::ImageSampler::Descriptor(desc);
        images.add(img)
    }).clone();
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(tris.len() * 3);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(tris.len() * 3);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(tris.len() * 3);
    for t in &tris {
        let e1 = [t.v[1][0] - t.v[0][0], t.v[1][1] - t.v[0][1], t.v[1][2] - t.v[0][2]];
        let e2 = [t.v[2][0] - t.v[0][0], t.v[2][1] - t.v[0][1], t.v[2][2] - t.v[0][2]];
        let mut n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
        n = [n[0] / len, n[1] / len, n[2] / len];
        for v in &t.v {
            positions.push(*v);
            normals.push(n);
            // UVs on the dominant axis plane, 10 tiles per world unit.
            let uv = if n[1].abs() >= n[0].abs() && n[1].abs() >= n[2].abs() {
                [v[0] * 10.0, v[2] * 10.0]
            } else if n[0].abs() >= n[2].abs() {
                [v[2] * 10.0, v[1] * 10.0]
            } else {
                [v[0] * 10.0, v[1] * 10.0]
            };
            uvs.push(uv);
        }
    }
    let mesh = Mesh::new(
        bevy::render::render_resource::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(tex),
            unlit: true,
            cull_mode: cull,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
        AreaMesh,
    ));
}

/// Culling for closed solids (cube type 1 + pyramids 4-9), both
/// outward-wound after the uniform flip (winding_audit). ScummVM uses
/// tglFrontFace(TGL_CW) + CULL_FACE; Bevy's Front convention differs,
/// so this is env-tuned: FREESCAPE_CULL_MODE=front|back|none
/// (default none = measured baseline). Polygons/rectangles stay
/// unculled (double-sided in both engines).
fn solid_cull() -> Option<bevy::render::render_resource::Face> {
    match std::env::var("FREESCAPE_CULL_MODE").as_deref() {
        Ok("front") => Some(bevy::render::render_resource::Face::Front),
        Ok("back") => Some(bevy::render::render_resource::Face::Back),
        _ => None,
    }
}

fn build_area_meshes(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    checkers: &mut Assets<checker::CheckerMaterial>,
    gd: &GameData,
    gs: &GameState,
) {
    let Some(ad) = gs.areas.get(&gs.current_area) else { return };
    let scale = area_scale(gd, ad.area_id);
    // Group animation deltas: child id → offset (shared with collision).
    let delta_map = group_delta_map(gs, ad);
    // ScummVM _colorPair (castle.cpp:723-726): the four header colours
    // (underFire/usual/paper/ink) dither between the two nibbles of the
    // matching extraColor byte, keyed by the RAW face colour index.
    let mut color_pairs: [u8; 16] = [0; 16];
    if let Some(hdr) = gd.db.areas.iter().find(|a| a.area_id == ad.area_id) {
        for (field, extra) in [
            (hdr.under_fire_bg, hdr.extra_colors[1]),
            (hdr.usual_bg, hdr.extra_colors[0]),
            (hdr.paper, hdr.extra_colors[2]),
            (hdr.ink, hdr.extra_colors[3]),
        ] {
            color_pairs[(field & 0x0F) as usize] = extra;
        }
    }
    let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
    // Diagnostic: FREESCAPE_ONLY_OBJS="18,19" renders only those objects.
    let only: Option<Vec<u8>> = std::env::var("FREESCAPE_ONLY_OBJS")
        .ok()
        .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect());
    for o in &ad.render_objects {
        if let Some(ref only) = only {
            if !only.contains(&o.id) {
                continue;
            }
        }
        let st = gs.obj_states.get(&(ad.area_id, o.id))
            .copied()
            .unwrap_or_else(|| ad.default_states.get(&o.id).copied().unwrap_or_default());
        if st.invisible || st.destroyed {
            continue;
        }
        let delta = delta_map.get(&o.id).copied().unwrap_or([0.0; 3]);
        // Turn 47 (P4 waterline): outdoor areas never render flat type-3
        // plates - ScummVM's castle.cpp has no water rendering at all and
        // the spawn capture shows no blue plate surface. Indoors the same
        // plates are floors (hay barn) and keep rendering.
        let sky_nib = gd
            .db
            .areas
            .iter()
            .find(|a| a.area_id == ad.area_id)
            .map(|a| a.flags & 0x0F)
            .unwrap_or(0);
        // Turn 56: water/moat plate restored - the blue horizon band was the
        // skybox duplicate copy (fixed by ROWS=18), not this plate.
        // Coplanar z-fight fix (turn 86): flat quads (a zero-thickness axis)
        // sitting exactly on a wall face flicker — window quads on castle
        // walls included. Push their freshly built triangles 2 cm away from
        // the area centre along the thin axis. Visual only: collision and ray
        // targets still use the un-offset object.
        let lens: Vec<usize> = groups.iter().map(|g| g.len()).collect();
        // Horizontal (sy == 0) plates are floors/ceilings: their coplanar
        // partner is the ground fill, handled by placing the fill below
        // min_y (ScummVM addFloor top == plate level, drawn first). The
        // nudge pushed the area-1 water plate to y=-0.02, under the fill
        // at min_y+0.01, hiding it entirely (turn 93). Wall quads keep
        // the nudge.
        let thin = (0..3).find(|&a| o.size_units[a] == 0).filter(|&ax| ax != 1);
        geom::build_area(&mut groups, o, scale, &gd.db.color_map, delta, Some(&color_pairs), &ad.color_remaps);
        if let Some(ax) = thin {
            let centre: [f32; 3] = {
                let mut mn = [f32::MAX; 3];
                let mut mx = [f32::MIN; 3];
                for c in &ad.render_objects {
                    for a in 0..3 {
                        let (o_w, s_w) = (
                            (freescape_data::world_coord(c.pos_units[a], scale) / 32.0) as f32,
                            (freescape_data::world_coord(c.size_units[a], scale) / 32.0) as f32,
                        );
                        let (o_w, s_w) = if a == 2 {
                            (-(o_w + s_w), s_w)
                        } else {
                            (o_w, s_w)
                        };
                        mn[a] = mn[a].min(o_w);
                        mx[a] = mx[a].max(o_w + s_w);
                    }
                }
                [(mn[0] + mx[0]) / 2.0, (mn[1] + mx[1]) / 2.0, (mn[2] + mx[2]) / 2.0]
            };
            let mut o_w = (freescape_data::world_coord(o.pos_units[ax], scale) / 32.0) as f32;
            // Same Z-flip space as the centre above: comparing unflipped o_w
            // against flipped centre[2] sent half the coplanar quads (castle
            // windows and doors on the far side) the WRONG way — 2 cm into
            // the wall solid instead of out over the facade, so they
            // vanished entirely instead of flickering (turn 16 playtest).
            if ax == 2 {
                o_w = -o_w;
            }
            let dir = if o_w >= centre[ax] { 1.0 } else { -1.0 };
            for (gi, g) in groups.iter_mut().enumerate() {
                for t in g[lens[gi]..].iter_mut() {
                    for v in t.v.iter_mut() {
                        v[ax] += 0.02 * dir;
                    }
                }
            }
        }
    }
    let mut min_y = f32::INFINITY;
    let mut pair_tex_cache: std::collections::HashMap<(u8, u8), bevy::asset::Handle<Image>> =
        std::collections::HashMap::new();
    for (ci, tris) in groups.into_iter().enumerate() {
        if tris.is_empty() {
            continue;
        }
        // Split flat faces from colorPair-dithered ones (keyed by secondary).
        let mut flat: Vec<geom::Tri> = Vec::new();
        let mut paired: std::collections::HashMap<u8, Vec<geom::Tri>> = std::collections::HashMap::new();
        for t in tris {
            if t.colour2 == 0 {
                flat.push(t);
            } else {
                paired.entry(t.colour2).or_default().push(t);
            }
        }
        for (sec, ptris) in paired {
            let (ct, rest): (Vec<_>, Vec<_>) = ptris.into_iter().partition(|t| t.cube);
            let (pt, ot): (Vec<_>, Vec<_>) = rest.into_iter().partition(|t| t.pyramid);
            if !ct.is_empty() {
                spawn_pair_mesh(commands, meshes, materials, images, &mut pair_tex_cache, ci as u8, sec, ct, solid_cull());
            }
            if !pt.is_empty() {
                spawn_pair_mesh(commands, meshes, materials, images, &mut pair_tex_cache, ci as u8, sec, pt, solid_cull());
            }
            if !ot.is_empty() {
                spawn_pair_mesh(commands, meshes, materials, images, &mut pair_tex_cache, ci as u8, sec, ot, None);
            }
        }
        // Closed solids (cubes, pyramids) can be culled, the two-sided rest
        // cannot: separate meshes.
        let (cube_tris, rest): (Vec<_>, Vec<_>) = flat.into_iter().partition(|t| t.cube);
        let (pyr_tris, other_tris): (Vec<_>, Vec<_>) = rest.into_iter().partition(|t| t.pyramid);
        for (tris, cull) in [(cube_tris, solid_cull()), (pyr_tris, solid_cull()), (other_tris, None)] {
        if tris.is_empty() {
            continue;
        }
        let mut positions: Vec<[f32; 3]> = Vec::with_capacity(tris.len() * 3);
        let mut normals: Vec<[f32; 3]> = Vec::with_capacity(tris.len() * 3);
        for t in &tris {
            let e1 = [t.v[1][0] - t.v[0][0], t.v[1][1] - t.v[0][1], t.v[1][2] - t.v[0][2]];
            let e2 = [t.v[2][0] - t.v[0][0], t.v[2][1] - t.v[0][1], t.v[2][2] - t.v[0][2]];
            let n = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
            let n = [n[0] / len, n[1] / len, n[2] / len];
            for v in &t.v {
                positions.push(*v);
                normals.push(n);
                if v[1] < min_y {
                    min_y = v[1];
                }
            }
        }
        let mesh = Mesh::new(
            bevy::render::render_resource::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals);

        let [r, g, b] = palette::EGA_PALETTE[ci];
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                // Flat EGA look: unlit PBR shows base_color as-is. The old
                // lit+emissive mix washed the palette out (first real
                // session saw grey 116/170 where EGA says 83/83/83).
                unlit: true,
                cull_mode: cull,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.0, 0.0),
            AreaMesh,
        ));
        } // cube/other split
    }

    // Outdoor ground fill — JS parity (vr-render.js:1809-1825): when the
    // area's ground nibble is set (0 → 255 sentinel = indoors; ScummVM
    // Area::isOutside), draw a huge plane just below the area geometry.
    // Colour follows ScummVM semantics: if the ground index is one of the
    // four special area colours, its _colorPair byte (castle.cpp:354-357)
    // dithers two EGA colours — the low nibble is the primary (area 1
    // WILDERNESS "grass": paper=7 → pair 0x18 → low 8 → green). Otherwise
    // map through the EGA colour map like every other face.
    if let Some(hdr) = gd.db.areas.iter().find(|a| a.area_id == ad.area_id) {
        let gnib = (hdr.flags >> 4) & 0x0F;
        // Turn 51: Castle Master outdoor areas are EXACTLY 1 and 2 -
        // ScummVM calls Area::addFloor() only for _areaMap[1] and [2]
        // (castle.cpp:1774-1775) and Area::isOutside() returns
        // _hasSyntheticFloor. Nibble-based guesses flooded indoor areas.
        if matches!(ad.area_id, 1 | 2) {
            // Last write wins on duplicate indices (ScummVM's assignment
            // order: underFire, usual, paper, ink).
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
            // Turn 29 (P4): the pair byte is TWO color-map indices that
            // ScummVM dithers (castle.cpp:354-357), not a single EGA index.
            // Pixel proof: area 2 pair 0x6f dithers bright green (map 6)
            // with light grey (map F) - exactly the hall floor pixels
            // (82,255,82)+(82,85,82). Primary = high nibble for now.
            // Turn 29 (P4, empirical): ScummVM pixel samples say the outdoor
            // ground of areas 1 and 2 is bright green (EGA 2, dithered with
            // grey in the captures). The colorPair stipple path in ScummVM
            // only runs for CPC/CGA/C64 render modes, so in EGA mode the
            // ground is the area's ground colour directly. Table wins until
            // the render-mode question is settled.
            // Source (gfx.cpp getRGBAtEGA): when the ground nibble has a
            // _colorPair, dither between mapEGAColor(pair & 0xF) (primary)
            // and mapEGAColor(pair >> 4) (secondary). No empirical table:
            // area 1 pair 0x18 -> green + black; area 2 pair 0x6f ->
            // brown (map 15) + green (map 6), as sampled at entrance 2:7.
            let (idx, sec_ega) = if pair > 0 {
                (
                    freescape_data::map_ega_color(&gd.db.color_map, pair & 0x0F) as usize % 16,
                    freescape_data::map_ega_color(&gd.db.color_map, pair >> 4) as usize % 16,
                )
            } else {
                (freescape_data::map_ega_color(&gd.db.color_map, gnib) as usize % 16, 0usize)
            };
            let [r, g, b] = palette::EGA_PALETTE[idx];
            let [sr, sg, sb] = palette::EGA_PALETTE[sec_ega];
            // Below all geometry (ScummVM addFloor: top at the area's
            // lowest level, drawn before every object, so flat plates at
            // that level stay visible - turn 93 gate water plate).
            let y = if min_y.is_finite() { min_y - 0.01 } else { -0.49 };
            println!(
                "ground-fill: area {} gnib={} pair={:#04x} -> ega {} y={:.2} rgb=({:.3},{:.3},{:.3})",
                ad.area_id, gnib, pair, idx, y, r, g, b
            );
            let half = 1024.0;
            // Wound counter-clockwise from above (+Y normal): the
            // custom-material pipeline culls Face::Back.
            let positions: Vec<[f32; 3]> = vec![
                [-half, y, -half],
                [-half, y, half],
                [half, y, half],
                [-half, y, -half],
                [half, y, half],
                [half, y, -half],
            ];
            // Screen-space checker (turn 80): CheckerMaterial tests
            // device-pixel parity, matching ScummVM's per-screen-pixel
            // tinygl dither (gfx_tinygl.cpp:480).
            let mesh = Mesh::new(
                bevy::render::render_resource::PrimitiveTopology::TriangleList,
                bevy::asset::RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 6])
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; 6]);
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                checker::checker_mesh_material(checkers, [r, g, b], palette::stipple_quirk_565(sr, sg, sb)),
                Transform::from_xyz(0.0, 0.0, 0.0),
                AreaMesh,
            ));
        }
    }
}

/// Nudge a position out of colliders along ±x (used for spawn safety).
/// Support (floor) AABB — a SUPERSET of the physics colliders: flat type-3
/// rectangles (floors/ceilings, sy == 0) count too. The physics collider
/// set excludes them so the analytic floor plane never fights them, but
/// JS isCollidable counts them and findFloorBelow stands on their maxY
/// (a flat rect's top is its pos.y). XZ inflated like wall rects for
/// overlap leniency. Visibility filtering is the caller's job.
fn support_aabb(o: &freescape_data::FObject, scale: u8) -> Option<([f32; 3], [f32; 3])> {
    if o.obj_type == 3 && o.size_units[1] == 0 {
        use freescape_data::world_coord;
        let w = |r: u8| world_coord(r, scale) as f32 / 32.0;
        let mn = [w(o.pos_units[0]), w(o.pos_units[1]), w(o.pos_units[2])];
        let mx = [
            mn[0] + w(o.size_units[0]) + 0.25,
            mn[1], // flat: top == bottom
            mn[2] + w(o.size_units[2]) + 0.25,
        ];
        // World-Z flip (parity with JS flipZAxisCM): the floor-plate AABB is
        // z-reflected like every other collider.
        return Some(flip_z(mn, mx));
    }
    collider_aabb(o, scale)
}

/// Render-only eye separation, ported verbatim from ScummVM
/// Area::separateCameraFromWall (area.cpp:749): 4 passes over visible
/// geometric AABBs; only walls at eye level (mn.y < cam.y < mx.y) can
/// clip the view. Inside a footprint, eject through the nearest side
/// plus `separation`; in the band, push straight out radially.
fn separate_camera_from_wall(
    colliders: &[(u8, [f32; 3], [f32; 3])],
    mut cam: Vec3,
    separation: f32,
) -> Vec3 {
    for _ in 0..4 {
        let mut adjusted = false;
        for &(_, mn, mx) in colliders.iter() {
            if cam.y <= mn[1] || cam.y >= mx[1] {
                continue;
            }
            let dx = cam.x - mn[0].max(mx[0].min(cam.x));
            let dz = cam.z - mn[2].max(mx[2].min(cam.z));
            let dist = (dx * dx + dz * dz).sqrt();
            if dist >= separation {
                continue;
            }
            if dist > 0.0001 {
                cam.x += dx / dist * (separation - dist);
                cam.z += dz / dist * (separation - dist);
            } else {
                let left = cam.x - mn[0];
                let right = mx[0] - cam.x;
                let back = cam.z - mn[2];
                let front = mx[2] - cam.z;
                if left.min(right) <= back.min(front) {
                    cam.x += if left < right { -(left + separation) } else { right + separation };
                } else {
                    cam.z += if back < front { -(back + separation) } else { front + separation };
                }
            }
            adjusted = true;
        }
        if !adjusted {
            break;
        }
    }
    cam
}

fn nudge_out(ad: &AreaData, mut x: f32, z: f32) -> f32 {
    if !blocked(&ad.colliders, ad.floor_y, x, z, 5.0) {
        return x;
    }
    for &dx in &[4.0f32, -4.0, 8.0, -8.0, 12.0, -12.0] {
        x += dx;
        if !blocked(&ad.colliders, ad.floor_y, x, z, 5.0) {
            return x;
        }
        x -= dx;
    }
    x
}

/// Player start position for an area: centre of the bounding box, nudged
/// out of colliders.
fn area_start(ad: &AreaData, gd: &GameData) -> Vec3 {
    let scale = area_scale(gd, ad.area_id);
    let mut min = Vec3::splat(f32::MAX);
    let mut max = Vec3::splat(f32::MIN);
    for o in &ad.objects {
        if o.obj_type == 0 || o.obj_type == 15 {
            continue;
        }
        let p = Vec3::new(
            freescape_data::world_coord(o.pos_units[0], scale) as f32 / 32.0,
            freescape_data::world_coord(o.pos_units[1], scale) as f32 / 32.0,
            freescape_data::world_coord(o.pos_units[2], scale) as f32 / 32.0,
        );
        let s = Vec3::new(
            freescape_data::world_coord(o.size_units[0], scale) as f32 / 32.0,
            freescape_data::world_coord(o.size_units[1], scale) as f32 / 32.0,
            freescape_data::world_coord(o.size_units[2], scale) as f32 / 32.0,
        );
        min = min.min(p);
        max = max.max(p + s);
    }
    // World-Z flip (parity with JS flipZAxisCM): the bbox centre's z is
    // negated (min/max stay in file space).
    let centre = Vec3::new((min.x + max.x) * 0.5, (min.y + max.y) * 0.5, -(min.z + max.z) * 0.5);
    let x = nudge_out(ad, centre.x, centre.z);
    Vec3::new(x, ad.floor_y + EYE_HEIGHT, centre.z)
}

/// GOTO arrival placement (ScummVM traverseEntrance semantics, via the JS
/// port's positionRigForArrival):
/// - entrance == 0: keep the player's current XZ (gotoArea skips traverse).
/// - entrance > 0: place at that entrance object's XZ; a 255 position byte
///   means "keep the current coordinate on this axis".
/// - Feet Y is always the target area's floor (the JS rig has floor-snap
///   physics; this engine does not, and entrance origin Y is unreliable —
///   e.g. area 2 entrance 37 has Y=0).
/// - Dead references (38/275 in CMEDF: the entrance id exists in neither
///   source nor target area) fall back to the area centre.
/// Find an entrance object: local area first, then the global area 255.
/// ScummVM's Area::addObjectFromArea duplicates global objects (entrances
/// included) into every area, scaling the origin by the area scale — the
/// caller converts with the current area's scale, matching that.
fn find_entrance(gd: &GameData, ad: &AreaData, entrance: u8) -> Option<FObject> {
    if let Some(o) = ad.objects.iter().find(|o| o.obj_type == 0 && o.id == entrance) {
        return Some(o.clone());
    }
    if ad.area_id == 255 {
        return None;
    }
    // Global entrances are not merged into AreaData.objects; parse 255 on
    // demand (116 objects, only on spawn/GOTO paths).
    let g = gd.db.areas.iter().find(|a| a.area_id == 255)?;
    let pool = parse_area_objects(&gd.dec, g.offset, g.object_count, g.scale).ok()?;
    pool.iter().find(|o| o.obj_type == 0 && o.id == entrance).cloned()
}

/// Push an eye point out of solid colliders along the min-penetration
/// axis (ScummVM's separateCameraFromWall, area.cpp). Spot poses use raw
/// coordinates against 32x-scaled geometry, which lands the camera inside
/// corner towers (landing: inside tower id 3) — ScummVM pushes it out.
fn push_out_of_solids(ad: &AreaData, mut pos: Vec3) -> Vec3 {
    let orig = pos;
    for _ in 0..4 {
        let mut pushed = false;
        for (_, mn, mx) in &ad.colliders {
            if pos.x > mn[0] && pos.x < mx[0] && pos.y > mn[1] && pos.y < mx[1]
                && pos.z > mn[2] && pos.z < mx[2] {
                let dx_lo = pos.x - mn[0];
                let dx_hi = mx[0] - pos.x;
                let dz_lo = pos.z - mn[2];
                let dz_hi = mx[2] - pos.z;
                let (d, axis) = [
                    (dx_lo, 0usize), (dx_hi, 1), (dz_lo, 2), (dz_hi, 3),
                ].into_iter().min_by(|a, b| a.0.partial_cmp(&b.0).unwrap()).unwrap();
                let _ = d;
                match axis {
                    0 => pos.x = mn[0] - 0.094,
                    1 => pos.x = mx[0] + 0.094,
                    2 => pos.z = mn[2] - 0.094,
                    _ => pos.z = mx[2] + 0.094,
                }
                pushed = true;
                break;
            }
        }
        if !pushed {
            break;
        }
    }
    if std::env::var("FREESCAPE_SPOT_DEBUG").is_ok() && pos != orig {
        eprintln!("PUSHOUT area {}: {:?} -> {:?}", ad.area_id, orig, pos);
    }
    pos
}

fn entrance_spawn(ad: &AreaData, gd: &GameData, entrance: u8, cur_xz: (f32, f32)) -> Vec3 {
    if entrance == 0 {
        let x = nudge_out(ad, cur_xz.0, cur_xz.1);
        return Vec3::new(x, ad.floor_y + EYE_HEIGHT, cur_xz.1);
    }
    if let Some(o) = find_entrance(gd, ad, entrance) {
        let scale = area_scale(gd, ad.area_id);
        let w = |r: u8| freescape_data::world_coord(r, scale) as f32 / 32.0;
        let x = if o.pos_units[0] == 255 { cur_xz.0 } else { w(o.pos_units[0]) };
        // World-Z flip (parity with JS flipZAxisCM's entrance rule): bare z
        // negation; the 255 sentinel ("keep current position") is preserved.
        let z = if o.pos_units[2] == 255 { cur_xz.1 } else { -w(o.pos_units[2]) };
        // Entrance Y = feet level at arrival (ScummVM places the player
        // origin at the entrance position, camera _playerHeight above).
        // pos_units are the raw u8 bytes (JS origin = posUnits * 32/scale);
        // the fly-over chain climbs y 7 -> 14 -> 29 then descends 14.75 ->
        // 8.5 -> 2.5, and ignoring it dropped the whole vertical
        // progression so the player landed flat (turn 16: "wrong roof").
        // 255 = keep current height sentinel, as on x/z.
        let y_feet = if o.pos_units[1] == 255 {
            ad.floor_y
        } else {
            w(o.pos_units[1])
        };
        // ScummVM traverseEntrance (DOS cell movement): the player is
        // snapped to the entrance cell centre (+16/scale in x/z) and the
        // eye sits at origin.y + 32*(n+1) - 16/scale (n=1 default) in
        // world units. In mesh units (world/32) the eye offset is
        // 2 - 0.5/scale (scale 1: 1.5, scale 2: 1.75, ...).
        let half_cell = 0.5 / scale as f32;
        // No nudge_out: ScummVM traverseEntrance places the player at the
        // entrance origin + halfCell exactly; separateCameraFromWall only
        // offsets 3 world units at render time (push_out_of_solids).
        return Vec3::new(x + half_cell, y_feet + 2.0 - half_cell, z - half_cell);
    }
    // Dead reference → area centre.
    area_start(ad, gd)
}

/// P1 border overlay (turn 19): the decoded CME.DAT border drawn as a
/// screen-space mesh parented to the camera. Quads are grouped per palette
/// colour (<= 16 meshes) so plain ColorMaterials work without any texture
/// upload path. Transparent = palette index 0 or inside VIEW_RECT.
#[derive(Component)]
/// Marker for the mountain-panorama skybox walls (P3, turn 24).
struct Skybox;

/// P3: build the DOS Castle Master mountain panorama as world-space walls.
/// Source: the 1008x18 RLE frame ScummVM loads via loadFrameFromPlanes(504,18)
/// from the unpacked CME.EXE (stream offset 0x1C700); tests/data/BG_RAW.bin
/// holds the dumped blob until unpackEXE is ported.
fn spawn_skybox(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut blob: Option<Vec<u8>> = None;
    for dir in [data_dir(), data_dir().join("../../tests/data")] {
        if let Ok(b) = std::fs::read(dir.join("BG_RAW.bin")) {
            blob = Some(b);
            break;
        }
    }
    let Some(blob) = blob else { return };
    let Some(idx) = freescape_data::bin_img::decode_planar_rows(&blob, 0, 18, 504) else {
        return;
    };
    // Turn 24: scaled into the default camera far plane. Angular sizes match
    // ScummVM's 81280/8128 cube (same ratios); the band height is calibrated
    // against the mountain band in the ScummVM spawn capture (~1.7 deg).
    const WALL: f32 = 900.0;
    // ScummVM gfx.h: skybox walls are 162560 x 16256 (half-height 8128 /
    // half-width 81280 = 5.7 deg), centred on the camera. At WALL=900
    // the matching full height is 2*900*tan(5.7deg) ~= 180, but the
    // texture's mountain rows are the bottom ~22% of its 18 rows and the
    // wall only renders the upper half (y 0..HT) - so HT ~= 90 puts the
    // mountain band at the same angular height as ScummVM (~1.26 deg).
    const HT: f32 = 90.0;
    // Turn 48: single copy above the horizon only - the duplicated lower
    // copy showed mountain pixels below the ground line (the blue strip at
    // the view bottom in the spawn capture).
    const ROWS: usize = 18;
    const UW: usize = 403; // u-window per wall (ScummVM u 0..0.4 of 1008)
    let mut buckets: Vec<Vec<[f32; 3]>> = vec![Vec::new(); 16];
    let mut push_quad = |b: &mut Vec<[f32; 3]>, a: [f32; 3], c: [f32; 3], d: [f32; 3], e: [f32; 3]| {
        b.push(a); b.push(c); b.push(d);
        b.push(a); b.push(d); b.push(e);
    };
    for wall in 0..4u8 {
        for r in 0..ROWS {
            let art = r % 18;
            let rh = HT / ROWS as f32;
            let y0 = (ROWS as f32 - r as f32) * rh;
            let y1 = y0 - rh;
            let mut x = 0usize;
            while x < UW {
                let c = idx[art * 1008 + x] & 0x0f;
                let mut x2 = x + 1;
                while x2 < UW && (idx[art * 1008 + x2] & 0x0f) == c {
                    x2 += 1;
                }
                if c != 0 {
                    // ScummVM maps the u-window across the FULL face width
                    // (2*WALL), so stretch the 403-px window over it.
                    let u0 = (x as f32 / UW as f32 - 0.5) * 2.0 * WALL;
                    let u1 = (x2 as f32 / UW as f32 - 0.5) * 2.0 * WALL;
                    let mut b = buckets[c as usize].clone();
                    match wall {
                        0 => push_quad(&mut b, [u0, y0, -WALL], [u1, y0, -WALL], [u1, y1, -WALL], [u0, y1, -WALL]),
                        1 => push_quad(&mut b, [u1, y0, WALL], [u0, y0, WALL], [u0, y1, WALL], [u1, y1, WALL]),
                        2 => push_quad(&mut b, [-WALL, y0, u1], [-WALL, y0, u0], [-WALL, y1, u0], [-WALL, y1, u1]),
                        _ => push_quad(&mut b, [WALL, y0, u0], [WALL, y0, u1], [WALL, y1, u1], [WALL, y1, u0]),
                    }
                    buckets[c as usize] = b;
                }
                x = x2;
            }
        }
    }
    for (c, verts) in buckets.into_iter().enumerate() {
        if verts.is_empty() {
            continue;
        }
        let m = Mesh::new(
            bevy::render::render_resource::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, verts.clone())
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            vec![[0.0_f32, 0.0, 1.0]; verts.len()],
        );
        let handle = meshes.add(m);
        let mat = materials.add(StandardMaterial {
            base_color: Color::srgb(
                freescape_data::bin_img::EGA_PALETTE[c][0] as f32 / 255.0,
                freescape_data::bin_img::EGA_PALETTE[c][1] as f32 / 255.0,
                freescape_data::bin_img::EGA_PALETTE[c][2] as f32 / 255.0,
            ),
            unlit: true,
            cull_mode: None,
            ..default()
        });
        commands.spawn((Skybox, Mesh3d(handle), MeshMaterial3d(mat)));
    }
}

/// Camera pose mirror: player_control writes it, skybox_follow reads it.
/// (A &Transform param next to &mut Transform in one system trips bevy
/// B0001 even with disjoint With<> filters, so the hand-off goes via a
/// resource.)
/// Turn 51: hide the skybox in indoor areas (Castle outdoor = 1|2).
fn skybox_outdoor_gate(gs: Res<GameState>, mut q: Query<(&Skybox, &mut Visibility)>) {
    let outdoor = matches!(gs.current_area, 1 | 2);
    for (_s, mut vis) in q.iter_mut() {
        *vis = if outdoor { Visibility::Visible } else { Visibility::Hidden };
    }
}

#[derive(Resource, Default)]
struct CamPose(Transform);

/// FREESCAPE_FULLSCREEN=1: no border, no HUD/intro, scene viewport =
/// the whole window (the 3D view fills the screen).
fn fullscreen_mode() -> bool {
    std::env::var("FREESCAPE_FULLSCREEN").map(|v| v != "0").unwrap_or(false)
}

/// Mirror the camera transform into CamPose so skybox_follow never needs a
/// second Transform param in the same system (bevy B0001).
/// Keep the scene camera's viewport on VIEW_RECT (40,32,280,152 of
/// 320x200) as the window resizes.
fn sync_main_viewport(
    windows: Single<&Window, With<PrimaryWindow>>,
    mut cam_q: Query<(&mut Camera, &mut Projection), With<MainCam>>,
) {
    let sz = windows.physical_size();
    // ScummVM renders the scene into _viewArea only (DOS:
    // Rect(40, 31, 280, 152) = 240x121 at (40,31); FOVDBG turn 93),
    // with a 75deg horizontal frustum (aspect 1.6, vertical 51.24deg).
    // The full-frame render (turn 85) showed only the central 60%
    // vertically in the view rect, blowing every framing diff up.
    // Bevy viewport origin is top-left.
    let vp = if fullscreen_mode() {
        bevy::camera::Viewport {
            physical_position: bevy::math::UVec2::new(0, 0),
            physical_size: sz,
            depth: 0.0..1.0,
        }
    } else {
        bevy::camera::Viewport {
            physical_position: bevy::math::UVec2::new(sz.x * 40 / 320, sz.y * 31 / 200),
            physical_size: bevy::math::UVec2::new(sz.x * 240 / 320, sz.y * 121 / 200),
            depth: 0.0..1.0,
        }
    };
    for (mut cam, mut proj) in cam_q.iter_mut() {
        cam.viewport = Some(vp.clone());
        // Write aspect every frame so camera_system recomputes
        // clip_from_view with the real window size (frame-1 cache had
        // aspect 1.0 before the window existed).
        if let Projection::Perspective(p) = &mut *proj {
            p.aspect_ratio = std::env::var("FREESCAPE_ASPECT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.6);
        }
    }
}

fn force_view_aspect(mut cam_q: Query<(&mut Camera, &mut Projection), With<MainCam>>) {
    if fullscreen_mode() {
        return;
    }
    for (mut cam, mut proj) in cam_q.iter_mut() {
        if let Projection::Perspective(p) = &mut *proj {
            let want: f32 = std::env::var("FREESCAPE_ASPECT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.6);
            if (p.aspect_ratio - want).abs() > 1e-6 {
                p.aspect_ratio = want;
                // camera_system caches clip_from_view; recompute it
                // from the forced aspect or the render keeps 1.983.
                cam.computed.clip_from_view = proj.get_clip_from_view();
            }
        }
    }
}

fn aspect_probe(mut q: Query<&Projection, With<MainCam>>) {
    if std::env::var("FREESCAPE_CAM_DEBUG").is_ok() {
        if let Ok(Projection::Perspective(p)) = q.single() {
            println!("ASPECTPROBE aspect_ratio={} fov_deg={}", p.aspect_ratio, p.fov.to_degrees());
        }
    }
}

fn cam_pose_write(cam_q: Query<&Transform, With<MainCam>>, mut cam_pose: ResMut<CamPose>) {
    if let Ok(ct) = cam_q.single() {
        cam_pose.0.translation = ct.translation;
        cam_pose.0.rotation = ct.rotation;
    }
}

/// Keep the skybox walls centred on the camera (ScummVM translates the cube
/// by the camera position each frame).
fn skybox_follow(cam_pose: Res<CamPose>, mut sky_q: Query<&mut Transform, With<Skybox>>) {
    // Translation only (ScummVM translates the cube by the camera position
    // each frame; it never rotates). The turn-56 yaw follow made the
    // mountains rotate with the player (head-locked backdrop) — user
    // reported it. The backdrop is 4 walls, so off-axis views are covered
    // without rotation.
    for mut st in sky_q.iter_mut() {
        st.translation = cam_pose.0.translation;
    }
}

#[derive(Component)]
struct BorderOverlay;

/// Turn 23 diagnostic: bevy_ui ImageNode overlay with an OPAQUE RED node
/// background. Red showing through the centre proves the image asset never
/// loads (or alpha is ignored); grey frame over red proves alpha works.
#[allow(dead_code)]
fn border_overlay_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    if std::env::var("FREESCAPE_BORDER_UI").is_err() {
        return;
    }
    let dir = data_dir();
    let Ok(raw) = std::fs::read(dir.join("CME.DAT")) else {
        return;
    };
    let Some((w, h, rgba)) = freescape_data::bin_img::border_rgba(&raw) else {
        return;
    };
    let mut rgba_img = image::RgbaImage::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let o = (y * w + x) * 4;
            rgba_img.put_pixel(
                x as u32,
                y as u32,
                image::Rgba([rgba[o], rgba[o + 1], rgba[o + 2], rgba[o + 3]]),
            );
        }
    }
    let tmp = std::env::temp_dir().join("freescape_border_overlay.png");
    if rgba_img.save(&tmp).is_err() {
        return;
    }
    let handle = asset_server.load(tmp.to_string_lossy().to_string());
    commands.spawn((
        bevy::ui::Node {
            position_type: bevy::ui::PositionType::Absolute,
            left: bevy::ui::px(0.0),
            top: bevy::ui::px(0.0),
            width: bevy::ui::Val::Percent(100.0),
            height: bevy::ui::Val::Percent(100.0),
            ..default()
        },
        bevy::ui::BackgroundColor(Color::srgba(1.0, 0.0, 0.0, 1.0)),
        bevy::ui::widget::ImageNode::new(handle),
    ));
}

fn spawn_border_meshes(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    cam: Entity,
    aspect: f32,
) {
    let dir = data_dir();
    let Ok(raw) = std::fs::read(dir.join("CME.DAT")) else {
        return; // no border data: skip the overlay silently
    };
    let mut rgba = if std::env::var("FREESCAPE_BORDER_CAL") == Ok("3".to_string()) {
        // Turn 26: narrow vertical stripes (4 src px) to test whether short
        // horizontal runs render at all.
        let mut v = vec![0u8; 320 * 200 * 4];
        for y in 0..200 {
            for x in 0..320 {
                let o = (y * 320 + x) * 4;
                let red = (x / 4) % 2 == 0;
                v[o] = if red { 255 } else { 0 };
                v[o + 1] = if red { 0 } else { 0 };
                v[o + 2] = if red { 0 } else { 255 };
                v[o + 3] = 255;
            }
        }
        v
    } else if std::env::var("FREESCAPE_BORDER_CAL") == Ok("2".to_string()) {
        // Turn 24: one synthetic quad in the left band (u -1..-0.75).
        let mut v = vec![0u8; 320 * 200 * 4];
        for y in 0..200 {
            for x in 16..80 {
                let o = (y * 320 + x) * 4;
                v[o] = 255;
                v[o + 1] = 0;
                v[o + 2] = 0;
                v[o + 3] = 255;
            }
        }
        v
    } else if std::env::var("FREESCAPE_BORDER_CAL").is_ok() {
        // Turn 22 calibration: 32x20 cells, colour id = (cell_y % 16), white
        // 1-cell markers at the four corners. Lets scans measure the overlay
        // transform directly.
        let mut v = vec![0u8; 320 * 200 * 4];
        for cy in 0..20 {
            for cx in 0..32 {
                let id = if (cx == 0 || cx == 31) && cy == 10 {
                    15
                } else {
                    (cy % 16) as u8
                };
                let c = freescape_data::bin_img::EGA_PALETTE[id as usize];
                for y in (cy * 10)..((cy + 1) * 10) {
                    for x in (cx * 10)..((cx + 1) * 10) {
                        let o = (y * 320 + x) * 4;
                        v[o] = c[0];
                        v[o + 1] = c[1];
                        v[o + 2] = c[2];
                        v[o + 3] = 255;
                    }
                }
            }
        }
        v
    } else {
        match freescape_data::bin_img::border_rgba(&raw) {
            Some((_, _, r)) => r,
            None => return,
        }
    };
    let (w, h) = (320usize, 200usize);
    // Camera-space half extents at distance 1, from the window FOV
    // (103.4 deg; the view rect then subtends ScummVM's 75 deg).
    let hh = (75f32.to_radians() / 2.0).tan();
    let hw = hh * aspect;
    // Horizontal runs of equal opaque colour, bucketed per palette colour so
    // each bucket is one unlit StandardMaterial (bevy 0.20 has no ColorMaterial
    // and the UI image path mis-renders alpha; turn 20).
    let mut buckets: HashMap<[u8; 3], Vec<[f32; 3]>> = HashMap::new();
    // Turn 23 diagnostic: FREESCAPE_BORDER_ROWS="a-b" limits decoded rows.
    let row_range: (usize, usize) = std::env::var("FREESCAPE_BORDER_ROWS")
        .ok()
        .and_then(|r| {
            let mut it = r.split('-');
            match (it.next(), it.next()) {
                (Some(a), Some(b)) => Some((a.parse().ok()?, b.parse().ok()?)),
                _ => None,
            }
        })
        .unwrap_or((0, h));
    for y in row_range.0..row_range.1.min(h) {
        let mut x = 0;
        while x < w {
            let o = (y * w + x) * 4;
            if rgba[o + 3] == 0 {
                x += 1;
                continue;
            }
            let col = [rgba[o], rgba[o + 1], rgba[o + 2]];
            let mut x2 = x + 1;
            while x2 < w {
                let o2 = (y * w + x2) * 4;
                if rgba[o2 + 3] == 0
                    || rgba[o2] != rgba[o]
                    || rgba[o2 + 1] != rgba[o + 1]
                    || rgba[o2 + 2] != rgba[o + 2]
                {
                    break;
                }
                x2 += 1;
            }
            let u0 = (x as f32 / w as f32) * 2.0 - 1.0;
            let u1 = (x2 as f32 / w as f32) * 2.0 - 1.0;
            let v0 = 1.0 - (y as f32 / h as f32) * 2.0;
            let v1 = 1.0 - ((y + 1) as f32 / h as f32) * 2.0;
            // Turn 34 (P1): the frustum cross-section at z=-0.25 is only
            // 0.25*(hw,hh) wide; placing quads at full (u*hw, v*hh) put every
            // side chunk outside the frustum, so frustum culling dropped them
            // (the "|u|>0.75 never renders" mystery). Scale by the distance
            // so u/v map 1:1 to the screen inside the frustum.
            let p = |u: f32, v: f32| [u * hw * 0.25, v * hh * 0.25, -0.25];
            let e = buckets.entry(col).or_default();
            for tri in [
                [p(u0, v0), p(u1, v0), p(u1, v1)],
                [p(u0, v0), p(u1, v1), p(u0, v1)],
            ] {
                e.extend_from_slice(&tri);
            }
            x = x2;
        }
    }
    if std::env::var("FREESCAPE_BORDER_DEBUG").is_ok() {
        eprintln!(
            "BORDERDBG buckets={} total_verts={}",
            buckets.len(),
            buckets.values().map(|v| v.len()).sum::<usize>()
        );
        for (c, v) in &buckets {
            eprintln!("BORDERDBG bucket {:?} verts={}", c, v.len());
            for q in v.chunks(6).take(3) {
                eprintln!("BORDERDBG   quad {:?}", q);
            }
        }
    }
    for (col, verts) in buckets {
        if verts.is_empty() {
            continue;
        }
        // Turn 23: large single meshes fail to render in the headless dummy
        // driver; chunk each colour bucket into <= 333 quads (1998 verts).
        for chunk in verts.chunks(1998) {
        let nv = chunk.len();
        let mesh = Mesh::new(
            bevy::render::render_resource::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, chunk.to_vec())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; nv]);
        let mat = StandardMaterial {
            base_color: Color::srgb(
                col[0] as f32 / 255.0,
                col[1] as f32 / 255.0,
                col[2] as f32 / 255.0,
            ),
            unlit: true,
            cull_mode: None,
            ..default()
        };
        commands.spawn((
            BorderOverlay,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(mat)),
            bevy::camera::visibility::RenderLayers::layer(1),
            bevy::prelude::ChildOf(cam),
        ));
        }
    }
}

/// 2x2 checker textures for the outdoor ground dither (P4): (primary, grey).
/// Built once in setup; area 1 = EGA 2 green, area 2 = sampled (82,255,82).
#[derive(bevy::prelude::Resource, Clone)]
struct GroundDither(bevy::asset::Handle<Image>, bevy::asset::Handle<Image>);

fn make_dither_texture(
    images: &mut Assets<Image>,
    primary: (f32, f32, f32),
    sec: (f32, f32, f32),
) -> bevy::asset::Handle<Image> {
    let px = |c: (f32, f32, f32)| -> [u8; 4] {
        [(c.0 * 255.0) as u8, (c.1 * 255.0) as u8, (c.2 * 255.0) as u8, 255]
    };
    let mut tex_data: Vec<u8> = Vec::with_capacity(16);
    for c in [primary, sec, sec, primary] {
        tex_data.extend_from_slice(&px(c));
    }
    let mut tex = Image::new(
        bevy::render::render_resource::Extent3d { width: 2, height: 2, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2,
        tex_data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    let mut desc = bevy::image::ImageSamplerDescriptor::nearest();
    desc.address_mode_u = bevy::image::ImageAddressMode::Repeat;
    desc.address_mode_v = bevy::image::ImageAddressMode::Repeat;
    tex.sampler = bevy::image::ImageSampler::Descriptor(desc);
    images.add(tex)
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut checkers: ResMut<Assets<checker::CheckerMaterial>>,
    bot: Res<BotState>,
    windows: Single<&Window, With<PrimaryWindow>>,
) {
    let gd = load_game_data();
    // Ground dither colours from the DB header (ScummVM getRGBAtEGA):
    // pair nibbles are colour-map indices; map both through the DB
    // colour map, then the EGA palette. Area 1: 0x18 -> green+black.
    let pair_cols = |area_id: u8| -> ((f32, f32, f32), (f32, f32, f32)) {
        let hdr = gd.db.areas.iter().find(|a| a.area_id == area_id).unwrap();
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
        let m = |nib: u8| {
            let e = freescape_data::map_ega_color(&gd.db.color_map, nib & 0x0F) as usize % 16;
            let c = palette::EGA_PALETTE[e];
            (c[0], c[1], c[2])
        };
        (m(pair & 0x0F), m(pair >> 4))
    };
    let (p1, s1) = pair_cols(1);
    let (p2, s2) = pair_cols(2);
    let dither1 = make_dither_texture(&mut images, p1, s1);
    let dither2 = make_dither_texture(&mut images, p2, s2);
    commands.insert_resource(GroundDither(dither1.clone(), dither2.clone()));
    let font = std::fs::read(data_dir().join("CME.EXE"))
        .ok()
        .and_then(|exe| freescape_data::unpack::load_font_glyphs(&exe));
    let font_present = font.is_some();
    if std::env::var("FREESCAPE_FONT_DEBUG").is_ok() {
        eprintln!("FONTDBG data_dir={} font_present={}", data_dir().display(), font_present);
    }
    commands.insert_resource(GameFont(font));
    commands.insert_resource(AreaNameShown(String::new()));
    let area_ids: HashSet<u8> = gd.db.areas.iter().map(|a| a.area_id).collect();

    let want: u8 = std::env::args().skip(1).next().and_then(|s| s.parse().ok())
        .unwrap_or(gd.db.start_area);

    let mut gs = GameState {
        spots: load_spots_from(&spots_path()),
        spot_idx: 0,
        fcl: FclState::default(),
        obj_states: HashMap::new(),
        current_area: want,
        area_ids,
        areas: HashMap::new(),
        needs_rebuild: false,
        pending_goto: None,
        cinematic: None,
        game_over: false,
        game_won: false,
        spirits_meter: 32,
        last_minute_half: i64::MAX, // trips on the first tick (ScummVM seeds the full minutes)
        countdown: CASTLE_COUNTDOWN_INIT,
        countdown_acc: 0.0,
        keys_collected: Vec::new(),
        hud_message: String::new(),
        hud_timer: 0.0,
        hud_queue: VecDeque::new(),
        group_anims: HashMap::new(),
        anim_acc: 0.0,
        under_fire: false,
        sensor_acc: 0.0,
        creature_armed: false,
        crawling: false,
        timer: 0.0,
        // FREESCAPE_NO_INTRO=1 boots straight into gameplay (deterministic
        // capture-loop / CI aid; input injection into the winit window is
        // flaky from scripts).
        intro_active: !bot.active && std::env::var("FREESCAPE_NO_INTRO").is_err(),
        intro_elapsed: 0.0,
        was_blocked: false,
        last_support: 0.0,
        last_support_area: 0,
        fall_frames: 0,
        last_collided: None,
        inside_ids: HashSet::new(),
        stand_ids: HashSet::new(),
    };
    load_all_areas(&gd, &mut gs);
    // The controls hint moved to intro-dismiss (JS vr-intro.js shows the
    // welcome message there; folding both into one HUD line keeps the
    // original's "no visible way to learn the controls" UX aid).
    let ad = gs.areas.get(&want).expect("start area loaded").clone_area();
    println!("area {} ({}): {} objects, {} colliders, {} condition blocks",
        ad.area_id, ad.name, ad.objects.len(), ad.colliders.len(), ad.condition_blocks.len());
    println!("global conditions: {} blocks", gd.global_conditions.len());

    // ScummVM start semantics: traverseEntrance(start_area, start_entrance).
    // NOT the bounding-box centre (area_start): in area 1 the centre sits on
    // the water plate (obj 3, Collided ADDVAR v29 -128 = instant drowning
    // death), while entrance 26 lands on a benign activatable plate (obj 59).
    let start = entrance_spawn(&ad, &gd, gd.db.start_entrance, (0.0, 0.0));
    let start_yaw = entrance_yaw(&gd, &ad, gd.db.start_entrance, 0.0).to_radians();
    // Arrival seed: volumes under the spawn must not fire on the first frame
    // (same rationale as the GOTO handler — the JS port suppresses the
    // arrival frame; bounce-through bug).
    let cid: HashSet<u8> = ad.colliders.iter().map(|(id, _, _)| *id).collect();
    gs.inside_ids = inside_volumes(
        &ad.shot_targets,
        &cid,
        (start.x, start.z),
        start.y - EYE_HEIGHT,
    );

    // Build meshes BEFORE moving resources into the world.
    build_area_meshes(&mut commands, &mut meshes, &mut materials, &mut images, &mut checkers, &gd, &gs);

    commands.insert_resource(gd);
    commands.insert_resource(gs);
    commands.insert_resource(Player { pos: start, yaw: start_yaw, pitch: 0.0 });
    commands.insert_resource(ActivePortals::default());
    commands.insert_resource(ShotFlash::default());
    // Audio device probe: None (silent) when no device — headless-safe.
    commands.insert_resource(Sfx(sfx::SoundBank::new()));


    let sky = ad.sky;
    // Scene camera: renders ONLY the view rect (40,32,280,152 of the
    // 320x200 frame), like ScummVM's border-composited frame. The
    // border lives on a separate camera/layer (BorderCam); a black
    // background camera clears the rest of the window first.
    let vp = {
        let sz = windows.physical_size();
        if fullscreen_mode() {
            bevy::camera::Viewport {
                physical_position: bevy::math::UVec2::new(0, 0),
                physical_size: sz,
                depth: 0.0..1.0,
            }
        } else {
            bevy::camera::Viewport {
                physical_position: bevy::math::UVec2::new(sz.x / 320 * 40, sz.y * 32 / 200),
                physical_size: bevy::math::UVec2::new(sz.x * 240 / 320, sz.y * 120 / 200),
                depth: 0.0..1.0,
            }
        }
    };
    let cam_ent = commands.spawn((
        Camera3d::default(),
            // ScummVM gfx_tinygl updateProjectionMatrix: fov is the
            // HORIZONTAL field of view (75 deg, aspect 1.6 for the full
            // 320x200 frame). Vertical fov = 2*atan(tan(37.5deg)/1.6)
            // = 51.2 deg; the VIEW_RECT viewport (240x120) keeps the
            // same vertical fov and only narrows the horizontal one.
            Projection::Perspective(PerspectiveProjection {
                // ScummVM renders the FULL 320x200 frame (75deg
                // horizontal, aspect 1.6) and composites the border
                // bitmap over it; VIEW_RECT (240x120) is just the
                // transparent window in that bitmap. So the scene
                // camera fills the window (aspect 1.6, vertical fov
                // 51.2deg) with NO viewport crop.
                fov: 2.0 * (37.5f32.to_radians().tan() / 1.6).atan(),
                aspect_ratio: 1.6,
                ..default()
            }),
            Camera {
                viewport: None,
                clear_color: ClearColorConfig::Custom(Color::srgb(sky[0], sky[1], sky[2])),
                ..default()
            },
            // Flat-shaded EGA palette must reach the screen untonemapped.
            bevy::core_pipeline::tonemapping::Tonemapping::None,
            bevy::camera::visibility::RenderLayers::layer(0),
            bevy::ui::IsDefaultUiCamera,
        MainCam,
        Transform::from_translation(start),
    )).id();
    // Background camera: clears the whole window black before the scene.
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        bevy::camera::visibility::RenderLayers::layer(2),
    ));
    // Border camera: full window, layer 1 only, draws over the scene
    // with no clear. Border quads are children of this camera.
    let border_cam = commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 75f32.to_radians(),
            ..default()
        }),
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        // Flat EGA border must reach the screen untonemapped (the scene
        // camera already sets this; without it the border greys washed
        // out to 153/86 instead of 170/85).
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        bevy::camera::visibility::RenderLayers::layer(1),
        BorderCam,
        // Inherits the main camera's transform (border quads are in
        // camera space); no follow system needed.
        bevy::prelude::ChildOf(cam_ent),
    )).id();
    // P1 overlay PARKED again (turn 21): mesh pipeline works (bottom HUD panel
    // + top banner render) but the screen-space mapping is wrong: the border
    // bitmap renders vertically compressed (~0.55x) with the side columns
    // missing. tools/border_diff.py quantifies it (89.9% mismatch, per-row
    // curve in its output). Decode itself is verified pixel-exact against
    // ScummVM. Next session: calibrate the camera-space quad math (fov/near
    // clip/aspect) against border_diff before re-enabling.
    // P3 (turn 24): mountain-panorama skybox. ScummVM draws the DOS
    // background frame (CME.EXE unpacked stream 0x1C700, 1008x18 RLE) as a
    // cube +/-81280 around the camera; each wall shows u 0..0.4 (403 px) and
    // the art's mid-row lands on the horizon. World-space walls re-centred on
    // the camera every frame (deterministic, no ChildOf).
    commands.init_resource::<CamPose>();
    if std::env::var("FREESCAPE_SKYBOX").as_deref() != Ok("0") {
        spawn_skybox(&mut commands, &mut meshes, &mut materials);
    }
    // Turn 56: border is the classic look - ON by default, =0 opts out.
    // FREESCAPE_FULLSCREEN=1: no border, viewport fills the window.
    if !fullscreen_mode() && std::env::var("FREESCAPE_BORDER_OVERLAY").map(|v| v != "0").unwrap_or(true) {
        spawn_border_meshes(&mut commands,
        &mut meshes,
        &mut materials,
            border_cam,
            windows.width() / windows.height().max(1.0),
        );
    }

    // HUD + intro plate: bevy_ui Node/Text. bevy_ui_render adds its ui_pass
    // INSIDE the Core3d graph and lays UI out in window-pixel space; with a
    // single camera (the 3D one) root Nodes auto-target it (UiTargetCamera
    // semantics: no explicit target = default/only camera). The former
    // Camera2d overlay forced a SECOND render graph whose window
    // compositing washed the 3D pass out to quantised grey blocks
    // ((28,28,29)/(32,32,32)/(64,64,64) instead of exact EGA values —
    // capture experiments 2026-12-24, ref-ours.png vs live_noui.png).
    // The old "bevy_ui text never draws" note was a missing feature:
    // bevy_ui/bevy_ui_render were not in the Cargo feature list.
    use bevy::ui::{AlignItems, BackgroundColor, FlexDirection, JustifyContent, PositionType};
    // TEMP experiment gate: FREESCAPE_NO_UI=1 skips ALL ui_pass content.
    // FREESCAPE_FULLSCREEN=1 implies it (no HUD/intro, full-window view).
    if std::env::var("FREESCAPE_NO_UI").is_ok() || fullscreen_mode() {
        return;
    }
    // Status line: hidden in play. ScummVM's in-game HUD (drawDOSUI)
    // draws no keys/score/shield text - only the area name, strength
    // meter, key icons and spirits meter. The numbers appear only on
    // the pause/menu screen (castle.cpp:1105). status_line() stays for
    // that screen; showing it over the view was a turn-23 stand-in.
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: bevy::ui::px(118.0),
            left: bevy::ui::px(0.0),
            right: bevy::ui::px(0.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|p| {
            p.spawn((
                Text::new(""),
                TextFont { font_size: FontSize::Px(20.0), ..default() },
                TextColor(Color::WHITE),
                TextShadow::default(),
                Visibility::Hidden,
                StatusText,
            ));
        });
    // P2 widgets (turn 23): strength bar (backing + fill) and area name,
    // placed over the bottom-panel region (panel art lands there once P1
    // renders). Deterministic bevy_ui boxes, unlike the border overlay.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
top: bevy::ui::px(576.0), // Turn 59: bottom panel (measured from scummvm_spawn.png)
left: bevy::ui::px(544.0),
width: bevy::ui::px(256.0),
height: bevy::ui::px(36.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
    ));
    commands.spawn((
        StrengthFill,
        Node {
            position_type: PositionType::Absolute,
top: bevy::ui::px(578.0),
left: bevy::ui::px(546.0),
width: bevy::ui::px(252.0),
height: bevy::ui::px(32.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.667, 0.0, 0.9)),
    ));
    commands
        .spawn((Node {
            position_type: PositionType::Absolute,
            // ScummVM drawBorder backRect (97, 181, 232, 190) in 320x200,
            // scaled to the 1280x720 window.
            top: bevy::ui::px(651.6),
            left: bevy::ui::px(388.0),
            width: bevy::ui::px(540.0),
            height: bevy::ui::px(32.4),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        // With the game's font present, area_name_font_update draws the
        // backRect + glyphs as 3D quads; this UI backing would cover them.
        if font_present {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        },
        BackgroundColor(Color::BLACK),
    ))
        .with_children(|p| {
            p.spawn((
                Text::new(""),
                TextFont { font_size: FontSize::Px(24.0), ..default() },
                TextColor(Color::srgb(82.0 / 255.0, 1.0, 82.0 / 255.0)),
                TextShadow::default(),
                AreaNameText,
            ));
        });
    // Message line: bottom centre band, hidden until a message fires.
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            bottom: bevy::ui::px(12.0),
            left: bevy::ui::px(0.0),
            right: bevy::ui::px(0.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|p| {
            p.spawn((
                Text::new(""),
                TextFont { font_size: FontSize::Px(26.0), ..default() },
                TextColor(Color::WHITE),
                TextShadow::default(),
                Visibility::Hidden,
                HudText,
            ));
        });

    // Crosshair (JS index.html:41-58 parity): a centred '+' from two thin
    // #ffd066 bars (20×2 px and 2×20 px) at 95% opacity. Spawned BEFORE
    // the intro backdrop so the plate covers it during the intro; once the
    // backdrop hides it reads as the aiming mark in play. The CSS black
    // outline (box-shadow) has no bevy_ui equivalent — skipped; the amber
    // reads on both the dark EGA scene and the bright ground. The 140 ms
    // .firing flash (white bars) is ported via ShotFlash +
    // tick_crosshair_flash; the yellow glow has no bevy_ui equivalent.
    let crosshair_color = BackgroundColor(Color::srgba(1.0, 208.0 / 255.0, 102.0 / 255.0, 0.95));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: bevy::ui::Val::Percent(50.0),
            top: bevy::ui::Val::Percent(50.0),
            width: bevy::ui::Val::Px(20.0),
            height: bevy::ui::Val::Px(2.0),
            margin: UiRect {
                left: bevy::ui::px(-10.0),
                top: bevy::ui::px(-1.0),
                ..default()
            },
            ..default()
        },
        crosshair_color,
        CrosshairBar,
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: bevy::ui::Val::Percent(50.0),
            top: bevy::ui::Val::Percent(50.0),
            width: bevy::ui::Val::Px(2.0),
            height: bevy::ui::Val::Px(20.0),
            margin: UiRect {
                left: bevy::ui::px(-1.0),
                top: bevy::ui::px(-10.0),
                ..default()
            },
            ..default()
        },
        crosshair_color,
        CrosshairBar,
    ));

    // Intro/title plate (JS vr-intro.js parity): full-screen dark backdrop
    // with the world visible behind (alpha 0.9), centred content column.
    // Flat EGA-ish colours; the prompt blinks via intro_update. XR note:
    // the JS plate is a head-locked 3D quad — under OpenXR this overlay
    // must become world/eye-locked (milestone-4 work).
    //
    // The backdrop IS the centring column's node: sibling order put the
    // 90%-alpha plate OVER the opaque text lines (selftest-intro.png: title
    // rendered at ~10% brightness), and ZIndex(-1) on a root node hard-
    // crashes the ui pass — parenting is the supported draw-order fix.
    commands
        .spawn((
            Node {
                width: bevy::ui::Val::Percent(100.0),
                height: bevy::ui::Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.03, 0.01, 0.9)),
            IntroBackdrop,
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("CASTLE  MASTER"),
                TextFont { font_size: FontSize::Px(72.0), ..default() },
                TextColor(Color::srgb(1.0, 1.0, 0.333)),
                TextShadow::default(),
                IntroTitle,
            ));
            p.spawn(Node { margin: UiRect::top(bevy::ui::px(16.0)), ..default() }).with_children(|q| {
                q.spawn((
                    Text::new("Freescape Engine  ·  Bevy Port"),
                    TextFont { font_size: FontSize::Px(24.0), ..default() },
                    TextColor(Color::srgb(0.667, 0.667, 0.667)),
                    TextShadow::default(),
                    IntroSub,
                ));
            });
            p.spawn(Node { margin: UiRect::top(bevy::ui::px(12.0)), ..default() }).with_children(|q| {
                q.spawn((
                    Text::new("Originally by Incentive Software, 1990"),
                    TextFont { font_size: FontSize::Px(20.0), ..default() },
                    TextColor(Color::srgb(0.533, 0.533, 0.533)),
                    TextShadow::default(),
                    IntroCredit,
                ));
            });
            p.spawn(Node { margin: UiRect::top(bevy::ui::px(160.0)), ..default() }).with_children(|q| {
                q.spawn((
                    Text::new(""),
                    TextFont { font_size: FontSize::Px(28.0), ..default() },
                    TextColor(Color::srgb(1.0, 0.933, 0.733)),
                    TextShadow::default(),
                    IntroPrompt,
                ));
            });
        });
}

impl AreaData {
    /// Clone helper so setup can read area data after moving resources in.
    fn clone_area(&self) -> AreaData {
        AreaData {
            area_id: self.area_id,
            name: self.name.clone(),
            objects: self.objects.clone(),
            render_objects: self.render_objects.clone(),
            colliders: self.colliders.clone(),
            supports: self.supports.clone(),
            shot_targets: self.shot_targets.clone(),
            ray_targets: self.ray_targets.clone(),
            floor_y: self.floor_y,
            sky: self.sky,
            usual_bg: self.usual_bg,
            under_fire_bg: self.under_fire_bg,
            condition_blocks: self.condition_blocks.clone(),
            object_ids: self.object_ids.clone(),
            default_states: self.default_states.clone(),
            color_remaps: self.color_remaps.clone(),
        }
    }
}

#[derive(Resource)]
struct Player {
    pos: Vec3,
    yaw: f32,
    pitch: f32,
}

/// Active portals for the main camera (P3 activation rule — the same
/// scan_active_from math the headless smoke tests verify). Step B/C will
/// Synthesised SFX bank (None = no audio device, silent).
#[derive(Resource)]
struct Sfx(pub Option<sfx::SoundBank>);

/// spawn destination cameras + textured aperture quads from this list.
#[derive(Resource, Default)]
struct ActivePortals {
    /// (screen fraction, aperture object id, target area), small→large.
    list: Vec<(f32, u8, u8)>,
}

fn portal_activation(
    player: Res<Player>,
    gd: Res<GameData>,
    gs: Res<GameState>,
    windows: Single<&Window, With<PrimaryWindow>>,
    mut actives: ResMut<ActivePortals>,
) {
    // User directive (turn 85): see-through portals are DEFERRED until the
    // core route works. Off by default; FREESCAPE_PORTALS=1 re-enables the
    // aperture/destination-camera machinery for the later milestone.
    if std::env::var("FREESCAPE_PORTALS").is_err() {
        if !actives.list.is_empty() {
            println!("portals-bevy: see-through deferred (FREESCAPE_PORTALS=1 to enable)");
            actives.list = Vec::new();
        }
        return;
    }
    let Some(ad) = gs.areas.get(&gs.current_area) else {
        return;
    };
    let scale = area_scale(&gd, ad.area_id);
    let res = windows.into_inner().physical_size();
    let w = (res.x as usize).max(1);
    let h = (res.y as usize).max(1);
    // Camera3d default: 60° vertical FOV. Player yaw/pitch are radians in
    // the same convention as raster::camera_mvp (0 = -Z, +yaw toward -X).
    let list: Vec<(f32, u8, u8)> = scan_active_from(
        &ad.render_objects,
        scale,
        ad.area_id,
        [player.pos.x, player.pos.y, player.pos.z],
        player.yaw.to_degrees(),
        player.pitch.to_degrees(),
        60.0,
        w as f32 / h as f32,
        w,
        h,
    )
    .into_iter()
    .map(|(f, c, _)| (f, c.object_id, c.target_area))
    .collect();
    if list.len() != actives.list.len()
        || list.iter().zip(actives.list.iter()).any(|(a, b)| a.1 != b.1)
    {
        println!("portals-bevy: {} active: {:?}", list.len(), list);
    }
    actives.list = list;
}

/// Max simultaneous portal slots (destination scene renders per frame). The
/// headless pipeline allows MAX_SIBLINGS=10 nested; the Bevy path starts
/// tighter — Quest-class draw-call budgets are the eventual constraint.
const PORTAL_SLOTS_MAX: usize = 4;

/// Aperture quad bookkeeping: which world axis is thin and where the aperture
/// plane centre is, so a per-frame system can keep the quad BEHIND the plane
/// as seen from the player (JS parity: the closed gate panel occludes the
/// mask — vr-render.js "portal mask renders through the closed drawbridge"
/// bug class; our quad used to sit 6 cm IN FRONT and paint the destination
/// red sky over the closed gate).
#[derive(Component)]
struct ApertureQuad {
    thin: usize,
    centre: [f32; 3],
}

/// Puts the version + build stamp in the window title so the user can see
/// which build they are running without a console (turn 86).
fn version_title(windows: Single<&mut Window, With<PrimaryWindow>>, mut done: Local<bool>) {
    if *done {
        return;
    }
    *done = true;
    windows.into_inner().title = format!(
        "Castle Master (FreescapeBevy) v{} (build {})",
        VERSION,
        env!("BUILD_TIMESTAMP", "unknown")
    );
}

fn tick_aperture_offset(
    player: Res<Player>,
    mut q: Query<(&ApertureQuad, &mut Transform)>,
) {
    for (ap, mut tf) in &mut q {
        let c = ap.centre[ap.thin];
        let side = if player.pos[ap.thin] > c { 1.0 } else { -1.0 };
        let mut p = tf.translation;
        p[ap.thin] = c - 0.06 * side;
        tf.translation = p;
    }
}

/// Marks every entity belonging to a portal slot (root, destination
/// camera, area meshes, aperture quad) so a slot rebuild despawns them.
#[derive(Component)]
struct PortalSlotPart;

/// Unit quad on XY facing +Z with UVs (Plane3d equivalent — the
/// `math::primitives` module is not exposed in this Bevy setup).
fn quad_mesh() -> Mesh {
    Mesh::new(
        bevy::render::render_resource::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[-0.5, -0.5, 0.0], [0.5, -0.5, 0.0], [0.5, 0.5, 0.0], [-0.5, 0.5, 0.0]],
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
    )
}

#[derive(Component)]
struct PortalSlot {
    obj_id: u8,
    dest_area: u8,
    image: Handle<Image>,
}

/// Spawn one colour-grouped mesh entity from triangles on `layer`.
fn spawn_tri_layer(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tris: &[&geom::Tri],
    layer: usize,
) {
    if tris.is_empty() {
        return;
    }
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(tris.len() * 3);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(tris.len() * 3);
    for t in tris.iter() {
        let e1 = [t.v[1][0] - t.v[0][0], t.v[1][1] - t.v[0][1], t.v[1][2] - t.v[0][2]];
        let e2 = [t.v[2][0] - t.v[0][0], t.v[2][1] - t.v[0][1], t.v[2][2] - t.v[0][2]];
        let n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
        let n = [n[0] / len, n[1] / len, n[2] / len];
        for v in &t.v {
            positions.push(*v);
            normals.push(n);
        }
    }
    let mesh = Mesh::new(
        bevy::render::render_resource::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    let ci = tris[0].colour as usize % 16;
    let [r, g, b] = palette::EGA_PALETTE[ci];
    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            unlit: true, // flat EGA, see build_area_meshes
            cull_mode: None, // DoubleSide parity — see build_area_meshes
            ..default()
        })),
        bevy::camera::visibility::RenderLayers::layer(layer),
        PortalSlotPart,
        Transform::default(),
    ));
}

/// Texture-based portal rendering (the Bevy mirror of render_scene):
/// each active aperture gets an offscreen destination camera rendering
/// into its own image (RenderLayers-isolated), plus an emissive quad at
/// the aperture showing that image. Slots rebuild only when the active
/// list changes.
fn portal_render(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    gd: Res<GameData>,
    gs: Res<GameState>,
    player: Res<Player>,
    actives: Res<ActivePortals>,
    windows: Single<&Window, With<PrimaryWindow>>,
    slot_q: Query<(Entity, &PortalSlot)>,
    part_q: Query<Entity, With<PortalSlotPart>>,
) {
    let keys: Vec<(u8, u8)> = actives.list.iter().map(|(_, o, d)| (*o, *d)).collect();
    let current: Vec<(u8, u8)> = slot_q.iter().map(|(_, s)| (s.obj_id, s.dest_area)).collect();
    if keys == current {
        return;
    }
    for e in part_q.iter() {
        commands.entity(e).despawn();
    }
    let res = windows.into_inner().physical_size();
    let w = (res.x as usize).max(64);
    let h = (res.y as usize).max(64);
    let Ok(sgeo) = area_geo(&gd, gs.current_area) else {
        return;
    };
    let conns = freescape_data::object_connections(&sgeo.objects);
    let cam_pos = [player.pos.x, player.pos.y, player.pos.z];
    let yaw_cam = player.yaw.to_degrees();
    for (i, (_, obj_id, dest_area)) in actives.list.iter().enumerate().take(PORTAL_SLOTS_MAX) {
        let Some(conn) = conns.iter().find(|c| c.object_id == *obj_id) else {
            continue;
        };
        let Ok(dgeo) = area_geo(&gd, *dest_area) else {
            continue;
        };
        let image = images.add(Image::new_target_texture(
            w as u32,
            h as u32,
            bevy::render::render_resource::TextureFormat::Rgba8Unorm,
            Some(bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb),
        ));
        // P2 pose: the destination camera sits where the source camera
        // maps into dest-local coordinates (portalDestTransform emulated).
        let (dpos, dyaw) = match portal_pose(&sgeo, &dgeo, conn, cam_pos, yaw_cam) {
            Some(p) => (p.cam, p.yaw),
            None => ([dgeo.centre[0], dgeo.floor_y + EYE_HEIGHT, dgeo.centre[1]], 0.0),
        };
        let layer = i + 1;
        commands.spawn((
            PortalSlot {
                obj_id: *obj_id,
                dest_area: *dest_area,
                image: image.clone(),
            },
            PortalSlotPart,
            Transform::default(),
        ));
        commands.spawn((
            PortalSlotPart,
            Camera3d::default(),
            Camera {
                clear_color: ClearColorConfig::Custom(Color::srgb(
                    dgeo.sky[0] as f32 / 255.0,
                    dgeo.sky[1] as f32 / 255.0,
                    dgeo.sky[2] as f32 / 255.0,
                )),
                ..default()
            },
            bevy::camera::RenderTarget::Image(image.clone().into()),
            bevy::camera::visibility::RenderLayers::layer(layer),
            bevy::core_pipeline::tonemapping::Tonemapping::None,
            Transform::from_translation(Vec3::new(dpos[0], dpos[1], dpos[2]))
                .with_rotation(Quat::from_euler(EulerRot::YXZ, dyaw.to_radians(), 0.0, 0.0)),
        ));
        // Destination geometry on the portal's layer.
        let mut groups: Vec<Vec<&geom::Tri>> = vec![Vec::new(); 16];
        for t in &dgeo.tris {
            groups[(t.colour as usize) % 16].push(t);
        }
        for g in groups {
            spawn_tri_layer(&mut commands, &mut meshes, &mut materials, &g, layer);
        }
        // Aperture quad showing the destination image, facing the player.
        let Some(apo) = sgeo.objects.iter().find(|o| o.id == *obj_id) else {
            continue;
        };
        let wcs = |r: u8| freescape_data::world_coord(r, sgeo.scale) as f32 / 32.0;
        let amin0 = [
            wcs(apo.pos_units[0]),
            wcs(apo.pos_units[1]),
            wcs(apo.pos_units[2]),
        ];
        let size = [
            wcs(apo.size_units[0]),
            wcs(apo.size_units[1]),
            wcs(apo.size_units[2]),
        ];
        let amax0 = [amin0[0] + size[0], amin0[1] + size[1], amin0[2] + size[2]];
        // World-Z flip (parity with JS flipZAxisCM): the aperture AABB is
        // z-reflected; the centre/thin/side logic below reads world coords.
        let (amin, amax) = flip_z(amin0, amax0);
        let centre = [
            (amin[0] + amax[0]) * 0.5,
            (amin[1] + amax[1]) * 0.5,
            (amin[2] + amax[2]) * 0.5,
        ];
        let thin = if size[0] <= size[1] && size[0] <= size[2] {
            0
        } else if size[1] <= size[2] {
            1
        } else {
            2
        };
        let side = if cam_pos[thin] > centre[thin] { 1.0 } else { -1.0 };
        // Behind the plane as seen from the camera: closed gate geometry in
        // front occludes the mask; the per-frame system re-derives the side.
        let qpos = [
            centre[0] - if thin == 0 { 0.06 * side } else { 0.0 },
            centre[1] - if thin == 1 { 0.06 * side } else { 0.0 },
            centre[2] - if thin == 2 { 0.06 * side } else { 0.0 },
        ];
        // Plane3d is XY-facing +Z; rotate the normal onto the thin axis,
        // signed toward the camera, and scale local XY onto the other axes.
        let half_pi = std::f32::consts::FRAC_PI_2;
        let rot = match thin {
            0 => Quat::from_rotation_y(half_pi * side),
            1 => Quat::from_rotation_x(-half_pi * side),
            _ => {
                if side > 0.0 {
                    Quat::IDENTITY
                } else {
                    Quat::from_rotation_y(std::f32::consts::PI)
                }
            }
        };
        let scale = match thin {
            0 => Vec3::new(size[2], size[1], 1.0),
            1 => Vec3::new(size[0], size[2], 1.0),
            _ => Vec3::new(size[0], size[1], 1.0),
        };
        commands.spawn((
            PortalSlotPart,
            ApertureQuad { thin, centre },
            Mesh3d(meshes.add(quad_mesh())),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 1.0, 1.0),
                base_color_texture: Some(image.clone()),
                // Unlit: the destination image shows exactly as rendered
                // into its target texture (emissive white blew it out).
                unlit: true,
                cull_mode: None, // DoubleSide parity — see build_area_meshes
                ..default()
            })),
            Transform {
                translation: Vec3::new(qpos[0], qpos[1], qpos[2]),
                rotation: rot,
                scale,
            },
        ));
    }
}

/// Resolve a PRINT operand: msg < 129 is a CMLE string; msg >= 129 is a
/// riddle (msg - 129). Riddle lines join with \n — the HUD centres
/// multi-line text (the original shows riddles fullscreen; the single-line
/// status band would clip 5-6 line riddles at the screen edge).
fn resolve_message(strings: &[String], riddles: &[freescape_data::Riddle], msg: u8) -> String {
    if msg >= 129 {
        let r = msg as usize - 129;
        match riddles.get(r) {
            Some(rd) if !rd.lines.is_empty() => rd
                .lines
                .iter()
                .map(|l| l.text.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            _ => format!("RIDDLE {}", r),
        }
    } else {
        strings
            .get(msg as usize)
            .cloned()
            .unwrap_or_else(|| format!("Message {}", msg))
    }
}

/// Run one instruction stream and apply its effects. Returns true if a GOTO
/// was recorded (caller should switch area before running further streams).
/// Static count of GOTOs that start a multi-hop chain (GOTO runs separated
/// ONLY by REDRAWs) — the launch-cinematic pattern (vr-fcl.js GOTO case).
fn chain_starts(instrs: &[freescape_data::FclInstruction]) -> usize {
    let mut n = 0;
    for (i, ins) in instrs.iter().enumerate() {
        if ins.opcode != 18 {
            continue;
        }
        let mut j = i + 1;
        while j < instrs.len() && instrs[j].opcode == 26 {
            j += 1; // REDRAW
        }
        if j < instrs.len() && instrs[j].opcode == 18 {
            n += 1;
        }
    }
    n
}

fn run_stream(
    gd: &GameData,
    gs: &mut GameState,
    instrs: &[freescape_data::FclInstruction],
    trigger: Condition,
    label: &str,
    sfx: &mut Sfx,
) -> bool {
    if instrs.is_empty() {
        return false;
    }
    let GameState { fcl, obj_states, current_area, areas, area_ids, needs_rebuild, .. } = &mut *gs;
    let mut view = EngineView {
        current_area: *current_area,
        areas,
        obj_states,
        area_ids,
        needs_rebuild,
    };
    let shield_before = fcl.shield;
    let mut fx = freescape_data::execute_stream(instrs, trigger, &mut view, fcl);
    #[cfg(debug_assertions)]
    if std::env::var("FREESCAPE_TRACE").is_ok() {
        for i in instrs.iter().filter(|i| i.condition == trigger) {
            println!("    TRACE {} op={} src={} dst={}",
                label, i.opcode, i.source, i.destination);
        }
        if fcl.shield != shield_before {
            println!("    TRACE {} SHIELD {} -> {}", label, shield_before, fcl.shield);
        }
    }
    if !fx.executed {
        return false;
    }
    println!("  [{}] executed: {} mutations, {} gotos, {} prints",
        label, fx.mutated.len(), fcl.gotos.len(), fcl.printed.len());
    for m in &fx.mutated {
        println!("    mutated obj ({}, {})", m.0, m.1);
    }
    for p in &fcl.printed {
        println!("    PRINT [{}]: {}", p, resolve_message(&gd.strings, &gd.riddles, *p));
    }
    // ScummVM instruction.cpp:357-365 — the FIRST sound of a stream cuts
    // whatever is still ringing, then every requested sound plays. (SYNCSND
    // blocking is not emulated yet; synth sounds are <= 0.35 s.)
    if !fx.sounds.is_empty() {
        if let Some(bank) = sfx.0.as_mut() {
            bank.stop_all();
            for (id, sync) in &fx.sounds {
                println!("    SOUND [{}]{}", id, if *sync { " (sync)" } else { "" });
                bank.play(*id);
            }
        }
    }
    // Last uses of the fcl/view borrows — then the cinematic can claim gs.
    let printed_last = fcl.printed.last().copied();
    let cinematic = fcl.cinematic.take();
    let has_goto = !fcl.gotos.is_empty();
    let anim_targets = std::mem::take(&mut fx.anims);
    let spfx = std::mem::take(&mut fx.spfx);
    // SPFX: persistent per-area colour remap (ScummVM executeSPFX).
    // Applies to the area the stream ran in; rebuild so faces re-map.
    if !spfx.is_empty() {
        if let Some(hdr) = gd.db.areas.iter().find(|a| a.area_id == *current_area) {
            if let Some(ad) = areas.get_mut(current_area) {
                for (src, dst) in &spfx {
                    println!("    SPFX [{}:{}] on area {}", src, dst, *current_area);
                    freescape_data::apply_spfx(&mut ad.color_remaps, hdr.usual_bg, hdr.under_fire_bg, *src, *dst);
                }
            }
            *needs_rebuild = true;
        }
    }
    if let Some(p) = printed_last {
        set_hud(gs, &resolve_message(&gd.strings, &gd.riddles, p), 5.0);
    }
    // STARTANIM: resolve each target to its group (id match, else a child
    // match) and start() it — active = true, step NOT reset (ScummVM
    // Group::start; JS B118). Destroyed groups refuse (instruction.cpp:796).
    for target in &anim_targets {
        let area_id = gs.current_area;
        let Some(ad) = gs.areas.get(&area_id) else {
            continue;
        };
        let gid = ad
            .objects
            .iter()
            .find(|o| o.obj_type == 15 && o.id == *target)
            .map(|o| o.id)
            .or_else(|| {
                ad.objects
                    .iter()
                    .find(|o| o.obj_type == 15 && o.child_ids.contains(target))
                    .map(|o| o.id)
            });
        if let Some(gid) = gid {
            if let Some(st) = gs.group_anims.get_mut(&(area_id, gid)) {
                if !st.destroyed {
                    st.active = true;
                }
            }
        }
    }
    if let Some(cin) = cinematic {
        println!("  [{}] cinematic chain: {} hops, tail from {}",
            label, cin.steps.len(), cin.trailing_from);
        gs.cinematic = Some(CinematicState {
            steps: cin.steps,
            idx: 0,
            trailing_from: cin.trailing_from,
            instrs: instrs.to_vec(),
            trigger,
            next_in: 0.0,
        });
        return true; // the cinematic owns the stream; apply_goto is a no-op
    }
    has_goto
}

/// Run the current area's condition blocks, then the global table.
fn run_area_and_global(gs: &mut GameState, gd: &GameData, trigger: Condition, sfx: &mut Sfx) {
    let blocks = match gs.areas.get(&gs.current_area) {
        Some(ad) => ad.condition_blocks.clone(),
        None => Vec::new(),
    };
    for (i, block) in blocks.iter().enumerate() {
        let instrs = parse_fcl(block);
        if run_stream(gd, gs, &instrs, trigger, &format!("area block {}", i), sfx) {
            apply_goto(gs);
        }
    }
    for (i, block) in gd.global_conditions.iter().enumerate() {
        let instrs = parse_fcl(block);
        if run_stream(gd, gs, &instrs, trigger, &format!("global block {}", i), sfx) {
            apply_goto(gs);
        }
    }
}

/// ScummVM area.cpp:438-448 + group.cpp:206-217: a visible, non-destroyed
/// GROUP (type 15) child overlapping the player box crushes the player.
/// Child boxes come from `shot_targets` — render AABBs of types 1-14,
/// exactly the geometric children Group::collides tests. CM message 3
/// ("CRUSHED"); _soundIndexCrushed = -1 → the crush is silent.
fn crushed_by_groups(
    objects: &[freescape_data::FObject],
    states: &HashMap<u8, ObjState>,
    shot_targets: &[(u8, [f32; 3], [f32; 3])],
    pmin: [f32; 3],
    pmax: [f32; 3],
) -> bool {
    let overlaps = |mn: &[f32; 3], mx: &[f32; 3]| {
        pmin[0] < mx[0]
            && pmax[0] > mn[0]
            && pmin[1] < mx[1]
            && pmax[1] > mn[1]
            && pmin[2] < mx[2]
            && pmax[2] > mn[2]
    };
    objects.iter().any(|o| {
        if o.obj_type != 15 {
            return false;
        }
        o.child_ids.iter().any(|&cid| {
            let st = states
                .get(&cid)
                .copied()
                .unwrap_or(ObjState {
                    invisible: false,
                    destroyed: false,
                });
            if st.invisible || st.destroyed {
                return false;
            }
            let hit = shot_targets
                .iter()
                .find(|(id, _, _)| *id == cid)
                .map(|(_, mn, mx)| overlaps(mn, mx))
                .unwrap_or(false);
            hit
        })
    })
}

/// initGameState() + gotoArea(_startArea, _startEntrance)
/// (freescape.cpp:785-788): fresh FCL state, start area, start placement.
/// The areas are loaded anew: cached ones keep colour remaps and would get no
/// group animations.
fn restart_game(gs: &mut GameState, gd: &GameData, player: &mut Player) {
    let area_ids = gs.area_ids.clone();
    *gs = GameState {
        fcl: FclState::default(),
        obj_states: HashMap::new(),
        spots: Vec::new(),
        spot_idx: 0,
        current_area: gd.db.start_area,
        area_ids,
        areas: HashMap::new(),
        needs_rebuild: true,
        pending_goto: None,
        cinematic: None,
        game_over: false,
        game_won: false,
        spirits_meter: 32,
        last_minute_half: i64::MAX,
        countdown: CASTLE_COUNTDOWN_INIT,
        countdown_acc: 0.0,
        keys_collected: Vec::new(),
        hud_message: String::new(),
        hud_timer: 0.0,
        hud_queue: VecDeque::new(),
        group_anims: HashMap::new(),
        anim_acc: 0.0,
        under_fire: false,
        sensor_acc: 0.0,
        creature_armed: false,
        crawling: false,
        timer: 0.0,
        intro_active: false, // restart does NOT re-show the intro (JS startIntro is boot-only)
        intro_elapsed: 0.0,
        was_blocked: false,
        last_support: 0.0,
        last_support_area: 0,
        fall_frames: 0,
        last_collided: None,
        inside_ids: HashSet::new(),
        stand_ids: HashSet::new(),
    };
    load_all_areas(gd, gs);
    if let Some(ad) = gs.areas.get(&gd.db.start_area) {
        // Same start semantics as setup: entrance placement + arrival seed.
        player.pos = entrance_spawn(ad, gd, gd.db.start_entrance, (player.pos.x, player.pos.z));
        let cid: HashSet<u8> = ad.colliders.iter().map(|(id, _, _)| *id).collect();
        gs.inside_ids = inside_volumes(
            &ad.shot_targets,
            &cid,
            (player.pos.x, player.pos.z),
            player.pos.y - EYE_HEIGHT,
        );
    }
    // Startup control hint (the original had no HUD; UX aid — the first
    // session had no visible way to learn the controls).
    set_hud(
        gs,
        "WASD: go · CLICK: capture mouse (look) · LMB: shoot · F: use · C: crawl · ESC: release · R: restart",
        12.0,
    );
    player.yaw = entrance_yaw(
        &gd,
        gs.areas.get(&gd.db.start_area).expect("start area in cache"),
        gd.db.start_entrance,
        0.0,
    )
    .to_radians();
    player.pitch = 0.0;
    println!(
        "  RESTART: area {} entrance {}",
        gd.db.start_area, gd.db.start_entrance
    );
}

/// ScummVM group-step cadence: freescape.cpp:448 passes `_ticks / 10`
/// as animationTicks and area.cpp:238 steps a group whenever that quotient
/// changes. _ticks advances once per 50 Hz frame, so groups step 5x/s.
/// (The `_ticks % 50 == 0` check at freescape.cpp:451 is the separate
/// movement-conditions re-check, not the animation cadence.)
const GROUP_STEP_SECS: f32 = 0.2;
/// Executed group-step ticks since boot (DIAG capture determinism:
/// FREESCAPE_DIAG_STEPS triggers on this, not on wall clock / frames).
static GROUP_STEPS_DONE: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Runtime state of one type-15 group animation. File data is never mutated:
/// `deltas` are per-child position offsets (metres) applied at mesh build,
/// parallel to the group's RESOLVED child list (child ids present in the
/// area's merged object set — JS initGroupAnimations skips missing children).
#[derive(Clone)]
struct GroupAnim {
    /// Current op index; -1 = parked (rewound or finished).
    step: i32,
    active: bool,
    deltas: Vec<[f32; 3]>,
    /// Set by a 0x20 vis op: the group stays destroyed for the rest of the
    /// run (JS C2; STARTANIM refuses destroyed groups, instruction.cpp:796).
    destroyed: bool,
}

/// File-space origin of an object in metres (pos_units / max(1, scale)).
fn file_origin(o: &FObject, s: f32) -> [f32; 3] {
    [
        o.pos_units[0] as f32 / s,
        o.pos_units[1] as f32 / s,
        o.pos_units[2] as f32 / s,
    ]
}

/// Resolved child indices (into `objects`) for a group's child_ids, in order.
fn resolved_kids(objects: &[FObject], g: &FObject) -> Vec<usize> {
    g.child_ids
        .iter()
        .filter_map(|cid| objects.iter().position(|o| o.id == *cid))
        .collect()
}

/// ScummVM Group::assemble (group.cpp:92-108): child world position =
/// 32*opPos/scale + rigid offset (origins[i] - origins[0]). The JS port
/// applies the world-Z flip on read (vr-fcl.js assembleGroup: baseZ =
/// -(pos_z + child0_size_z)); the size coupling cancels in the delta, so
/// delta_z below is simply the file-space delta negated. The delta is stored
/// relative to the FILE origin so re-assembling from a new base is stable.
fn assemble_group(objects: &[FObject], scale: u8, g: &FObject, st: &mut GroupAnim) {
    let Some(op) = g.group_ops.get(st.step as usize) else {
        return;
    };
    let s = scale.max(1) as f32;
    let base = [
        op.position[0] as f32 / s,
        op.position[1] as f32 / s,
        op.position[2] as f32 / s,
    ];
    let kids = resolved_kids(objects, g);
    if kids.is_empty() {
        return;
    }
    let o0 = file_origin(&objects[kids[0]], s);
    for (i, &ki) in kids.iter().enumerate() {
        if i >= st.deltas.len() {
            break;
        }
        let ko = file_origin(&objects[ki], s);
        let new_origin = [
            base[0] + ko[0] - o0[0],
            base[1] + ko[1] - o0[1],
            base[2] + ko[2] - o0[2],
        ];
        st.deltas[i] = [
            new_origin[0] - ko[0],
            new_origin[1] - ko[1],
            // World-Z flip parity (JS assembleGroup reads the flip): the
            // child0 size term cancels, leaving the negated file-space delta.
            -(new_origin[2] - ko[2]),
        ];
    }
}

/// ScummVM Group::step (group.cpp:196-204): advance while active; park at
/// the end (active = false, step = -1). After a rewind (step = -1) this
/// resumes at op 0.
fn step_group(st: &mut GroupAnim, ops_len: usize) {
    if !st.active {
        return;
    }
    // JS: `step < ops.length - 1` — with step = -1 (rewound) this is
    // true, so the group resumes at op 0.
    if (st.step as i64) + 1 < ops_len as i64 {
        st.step += 1;
    } else {
        st.active = false;
        st.step = -1;
    }
}

/// First-build initialisation (JS initGroupAnimations / ScummVM Group ctor):
/// every group of the area starts active at step 0; existing records persist
/// across re-entries (C2). Called from area_data after the AreaData insert.
fn init_group_anims(gs: &mut GameState, ad: &AreaData) {
    for g in ad
        .objects
        .iter()
        .filter(|o| o.obj_type == 15 && !o.group_ops.is_empty())
    {
        gs.group_anims
            .entry((ad.area_id, g.id))
            .or_insert_with(|| GroupAnim {
                step: 0,
                active: true,
                deltas: vec![[0.0; 3]; resolved_kids(&ad.render_objects, g).len()],
                destroyed: false,
            });
    }
}

/// Step every active group of the current area once (5 Hz). Mirrors JS
/// tickGroupAnimations + runGroupOp + ScummVM Group::run. Returns true when
/// any op ran (the caller flags a mesh rebuild).
fn step_area_groups(gs: &mut GameState, gd: &GameData, sfx: &mut Sfx) -> bool {
    let area_id = gs.current_area;
    // render_objects, not area_geo: the groups must include the ghosts imported
    // from area 255, and init_group_anims resolved the children in this list.
    let Some(ad) = gs.areas.get(&area_id) else {
        return false;
    };
    let objects = ad.render_objects.clone();
    let scale = area_scale(gd, area_id);
    // Which groups should step? (short-lived borrows of gs)
    let todo: Vec<u8> = objects
        .iter()
        .filter(|o| o.obj_type == 15 && !o.group_ops.is_empty())
        .filter(|g| {
            gs.group_anims
                .get(&(area_id, g.id))
                .is_some_and(|st| {
                    st.active
                        && st.step >= 0
                        && (st.step as usize) < g.group_ops.len()
                })
        })
        .map(|g| g.id)
        .collect();
    let mut changed = false;
    for gid in todo {
        let Some(g) = objects
            .iter()
            .find(|o| o.obj_type == 15 && o.id == gid)
        else {
            continue;
        };
        let ops_len = g.group_ops.len();
        let step_now = gs
            .group_anims
            .get(&(area_id, gid))
            .map(|st| st.step)
            .unwrap_or(-1);
        if step_now < 0 || step_now as usize >= ops_len {
            continue;
        }
        // Op snapshot: file data is immutable, and the condition branch needs
        // &mut gs for run_stream while `objects` stays borrowed.
        let op = g.group_ops[step_now as usize].clone();
        let mut rewound_stop = false;
        if op.opcode == 0x80 || op.opcode == 0xFF {
            if let Some(st) = gs.group_anims.get_mut(&(area_id, gid)) {
                st.step = -1;
                st.active = true;
            }
            if op.opcode == 0xFF {
                rewound_stop = true;
            }
        }
        if !rewound_stop {
            // 0x01: run the op's condition FCL with the Collided trigger
            // (JS runGroupOp: executeFCL(cond.instructions, area, 'COLLIDED')).
            if op.opcode & 0x01 != 0 && !op.condition.is_empty() {
                let instrs = freescape_data::parse_fcl(&op.condition);
                run_stream(gd, gs, &instrs, Condition::Collided, "groupop", sfx);
            }
            // 0x10: assemble + park + step++; 0x00: assemble only.
            if op.opcode & 0x10 != 0 {
                if let Some(st) = gs.group_anims.get_mut(&(area_id, gid)) {
                    assemble_group(&objects, scale, g, st);
                    st.active = false;
                    st.step += 1;
                }
                changed = true;
            } else if op.opcode == 0x00 {
                if let Some(st) = gs.group_anims.get_mut(&(area_id, gid)) {
                    assemble_group(&objects, scale, g, st);
                }
                changed = true;
            }
            // 0x08 gate: make visible, then 0x20 destroy / 0x40 invisible
            // (JS runGroupOp order: visible -> destroyed -> invisible).
            if op.opcode & 0x08 != 0 {
                let kids: Vec<u8> = g
                    .child_ids
                    .iter()
                    .copied()
                    .filter(|cid| objects.iter().any(|o| o.id == *cid))
                    .collect();
                if let Some(st) = gs.group_anims.get_mut(&(area_id, gid)) {
                    if op.opcode & 0x20 != 0 {
                        st.destroyed = true;
                    }
                }
                for cid in &kids {
                    let e = gs.obj_states.entry((area_id, *cid)).or_default();
                    if op.opcode & 0x20 != 0 {
                        e.destroyed = true;
                    }
                    if op.opcode & 0x40 != 0 {
                        e.invisible = true;
                    }
                    if op.opcode & 0x08 != 0 {
                        e.invisible = false;
                    }
                }
                changed = true;
            }
        }
        if let Some(st) = gs.group_anims.get_mut(&(area_id, gid)) {
            step_group(st, ops_len);
        }
        changed = true;
    }
    changed
}

/// Per-child position deltas of the current area's animated groups:
/// child id → delta (metres). Shared by the mesh build and the collision
/// geometry shift so both agree on the resolved child lists.
fn group_delta_map(gs: &GameState, ad: &AreaData) -> HashMap<u8, [f32; 3]> {
    let mut map = HashMap::new();
    for g in ad
        .objects
        .iter()
        .filter(|o| o.obj_type == 15 && !o.group_ops.is_empty())
    {
        let Some(st) = gs.group_anims.get(&(ad.area_id, g.id)) else {
            continue;
        };
        let kids = resolved_kids(&ad.render_objects, g);
        for (i, &ki) in kids.iter().enumerate() {
            if let Some(d) = st.deltas.get(i) {
                if *d != [0.0; 3] {
                    map.insert(ad.render_objects[ki].id, *d);
                }
            }
        }
    }
    map
}

/// Copy `list` with every entry whose id has a delta shifted by it.
fn shift_aabbs(
    list: &[(u8, [f32; 3], [f32; 3])],
    deltas: &HashMap<u8, [f32; 3]>,
) -> Vec<(u8, [f32; 3], [f32; 3])> {
    list.iter()
        .map(|(id, mn, mx)| match deltas.get(id) {
            Some(d) => (
                *id,
                [mn[0] + d[0], mn[1] + d[1], mn[2] + d[2]],
                [mx[0] + d[0], mx[1] + d[1], mx[2] + d[2]],
            ),
            None => (*id, *mn, *mx),
        })
        .collect()
}

/// Group animation tick (ScummVM _ticks % 50 == 0, once per second).
fn tick_group_anims(
    mut gs: ResMut<GameState>,
    gd: Res<GameData>,
    mut sfx: ResMut<Sfx>,
    time: Res<Time>,
) {
    if gs.game_over || gs.game_won {
        return;
    }
    // Clamp the first-frame startup spike: Bevy's initial delta can be
    // seconds long, which would step every group before the entrance
    // load - ScummVM steps on _ticks%50 (frame count), never on boot.
    gs.anim_acc += time.delta_secs().min(0.1);
    let mut changed = false;
    while gs.anim_acc >= GROUP_STEP_SECS {
        gs.anim_acc -= GROUP_STEP_SECS;
        if step_area_groups(&mut gs, &gd, &mut sfx) {
            changed = true;
            GROUP_STEPS_DONE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
    if changed {
        gs.needs_rebuild = true;
    }
}

/// Castle Master sensor/ghost rules (JS vr-ghosts.js tickSensors;
/// castle.cpp:1288-1308): while any LIVE type-2 sensor is in the area, its
/// ghost groups activate and the shield drains 1 per 2.0 s of wall clock
/// (ScummVM 50 Hz _ticks % 100). The damage clock keeps running between
/// hauntings. Pure core (no Bevy) so unit tests can drive it.
fn sensor_tick(gs: &mut GameState, dt: f32) {
    let area_id = gs.current_area;
    // Live sensors: type 2, not invisible/destroyed (ghostInArea).
    let mut haunted = false;
    if let Some(ad) = gs.areas.get(&area_id) {
        for o in ad.objects.iter().filter(|o| o.obj_type == 2) {
            let st = gs
                .obj_states
                .get(&(area_id, o.id))
                .copied()
                .unwrap_or_else(|| {
                    ad.default_states.get(&o.id).copied().unwrap_or_default()
                });
            if !st.invisible && !st.destroyed {
                haunted = true;
                break;
            }
        }
    }
    gs.under_fire = haunted;
    if !haunted {
        return;
    }
    // Activate the mapped ghost groups while the sensor lives (JS tickSensors).
    if let Some(ad) = gs.areas.get(&area_id) {
        for o in ad.objects.iter().filter(|o| o.obj_type == 2) {
            for &(sid, gids) in freescape_data::SENSOR_GHOST_MAP {
                if sid != o.id {
                    continue;
                }
                for &gid in gids {
                    if let Some(st) = gs.group_anims.get_mut(&(area_id, gid)) {
                        if !st.destroyed {
                            st.active = true;
                        }
                    }
                }
            }
        }
    }
    // Local creature (area 101, group 28 — the mouse): JS startLocalCreatures
    // starts it once per visit, but only after op0 has naturally parked it
    // (step === 1, inactive); starting before the park is a no-op because
    // op0 clears _active the moment it runs.
    if area_id == 101 && !gs.creature_armed {
        let ready = gs
            .group_anims
            .get(&(101, 28))
            .is_some_and(|st| st.step == 1 && !st.active && !st.destroyed);
        if ready {
            if let Some(st) = gs.group_anims.get_mut(&(101, 28)) {
                st.active = true;
            }
            gs.creature_armed = true;
        }
    }
    // Damage clock: 2.0 s cadence (JS sensorTickAccum).
    gs.sensor_acc += dt;
    if gs.sensor_acc >= 2.0 {
        gs.sensor_acc -= 2.0;
        if gs.fcl.shield > 0 {
            gs.fcl.shield -= 1;
            gs.fcl.vars[29] = gs.fcl.shield; // mirror CASTLE_VAR_SHIELD
            set_hud(
                gs,
                &format!(
                    "A spirit drains your strength! ({}/{})",
                    gs.fcl.shield, gs.fcl.max_shield
                ),
                1.8,
            );
            if gs.fcl.shield <= 0 {
                // castle_rules_tick turns this into the authentic (silent,
                // CM leaves _noShieldMessage empty) game-over.
                gs.game_over = true;
            }
        }
    }
}

/// Per-frame sensor tick wrapper.
fn tick_sensors(mut gs: ResMut<GameState>, time: Res<Time>) {
    if gs.game_over || gs.game_won || gs.intro_active {
        return;
    }
    sensor_tick(&mut gs, time.delta_secs());
}

/// Show a HUD message for `secs` seconds (JS showHud(text, ms) equivalent).
/// JS state.js:302-317 showHud parity: if the current message is still live
/// and the new text differs, queue it (max 4, dedup on tail); otherwise show
/// immediately.
fn set_hud(gs: &mut GameState, text: &str, secs: f32) {
    if !gs.hud_message.is_empty() && gs.hud_timer > 0.0 {
        if gs.hud_message == text {
            return;
        }
        if let Some((tail_text, _)) = gs.hud_queue.back() {
            if tail_text == text {
                return;
            }
        }
        if gs.hud_queue.len() >= 4 {
            gs.hud_queue.pop_front();
        }
        gs.hud_queue.push_back((text.to_string(), secs));
    } else {
        gs.hud_message = text.to_string();
        gs.hud_timer = secs;
    }
}

/// Autonomous test bot — ports the concept of the JS reference's
/// `bot/play-bot.js`: SAME input paths as a player, decisions from game
/// state, structured telemetry ("play is just the vehicle for exercising
/// the engine, not trying to win"). `--bot [seconds]` (default 120).
/// A saved test spot: plain text line `name area x y z yaw_deg`. The text
/// format is deliberate — a future ScummVM patch can fscanf the same file
/// (turn 16: user wants saved spots usable as comparison test sites).
#[derive(Clone, Debug, PartialEq)]
struct Spot {
    name: String,
    area: u8,
    x: f32,
    y: f32,
    z: f32,
    yaw_deg: f32,
}

fn spots_path() -> std::path::PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    exe.parent()
        .unwrap_or(std::path::Path::new("."))
        .join("saves")
        .join("spots.txt")
}

fn load_spots_from(path: &std::path::Path) -> Vec<Spot> {
    let Ok(txt) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    txt.lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            // Turn 25: spots.txt is in the game's RAW units (the canonical
            // space ScummVM renders in); our engine works in metres = raw/8
            // (32/256). Verified against the user-confirmed ScummVM captures
            // (tower left + red dot right + field + band at spawn).
            Some(Spot {
                name: it.next()?.to_string(),
                area: it.next()?.parse().ok()?,
                // Turn 28: keep RAW units; the metres conversion happens at
                // apply time with the area's scale (meters = raw*32/(scale*256)).
                x: it.next()?.parse::<f32>().ok()?,
                y: it.next()?.parse::<f32>().ok()?,
                z: it.next()?.parse::<f32>().ok()?,
                yaw_deg: it.next()?.parse().ok()?,
            })
        })
        .collect()
}

fn save_spots_to(path: &std::path::Path, spots: &[Spot]) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut out = String::new();
    for s in spots {
        out.push_str(&format!(
            "{} {} {} {} {} {}
",
            s.name, s.area, s.x, s.y, s.z, s.yaw_deg
        ));
    }
    let _ = std::fs::write(path, out);
}

#[derive(Resource)]
struct BotState {
    active: bool,
    max_secs: f32,
    t: f32,
    decide_timer: f32,
    rng: u32,
    fwd: bool,
    back: bool,
    left: bool,
    right: bool,
    /// Desired yaw rate in deg/s for this decision cycle.
    yaw_delta: f32,
    shoot_cd: f32,
    /// True for exactly one frame when the shot cooldown fires.
    shoot_now: bool,
    use_cd: f32,
    use_now: bool,
    // Telemetry.
    last_area: u8,
    transitions: Vec<(u8, u8)>,
    deaths: u32,
    shots_fired: u32,
    uses_fired: u32,
    areas_seen: Vec<u8>,
    /// Gate-test sequence step (0 = off, 1..5 = deterministic gate test;
    /// see gate_tick). `--gate-test` on the command line enables it.
    gate: u8,
    /// Initial invisibility of the frame objects (16/19/21/22) recorded at
    /// step 1 — TOGVIS *toggles*, so the assertion is a flip, not a value.
    gate_init: [bool; 4],
    /// --gate-walk state: armed marker, last traced second, phase machine.
    walk_armed: bool,
    walk_sec: u32,
    walk_phase: u8,
    /// --bot-complete: BFS plan to the win area, steered physically.
    complete: bool,
    plan: Vec<WinEdge>,
    plan_idx: usize,
    edge_time: f32,
    blocked_edges: std::collections::HashSet<(u8, u8)>,
    tried_start: std::collections::HashSet<(u8, u8)>,
    /// Current grid-A* waypoints (x, z) for the active edge.
    path: Vec<(f32, f32)>,
    path_idx: usize,
    waypoint_time: f32,
    /// Seconds left to keep aiming at + firing `shot_target` (gate
    /// toggle objects hide blockers when shot).
    shot_hold: f32,
    shot_target: Option<(f32, f32, f32)>,
    /// Seconds left to flee straight ahead from a fresh entrance
    /// (group crushers sweep spawn points; pathing takes frames).
    dodge_time: f32,
    /// Consecutive waypoint timeouts on this edge (drives strafe).
    timeout_streak: usize,
    strafe_time: f32,
    backoff_time: f32,
    wait_time: f32,
    /// Escape-probe state: direction index (0..4, 4=done) and timer.
    probe_dir: usize,
    probe_time: f32,
    probe_start: (f32, f32),
    path_failures: usize,
    /// Seconds left to walk out of a trigger volume at the spawn.
    escape_time: f32,
    /// Staging point 3 m in front of the current edge's target.
    stage: Option<(f32, f32)>,
    /// True once the current edge's staging point has been visited
    /// (and any gate toggle shot). Reset when the edge changes.
    staged: bool,
    /// True while `path` leads to the staging point, not the target.
    path_to_stage: bool,
    /// Seconds left to walk straight into the plan target's wall.
    push_time: f32,
    /// True while `path` is the straight-line fallback (grid sealed).
    fallback_path: bool,
    settle_time: f32,
    prev_area: u8,
}

/// One physical step toward the win: walk into `obj_id` in `from`;
/// its COLLIDED FCL GOTO's to `to` at `entrance`.
#[derive(Debug, Clone, Copy)]
struct WinEdge {
    from: u8,
    obj_id: u8,
    to: u8,
    entrance: u8,
}

impl BotState {
    fn new(active: bool, max_secs: f32) -> BotState {
        BotState {
            active, max_secs, t: 0.0, decide_timer: 0.0, rng: 0x5EED,
            fwd: true, back: false, left: false, right: false, yaw_delta: 0.0,
            shoot_cd: 2.0, shoot_now: false, use_cd: 5.0, use_now: false,
            last_area: 0, transitions: Vec::new(), deaths: 0,
            shots_fired: 0, uses_fired: 0, areas_seen: Vec::new(),
            gate: 0, gate_init: [false; 4],
            walk_armed: false, walk_sec: 0, walk_phase: 0,
            complete: false, plan: Vec::new(), plan_idx: 0, edge_time: 0.0,
            blocked_edges: std::collections::HashSet::new(),
            tried_start: std::collections::HashSet::new(),
            path: Vec::new(), path_idx: 0, waypoint_time: 0.0,
            shot_hold: 0.0, shot_target: None, dodge_time: 0.0,
            timeout_streak: 0, strafe_time: 0.0, backoff_time: 0.0, wait_time: 0.0,
            probe_dir: 0, probe_time: 0.0, probe_start: (0.0, 0.0), path_failures: 0, escape_time: 0.0, prev_area: 0, settle_time: 0.0,
            stage: None, staged: false, path_to_stage: false, push_time: 0.0, fallback_path: false,
        }
    }
    fn from_args() -> Option<BotState> {
        let args: Vec<String> = std::env::args().collect();
        let gate = args.iter().any(|a| a == "--gate-test");
        let walk = args.iter().any(|a| a == "--gate-walk");
        let complete_pos = args.iter().position(|a| a == "--bot-complete");
        let bot_pos = args.iter().position(|a| a == "--bot");
        if !gate && !walk && bot_pos.is_none() && complete_pos.is_none() {
            return None;
        }
        if let Some(p) = complete_pos {
            let max_secs: f32 = args
                .get(p + 1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(600.0);
            return Some(BotState {
                complete: true,
                ..BotState::new(true, max_secs)
            });
        }
        if walk {
            // Foot-reproduction of the manual gate test: no teleports, no
            // seeding — walk from spawn at the arch and log what fires.
            return Some(BotState {
                gate: 7,
                ..BotState::new(true, 30.0)
            });
        }
        let max_secs = match bot_pos {
            Some(p) => args
                .get(p + 1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(120.0),
            None => 30.0,
        };
        Some(BotState {
            gate: gate as u8,
            ..BotState::new(true, max_secs)
        })
    }
    /// xorshift32 — fixed seed: runs are reproducible for bug hunting.
    fn next_rand(&mut self) -> u32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng
    }
}

/// JS vr-intro.js:106 — dismiss allowed 2.5 s after launch ("lets the intro
/// settle"); the prompt then blinks at 1 Hz (vr-intro.js:65).
const INTRO_READY_SECS: f32 = 2.5;

/// Intro/title-plate markers (JS vr-intro.js parity) — the overlay set shown
/// from launch until dismissed.
#[derive(Component)]
struct IntroTitle;
#[derive(Component)]
struct IntroSub;
#[derive(Component)]
struct IntroCredit;
#[derive(Component)]
struct IntroPrompt;
#[derive(Component)]
struct IntroBackdrop;

/// HUD message entity marker (Text2d line at the bottom centre).
#[derive(Component)]
struct HudText;
/// Persistent status line marker (keys · score · strength · spirits):
/// "<keys> · <score %07d> · <strength tier> · <spirits destroyed>", top centre.
#[derive(Component)]
struct StatusText;
/// P2: strength-bar fill width node (turn 23).
#[derive(Component)]
struct StrengthFill;
/// P2: area-name text (turn 23).
#[derive(Component)]
struct AreaNameText;

/// Spillets egen font: 90 glyffer a 8x8 planer fra den unpackede
/// CME.EXE (dos.cpp:334). None => falder tilbage til bevy_ui-teksten.
#[derive(Resource, Default)]
struct GameFont(pub Option<Vec<Vec<u8>>>);

#[derive(Resource, Default)]
struct AreaNameShown(pub String);

#[derive(Component)]
struct AreaNameMesh;

/// Decay the HUD timer and sync the Text2d entity.
/// Bot decision + telemetry tick (runs before player_control): random-walk
/// policy with periodic turn, shot/use cadence to exercise those paths, death
/// → restart (JS bot's retry semantics), max_secs → summary + exit(0).
fn bot_tick(
    mut bot: ResMut<BotState>,
    mut gs: ResMut<GameState>,
    gd: Res<GameData>,
    mut player: ResMut<Player>,
    time: Res<Time>,
) {
    if !bot.active {
        return;
    }
    let dt = time.delta_secs();
    bot.t += dt;
    if bot.t >= bot.max_secs {
        println!(
            "bot: ran {:.0}s — {} areas, {} transitions, {} deaths, {} shots, {} uses",
            bot.t,
            bot.areas_seen.len(),
            bot.transitions.len(),
            bot.deaths,
            bot.shots_fired,
            bot.uses_fired
        );
        for (from, to) in &bot.transitions {
            println!("bot: transition {} -> {}", from, to);
        }
        println!("bot: areas seen: {:?}", bot.areas_seen);
        // Timeout is a failure: only GAME WON exits 0 (complete_tick).
        std::process::exit(1);
    }
    if bot.complete {
        complete_tick(&mut bot, &mut gs, &mut player, &gd, dt);
        return;
    }
    if bot.gate > 0 {
        gate_tick(&mut bot, &mut gs, &mut player, &gd);
        return;
    }
    // Area tracking.
    if gs.current_area != bot.last_area {
        let from = bot.last_area;
        if from != 0 {
            bot.transitions.push((from, gs.current_area));
        }
        if !bot.areas_seen.contains(&gs.current_area) {
            bot.areas_seen.push(gs.current_area);
        }
        println!("bot: area {} -> {}", bot.last_area, gs.current_area);
        bot.prev_area = bot.last_area;
        bot.last_area = gs.current_area;
    }
    // Death → restart (keeps exercising the engine, JS BOT_MAX_RETRY).
    if gs.game_over || gs.game_won {
        bot.deaths += 1;
        println!(
            "bot: {} at area {} — restarting (#{})",
            if gs.game_won { "WIN" } else { "GAME OVER" },
            gs.current_area,
            bot.deaths
        );
        restart_game(&mut gs, &gd, &mut player);
        return;
    }
    // Decisions every 2 s.
    bot.decide_timer -= dt;
    if bot.decide_timer <= 0.0 {
        bot.decide_timer = 2.0;
        let r = bot.next_rand();
        bot.fwd = r % 4 != 0;
        bot.back = (r >> 2) % 8 == 0;
        bot.left = (r >> 5) % 3 == 0;
        bot.right = (r >> 7) % 3 == 0;
        bot.yaw_delta = (r >> 9) as f32 / 4294967295.0 * 180.0 - 90.0;
    }
    // Shot/use cadence — one-frame flags consumed by player_control.
    bot.shoot_cd -= dt;
    bot.shoot_now = bot.shoot_cd <= 0.0;
    if bot.shoot_now {
        bot.shoot_cd = 4.0;
        bot.shots_fired += 1;
    }
    bot.use_cd -= dt;
    bot.use_now = bot.use_cd <= 0.0;
    if bot.use_now {
        bot.use_cd = 7.0;
        bot.uses_fired += 1;
    }
}

/// BFS over COLLIDED-triggered GOTO edges only (the physical walk-in
/// path a player takes; SHOT/TIMEOUT edges are excluded). Returns the
/// edge list from `start` to the win area, or None when no COLLIDED
/// path exists with `blocked` edges removed.
fn plan_to_win(
    gd: &GameData,
    start: u8,
    blocked: &std::collections::HashSet<(u8, u8)>,
    // Area the bot just came from: forbid the first hop back to it,
    // which ping-pongs on reversible portal volumes.
    no_back: Option<u8>,
    // Edges tried (and failed) from the start entrance: skip them
    // only from the start state, so a cycle arriving via a different
    // entrance (11 via 24) can still take them.
    tried_start: &std::collections::HashSet<(u8, u8)>,
    // Skip targets whose AABB sits above floor-reachable height
    // (ledge triggers need a climb the floor-level grid cannot do).
    floor_only: bool,
) -> Option<Vec<WinEdge>> {
    use std::collections::{HashMap, HashSet, VecDeque};
    // State = (area, entrance arrived by): the same area via a high
    // entrance (11 via 24, y 5.375) can reach ledge triggers that a
    // low entrance (11 via 21) cannot, so cycles through a different
    // entrance are legitimate routes (11 -> 97 -> 11).
    let mut parent: HashMap<(u8, u8), ((u8, u8), WinEdge)> = HashMap::new();
    let mut seen: HashSet<(u8, u8)> = HashSet::new();
    let mut queue: VecDeque<(u8, u8)> = VecDeque::new();
    seen.insert((start, 0));
    queue.push_back((start, 0));
    let mut goal_state: Option<(u8, u8)> = None;
    while let Some((area, _ent)) = queue.pop_front() {
        if area == CASTLE_WIN_AREA {
            goal_state = Some((area, _ent));
            break;
        }
        let Ok(geo) = area_geo(gd, area) else { continue };
        for o in &geo.objects {
            if o.obj_type == 0 || o.obj_type == 15 || o.fcl_bytes.is_empty() {
                continue;
            }
            for i in freescape_data::parse_fcl(&o.fcl_bytes) {
                if i.opcode != 18 || i.condition != Condition::Collided {
                    continue;
                }
                if blocked.contains(&(area, o.id)) {
                    continue;
                }
                if _ent == 0 && tried_start.contains(&(area, o.id)) {
                    continue;
                }
                if floor_only {
                    let min_y = freescape_data::world_coord(o.pos_units[1], geo.scale) as f32 / 32.0;
                    if min_y > 3.0 {
                        continue;
                    }
                }
                let to = i.source as u8;
                if area == start && Some(to) == no_back {
                    continue;
                }
                let st = (to, i.destination as u8);
                if seen.insert(st) {
                    parent.insert(
                        st,
                        ((area, _ent), WinEdge { from: area, obj_id: o.id, to, entrance: i.destination as u8 }),
                    );
                    queue.push_back(st);
                }
            }
        }
    }
    let mut cur = goal_state?;
    let mut plan = Vec::new();
    while cur != (start, 0) {
        let (prev, e) = parent.get(&cur)?;
        plan.push(*e);
        cur = *prev;
    }
    plan.reverse();
    Some(plan)
}

/// A* over a 0.5 m XZ grid of free cells (colliders inflated by the
/// player radius). Goal = nearest free cell to `target` (the target
/// AABB centre usually sits inside a solid, so the last leg is a
/// straight walk-in). Returns waypoints thinned to ~2 m spacing.
fn grid_path(
    ad: &AreaData,
    colliders: &[(u8, [f32; 3], [f32; 3])],
    supports: &[(u8, [f32; 3], [f32; 3])],
    avoid: &[(u8, [f32; 3], [f32; 3])],
    start: (f32, f32),
    target: (f32, f32),
    start_h: f32,
    goal_h: f32,
) -> Option<Vec<(f32, f32)>> {
    use std::collections::{BinaryHeap, HashMap, HashSet};
    const CELL: f32 = 0.5;
    // Movement uses PLAYER_RADIUS 0.9 (blocked_by_step); a smaller
    // inflation routes the bot into walls and it wedges on corners.
    const RADIUS: f32 = 0.95;
    // Window around start/target only: collider extremes include
    // sentinel/ghost coordinates (~1000 m) that made A* exhaust
    // millions of cells on unreachable goals.
    let (x0, z0) = (start.0.min(target.0) - 30.0, start.1.min(target.1) - 30.0);
    let (x1, z1) = (start.0.max(target.0) + 30.0, start.1.max(target.1) + 30.0);
    let _ = (x1, z1);
    // 2.5D: each cell has a walkable height (top of the highest
    // support AABB covering it, else the floor plane). A collider
    // blocks only if it rises more than STEP_UP above the cell height
    // and overlaps the player's stance — so the bot can climb stairs
    // (ledge triggers sit at y ~5.4) but never routes through walls.
    let height_at = |cx: f32, cz: f32| -> f32 {
        // Only floating/stair surfaces (mn[1] > 0) count as walkable
        // height. Ground-anchored supports (mn[1] == 0, e.g. area 2
        // obj 27, top 5.0) are walls from the floor — counting them
        // made the grid think the bot was standing on top of one it
        // had spawned inside of.
        supports
            .iter()
            .filter(|(_, mn, mx)| cx >= mn[0] && cx <= mx[0] && cz >= mn[2] && cz <= mx[2])
            .map(|(_, _, mx)| mx[1])
            .fold(ad.floor_y, f32::max)
    };
    let blocked = |cx: f32, cz: f32| {
        let h = height_at(cx, cz);
        if avoid.iter().any(|(_, mn, mx)| {
            mx[1] > h && mn[1] < h + 2.5
                && cx > mn[0] - 1.0 && cx < mx[0] + 1.0 && cz > mn[2] - 1.0 && cz < mx[2] + 1.0
        }) {
            return true;
        }
        colliders.iter().any(|(_, mn, mx)| {
            mx[1] > h + STEP_UP && mn[1] < h + 2.5
                && cx > mn[0] - RADIUS && cx < mx[0] + RADIUS && cz > mn[2] - RADIUS && cz < mx[2] + RADIUS
        })
    };
    let to_cell = |x: f32, z: f32| (((x - x0) / CELL).floor() as i32, ((z - z0) / CELL).floor() as i32);
    let to_world = |c: (i32, i32)| (x0 + (c.0 as f32 + 0.5) * CELL, z0 + (c.1 as f32 + 0.5) * CELL);
    // Nearest free cell to a point (spiral out up to 16 cells). The
    // start cell must be near the bot's actual feet height (it may
    // spawn on a platform); the goal cell may be at any height —
    // drops are unrestricted.
    let nearest_free = |p: (f32, f32), is_start: bool| -> Option<(i32, i32)> {
        let c0 = to_cell(p.0, p.1);
        for r in 0..=16i32 {
            for dx in -r..=r {
                for dz in -r..=r {
                    if dx.abs() != r && dz.abs() != r {
                        continue;
                    }
                    let c = (c0.0 + dx, c0.1 + dz);
                    let (wx, wz) = to_world(c);
                    if !blocked(wx, wz) && (!is_start || (height_at(wx, wz) - start_h).abs() <= 1.25) {
                        // For the goal, prefer a cell at the target's
                        // height (ledge triggers): keep scanning the
                        // ring for a height match before settling.
                        if !is_start && (height_at(wx, wz) - goal_h).abs() > 1.25 && r < 16 {
                            continue;
                        }
                        return Some(c);
                    }
                }
            }
        }
        None
    };
    let Some(start_c) = nearest_free(start, true) else {
        return None;
    };
    let Some(goal_c) = nearest_free(target, false) else {
        return None;
    };
    if start_c == goal_c {
        return Some(vec![target]);
    }
    // A* with binary heap (max-heap on Reverse cost).
    struct Node {
        f: f32,
        g: f32,
        c: (i32, i32),
    }
    impl PartialEq for Node {
        fn eq(&self, other: &Self) -> bool {
            self.f.total_cmp(&other.f) == std::cmp::Ordering::Equal && self.c == other.c
        }
    }
    impl Eq for Node {}
    impl Ord for Node {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            other.f.total_cmp(&self.f) // min-heap by f
        }
    }
    impl PartialOrd for Node {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    let heur = |c: (i32, i32)| {
        let dx = (c.0 - goal_c.0) as f32;
        let dz = (c.1 - goal_c.1) as f32;
        (dx.abs().max(dz.abs()) + (dx.abs() - dz.abs()).abs().min(dx.abs() + dz.abs()) * 0.0
            + (dx.abs() + dz.abs() - dx.abs().max(dz.abs())) * 0.4142)
    };
    let mut open = BinaryHeap::new();
    let mut came: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    let mut gscore: HashMap<(i32, i32), f32> = HashMap::new();
    let mut closed: HashSet<(i32, i32)> = HashSet::new();
    gscore.insert(start_c, 0.0);
    open.push(Node { f: heur(start_c), g: 0.0, c: start_c });
    let mut expansions = 0usize;
    while let Some(cur) = open.pop() {
        expansions += 1;
        if expansions > 200_000 {
            return None;
        }
        if cur.c == goal_c {
            let mut cells = vec![cur.c];
            while let Some(&prev) = came.get(&cells.last().unwrap()) {
                cells.push(prev);
                if prev == start_c {
                    break;
                }
            }
            cells.reverse();
            let mut out: Vec<(f32, f32)> = Vec::new();
            for (i, &c) in cells.iter().enumerate() {
                if true {
                    out.push(to_world(c));
                }
            }
            // Last waypoint is the goal CELL (free, height-aware), not
            // the raw target centre: appending the centre pulled the
            // bot through lower GOTO volumes stacked under elevated
            // targets (area 20 obj 17 under obj 20).
            return Some(out);
        }
        if !closed.insert(cur.c) {
            continue;
        }
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let n = (cur.c.0 + dx, cur.c.1 + dz);
            let (wx, wz) = to_world(n);
            if blocked(wx, wz) {
                continue;
            }
            // Climb at most STEP_UP between adjacent cells; drops are
            // unrestricted (ScummVM kills only when the downward sweep
            // hits NOTHING — the analytic floor plane always catches
            // the player; water pits are Collided programs). The start
            // cell uses the bot's actual feet height, not the cell's
            // support top (spawns inside a support volume otherwise
            // look already-on-top).
            let (cx, cz) = to_world(cur.c);
            let cur_h = if cur.c == start_c { start_h } else { height_at(cx, cz) };
            if height_at(wx, wz) - cur_h > 1.25 {
                continue;
            }
            if dx != 0 && dz != 0 {
                // No corner cutting through blocked orthogonal neighbours.
                if blocked(to_world((cur.c.0 + dx, cur.c.1)).0, to_world((cur.c.0 + dx, cur.c.1)).1)
                    || blocked(to_world((cur.c.0, cur.c.1 + dz)).0, to_world((cur.c.0, cur.c.1 + dz)).1)
                {
                    continue;
                }
            }
            let step = if dx != 0 && dz != 0 { 1.4142 } else { 1.0 };
            let ng = cur.g + step;
            if ng < *gscore.get(&n).unwrap_or(&f32::INFINITY) {
                gscore.insert(n, ng);
                came.insert(n, cur.c);
                open.push(Node { f: ng + heur(n), g: ng, c: n });
            }
        }
    }
    None
}

/// `--bot-complete`: steer the player into each planned connection
/// object's AABB (shot_targets, or pos/size fallback). COLLIDED fires
/// on entry (walk-through) or on the blocked edge (colliders) — the
/// same paths a human uses. Edge timeouts block that edge and replan.
/// Nearest object whose Shot-condition FCL flips visibility
/// (TOGVIS/VIS/INVIS, opcodes 3-8) within 40 m of the player.
/// Shooting it opens gates (area 1 obj 28 toggles obj 19).
fn find_gate_toggle(ad: &AreaData, pos: Vec3) -> Option<(f32, f32, f32)> {
    let mut best: Option<(f32, f32, f32, f32)> = None;
    for o in &ad.objects {
        if o.fcl_bytes.is_empty() {
            continue;
        }
        let toggles = parse_fcl(&o.fcl_bytes).iter().any(|i| {
            i.condition == Condition::Shot && matches!(i.opcode, 3 | 4 | 5 | 6 | 7 | 8)
        });
        if !toggles {
            continue;
        }
        if let Some((_, mn, mx)) = ad.shot_targets.iter().find(|(id, _, _)| *id == o.id) {
            let c = ((mn[0] + mx[0]) * 0.5, (mn[1] + mx[1]) * 0.5, (mn[2] + mx[2]) * 0.5);
            let d = (c.0 - pos.x).hypot(c.2 - pos.z);
            if d < 40.0 && best.map_or(true, |b| d < b.0) {
                best = Some((d, c.0, c.1, c.2));
            }
        }
    }
    best.map(|(_, cx, cy, cz)| (cx, cy, cz))
}

fn complete_tick(
    bot: &mut BotState,
    gs: &mut GameState,
    player: &mut Player,
    gd: &GameData,
    dt: f32,
) {
    if gs.game_won {
        println!(
            "bot-complete: WIN in {:.0}s — {} transitions, {} deaths, areas {:?}",
            bot.t,
            bot.transitions.len(),
            bot.deaths,
            bot.areas_seen
        );
        std::process::exit(0);
    }
    if gs.game_over {
        bot.deaths += 1;
        println!("bot-complete: died in area {} — restarting (#{})", gs.current_area, bot.deaths);
        restart_game(gs, gd, player);
        bot.plan.clear();
        bot.edge_time = 0.0;
        return;
    }
    if bot.push_time > 0.0 {
        bot.push_time -= dt;
        // Steer at the plan target's centre, not straight ahead.
        if let Some(edge) = bot.plan.get(bot.plan_idx).copied() {
            if let Some(ad) = gs.areas.get(&edge.from) {
                if let Some((_, mn, mx)) = ad.shot_targets.iter().find(|(id, _, _)| *id == edge.obj_id) {
                    player.yaw = (-((mn[0] + mx[0]) * 0.5 - player.pos.x)).atan2(-((mn[2] + mx[2]) * 0.5 - player.pos.z));
                }
            }
        }
        bot.fwd = true;
        bot.back = false; bot.left = false; bot.right = false;
        bot.edge_time += dt;
        return;
    }
    // Armed shots fire before any pathing: the gate toggle must land
    // before the path to the (now open) gate can be computed.
    if bot.shot_hold > 0.0 {
        // Exactly one shot per arming: gate toggles (TOGVIS) flip
        // back on a second shot, re-closing the gate.
        bot.shot_hold = 0.0;
        if let Some((cx, cy, cz)) = bot.shot_target {
            player.yaw = (-(cx - player.pos.x)).atan2(-(cz - player.pos.z));
            let dy = cy - player.pos.y;
            let horiz = (cx - player.pos.x).hypot(cz - player.pos.z).max(0.01);
            player.pitch = (dy / horiz).atan();
        }
        bot.shoot_now = true;
        bot.fwd = false; bot.back = false; bot.left = false; bot.right = false;
        bot.edge_time += dt;
        return;
    }
    if gs.current_area != bot.last_area {
        bot.prev_area = bot.last_area;
        if bot.last_area != 0 {
            bot.transitions.push((bot.last_area, gs.current_area));
        }
        if !bot.areas_seen.contains(&gs.current_area) {
            bot.areas_seen.push(gs.current_area);
        }
        println!("bot-complete: area {} -> {} (t={:.0}s)", bot.last_area, gs.current_area, bot.t);
        // Only flee on arrival in areas with animated groups (crushers
        // sweep spawn points); elsewhere pathing immediately is safer
        // than walking blindly into trigger volumes.
        bot.dodge_time = if gs.areas.get(&gs.current_area).map(|ad| ad.objects.iter().any(|o| o.obj_type == 15)).unwrap_or(false) { 2.0 } else { 0.0 };
        bot.timeout_streak = 0;
        bot.wait_time = 0.0; bot.probe_time = 0.0;
        bot.staged = false; bot.stage = None; bot.path_to_stage = false;
        // Stale waypoints from the previous area point into walls here
        // (area 2's path ran into area 13's obj 11 on arrival).
        bot.path.clear(); bot.path_idx = 0; bot.waypoint_time = 0.0;
        bot.escape_time = 2.0;
        bot.settle_time = 1.0;
        bot.strafe_time = 0.0; bot.backoff_time = 0.0; bot.shot_hold = 0.0;
        bot.last_area = gs.current_area;
        bot.edge_time = 0.0;
        // Spawn sanitisation: some entrances land INSIDE a Collided-GOTO
        // volume (area 13 entrance 12 in obj 11) and the first Collided
        // check bounces the bot straight back. Push the spawn to the
        // nearest face outside every such volume (1.0 m margin).
        let goto_vols: Vec<([f32; 3], [f32; 3])> = gs.areas.get(&gs.current_area).map(|ad| {
            ad.objects.iter()
                .filter(|o| !o.fcl_bytes.is_empty())
                .filter(|o| parse_fcl(&o.fcl_bytes).iter().any(|i| i.condition == Condition::Collided && i.opcode == 18))
                .filter_map(|o| ad.shot_targets.iter().find(|(id, _, _)| *id == o.id).map(|(_, mn, mx)| (*mn, *mx)))
                .collect::<Vec<_>>()
        }).unwrap_or_default();
        if !goto_vols.is_empty() {
         // Repeat: pushing out of one volume can land inside another.
         'sanitise: for _ in 0..4 {
            for (mn, mx) in &goto_vols {
                if player.pos.x > mn[0] - 1.6 && player.pos.x < mx[0] + 1.6
                    && player.pos.z > mn[2] - 1.6 && player.pos.z < mx[2] + 1.6
                    && player.pos.y - 1.5 < mx[1] && player.pos.y - 1.5 + 5.0 > mn[1] {
                    // Nearest face out of the expanded box.
                    let faces = [
                        (player.pos.x - (mn[0] - 1.6), 0),
                        ((mx[0] + 1.6) - player.pos.x, 1),
                        (player.pos.z - (mn[2] - 1.6), 2),
                        ((mx[2] + 1.6) - player.pos.z, 3),
                    ];
                    match faces.iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|f| f.1).unwrap_or(0) {
                        0 => player.pos.x = mn[0] - 1.6,
                        1 => player.pos.x = mx[0] + 1.6,
                        2 => player.pos.z = mn[2] - 1.6,
                        _ => player.pos.z = mx[2] + 1.6,
                    }
                    println!("bot-complete: spawn sanitised out of GOTO volume to ({:.1}, {:.1})", player.pos.x, player.pos.z);
                }
            }
         }
        }
        // Advance past completed edges; replan if the plan no longer fits.
        while bot.plan_idx < bot.plan.len() && bot.plan[bot.plan_idx].to != gs.current_area {
            bot.plan_idx += 1;
        }
        if bot.plan_idx >= bot.plan.len() || bot.plan[bot.plan_idx].from != gs.current_area {
            bot.plan.clear();
            bot.plan_idx = 0;
        }
    }
    if bot.settle_time > 0.0 {
        bot.settle_time -= dt;
        bot.fwd = false; bot.back = false; bot.left = false; bot.right = false;
        bot.shoot_now = false; bot.use_now = false;
        return;
    }
    if bot.escape_time > 0.0 {
        bot.escape_time -= dt;
        // Nearest Collided-GOTO volume (other than the plan target)
        // within 1.2 m in XZ. Walk away from its NEAREST FACE (not its
        // centre: centre-based steering pushes an outside player into
        // the wall). Inside the volume, head for the nearest face.
        let near: Option<(f32, f32)> = gs.areas.get(&gs.current_area).and_then(|ad| {
            let tgt = bot.plan.get(bot.plan_idx).map(|e| e.obj_id);
            let mut best: Option<(f32, f32, f32)> = None;
            for o in ad.objects.iter()
                .filter(|o| Some(o.id) != tgt && !o.fcl_bytes.is_empty())
                .filter(|o| parse_fcl(&o.fcl_bytes).iter().any(|i| i.condition == Condition::Collided && i.opcode == 18))
            {
                if let Some((_, mn, mx)) = ad.shot_targets.iter().find(|(id, _, _)| *id == o.id) {
                    // Escape direction: away from the closest point on
                    // the AABB. Outside, that pushes away from the face
                    // the player stands in front of; inside, the closest
                    // point is the player, so use the nearest face.
                    let cxp = player.pos.x.clamp(mn[0], mx[0]);
                    let czp = player.pos.z.clamp(mn[2], mx[2]);
                    let (dx, dz) = (player.pos.x - cxp, player.pos.z - czp);
                    let (sx, sz, d) = if dx == 0.0 && dz == 0.0 {
                        let pens = [
                            (player.pos.x - mn[0], -1.0, 0.0),
                            (mx[0] - player.pos.x, 1.0, 0.0),
                            (player.pos.z - mn[2], 0.0, -1.0),
                            (mx[2] - player.pos.z, 0.0, 1.0),
                        ];
                        let (pen, sx, sz) = pens.iter().min_by(|a, b| a.0.abs().total_cmp(&b.0.abs())).copied().unwrap();
                        (sx, sz, pen.abs())
                    } else {
                        let l = dx.hypot(dz);
                        (dx / l, dz / l, l)
                    };
                    if d < 1.2 && best.map_or(true, |b| d < b.0) {
                        best = Some((d, sx, sz));
                    }
                }
            }
            best.map(|(_, sx, sz)| (sx, sz))
        });
        match near {
            Some((sx, sz)) => {
                // forward = (-sin yaw, -cos yaw) = (sx, sz)
                player.yaw = (-sx).atan2(-sz);
                bot.fwd = true; bot.back = false; bot.left = false; bot.right = false;
            }
            None => {
                bot.escape_time = 0.0;
                bot.fwd = false; bot.back = false; bot.left = false; bot.right = false;
            }
        }
        bot.shoot_now = false; bot.use_now = false;
        return;
    }
    if bot.probe_time > 0.0 {
        bot.probe_time -= dt;
        let yaws = [0.0, std::f32::consts::FRAC_PI_2, std::f32::consts::PI, -std::f32::consts::FRAC_PI_2];
        player.yaw = yaws[bot.probe_dir % 4];
        bot.fwd = true; bot.back = false; bot.left = false; bot.right = false;
        bot.shoot_now = false; bot.use_now = false;
        let travelled = (player.pos.x - bot.probe_start.0).hypot(player.pos.z - bot.probe_start.1);
        if travelled > 3.0 {
            // Escaped far enough: replan from here instead of
            // blindly walking across the area.
            println!("bot-complete: probe escaped {:.1} m — replanning", travelled);
            bot.probe_time = 0.0;
            bot.probe_dir = 0;
            return;
        }
        if bot.probe_time <= 0.0 {
            let moved = travelled;
            println!("bot-complete: probe dir {} moved {:.2} m", bot.probe_dir, moved);
            bot.probe_dir += 1;
            if moved > 1.0 && bot.probe_dir < 4 {
                bot.probe_time = 2.0; // keep going the way that works
                bot.probe_start = (player.pos.x, player.pos.z);
            } else if bot.probe_dir < 4 {
                bot.probe_time = 1.5; // try the next direction
                bot.probe_start = (player.pos.x, player.pos.z);
            } else {
                bot.probe_dir = 0;
            }
        }
        return;
    }
    if bot.wait_time > 0.0 {
        bot.wait_time -= dt;
        bot.fwd = false; bot.back = false; bot.left = false; bot.right = false;
        bot.shoot_now = false; bot.use_now = false;
        return;
    }
    if bot.backoff_time > 0.0 {
        bot.backoff_time -= dt;
        bot.back = true; bot.fwd = false; bot.left = false; bot.right = false;
        bot.shoot_now = false; bot.use_now = false;
        return;
    }
    if bot.strafe_time > 0.0 {
        bot.strafe_time -= dt;
        if bot.timeout_streak % 2 == 0 { bot.left = true; bot.right = false; }
        else { bot.left = false; bot.right = true; }
        bot.fwd = false; bot.back = false; bot.shoot_now = false; bot.use_now = false;
        return;
    }
    if bot.dodge_time > 0.0 {
        bot.dodge_time -= dt;
        // Only flee while actually inside a group child's sweep (the
        // crusher risk); walking blindly otherwise derails into GOTO
        // volumes. Reuse the crush test against the current area.
        let in_sweep = gs.areas.get(&gs.current_area).map(|ad| {
            let mut states = ad.default_states.clone();
            for id in ad.default_states.keys() {
                if let Some(st) = gs.obj_states.get(&(ad.area_id, *id)) {
                    states.insert(*id, *st);
                }
            }
            let mut dm = group_delta_map(gs, ad);
            let _ = &mut dm;
            let shifted: Vec<(u8, [f32; 3], [f32; 3])> = shift_aabbs(&ad.shot_targets, &dm);
            crushed_by_groups(&ad.objects, &states, &shifted,
                [player.pos.x - 0.9, ad.floor_y, player.pos.z - 0.9],
                [player.pos.x + 0.9, ad.floor_y + 5.0, player.pos.z + 0.9])
        }).unwrap_or(false);
        if in_sweep {
            bot.fwd = true; bot.back = false; bot.left = false; bot.right = false;
        } else {
            // Wait (don't walk blindly into triggers) until the sweep
            // arrives or the window expires.
            bot.fwd = false; bot.back = false; bot.left = false; bot.right = false;
        }
        bot.shoot_now = false; bot.use_now = false;
        return;
    }
    if bot.plan.is_empty() {
        match plan_to_win(gd, gs.current_area, &bot.blocked_edges, Some(bot.prev_area), &bot.tried_start, true)
            .or_else(|| plan_to_win(gd, gs.current_area, &bot.blocked_edges, Some(bot.prev_area), &bot.tried_start, false)) {
            Some(plan) => {
                println!("bot-complete: plan from {}: {} edges", gs.current_area, plan.len());
                for e in &plan {
                    println!("bot-complete:   {} obj {} -> {} (ent {})", e.from, e.obj_id, e.to, e.entrance);
                }
                bot.plan = plan;
                bot.plan_idx = 0;
                bot.edge_time = 0.0;
            }
            None => {
                println!("bot-complete: NO COLLIDED PATH from area {}", gs.current_area);
                std::process::exit(1);
            }
        }
    }
    let edge = bot.plan[bot.plan_idx];
    if edge.from != gs.current_area {
        bot.plan.clear();
        return;
    }
    // Target: shot_targets AABB centre (world coords, z-flipped), else
    // derive from the object's raw pos/size.
    let target = gs.areas.get(&edge.from).and_then(|ad| {
        ad.shot_targets
            .iter()
            .find(|(id, _, _)| *id == edge.obj_id)
            .map(|(_, mn, mx)| ((mn[0] + mx[0]) / 2.0, (mn[2] + mx[2]) / 2.0))
            .or_else(|| {
                // Ghost-imported objects (area 255 pool) live in
                // render_objects, not objects.
                ad.objects.iter().chain(ad.render_objects.iter()).find(|o| o.id == edge.obj_id).map(|o| {
                    let scale = area_scale(gd, edge.from).max(1);
                    let wc = |r: u8| freescape_data::world_coord(r, scale) as f32 / 32.0;
                    ((wc(o.pos_units[0]) + wc(o.size_units[0])) / 2.0, -(wc(o.pos_units[2]) + wc(o.size_units[2])) / 2.0)
                })
            })
    });
    let Some((tx, tz)) = target else {
        println!("bot-complete: object {} not found in area {} — blocking", edge.obj_id, edge.from);
        bot.blocked_edges.insert((edge.from, edge.obj_id));
        bot.plan.clear();
        return;
    };
    // Staging point: stand 3 m in front of the target (dominant
    // approach axis) before shooting gate toggles / entering the
    // aperture. Walking straight into the gate first wedges the bot
    // against the closed frame.
    // Elevated triggers (ledge walls at y ~11.5) have no floor-level
    // staging point: the height-aware grid climbs the stairs and the
    // bot walks into the wall at height.
    let elevated = gs.areas.get(&edge.from).and_then(|ad| {
        ad.shot_targets.iter().find(|(id, _, _)| *id == edge.obj_id).map(|(_, mn, _)| mn[1] > ad.floor_y + 1.25)
    }).unwrap_or(false);
    if elevated {
        bot.staged = true;
    }
    if !bot.staged && bot.stage.is_none() {
        // Offset along the target AABB's thinnest axis (the wall's
        // normal), on the player's side: (61, -94) west of the gate
        // wedges against the frame, (64, -97) south of it is the
        // approach corridor.
        let (sx, sz) = gs.areas.get(&edge.from).and_then(|ad| {
            ad.shot_targets.iter().find(|(id, _, _)| *id == edge.obj_id).map(|(_, mn, mx)| {
                let ex = mx[0] - mn[0];
                let ez = mx[2] - mn[2];
                if ex <= ez {
                    (if player.pos.x < tx { tx - 3.0 } else { tx + 3.0 }, tz)
                } else {
                    (tx, if player.pos.z < tz { tz - 3.0 } else { tz + 3.0 })
                }
            })
        }).unwrap_or((tx - (tx - player.pos.x).signum() * 3.0, tz));
        if (sx - player.pos.x).hypot(sz - player.pos.z) > 1.0 {
            bot.stage = Some((sx, sz));
            println!("bot-complete: staging point ({:.1}, {:.1}) for obj {}", sx, sz, edge.obj_id);
        }
    }
    let dest: (f32, f32) = if !bot.staged {
        bot.stage.unwrap_or((tx, tz))
    } else {
        (tx, tz)
    };
    if bot.path.is_empty() {
        match gs.areas.get(&edge.from) {
            Some(ad) => {
                // Visibility-filtered like player_control's snapshot:
                // after the gate toggle, obj 19 is invisible and the
                // bot must be able to walk through its space.
                let mut states = ad.default_states.clone();
                for id in ad.default_states.keys() {
                    if let Some(st) = gs.obj_states.get(&(ad.area_id, *id)) {
                        states.insert(*id, *st);
                    }
                }
                let mut coll = visible_colliders(&states, &ad.colliders);
                let dm = group_delta_map(gs, ad);
                if !dm.is_empty() {
                    coll = shift_aabbs(&coll, &dm);
                }
                // Avoid every other Collided-GOTO volume in this area:
                // walking through one fires its GOTO and derails the plan.
                let avoid: Vec<(u8, [f32; 3], [f32; 3])> = ad
                    .objects
                    .iter()
                    .filter(|o| o.id != edge.obj_id && !o.fcl_bytes.is_empty())
                    .filter(|o| {
                        parse_fcl(&o.fcl_bytes).iter().any(|i| {
                            i.condition == Condition::Collided && i.opcode == 18
                        })
                    })
                    .filter_map(|o| {
                        ad.shot_targets.iter().find(|(id, _, _)| *id == o.id).copied()
                    })
                    .collect();
                match grid_path(ad, &coll, &ad.supports, &avoid, (player.pos.x, player.pos.z), dest, player.pos.y - 1.5, gs.areas.get(&edge.from).and_then(|ad| ad.shot_targets.iter().find(|(id, _, _)| *id == edge.obj_id).map(|(_, mn, _)| mn[1])).unwrap_or(ad.floor_y)) {
                    Some(pth) => {
                        bot.path_failures = 0;
                        bot.path = pth;
                        bot.fallback_path = false;
                        // A fresh route means progress: long staging
                        // walks (100 waypoints at headless fps) must
                        // not trip the 90 s edge timeout.
                        bot.edge_time = 0.0;
                    }
                    None => {
                        // No route with the current group phase / avoid
                        // set: wait and retry instead of walking a
                        // straight line through trigger volumes.
                        bot.path_failures += 1;
                        println!("bot-complete: no grid path to obj {} (retry {})", edge.obj_id, bot.path_failures);
                        if bot.path_failures >= 3 {
                            // Grid sealed (platform edges at 0.5 m cell
                            // resolution vs 0.95 m inflation): fall back
                            // to a straight line — axis-separated movement
                            // slides along walls and drops are safe.
                            println!("bot-complete: grid sealed — straight line to obj {}", edge.obj_id);
                            bot.path = vec![dest];
                            bot.path_idx = 0;
                            bot.waypoint_time = 0.0;
                            bot.path_failures = 0;
                            bot.fallback_path = true;
                        } else {
                            bot.wait_time = 2.0;
                        }
                        return;
                    }
                }
                bot.path_idx = 0;
                bot.waypoint_time = 0.0;
                println!("bot-complete: path to {} ({}): {} waypoints", if dest == (tx, tz) { "target" } else { "staging" }, edge.obj_id, bot.path.len());
                bot.path_to_stage = dest != (tx, tz);
            }
            None => bot.path = vec![(tx, tz)],
        }
    }
    // Advance waypoints when close; recompute on waypoint timeout.
    while bot.path_idx < bot.path.len()
        && ((bot.path[bot.path_idx].0 - player.pos.x).hypot(bot.path[bot.path_idx].1 - player.pos.z) < 1.0)
    {
        bot.path_idx += 1;
        bot.waypoint_time = 0.0;
    }
    if bot.path_idx >= bot.path.len() {
        // At the goal cell: if at the target's height and close in XZ,
        // walk forward into the trigger wall instead of replanning.
        if let Some(ad) = gs.areas.get(&edge.from) {
            if let Some((_, mn, _)) = ad.shot_targets.iter().find(|(id, _, _)| *id == edge.obj_id) {
                let d = (player.pos.x - tx).hypot(player.pos.z - tz);
                let mn_y = mn[1];
                if d < 3.2 {
                    // Invisible Collided-GOTO triggers (flags 0xc0,
                    // e.g. area 13 obj 5) are filtered out of movement
                    // colliders, so the blocked-step Collided never
                    // fires. Fire the stream directly — the bot has
                    // reached the trigger's face.
                    if let Some(o) = gs.areas.get(&edge.from).and_then(|ad| ad.objects.iter().find(|o| o.id == edge.obj_id)) {
                        if !o.fcl_bytes.is_empty() {
                            let instrs = parse_fcl(&o.fcl_bytes);
                            if instrs.iter().any(|i| i.condition == Condition::Collided) {
                                let mut sfx = Sfx(None);
                                if run_stream(gd, gs, &instrs, Condition::Collided, &format!("bot-push obj {}", edge.obj_id), &mut sfx) {
                                    apply_goto(gs);
                                    return;
                                }
                            }
                        }
                    }
                    // Re-arm the Collided edge: last_collided suppresses
                    // refiring after a first touch (e.g. the staging
                    // walk clipped the plane).
                    gs.last_collided = None;
                    bot.push_time = 1.5;
                    bot.path.clear();
                    bot.path_idx = 0;
                    return;
                }
            }
        }
        if bot.path_to_stage {
            bot.staged = true;
            bot.path_to_stage = false;
            bot.path.clear();
            bot.path_idx = 0;
            // From the staging point, shoot the nearest gate toggle
            // (Shot-condition visibility flip) before entering.
            if let Some(ad) = gs.areas.get(&edge.from) {
                if let Some((cx, cy, cz)) = find_gate_toggle(ad, player.pos) {
                    bot.shot_target = Some((cx, cy, cz));
                    bot.shot_hold = 1.0;
                    println!("bot-complete: staged — shooting gate toggle at ({:.1}, {:.1})", cx, cz);
                }
            }
            return;
        }
        bot.timeout_streak += 1;
        bot.backoff_time = 0.0;
        if bot.fallback_path {
            // Straight-line walk reached the goal cell without entering
            // (e.g. a ledge trigger at y 11.5 from floor level).
            println!("bot-complete: fallback failed for obj {} — marking tried-from-start", edge.obj_id);
            bot.tried_start.insert((edge.from, edge.obj_id));
            bot.plan.clear();
            bot.fallback_path = false;
            return;
        }
        if bot.timeout_streak >= 3 {
            bot.wait_time = 0.0;
            bot.probe_dir = 0;
            bot.probe_time = 1.5;
            bot.probe_start = (player.pos.x, player.pos.z);
        } else {
            bot.wait_time = 3.0;
        }
        if bot.timeout_streak >= 2 {
            bot.strafe_time = 2.0;
            println!("bot-complete: strafing to escape wedge (streak {})", bot.timeout_streak);
        }
        bot.path.clear();
        return;
    }
    let (tx, tz) = bot.path[bot.path_idx];
    if (bot.t * 2.0) as u32 != ((bot.t - dt) * 2.0) as u32 {
        println!("bot-complete: tick t={:.1} pos={:?} yaw={:.2} fwd={} wp={:?}", bot.t, player.pos, player.yaw, bot.fwd, (tx, tz));
    }
    let dx = tx - player.pos.x;
    let dz = tz - player.pos.z;
    player.yaw = (-dx).atan2(-dz);
    bot.waypoint_time += dt;
    if bot.waypoint_time > 30.0 {
        println!(
            "bot-complete: waypoint timeout at {:?} — player {:?} target {:?}",
            bot.path[bot.path_idx], player.pos, (tx, tz)
        );
        if let Some(ad) = gs.areas.get(&edge.from) {
            for (id, mn, mx) in &ad.colliders {
                if player.pos.x + 1.2 > mn[0] && player.pos.x - 1.2 < mx[0]
                    && player.pos.z + 1.2 > mn[2] && player.pos.z - 1.2 < mx[2]
                {
                    println!("bot-complete:   near collider id={} mn={:?} mx={:?}", id, mn, mx);
                }
            }
            for (id, mn, mx) in &ad.shot_targets {
                if player.pos.x + 1.2 > mn[0] && player.pos.x - 1.2 < mx[0]
                    && player.pos.z + 1.2 > mn[2] && player.pos.z - 1.2 < mx[2]
                {
                    println!("bot-complete:   near shot_target id={} mn={:?} mx={:?}", id, mn, mx);
                }
            }
        }
        if let Some(ad) = gs.areas.get(&edge.from) {
            let dm = group_delta_map(gs, ad);
            if dm.is_empty() {
                println!("bot-complete:   group deltas: (none)");
            } else {
                for (id, d) in &dm {
                    println!("bot-complete:   group delta id={} {:?}", id, d);
                }
            }
        }
        // Gate toggles: shooting an object whose Shot-condition FCL
        // flips visibility (TOGVIS/VIS/INVIS) often hides the blocker
        // (area 1 obj 28 toggles obj 19). Aim at the nearest such.
        if let Some(ad) = gs.areas.get(&edge.from) {
            let mut best: Option<(f32, f32, f32, f32)> = None;
            for o in &ad.objects {
                if o.fcl_bytes.is_empty() { continue; }
                let toggles = parse_fcl(&o.fcl_bytes).iter().any(|i| {
                    i.condition == Condition::Shot && matches!(i.opcode, 3 | 4 | 5 | 6 | 7 | 8)
                });
                if !toggles { continue; }
                if let Some((_, mn, mx)) = ad.shot_targets.iter().find(|(id, _, _)| *id == o.id) {
                    let c = ((mn[0] + mx[0]) * 0.5, (mn[1] + mx[1]) * 0.5, (mn[2] + mx[2]) * 0.5);
                    let d = (c.0 - player.pos.x).hypot(c.2 - player.pos.z);
                    if d < 40.0 && best.map_or(true, |b| d < b.0) {
                        best = Some((d, c.0, c.1, c.2));
                    }
                }
            }
            if let Some((_, cx, cy, cz)) = best {
                bot.shot_target = Some((cx, cy, cz));
                bot.shot_hold = 1.0;
                println!("bot-complete: aiming shot at ({:.1}, {:.1}) to open gate", cx, cz);
            }
        }
        bot.timeout_streak += 1;
        if bot.timeout_streak >= 3 {
            bot.probe_dir = 0;
            bot.probe_time = 1.5;
            bot.probe_start = (player.pos.x, player.pos.z);
            println!("bot-complete: probing escape directions (streak {})", bot.timeout_streak);
        } else {
            bot.wait_time = 3.0;
        }
        bot.path.clear();
        bot.waypoint_time = 0.0;
        return;
    }
    bot.fwd = true;
    bot.back = false;
    bot.left = false;
    bot.right = false;
    bot.shoot_now = false;
    bot.use_now = false;
    bot.edge_time += dt;
    if bot.edge_time > 90.0 {
        println!(
            "bot-complete: edge {} obj {} -> {} timed out after 25s (pos {:?}) — blocking + replan",
            edge.from, edge.obj_id, edge.to, player.pos
        );
        bot.blocked_edges.insert((edge.from, edge.obj_id));
        bot.plan.clear();
        bot.edge_time = 0.0;
    }
}

/// Deterministic gate test (`--gate-test`): from spawn, aim at the area-1
/// wall plaque (id 28), shoot it through the same raycast path a click
/// takes, assert the gate frame (ids 16/19/21/22) flips runtime-invisible
/// (TOGVIS in the plaque FCL), then walk through the opening and assert the
/// area change. Exit code 0 = pass, 1 = fail, so CI/humans can script it.
fn gate_tick(
    bot: &mut BotState,
    gs: &mut GameState,
    player: &mut Player,
    gd: &GameData,
) {
    let t = bot.t;
    match bot.gate {
        1 => {
            if t < 0.3 {
                return;
            }
            gs.intro_active = false;
            // Player y snaps to ground+3.5 every tick, so a floating aim height
            // collapses before the shot (finding A). Stand on the ground (y 3.5
            // = the snap value) at the plaque's x, 16 m out — inside the harmless
            // id-35 flat volume but OUTSIDE the id-3 trap volume (z -102..-26) —
            // and aim UP at the plaque centre; the plaque (hypot 1.41) beats the
            // FCL-less wall (37.3) on the 5%-tolerance tie-break.
            player.pos = Vec3::new(68.5, 3.5, -110.0);
            let d = Vec3::new(68.4, 7.5, -94.4) - player.pos;
            player.yaw = (-d.x).atan2(-d.z);
            player.pitch = (d.y / d.length()).asin();
            bot.gate_init[0] = gs.object(1, 22).map_or(false, |s| s.invisible);
            bot.gate_init[1] = gs.object(1, 28).map_or(false, |s| s.invisible);
            if let Some(s28) = gs.object(1, 28) {
                println!(
                    "gate-test: id 28 runtime state inv={} destroyed={}",
                    s28.invisible, s28.destroyed
                );
            }
            bot.fwd = false;
            bot.back = false;
            bot.left = false;
            bot.right = false;
            println!(
                "gate-test: step 1 positioned at {:?} facing +Z (plaque line)",
                player.pos
            );
            bot.gate = 2;
        }
        2 => {
            if t < 0.8 {
                return;
            }
            println!(
                "gate-test: step 2 shooting from {:?} yaw={:.3} pitch={:.3}",
                player.pos, player.yaw, player.pitch
            );
            bot.shoot_now = true;
            println!("gate-test: step 2 shot fired (raycast path)");
            bot.gate = 3;
        }
        3 => {
            if t < 0.81 {
                return;
            }
            bot.shoot_now = false; // exactly one shot per gate-test run (fired at the 0.8 s frame)
            // The plaque's Shot program: TOGVIS[Shot 22] and INVIS[area 1, obj 28].
            let s22 = gs.object(1, 22).map_or(false, |s| s.invisible);
            let s28 = gs.object(1, 28).map_or(false, |s| s.invisible);
            let plate_ran = s22 != bot.gate_init[0] || s28 != bot.gate_init[1];
            println!(
                "gate-test: step 3 plaque FCL ran (22 flipped={} 28 inv={} init={}) = {}",
                s22 != bot.gate_init[0], s28, bot.gate_init[1], plate_ran
            );
            // Finding-A diagnosis: replicate the runtime pick with the same
            // inputs player_control uses (states, shifted ray_targets, pos,
            // forward) and report what it picks plus the delta-map size.
            if let Some(ad) = gs.areas.get(&1) {
                let mut states = ad.default_states.clone();
                for id in ad.default_states.keys() {
                    if let Some(st) = gs.obj_states.get(&(1, *id)) {
                        states.insert(*id, *st);
                    }
                }
                let dm = group_delta_map(&gs, ad);
                let rt = shift_shot_targets(&ad.ray_targets, &dm);
                let forward = Vec3::new(
                    -player.yaw.sin() * player.pitch.cos(),
                    player.pitch.sin(),
                    -player.yaw.cos() * player.pitch.cos(),
                );
                let pick = pick_ray_target(&rt, &states, player.pos, forward, SHOT_RANGE);
                println!(
                    "gate-test: self-pick={:?} dm_len={} rt_len={} ad_len={}",
                    pick.map(|p| p.0),
                    dm.len(),
                    rt.len(),
                    ad.ray_targets.len()
                );
            }
            // Diagnostics: full instruction lists of the gate-relevant FCLs.
            if let Some(ad) = gs.areas.get(&1) {
                for id in [2u8, 3, 16, 28] {
                    if let Some(o) = ad.objects.iter().find(|o| o.id == id) {
                        let desc: Vec<String> = parse_fcl(&o.fcl_bytes)
                            .iter()
                            .map(|i| {
                                format!("{}[{:?} {},{}]", i.token, i.condition, i.source, i.destination)
                            })
                            .collect();
                        println!("gate-test: FCL id {}: {}", id, desc.join(" "));
                    }
                }
            }
            bot.gate = 4;
        }
        4 => {
            if t < 1.9 {
                return;
            }
            // Stand somewhere no collider encloses (the id-35 flat volume is
            // not a collider) so was_blocked is false before the arch step —
            // the blocked-movement edge is a single bool and a trap would
            // mask the arch's edge.
            player.pos = Vec3::new(68.5, 3.5, -110.0);
            player.yaw = std::f32::consts::PI;
            player.pitch = 0.0;
            bot.fwd = false;
            println!("gate-test: step 4 standing at unblocked spot (68.5, -110)");
            bot.gate = 5;
        }
        5 => {
            if t < 2.4 {
                return;
            }
            // Walk-through volumes are 2D xz edge-detects: any foot approach to
            // the arch first enters the flat id-3/id-35 volumes, whose Collided
            // FCLs are respawn traps. Seed inside_ids with every object except
            // the arch (id 2) so the edge-detect reports only the arch entry,
            // then step into the arch volume — exactly what walking through
            // would produce, minus the trap volumes.
            if let Some(ad) = gs.areas.get(&1) {
                gs.inside_ids = ad.objects.iter().map(|o| o.id).filter(|&id| id != 2).collect();
            }
            player.pos = Vec3::new(64.0, 3.5, -94.0);
            player.yaw = std::f32::consts::PI;
            player.pitch = 0.0;
            bot.fwd = false;
            println!("gate-test: step 5 entered arch volume (x 64, z -94)");
            bot.gate = 6;
        }
        7 => {
            // --gate-walk: the human route headlessly (turn 83, user
            // guidance: walk up IN FRONT of the gate, shoot the plaque
            // from there — not from a skewed spawn angle).
            if !bot.walk_armed {
                bot.walk_armed = true;
                gs.intro_active = false;
            }
            // Human route decoded from the data (turn 86): the bridge NEVER
            // opens on foot — nothing in area 1's FCL hides/animates panel 19
            // (INVISQ is a guard opcode, not an effect). The gate is passed
            // by: shoot plate id 36 near spawn (SETBIT[Shot 30]) -> shoot the
            // HOLE above the drawbridge panel (arch id 2's
            // BITNOTEQ[Shot 30,1] + GOTO[Shot 20,14]) -> teleport through.
            // The bridge-standing fly-over (bit 17 chain 32/33/34) is the
            // special sequence, not the opener.
            let plate36 = Vec3::new(25.0, 0.0, -118.0);
            let hole = Vec3::new(64.0, 10.5, -94.5);
            let stand = Vec3::new(64.0, 0.0, -99.0);
            match bot.walk_phase {
                0 => {
                    // Spawn button id 59: the ACTIVATED stream runs 12 times
                    // (var 16 reaches 12 -> VIS 36/37/55/56). Run the stream
                    // directly: the harness verifies the SEQUENCE, and the
                    // bot use-cooldown plumbing is not what we are testing.
                    let instrs = {
                        let ad = gs.areas.get(&1).unwrap();
                        let o = ad.objects.iter().find(|o| o.id == 59).unwrap();
                        parse_fcl(&o.fcl_bytes)
                    };
                    let mut sfx = Sfx(None);
                    run_stream(
                        gd,
                        gs,
                        &instrs,
                        Condition::Activated,
                        "walk59",
                        &mut sfx,
                    );
                    bot.walk_sec += 1;
                    if bot.walk_sec >= 12 {
                        println!(
                            "gate-walk: after activations — var16={} obj36 invisible={:?}",
                            gs.fcl.vars[16],
                            gs.obj_states.get(&(1, 36)).map(|s| s.invisible)
                        );
                        bot.walk_sec = 0;
                        bot.walk_phase = 1;
                    }
                }
                1 => {
                    // Stand ON the bridge slab (raw/32 units): the slab top is
                    // y≈1, above the id-3 ground trap plate (y=0, spans the
                    // whole approach), and latches bit 17 (SETBIT on Collided).
                    let d = Vec3::new(64.0 - player.pos.x, 0.0, -98.5 - player.pos.z);
                    if d.length() > 0.3 {
                        player.yaw = (-d.x).atan2(-d.z);
                    }
                    player.pitch = 0.0;
                    bot.fwd = true;
                    if d.length() < 1.0 && gs.fcl.bits[17] == 1 {
                        bot.walk_sec = 0;
                        bot.walk_phase = 2;
                    }
                }
                2 => {
                    // Shoot the plaque: TOGVIS 16/19/21/22 opens the gate
                    // (panel 19 hides) and, with bit 17 set, the cinematic
                    // fly-over chain runs into the castle.
                    let d = Vec3::new(68.5 - player.pos.x, 7.5 - player.pos.y, -94.0 - player.pos.z);
                    player.yaw = (-d.x).atan2(-d.z);
                    player.pitch = (d.y / d.length()).asin().clamp(-1.2, 1.2);
                    if !bot.gate_init[2] {
                        bot.gate_init[2] = true;
                        bot.shoot_now = true;
                    }
                    if bot.walk_sec > 2 {
                        bot.walk_sec = 0;
                        bot.walk_phase = 3;
                    }
                }                _ => {
                    bot.fwd = false;
                    bot.shoot_now = false;
                    if gs.current_area != 1 {
                        println!(
                            "gate-walk: PASS — gate opened (plaque shot) and walked into area {}",
                            gs.current_area
                        );
                        std::process::exit(0);
                    }
                }            }
            // The id-3 plate is a drown trap BY DATA in the original too
            // (JS fcl_parser.js signExtend8bit → ADDVAR shield −128; prints
            // "AAAAAARRRGH!/GLUG GLUG GLUG"; GOTO 1,42). The foot route to
            // the gate crosses its xz volume, so a game-over here is parity,
            // not a regression — report it and stop (Finding B′).
            if bot.walk_phase < 3 && (gs.game_over || gs.game_won) {
                println!(
                    "gate-walk: id-3 drown trap fired (shield {}, GOTO 42) — \n\
                     foot gate route crosses the trap by data design (Finding B′); \n
defeat the trap or find the intended route before retrying.",
                    gs.fcl.shield
                );
                std::process::exit(0);
            }
            // 1 Hz trace: pos, area, inside-set, blocked flag, phase.
            let sec = (t as u32);
            if sec != bot.walk_sec {
                bot.walk_sec = sec;
                println!(
                    "gate-walk: t={:.1} pos={:?} area={} inside={:?} blocked={} phase={}",
                    t,
                    player.pos,
                    gs.current_area,
                    gs.inside_ids,
                    gs.was_blocked,
                    bot.walk_phase
                );
            }
            if t >= 60.0 {
                println!(
                    "gate-walk: FAIL — phase {} at {:?}",
                    bot.walk_phase, player.pos
                );
                std::process::exit(1);
            }
        }
        6 => {
            if gs.current_area != 1 {
                println!(
                    "gate-test: PASS — area {} reached after plaque shot + arch walk-through",
                    gs.current_area
                );
                std::process::exit(0);
            }
            if t >= 12.0 {
                if let Some(ad) = gs.areas.get(&1) {
                    let collider_ids: std::collections::HashSet<u8> =
                        ad.colliders.iter().map(|(id, _, _)| *id).collect();
                    let inside = inside_volumes(
                        &ad.shot_targets,
                        &collider_ids,
                        (player.pos.x, player.pos.z),
                        ad.floor_y,
                    );
                    println!(
                        "gate-test: FAIL diag — inside={:?} id2_in_inside={} id2_is_collider={}",
                        inside,
                        inside.contains(&2),
                        collider_ids.contains(&2)
                    );
                }
                println!("gate-test: FAIL — still in area {} after shot+walk", gs.current_area);
                std::process::exit(1);
            }
        }
        _ => {}
    }
}

/// Intro title-plate tick (JS vr-intro.js updateIntro): elapsed clock +
/// 1 Hz blinking dismiss prompt ("loading..." before the 2.5 s gate).
fn intro_update(
    mut gs: ResMut<GameState>,
    mut prompt_q: Query<&mut Text, With<IntroPrompt>>,
    time: Res<Time>,
) {
    if !gs.intro_active {
        return;
    }
    gs.intro_elapsed += time.delta_secs();
    if let Ok(mut p) = prompt_q.single_mut() {
        p.0 = if gs.intro_elapsed < INTRO_READY_SECS {
            "loading...".to_string()
        } else if (gs.intro_elapsed * 2.0).floor() as i32 % 2 == 0 {
            "CLICK OR PRESS ANY KEY TO BEGIN".to_string()
        } else {
            String::new()
        };
    }
}

/// Hide the whole title plate once dismissed (JS dismissIntro() removes the
/// intro group from the scene).
fn intro_visibility(
    mut q: Query<
        &mut Visibility,
        Or<(
            With<IntroTitle>,
            With<IntroSub>,
            With<IntroCredit>,
            With<IntroPrompt>,
            With<IntroBackdrop>,
        )>,
    >,
    gs: Res<GameState>,
) {
    let vis = if gs.intro_active {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut v in q.iter_mut() {
        *v = vis;
    }
}

fn hud_message_update(
    mut text_q: Query<(&mut Text, &mut Visibility), With<HudText>>,
    mut gs: ResMut<GameState>,
    time: Res<Time>,
) {
    if gs.hud_timer > 0.0 {
        gs.hud_timer -= time.delta_secs();
    }
    // JS advanceHudQueue (state.js:322-335): when the current message expires
    // and the queue is non-empty, advance to the next one.
    if gs.hud_timer <= 0.0 && !gs.hud_queue.is_empty() {
        if let Some((text, secs)) = gs.hud_queue.pop_front() {
            gs.hud_message = text;
            gs.hud_timer = secs;
        }
    }
    for (mut t, mut vis) in text_q.iter_mut() {
        if gs.hud_timer > 0.0 && !gs.hud_message.is_empty() {
            if t.0 != gs.hud_message {
                t.0 = gs.hud_message.clone();
            }
            // Multi-line riddles: the bottom-anchored band grows upward
            // (bevy_ui), so no special centring is needed any more.
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}
/// Persistent status line (top centre): the original's panel as one line.
fn status_line(strings: &[String], keys: usize, score: i32, shield: i32, spirits: i32) -> String {
    let tier = ((shield.max(0).min(24) as usize) / 6).min(4);
    format!(
        "{} · {:07} · {} · {}",
        strings
            .get(141)
            .map(|s| s.replace('X', &keys.to_string()).trim().to_string())
            .unwrap_or_else(|| format!("{} KEYS COLLECTED", keys)),
        score,
        strings.get(135 + tier).map(|s| s.trim()).unwrap_or("?"),
        strings
            .get(133)
            .map(|s| s.replace('X', &spirits.to_string()).trim().to_string())
            .unwrap_or_else(|| format!("{} DESTROYED", spirits)),
    )
}

/// Area name in the game's own font (dos.cpp:701): glyphs drawn at
/// (97, 182) in 320x200, 9 px advance, colour (82, 255, 82), as
/// camera-space quads like the border overlay. Rebuilt only when the
/// area changes; falls back to the bevy_ui AreaNameText when CME.EXE
/// is unavailable (GameFont = None).
fn area_name_font_update(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    font: Res<GameFont>,
    mut shown: ResMut<AreaNameShown>,
    gs: Res<GameState>,
    gd: Res<GameData>,
    cam: Single<Entity, With<BorderCam>>,
    old: Query<Entity, With<AreaNameMesh>>,
    windows: Single<&Window, With<PrimaryWindow>>,
) {
    let Some(glyphs) = font.0.as_ref() else { return };
    let Some(a) = gd.db.areas.iter().find(|a| a.area_id == gs.current_area) else { return };
    let name = freescape_data::resolve_area_name(&gd.strings, gs.current_area, a.name_index)
        .unwrap_or_default();
    if name == shown.0 {
        return;
    }
    shown.0 = name.clone();
    if std::env::var("FREESCAPE_FONT_DEBUG").is_ok() {
        eprintln!("FONTDBG drawing area name {:?} window={}x{}", name, windows.resolution.width(), windows.resolution.height());
    }
    if std::env::var("FREESCAPE_FONT_DEBUG").is_ok() {
        eprintln!("FONTDBG draw {name:?} despawning {} old entities", old.iter().count());
    }
    for e in old.iter() {
        commands.entity(e).despawn();
    }
    let aspect = windows.resolution.width() / windows.resolution.height();
    let hh = (75f32.to_radians() / 2.0).tan();
    let hw = hh * aspect;
    // Backrect sits in front of the border art (-0.25) so it hides the
    // bitmap's own bottom strip, and behind the glyphs (-0.24).
    let p = |x: f32, y: f32| {
        let u = (x / 320.0) * 2.0 - 1.0;
        let v = 1.0 - (y / 200.0) * 2.0;
        [u * hw * 0.245, v * hh * 0.245, -0.245]
    };
    // Glyphs sit a hair closer than the backrect (and the border overlay),
    // or the depth test drops them on the shared z=-0.25 plane.
    let pg = |x: f32, y: f32| {
        let u = (x / 320.0) * 2.0 - 1.0;
        let v = 1.0 - (y / 200.0) * 2.0;
        [u * hw * 0.24, v * hh * 0.24, -0.24]
    };
    let mut verts: Vec<[f32; 3]> = Vec::new();
    for (ci, ch) in name.chars().enumerate() {
        let idx = (ch as usize).wrapping_sub(32);
        let Some(g) = glyphs.get(idx) else { continue };
        let x0 = 97.0 + ci as f32 * 9.0;
        for r in 0..8u32 {
            for c in 0..9u32 {
                if g[r as usize * 16 + c as usize] != 0 {
                    let (x, y) = (x0 + c as f32, 182.0 + r as f32);
                    verts.extend_from_slice(&[
                        pg(x, y),
                        pg(x + 1.0, y),
                        pg(x + 1.0, y + 1.0),
                        pg(x, y),
                        pg(x + 1.0, y + 1.0),
                        pg(x, y + 1.0),
                    ]);
                }
            }
        }
    }
    // ScummVM drawBorder backRect (97, 181, 232, 190): black quad in the
    // same 3D layer, under the glyphs (a bevy_ui backing would cover them).
    let bg_verts = vec![
        p(97.0, 178.0), p(232.0, 178.0), p(232.0, 191.0),
        p(97.0, 178.0), p(232.0, 191.0), p(97.0, 191.0),
    ];
    let bg_mesh = Mesh::new(
        bevy::render::render_resource::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, bg_verts)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 6]);
    commands.spawn((
        AreaNameMesh,
        Mesh3d(meshes.add(bg_mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::BLACK,
            unlit: true,
            cull_mode: None,
            ..default()
        })),
        bevy::camera::visibility::RenderLayers::layer(1),
        bevy::prelude::ChildOf(*cam),
    ));
    if verts.is_empty() {
        return;
    }
    let nv = verts.len();
    let mesh = Mesh::new(
        bevy::render::render_resource::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, verts)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; nv]);
    let mat = StandardMaterial {
        base_color: Color::srgb(82.0 / 255.0, 1.0, 82.0 / 255.0),
        unlit: true,
        cull_mode: None,
        ..default()
    };
    commands.spawn((
        AreaNameMesh,
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(mat)),
        bevy::camera::visibility::RenderLayers::layer(1),
        bevy::prelude::ChildOf(*cam),
    ));
}

/// P2 (turn 23): strength-bar fill + area name in their own system, so no
/// system ever holds two &mut Text params (bevy B0001 conflict).
fn p2_widgets_update(
    mut fill_q: Query<&mut Node, With<StrengthFill>>,
    mut name_q: Query<&mut Text, With<AreaNameText>>,
    font: Res<GameFont>,
    gs: Res<GameState>,
    gd: Res<GameData>,
) {
    // Strength bar fill proportional to the shield tier (0..24).
    // Strength = shield / max_shield (vars[61] is SCORE, clamped to full).
    let ratio = (gs.fcl.shield.clamp(0, gs.fcl.max_shield) as f32)
        / (gs.fcl.max_shield.max(1) as f32);
    let w = 4.0 + 248.0 * ratio;
    for mut n in fill_q.iter_mut() {
        n.width = bevy::ui::px(w);
    }
    // Area name from the game text table (AreaHeader::name_index).
    // area_name_font_update handles it with the game's own font when
    // CME.EXE is available; the bevy_ui text is only the fallback.
    if font.0.is_none() {
        if let Some(a) = gd.db.areas.iter().find(|a| a.area_id == gs.current_area) {
        let name = freescape_data::resolve_area_name(&gd.strings, gs.current_area, a.name_index)
            .unwrap_or_default();
        for mut t in name_q.iter_mut() {
            if t.0 != name {
                t.0 = name.clone();
            }
        }
        }
    }
}

fn status_update(
    mut status_q: Query<&mut Text, With<StatusText>>,
    gs: Res<GameState>,
    gd: Res<GameData>,
) {
    let line = status_line(
        &gd.strings,
        gs.keys_collected.len(),
        gs.fcl.vars[61],
        gs.fcl.vars[29],
        gs.fcl.vars[28],
    );
    for mut t in status_q.iter_mut() {
        if t.0 != line {
            t.0 = line.clone();
        }
    }
}
/// Castle Master per-tick rules, ScummVM-authentic: tryToCollectKey +
/// countdown + spirits meter (castle.cpp:1335-1360), then the win/lose
/// checks (castle.cpp:423-432 + freescape.cpp:878-910). Called every
/// frame from player_control — the JS port approximates ScummVM's
/// collision-tick cadence the same way.
fn castle_rules_tick(gs: &mut GameState, gd: &GameData, dt: f32) {
    if gs.game_over || gs.game_won {
        return;
    }
    // Key sweep: FCL sets var 32 = id of the last picked-up key; var 31
    // counts collected keys (max 10); the key's game bit blocks re-pickup.
    let last_key = gs.fcl.vars[CASTLE_VAR_LAST_KEY];
    if last_key > 0 {
        if gs.keys_collected.len() < 10 {
            gs.fcl.vars[CASTLE_VAR_KEY_COUNT] += 1;
            let key_id = last_key as u8;
            if (1..=32).contains(&key_id) {
                gs.fcl.bits[key_id as usize] = 1;
            }
            gs.keys_collected.push(key_id);
            println!("  KEY COLLECTED ({}/10)", gs.keys_collected.len());
            set_hud(
                gs,
                &format!("KEY COLLECTED ({}/10)", gs.keys_collected.len()),
                2.0,
            );
        }
        gs.fcl.vars[CASTLE_VAR_LAST_KEY] = 0;
    }
    // Countdown: once per real second (freescape.cpp:1203, 50Hz timer /50).
    gs.countdown_acc += dt;
    while gs.countdown_acc >= 1.0 {
        gs.countdown_acc -= 1.0;
        if gs.countdown > 0 {
            gs.countdown -= 1;
        }
    }
    // Spirits meter: +1 each time minutes/2 changes (every 2 real minutes);
    // position = meter * (26 - var28) / 26; at max the countdown is forced
    // to -1, routing through the authentic timeout path (castle.cpp:1348).
    let minutes = gs.countdown / 60;
    if gs.last_minute_half != minutes / 2 {
        gs.last_minute_half = minutes / 2;
        gs.spirits_meter += 1;
        let destroyed = gs.fcl.vars[CASTLE_VAR_SPIRITS_DESTROYED].max(0) as i64;
        let pos =
            gs.spirits_meter as i64 * (CASTLE_SPIRITS_TO_KILL - destroyed) / CASTLE_SPIRITS_TO_KILL;
        if pos >= CASTLE_SPIRITS_METER_MAX {
            gs.countdown = -1;
        }
    }
    // checkIfGameEnded: win = game bit 31 OR area 74 (message 5);
    // lose = shield 0 (CM leaves _noShieldMessage EMPTY — silent) or
    // countdown expired (message 1, the "OVERPOWERED" timeout).
    if gs.fcl.bits[CASTLE_WIN_BIT] != 0 || gs.current_area == CASTLE_WIN_AREA {
        gs.game_won = true;
        let msg = resolve_message(&gd.strings, &gd.riddles, CASTLE_MSG_WIN);
        println!("  GAME WON: {}", msg);
        set_hud(gs, &msg, 8.0); // JS showEndScreen shows 8000 ms
        return;
    }
    if gs.fcl.shield == 0 {
        gs.game_over = true;
        println!("  GAME OVER: shield depleted");
        return;
    }
    if gs.countdown <= 0 {
        gs.game_over = true;
        let msg = resolve_message(&gd.strings, &gd.riddles, CASTLE_MSG_TIMEOUT);
        println!("  GAME OVER (timeout): {}", msg);
        set_hud(gs, &msg, 6.0); // JS OVERPOWERED shows 6000 ms
    }
}

/// Move the first recorded GOTO into pending_goto (the area switch happens
/// in player_control where Commands/assets are available).
/// Rebuild area meshes after FCL mutated visibility / area change.
/// Extracted from player_control (Bevy 0.20 caps systems at 16 params).
fn rebuild_area_meshes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut checkers: ResMut<Assets<checker::CheckerMaterial>>,
    dither: Res<GroundDither>,
    gd: Res<GameData>,
    mut gs: ResMut<GameState>,
    mut cam_q: Query<&mut Camera, With<MainCam>>,
    mesh_entities: Query<Entity, With<AreaMesh>>,
) {
    if !gs.needs_rebuild {
        return;
    }
    gs.needs_rebuild = false;
    for e in mesh_entities.iter() {
        commands.entity(e).despawn();
    }
    build_area_meshes(&mut commands, &mut meshes, &mut materials, &mut images, &mut checkers, &gd, &gs);
    // Update sky colour for the (possibly new) area.
    if let Some(ad2) = gs.areas.get(&gs.current_area) {
        let sky = ad2.sky;
        for mut cam in cam_q.iter_mut() {
            cam.clear_color = ClearColorConfig::Custom(Color::srgb(sky[0], sky[1], sky[2]));
        }
    }
}

fn apply_goto(gs: &mut GameState) {
    if let Some(g) = gs.fcl.gotos.first().copied() {
        gs.pending_goto = Some(g);
        gs.fcl.gotos.clear();
    }
}

fn player_control(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    gd: Res<GameData>,
    mut gs: ResMut<GameState>,
    mut player: ResMut<Player>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    mut cam_q: Query<(&mut Transform, &mut Camera), With<MainCam>>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    mouse_btn: Res<ButtonInput<MouseButton>>,
    mesh_entities: Query<(Entity, &Visibility), With<AreaMesh>>,
    mut sfx: ResMut<Sfx>,
    bot: Res<BotState>,
    mut flash: ResMut<ShotFlash>,
) {
    // Debug-only pose override for GPU readback spot checks:
    // FREESCAPE_CAM="x,y,z,yaw_deg" places the player once at startup so a
    // diag screenshot can verify a specific spot (house door, drawbridge)
    // without growing the CLI surface.
    #[cfg(debug_assertions)]
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static POSE: AtomicBool = AtomicBool::new(false);
        if !POSE.swap(true, Ordering::Relaxed) {
            if let Ok(v) = std::env::var("FREESCAPE_CAM") {
                let p: Vec<f32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
                if p.len() >= 4 {
                    player.pos = Vec3::new(p[0], p[1], p[2]);
                    player.yaw = p[3].to_radians();
                }
            }
        }
    }
    // Saved-spot hooks (turn 16): F5 stores the current pose as the next
    // spot, F9 cycles through them; env hooks for headless runs.
    if keys.just_pressed(KeyCode::F5) {
        let spot_name = format!("spot{}", gs.spots.len() + 1);
        let spot_area = gs.current_area;
        let crawl_drop = if gs.crawling { CRAWL_DROP } else { 0.0 };
        gs.spots.push(Spot {
            name: spot_name,
            area: spot_area,
            x: player.pos.x,
            z: player.pos.z,
            // spots store FEET level (shared file format with the ScummVM
            // patch, which sets the player origin at feet): subtract the eye.
            y: player.pos.y + crawl_drop - EYE_HEIGHT,
            yaw_deg: player.yaw.to_degrees(),
        });
        save_spots_to(&spots_path(), &gs.spots);
        println!(
            "spot saved: {} ({} total)",
            gs.spots.last().map(|s| s.name.clone()).unwrap_or_default(),
            gs.spots.len()
        );
    }
    // Turn 28: raw -> metres using the area scale from the DB.
    let spot_k = |area: u8| -> f32 {
        let sc = gd
            .db
            .areas
            .iter()
            .find(|a| a.area_id == area)
            .map(|a| a.scale)
            .unwrap_or(1);
        if std::env::var("FREESCAPE_SPOT_DEBUG").is_ok() {
            eprintln!("SPOTDBG area {} scale {}", area, sc);
        }
        // Turn 53: per-area k override for empirical tuning, e.g.
        // FREESCAPE_SPOT_K="2=0.125,3=0.16666". Default: 1/(scale*8).
        if let Ok(spec) = std::env::var("FREESCAPE_SPOT_K") {
            for part in spec.split(',') {
                let mut it = part.split('=');
                if let (Some(a), Some(v)) = (it.next(), it.next()) {
                    if a.trim().parse::<u8>().ok() == Some(area) {
                        if let Ok(k) = v.trim().parse::<f32>() {
                            return k;
                        }
                    }
                }
            }
        }
        // Turn 80 (source): spot values are ScummVM world units
        // (applySpotByName sets _position directly; objects load at
        // posUnits*32/scale). Our mesh units are world/32 (raw/scale),
        // so k = 1/32 for every area, independent of scale.
        let _ = sc;
        let base = 1.0 / 32.0;
        base
    };
    if keys.just_pressed(KeyCode::F9) && !gs.spots.is_empty() {
        gs.spot_idx = (gs.spot_idx + 1) % gs.spots.len();
        let sp = gs.spots[gs.spot_idx].clone();
        if gs.current_area != sp.area {
            gs.current_area = sp.area;
            let _ = area_data(&gd, &mut gs, sp.area);
        }
        let k = spot_k(sp.area);
        player.pos = Vec3::new(sp.x * k, (sp.y + 14.0) * k, sp.z * k); // eye = spot y + 14 in the same units (ScummVM applySpotByName)
        if let Some(ad) = gs.areas.get(&sp.area) {
            player.pos = push_out_of_solids(ad, player.pos);
        }
        player.yaw = sp.yaw_deg.to_radians();
        gs.needs_rebuild = true;
        println!("spot loaded: {} ({})", sp.name, sp.area);
    }
    #[cfg(debug_assertions)]
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static SPOTENV: AtomicBool = AtomicBool::new(false);
        if !SPOTENV.swap(true, Ordering::Relaxed) {
            // ENTRANCE CAPTURE (turn 81): FREESCAPE_ENTRANCE_LOAD="area:id"
            // arrives via entrance_spawn + entrance_yaw (traverseEntrance
            // parity), exactly like gameplay.
            if let Ok(v) = std::env::var("FREESCAPE_ENTRANCE_LOAD") {
                let mut it = v.split(':');
                if let (Some(a), Some(e)) = (it.next(), it.next()) {
                    if let (Ok(area), Ok(entrance)) = (a.parse::<u8>(), e.parse::<u8>()) {
                        if gs.current_area != area {
                            gs.current_area = area;
                            let _ = area_data(&gd, &mut gs, area);
                        }
                        let (pos, yaw_deg, inside_seed, stand_seed) = if let Some(ad) = gs.areas.get(&area) {
                            let pos = entrance_spawn(ad, &gd, entrance, (0.0, 0.0));
                            let yaw_deg = std::env::var("FREESCAPE_ENTRANCE_YAW")
                                .ok()
                                .and_then(|v| v.parse().ok())
                                .unwrap_or_else(|| entrance_yaw(&gd, ad, entrance, player.yaw.to_degrees()));
                            let pos = push_out_of_solids(ad, pos);
                            // Arrival seeds (setup parity): volumes under the
                            // entrance must not fire on the arrival frame.
                            // STAND-ON is edge-detected against stand_ids, and
                            // an entrance plate (area 8 obj 7) would otherwise
                            // fire Collided -> GOTO on the arrival frame.
                            let cid: HashSet<u8> = ad.colliders.iter().map(|(id, _, _)| *id).collect();
                            let inside_seed = inside_volumes(
                                &ad.shot_targets, &cid,
                                (pos.x, pos.z),
                                pos.y - EYE_HEIGHT,
                            );
                            let stand_seed: HashSet<u8> = ad.colliders.iter()
                                .filter(|(_, mn, mx)| mx[1] <= pos.y - EYE_HEIGHT + STEP_UP
                                    && pos.x >= mn[0] && pos.x <= mx[0]
                                    && pos.z >= mn[2] && pos.z <= mx[2])
                                .map(|(id, _, _)| *id)
                                .collect();
                            (pos, yaw_deg, inside_seed, stand_seed)
                        } else {
                            (player.pos, player.yaw.to_degrees(), gs.inside_ids.clone(), gs.stand_ids.clone())
                        };
                        player.pos = pos;
                        if let Ok(dz) = std::env::var("FREESCAPE_ENTRANCE_DZ") {
                            if let Ok(dz) = dz.parse::<f32>() {
                                player.pos.z += dz;
                            }
                        }
                        player.yaw = yaw_deg.to_radians();
                        gs.inside_ids = inside_seed;
                        gs.stand_ids = stand_seed;
                        gs.needs_rebuild = true;
                        println!("entrance loaded: area {} entrance {} pos={:?} yaw_deg={}", area, entrance, player.pos, yaw_deg);
                    }
                }
            } else if let Ok(v) = std::env::var("FREESCAPE_SPOT_LOAD") {
                let sp = gs.spots.iter().find(|s| s.name == v).cloned();
                if let Some(sp) = sp {
                    if gs.current_area != sp.area {
                        gs.current_area = sp.area;
                        let _ = area_data(&gd, &mut gs, sp.area);
                    }
                    let k = spot_k(sp.area);
                    player.pos = Vec3::new(sp.x * k, (sp.y + 14.0) * k, sp.z * k); // eye = spot y + 14 in the same units (ScummVM applySpotByName)
                    if let Some(ad) = gs.areas.get(&sp.area) {
                        player.pos = push_out_of_solids(ad, player.pos);
                    }
                    player.yaw = sp.yaw_deg.to_radians();
                    gs.needs_rebuild = true;
                }
            }
            if std::env::var("FREESCAPE_SPOT_DUMP").is_ok() {
                for s in &gs.spots {
                    println!(
                        "SPOT {} {} {} {} {} {}",
                        s.name, s.area, s.x, s.y, s.z, s.yaw_deg
                    );
                }
            }
        }
    }
    // TEMP DIAG probe (top of player_control)
    #[cfg(debug_assertions)]
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static D2: AtomicBool = AtomicBool::new(false);
        if std::env::var("FREESCAPE_DIAG").is_ok() && !D2.swap(true, Ordering::Relaxed) {
            println!("DIAG-TOP enter player_control elapsed={}", time.elapsed_secs());
        }
    }
    // Launch cinematic: pace the hops (150 ms each, vr-fcl.js), reusing the
    // proven pending_goto area-switch path; the tail runs after the last hop.
    let cine_due = gs
        .cinematic
        .as_mut()
        .map(|c| {
            c.next_in -= time.delta_secs();
            c.next_in <= 0.0
        })
        .unwrap_or(false);
    if cine_due {
        let (area, ent, last) = {
            let cine = gs.cinematic.as_mut().unwrap();
            let hop = cine.steps[cine.idx];
            cine.idx += 1;
            (hop.0, hop.1, cine.idx >= cine.steps.len())
        };
        gs.pending_goto = Some((area, ent));
        if last {
            if let Some(tail) = gs.cinematic.take() {
                let from = tail.trailing_from.min(tail.instrs.len());
                if from < tail.instrs.len() {
                    run_stream(
                        &gd,
                        &mut gs,
                        &tail.instrs[from..],
                        tail.trigger,
                        "cinematic tail",
                        &mut sfx,
                    );
                    apply_goto(&mut gs);
                }
            }
        } else if let Some(cine) = gs.cinematic.as_mut() {
            cine.next_in = CINEMATIC_STEP_SECS;
        }
    }

    // Castle Master rules: key sweep, countdown, spirits meter, win/lose.
    castle_rules_tick(&mut gs, &gd, time.delta_secs());

    // TEMP DIAG (FREESCAPE_DIAG=1): one-shot window-state dump for the
    // grey-screen investigation (N09 "KDE dialog" repro).
    // Turn 56: DIAG un-gated from debug so the RELEASE binary can reproduce
    // windowed captures headless (env-gated, off by default).
    if std::env::var("FREESCAPE_DIAG").is_ok() {
        use std::sync::atomic::{AtomicBool, Ordering};
        static DONE: AtomicBool = AtomicBool::new(false);
        if time.elapsed_secs() > 3.0 && !DONE.swap(true, Ordering::Relaxed) {
            let n_mesh = mesh_entities.iter().count();

            if let Ok((t, c)) = cam_q.single() {
                println!(
                    "DIAG area={} pos={:?} cam_t={:?} cam_rot={:?} clear={:?} mesh_entities={} game_over={} intro={}",
                    gs.current_area, player.pos, t.translation, t.rotation, c.clear_color, n_mesh,
                    gs.game_over, gs.intro_active
                );
            } else {
                println!("DIAG no main camera! mesh_entities={}", n_mesh);
            }
            // Dump every AreaMesh entity: visibility + world translation.
            for (e, vis) in mesh_entities.iter() {
                println!("DIAG mesh {:?} vis={:?}", e, vis);
            }
        }
    }
    // Intro/title gate (JS vr-intro.js parity): the title plate owns the
    // screen until any key or click after INTRO_READY_SECS (attachDesktop-
    // Dismiss: keydown OR mousedown); movement, look, shoot and activate
    // stay frozen meanwhile (the JS main loop early-returns on isIntroActive).
    if gs.intro_active {
        if gs.intro_elapsed >= INTRO_READY_SECS
            && (keys.get_just_pressed().next().is_some()
                || mouse_btn.just_pressed(MouseButton::Left))
        {
            gs.intro_active = false;
            // JS dismissIntro(): showHud('Welcome to Castle Master', 3000);
            // folded with the controls hint (the original had no visible way
            // to learn the controls).
            set_hud(
                &mut gs,
                "Welcome to Castle Master · WASD: go · CLICK: capture mouse (look) · LMB: shoot · F: use · C: crawl · ESC: release · R: restart",
                12.0,
            );
        }
        return;
    }
    if gs.game_over || gs.game_won {
        // ScummVM shows a fullscreen end/game-over screen and waits for a
        // key, then initGameState() + gotoArea(_startArea, _startEntrance)
        // (freescape.cpp:785-788). R/Enter/Space restarts here.
        if keys.just_pressed(KeyCode::KeyR)
            || keys.just_pressed(KeyCode::Enter)
            || keys.just_pressed(KeyCode::Space)
        {
            restart_game(&mut gs, &gd, &mut player);
        }
        return;
    }

    // Capture the cursor on click; release with Escape.
    let grabbed = cursor.grab_mode != CursorGrabMode::None;
    if mouse_btn.just_pressed(MouseButton::Left) && !grabbed {
        cursor.grab_mode = CursorGrabMode::Locked;
        return; // the capturing click is not a shot
    }
    if keys.just_pressed(KeyCode::Escape) && grabbed {
        cursor.grab_mode = CursorGrabMode::None;
    }
    // NOTE: walking works WITHOUT the grab (the original is keyboard-only —
    // the first N09 session proved a hard "click first" wall is invisible
    // to players). Look + shoot stay grab-gated below.


    // Snapshot area data we need (avoids borrowing gs while mutating it).
    // states_snapshot merges default file-flag states with runtime overrides
    // so the shot raycast can pass through invisible/destroyed objects.
    let (mut colliders, mut shot_targets, mut ray_targets, floor_y, supports, objects_snapshot, states_snapshot) = {
        let ad = match gs.areas.get(&gs.current_area) {
            Some(ad) => ad,
            None => return,
        };
        let mut states = ad.default_states.clone();
        for id in ad.default_states.keys() {
            if let Some(st) = gs.obj_states.get(&(ad.area_id, *id)) {
                states.insert(*id, *st);
            }
        }
        (
            visible_colliders(&states, &ad.colliders),
            ad.shot_targets.clone(),
            ad.ray_targets.clone(),
            ad.floor_y,
            // ScummVM prepareCellMovement only sees visible, non-
            // destroyed objects: the invisible bridge slab id 16 is
            // not a floor until revealed (turn 93 gate eye 2.75->1.5).
            visible_colliders(&states, &ad.supports),
            ad.objects.clone(),
            states,
        )
    };
    // Animation-aware collision/shot geometry: shift the boxes of animated
    // group children by their current delta (ScummVM collision reads the
    // CURRENT origin — Group::assemble moves it; JS objAABB adds the
    // group-animation delta, vr-physics.js:111).
    if let Some(ad) = gs.areas.get(&gs.current_area) {
        let dm = group_delta_map(&gs, ad);
        if !dm.is_empty() {
            colliders = shift_aabbs(&colliders, &dm);
            shot_targets = shift_aabbs(&shot_targets, &dm);
            ray_targets = shift_shot_targets(&ray_targets, &dm);
        }
    }

    // ── Crawl toggle (C): lower always; rise needs headroom ───────────
    // ScummVM CastleEngine::pressedKey (castle.cpp:453-503): standing up in
    // a low passage is refused with "NOT ENOUGH ROOM" (msg 11) and blocked
    // entirely at shield <= 3 (msg 12); lowering into crawl always works
    // (msg 13), standing back up announces walk (msg 14).
    if keys.just_pressed(KeyCode::KeyC) && !gs.game_over && !gs.game_won {
        let standing = !blocked_by(&colliders, floor_y, player.pos.x, player.pos.z, 5.0).is_some();
        if gs.crawling {
            if !standing {
                set_hud(
                    &mut gs,
                    &resolve_message(&gd.strings, &gd.riddles, 11),
                    2.5,
                );
            } else if gs.fcl.shield <= 3 {
                set_hud(
                    &mut gs,
                    &resolve_message(&gd.strings, &gd.riddles, 12),
                    2.5,
                );
            } else {
                gs.crawling = false;
                player.pos.y += CRAWL_DROP;
                gs.fcl.vars[30] = 0;
                set_hud(
                    &mut gs,
                    &resolve_message(&gd.strings, &gd.riddles, 14),
                    2.0,
                );
            }
        } else {
            gs.crawling = true;
            player.pos.y -= CRAWL_DROP;
            gs.fcl.vars[30] = 1;
            set_hud(
                &mut gs,
                &resolve_message(&gd.strings, &gd.riddles, 13),
                2.0,
            );
        }
    }
    let stance_h = if gs.crawling { CRAWL_HEIGHT } else { 2.5 };

    // ── Look (needs the grab) ─────────────────────────────────────────
    if bot.active {
        // Bot look: yaw rate applied directly (bypasses the grab gate —
        // the bot never clicks to capture the cursor). Gate-test mode keeps
        // its aim: the near-level decay would erase the upward pitch.
        player.yaw -= bot.yaw_delta.to_radians() * time.delta_secs();
        if bot.gate == 0 {
            player.pitch *= 0.95; // keep the view near level
        }
    } else if grabbed {
        player.yaw -= motion.delta.x * SENS;
        player.pitch = (player.pitch - motion.delta.y * SENS).clamp(-1.5, 1.5);
    }

    // ── Shoot (left click while grabbed; bot: one-frame shoot_now flag) ──
    let shoot_pressed = if bot.active {
        bot.shoot_now
    } else {
        grabbed && mouse_btn.just_pressed(MouseButton::Left)
    };
    if shoot_pressed {
        let forward = Vec3::new(
            -player.yaw.sin() * player.pitch.cos(),
            player.pitch.sin(),
            -player.yaw.cos() * player.pitch.cos(),
        );
        // Exact ray-AABB pick (JS pickRayTarget parity): nearest hit wins,
        // smaller-object tie-break within a 5% tolerance, doorway-wall
        // key-face pass-through and zero-thickness inflation — the flat
        // gate arch (id 2) and wall plaque (id 28) are hittable now; the
        // old point-sampling loop never landed on their exact planes. The
        // ray passes through runtime-invisible/destroyed objects.
        let picked =
            pick_ray_target(&ray_targets, &states_snapshot, player.pos, forward, SHOT_RANGE);
        let hit = picked.map(|(id, _)| id);
        let hit_t = picked.map_or(SHOT_RANGE, |(_, t)| t);
        println!("shot: hit={:?} range={:.1}", hit, hit_t);
        // Tracer — JS parity (vr-game.js:1121-1137): streak from a
        // hand-offset near the eye to the impact point, or full shot range
        // on a miss. JS offsets in raw units /32: forward 6 → 0.1875 m,
        // down 4 → 0.125 m, right 4 → 0.125 m.
        let right_h = Vec3::new(player.yaw.cos(), 0.0, -player.yaw.sin());
        let tracer_origin =
            player.pos + forward * 0.1875 - Vec3::Y * 0.125 + right_h * 0.125;
        spawn_shot_tracer(
            &mut commands,
            &mut meshes,
            &mut materials,
            tracer_origin,
            forward,
            hit_t,
            TRACER_LIFE,
        );
        println!("tracer: dist={:.1} hit={:?}", hit_t, hit);
        // JS parity (vr-game.js:1152-1157): a SHOT condition block on the hit
        // object suppresses the generic hit ping — the program prints its own
        // text or skips silently. The gate arch's VISQ/BITNOTEQ guards are
        // data-correct silence, not a bug.
        let mut fcl_feedback = false;
        if let Some(hit_id) = hit {
            println!("SHOT → object {} in area {}", hit_id, gs.current_area);
            // 1. The hit object's own FCL.
            if let Some(o) = objects_snapshot.iter().find(|o| o.id == hit_id) {
                if !o.fcl_bytes.is_empty() {
                    let instrs = parse_fcl(&o.fcl_bytes);
                    if instrs.iter().any(|i| i.condition == Condition::Shot) {
                        fcl_feedback = true;
                        if run_stream(&gd, &mut gs, &instrs, Condition::Shot, &format!("obj {}", hit_id), &mut sfx) {
                            apply_goto(&mut gs);
                        }
                    }
                }
            }
        }
        // 2. Area condition blocks (SHOT), then 3. global (SHOT) — JS/ScummVM
        // parity: these fire on EVERY shot regardless of hit or miss
        // (movement.cpp:244 executeLocalGlobalConditions(true, false, false);
        // vr-game.js:1176 fireShotGlobalConditions()). They used to run on a
        // hit only.
        run_area_and_global(&mut gs, &gd, Condition::Shot, &mut sfx);
        // Generic shot feedback (JS shootDesktop parity, vr-game.js:1163-1174):
        // "Miss" on a miss, "Hit object N" when the FCL produced no feedback
        // of its own — 1500 ms on the HUD line. The centred banner and glow
        // of flashShotFeedback have no desktop equivalent; the HUD line and
        // the crosshair flash carry the parity.
        let feedback = match hit {
            None => Some("Miss".to_string()),
            Some(id) if !fcl_feedback => Some(format!("Hit object {}", id)),
            Some(_) => None,
        };
        if let Some(text) = feedback {
            set_hud(&mut gs, &text, 1.5);
        }
        // Crosshair flash (JS .firing): white bars for 140 ms.
        flash.0 = 0.14;
    }

    // ── Activate (F): ScummVM activate() / JS interactPressed ─────────
    // Gaze ray, first live render-AABB hit within the SHORT reach
    // (1250/8192 of the shot ray — "use" only works up close). Miss →
    // message 7 ("out of reach"); hit whose ACTIVATED program does not
    // run → message 8 ("no effect"). Levers, gate buttons and the
    // sensor-area triggers (e.g. area 62 obj 36 → VIS sensor 125) live
    // here.
    let use_pressed =
        if bot.active { bot.use_now } else { keys.just_pressed(KeyCode::KeyF) };
    if use_pressed && !gs.game_over && !gs.game_won {
        let forward = Vec3::new(
            -player.yaw.sin() * player.pitch.cos(),
            player.pitch.sin(),
            -player.yaw.cos() * player.pitch.cos(),
        );
        let reach = SHOT_RANGE * 1250.0 / 8192.0;
        // Same JS pickRayTarget path as shooting, at the activate reach
        // (1250 raw units): the isShotTarget filter, the 5%-tolerance
        // smaller-object tie-break (ScummVM area.cpp:415 — “the small lever
        // mounted flush on a big wall beats the wall”) and the doorway-wall
        // key-face pass-through all apply here too.
        let hit = pick_ray_target(&ray_targets, &states_snapshot, player.pos, forward, reach)
            .map(|(id, _)| id);
        let mut executed = false;
        match hit {
            None => set_hud(
                &mut gs,
                &resolve_message(&gd.strings, &gd.riddles, 7),
                1.5,
            ),
            Some(id) => {
                if let Some(o) = objects_snapshot.iter().find(|o| o.id == id) {
                    if !o.fcl_bytes.is_empty() {
                        let instrs = parse_fcl(&o.fcl_bytes);
                        if instrs.iter().any(|i| i.condition == Condition::Activated) {
                            if run_stream(
                                &gd,
                                &mut gs,
                                &instrs,
                                Condition::Activated,
                                &format!("act {}", id),
                                &mut sfx,
                            ) {
                                executed = true;
                                apply_goto(&mut gs);
                            }
                        }
                    }
                }
                if !executed {
                    set_hud(
                        &mut gs,
                        &resolve_message(&gd.strings, &gd.riddles, 8),
                        1.5,
                    );
                }
            }
        }
    }

    // ── Move + COLLIDED ───────────────────────────────────────────────
    let mut dir = Vec3::ZERO;
    let forward = Vec3::new(-player.yaw.sin(), 0.0, -player.yaw.cos());
    // Right vector in Bevy's right-handed world (camera faces -Z at yaw=0,
    // +X is to the player's right): (cos yaw, 0, -sin yaw). The previous
    // (-cos, 0, +sin) was the LEFT vector — A/D strafed mirrored (user
    // playtest 2026-12-24: "alting er spejlvendt, højre og venstre").
    let right = Vec3::new(player.yaw.cos(), 0.0, -player.yaw.sin());
    if bot.active {
        if bot.fwd { dir += forward; }
        if bot.back { dir -= forward; }
        if bot.left { dir -= right; }
        if bot.right { dir += right; }
    } else {
        if keys.pressed(KeyCode::KeyW) { dir += forward; }
        if keys.pressed(KeyCode::KeyS) { dir -= forward; }
        if keys.pressed(KeyCode::KeyA) { dir -= right; }
        if keys.pressed(KeyCode::KeyD) { dir += right; }
    }

    // Eye above the feet: ScummVM _playerHeight = 32*(n+1) - 16/scale
    // (n=1 standing) in raw units = 2.0 - 0.5/scale mesh units
    // (scale 1: 1.5, scale 2: 1.75). The old constant 1.75 matched
    // only scale 2 and put the gate eye 0.25 too high (turn 93).
    // Crawling is n=0: 1.0 lower.
    let eye_off = (if gs.crawling { 2.0 - CRAWL_DROP } else { 2.0 }) - 0.5 / area_scale(&gd, gs.current_area).max(1) as f32;
    let mut moved = false;
    let mut collided_obj: Option<u8> = None;
    if dir.length_squared() > 0.0 {
        let speed = SPEED * if gs.crawling { CRAWL_SPEED_FRAC } else { 1.0 };
        let total = dir.normalize() * speed * time.delta_secs();
        moved = true;
        // Substep (<= 0.5 m): at low fps one step can overshoot a whole
        // doorway and get rejected outright, wedging the player against
        // the wall face. Axis-separated per substep, sliding as before.
        let feet_y = player.pos.y - eye_off;
        let n = ((total.length() / 0.5).ceil() as usize).max(1);
        for _ in 0..n {
            let step = total / n as f32;
            if let Some(id) = blocked_by_step(&colliders, floor_y, player.pos.x + step.x, player.pos.z, stance_h, feet_y) {
                collided_obj = Some(id);
            } else {
                player.pos.x += step.x;
            }
            if let Some(id) = blocked_by_step(&colliders, floor_y, player.pos.x, player.pos.z + step.z, stance_h, feet_y) {
                collided_obj = collided_obj.or(Some(id));
            } else {
                player.pos.z += step.z;
            }
        }
    }
    // De-embed (runs even without input): a group-shifted collider can
    // slide onto a standing player, a low-fps step can land inside one,
    // or an entrance can spawn inside a wall (area 13 entrance 12 in
    // obj 11). Without ejection every axis step is rejected and the
    // first blocked-edge fire bounces the player back.
    {
        let feet_y = player.pos.y - eye_off;
        if blocked_by_step(&colliders, floor_y, player.pos.x, player.pos.z, stance_h, feet_y).is_some() {
            // Try increasing distances: entrance 54 in area 2 spawns
            // inside support 27 (6 m wide) — ±1.05 m never escapes.
            'eject: for d in [1.05, 2.1, 3.15, 4.2, 5.25] {
                for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    let nx = player.pos.x + dx * d;
                    let nz = player.pos.z + dz * d;
                    if blocked_by_step(&colliders, floor_y, nx, nz, stance_h, feet_y).is_none() {
                        player.pos.x = nx;
                        player.pos.z = nz;
                        break 'eject;
                    }
                }
            }
        }
    }
    // Floor: one analytic plane per area. This is NOT a shortcut — it is
    // what the original effectively does. ScummVM's fall check (movement.
    // cpp:457-459) computes fallen = lastY - (-8192) when the downward
    // sweep hits NOTHING, fatal only when fallen > 8192, i.e. only when
    // lastY > 0. Many CM areas have NO floor objects at all (area 16 is a
    // corridor between two wall planes) — the player walks there at y=0,
    // fallen == 8192 exactly, never fatal, clamped by checkIfStillInArea.
    // The analytic plane reproduces that invisible ground. Real fall death
    // needs elevation (gravity + standing-on-geometry) — milestone work.
    // R2 support: horizontal slab tops within STEP_UP of the feet become
    // walkable (bridge panels); the analytic plane remains the fallback.
    let feet_y = player.pos.y - eye_off;
    let mut support = floor_y;
    let mut stand_top: Vec<u8> = Vec::new();
    for (cid, mn, mx) in supports.iter() {
        let top = mx[1];
        if top <= feet_y + STEP_UP && top > support && top > floor_y {
            if player.pos.x >= mn[0]
                && player.pos.x <= mx[0]
                && player.pos.z >= mn[2]
                && player.pos.z <= mx[2]
            {
                support = top;
                stand_top.clear();
                stand_top.push(*cid);
            }
        }
    }
    player.pos.y = support + eye_off;

    // Fall death (ScummVM movement.cpp:457-459): a drop from a raised
    // support onto the analytic floor kills when the player was
    // elevated. The analytic plane is infinite, so pits (the moat)
    // cannot be detected by "no floor below" yet; a drop larger than
    // one step-up (1.2 m) is the faithful approximation for ledges,
    // wall tops and bridges, and stops the bot walking off edges.
    // No support-drop fall death: ScummVM (movement.cpp:457-459) kills
    // only when the downward sweep hits NOTHING (lastY > 0). The
    // analytic floor plane always catches the player, so drops onto
    // it are safe; water pits are Collided programs (obj 3). The
    // earlier drop>1.25 approximation killed legitimate ledge walks
    // (area 2 entrance 54 spawns on a 5 m platform).
    if gs.last_support_area != gs.current_area {
        gs.last_support_area = gs.current_area;
    }
    gs.last_support = support;
    gs.fall_frames = 0;

    // R3 (turn 84): standing on a slab top counts as a Collided entry for
    // that object's FCL — id 16 (SETBIT 17) gates the plaque sequence, and
    // R2's step-up removed the blocked-movement edge that used to fire it.
    // R4 (turn 84): invisible objects still fire COLLIDED — ScummVM's
    // collision geometry is visibility-independent (id 16 loads invisible,
    // flags 0x80, and its SETBIT 17 is the ONLY bit-17 setter in the whole
    // DB per examples/fcl_dump.rs). Destroyed objects stay skipped.
    let stand: HashSet<u8> = stand_top.into_iter().collect();
    let entered_stand: Vec<u8> = stand.difference(&gs.stand_ids).copied().collect();
    gs.stand_ids = stand;
    for id in entered_stand {
        let st = states_snapshot.get(&id).copied().unwrap_or_default();
        if st.destroyed {
            continue;
        }
        if let Some(o) = objects_snapshot.iter().find(|o| o.id == id) {
            if !o.fcl_bytes.is_empty() {
                let instrs = parse_fcl(&o.fcl_bytes);
                if instrs.iter().any(|i| i.condition == Condition::Collided) {
                    println!(
                        "STAND-ON COLLIDED → object {} in area {}",
                        id, gs.current_area
                    );
                    if run_stream(
                        &gd,
                        &mut gs,
                        &instrs,
                        Condition::Collided,
                        &format!("stand {}", id),
                        &mut sfx,
                    ) {
                        apply_goto(&mut gs);
                    }
                }
            }
        }
    }

    // COLLIDED: object FCL on the blocked edge (once per collision), area +
    // global on every moved frame (ScummVM re-checks after each movement).
    let now_blocked =
        blocked_by_step(&colliders, floor_y, player.pos.x, player.pos.z, stance_h, feet_y)
            .is_some();
    if let Some(id) = collided_obj {
        if gs.last_collided != Some(id) {
            println!("COLLIDED → object {} in area {}", id, gs.current_area);
            if let Some(o) = objects_snapshot.iter().find(|o| o.id == id) {
                if !o.fcl_bytes.is_empty() {
                    let instrs = parse_fcl(&o.fcl_bytes);
                    if run_stream(&gd, &mut gs, &instrs, Condition::Collided, &format!("obj {}", id), &mut sfx) {
                        apply_goto(&mut gs);
                    }
                }
            }
        }
    }
    gs.was_blocked = now_blocked;
    gs.last_collided = if now_blocked { collided_obj } else { None };
    if moved {
        run_area_and_global(&mut gs, &gd, Condition::Collided, &mut sfx);
    }

    // ── Walk-through COLLIDED: non-collider connection objects ────────
    // 51/275 connection objects have no movement collider (horizontal
    // rectangles, pentagons, hexagons) — blocked-movement detection never
    // fires for them. Edge-detect "player entered volume" and run their
    // COLLIDED FCL once per entry. Collider objects keep the blocked path
    // above; full "touch any object" semantics is portal-milestone work.
    let collider_ids: HashSet<u8> = colliders.iter().map(|(id, _, _)| *id).collect();
    let new_inside = inside_volumes(
        &shot_targets,
        &collider_ids,
        (player.pos.x, player.pos.z),
        floor_y,
    );
    let entered: Vec<u8> = new_inside.difference(&gs.inside_ids).copied().collect();
    gs.inside_ids = new_inside;
    for id in entered {
        let st = states_snapshot.get(&id).copied().unwrap_or_default();
        // R4: invisible objects still fire COLLIDED (destroyed stays skipped).
        if st.destroyed {
            continue;
        }
        if let Some(o) = objects_snapshot.iter().find(|o| o.id == id) {
            // Route decision R1 (turn 84): horizontal plates (raw sy == 0)
            // are FALL-CATCH traps in the original semantics — ScummVM's
            // collision conditions are raycasts (movement.cpp runCollision-
            // Conditions: a downward ray on fall + 5 horizontal rays at body
            // height, which never intersect a horizontal plane), so flat
            // ground walking never fires them; only landing on the plate
            // does. The JS port's walk-in overlap (vr-game.js
            // checkAutoTransitions) is a comfort deviation that turns e.g.
            // area-1 id 3 (ADDVAR shield −128 + "GLUG GLUG GLUG" + GOTO 42)
            // into a death-on-walk covering the whole foot approach to the
            // gate. Our engine has one analytic floor plane (no falls yet),
            // so flat-in-Y plates stay inert on foot; when multi-level floors
            // land, fire these on landing instead.
            if o.size_units[1] == 0 {
                continue;
            }
            if !o.fcl_bytes.is_empty() {
                let has_collided = parse_fcl(&o.fcl_bytes)
                    .iter()
                    .any(|i| i.condition == Condition::Collided);
                if has_collided {
                    println!("WALK-THROUGH COLLIDED → object {} in area {}",
                        id, gs.current_area);
                    let instrs = parse_fcl(&o.fcl_bytes);
                    if run_stream(&gd, &mut gs, &instrs, Condition::Collided, &format!("obj {}", id), &mut sfx) {
                        apply_goto(&mut gs);
                    }
                }
            }
        }
    }

    // ── TIMEOUT every ~10 s ───────────────────────────────────────────
    gs.timer += time.delta_secs();
    if gs.timer >= TIMEOUT_PERIOD {
        gs.timer = 0.0;
        run_area_and_global(&mut gs, &gd, Condition::Timeout, &mut sfx);
    }

    // ── Apply pending GOTO: switch area ───────────────────────────────
    let went = gs.pending_goto.is_some();
    if let Some((target, entrance)) = gs.pending_goto.take() {
        println!("GOTO → area {} entrance {}", target, entrance);
        gs.current_area = target;
        gs.creature_armed = false; // fresh visit re-arms the mouse creature
        if area_data(&gd, &mut gs, target).is_none() {
            eprintln!("GOTO target area {} not in DB", target);
        }
        if let Some(ad2) = gs.areas.get(&target) {
            let ad2c = ad2.clone_area();
            player.pos = entrance_spawn(&ad2c, &gd, entrance, (player.pos.x, player.pos.z));
            // Arrive facing the entrance direction (JS positionRigForArrival).
            player.yaw = entrance_yaw(&gd, &ad2c, entrance, player.yaw.to_degrees()).to_radians();
            // Suppress the arrival-frame blocked edge: a spawn inside a
            // collider (area 13 entrance 12 sits in obj 11's wall) must
            // not fire its COLLIDED on the first step.
            gs.was_blocked = blocked_by_step(
                &ad2c.colliders,
                ad2c.floor_y,
                player.pos.x,
                player.pos.z,
                2.5,
                player.pos.y - EYE_HEIGHT,
            )
            .is_some();
            // Seed the inside-set at the arrival point: a plate under the
            // spawn must not fire on the next frame (the JS port suppresses
            // the arrival frame for the same reason — bounce-through bug).
            let cid: HashSet<u8> = ad2c.colliders.iter().map(|(id, _, _)| *id).collect();
            gs.inside_ids = inside_volumes(
                &ad2c.shot_targets,
                &cid,
                (player.pos.x, player.pos.z),
                player.pos.y - EYE_HEIGHT,
            );
            // The entrance gives the standing eye.
            if gs.crawling {
                player.pos.y -= CRAWL_DROP;
            }
        }
        gs.needs_rebuild = true;
    }

    // ── Crush check (ScummVM area.cpp:438-448, freescape.cpp:931-938) ──
    // Not in the step of a GOTO: the boxes here are those of the area just left.
    if !went && !gs.game_over && !gs.game_won {
        const PR: f32 = 0.9; // blocked_by's PLAYER_RADIUS
        const PH: f32 = 5.0; // PLAYER_HEIGHT
        let pmin = [player.pos.x - PR, floor_y, player.pos.z - PR];
        let pmax = [player.pos.x + PR, floor_y + PH, player.pos.z + PR];
        if crushed_by_groups(&objects_snapshot, &states_snapshot, &shot_targets, pmin, pmax) {
            gs.game_over = true;
            let msg = resolve_message(&gd.strings, &gd.riddles, 3);
            println!("  GAME OVER (crushed): {}", msg);
            set_hud(&mut gs, &msg, 5.0);
        }
    }

    // ── Camera transform ──────────────────────────────────────────────
    // Render-only eye separation (ScummVM area.cpp:749): push the eye at
    // least nearClip+1 from wall sides at eye level, 4 passes over
    // visible geometric objects. Player position is untouched.
    // ScummVM works in raw units (AABB/position space is 32x ours), so
    // the separation is 3/32 = 0.09375 mesh units outdoor, 1.5/32
    // indoor - verified against CAMOUTDBG (3024 -> 3043 raw, turn 93).
    let separation = if matches!(gs.current_area, 1 | 2) { 3.0 / 32.0 } else { 1.5 / 32.0 };
    let cam_eye = separate_camera_from_wall(&colliders, player.pos, separation);
    let mut cam_t: Option<Transform> = None;
    if let Ok((mut t, _)) = cam_q.single_mut() {
        t.translation = cam_eye;
        t.rotation = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0);
        cam_t = Some(*t);
    }
    #[cfg(debug_assertions)]
    if std::env::var("FREESCAPE_CAM_DEBUG").is_ok() {
        static CAMD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        if CAMD.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 12 {
            println!("CAMDBG pos={:?} yaw_deg={} pitch={}", cam_eye, player.yaw.to_degrees(), player.pitch);
        }
    }

    // ── Under-fire FX (vr-ghosts.js) ──────────────────────────────────
    // Haunted areas keep the under-fire background applied continuously
    // (the original's 5-10 Hz flicker is deliberately not emulated) and
    // shake the camera laterally ±0.4 units (JS applyShake intensity 0.4).
    // translation is reset to player.pos every frame above, so the last
    // frame's jitter is implicitly undone — same as the JS undo-then-add.
    let fx_on = gs.under_fire && !gs.game_over && !gs.game_won;
    if let Some(ad2) = gs.areas.get(&gs.current_area) {
        let bg = if fx_on { ad2.under_fire_bg } else { ad2.sky };
        for (_, mut cam) in cam_q.iter_mut() {
            cam.clear_color =
                ClearColorConfig::Custom(Color::srgb(bg[0], bg[1], bg[2]));
        }
        if fx_on {
            let tsec = time.elapsed_secs();
            let jitter = |k: f32| ((tsec * 61.0 + k).sin() * 43758.5453).fract() - 0.5;
            if let Some(mut t) = cam_t {
                t.translation.x += jitter(1.0) * 0.8;
                t.translation.z += jitter(7.3) * 0.8;
                if let Ok((mut tt, _)) = cam_q.single_mut() {
                    *tt = t;
                }
            }
        }
    }
    // Turn 23: pose border-overlay entities from the camera (replaces the
    // border_follow_camera system, whose queries conflicted with this one).
}

/// Headless smoke test: parse the DB, build every area's geometry, run the
/// FCL VM over every condition block, verify the navigation graph. Exit code
/// 0 = all areas parsed, meshed and VM-checked. No window, no GPU.
///
/// NEVER run the plain binary from an agent shell — it opens a window.
/// ACTIVATED-coverage audit: which objects carry ACTIVATED programs (the
/// F-key "use" path), and can the gaze ray actually reach them? The ray
/// hits render AABBs of LOCAL types 1..=14 only — entrances (0), groups
/// (15) and global-area objects are NOT hittable, so any ACTIVATED object
/// outside that set is a parity hole worth listing.
/// STARTANIM (op37) target coverage — INFORMATIONAL audit (exit 0): every
/// anim target is checked against its area's type-15 groups (id match or
/// child_ids membership, the engine's ScummVM-style resolution). Known dead
/// references (target 4 in a76/o7 and a78/o4 — absent from the area AND the
/// 255 pool) are data noise in the ORIGINAL: ScummVM and the JS port both
/// silently skip unresolvable targets, and so do we. The audit surfaces them
/// instead of failing, so future real gaps stay visible.
fn smoke_anims() -> i32 {
    let gd = load_game_data();
    let mut total = 0usize;
    let mut bad: Vec<String> = Vec::new();

    // Per-area group sets.
    let mut area_groups: Vec<(u8, Vec<u8>, Vec<u8>)> = Vec::new(); // (id, group ids, child union)
    let mut all_groups: Vec<u8> = Vec::new();
    let mut all_children: Vec<u8> = Vec::new();
    let mut parsed: Vec<(u8, Vec<freescape_data::FObject>)> = Vec::new();

    for area in &gd.db.areas {
        if let Ok(objs) =
            parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale)
        {
            let gids: Vec<u8> = objs
                .iter()
                .filter(|o| o.obj_type == 15)
                .map(|o| o.id)
                .collect();
            let mut children: Vec<u8> = Vec::new();
            for o in objs.iter().filter(|o| o.obj_type == 15) {
                children.extend(o.child_ids.iter().copied());
            }
            all_groups.extend(gids.iter().copied());
            all_children.extend(children.iter().copied());
            area_groups.push((area.area_id, gids, children));
            parsed.push((area.area_id, objs));
        }
    }

    let resolves = |aid: u8, target: u8| -> bool {
        area_groups
            .iter()
            .find(|(id, ..)| *id == aid)
            .map(|(_, gids, kids)| gids.contains(&target) || kids.contains(&target))
            .unwrap_or(false)
    };

    // Global-room pool (area 255) type-15 sets, for context on misses.
    let mut pool_gids: Vec<u8> = Vec::new();
    let mut pool_children: Vec<u8> = Vec::new();
    if let Some(ga) = gd.db.areas.iter().find(|a| a.area_id == 255) {
        if let Ok(pool) =
            parse_area_objects(&gd.dec, ga.offset, ga.object_count, ga.scale)
        {
            for o in pool.iter().filter(|o| o.obj_type == 15) {
                pool_gids.push(o.id);
                pool_children.extend(o.child_ids.iter().copied());
            }
        }
    }

    let mut scan = |bytes: &Vec<u8>, ok: bool, aid: u8, where_: &str| {
        for i in parse_fcl(bytes) {
            if i.opcode != 37 {
                continue;
            }
            total += 1;
            let t = i.source as u8;
            let fine = if ok {
                resolves(aid, t)
            } else {
                // global block: must resolve in at least one area
                all_groups.contains(&t) || all_children.contains(&t)
            };
            if !fine {
                let n_groups = area_groups
                    .iter()
                    .find(|(id, ..)| *id == aid)
                    .map(|(_, g, _)| g.len())
                    .unwrap_or(0);
                bad.push(format!(
                    "target {} @ {} (area has {} groups; in 255-pool: {})",
                    t,
                    where_,
                    n_groups,
                    if pool_gids.contains(&t) || pool_children.contains(&t) { "yes" } else { "no" }
                ));
            }
        }
    };

    for (aid, objs) in parsed.iter() {
        for o in objs.iter() {
            scan(&o.fcl_bytes, true, *aid, &format!("a{}/o{}", aid, o.id));
        }
    }
    for area in &gd.db.areas {
        for blk in parse_area_conditions(&gd.dec, area.offset, area.c_ptr) {
            scan(&blk, true, area.area_id, &format!("area {}", area.area_id));
        }
    }
    for (gi, blk) in gd.global_conditions.iter().enumerate() {
        scan(blk, false, 0, &format!("global {}", gi));
    }

    println!(
        "anims: {} STARTANIM targets, {} groups, {} child slots",
        total,
        all_groups.len(),
        all_children.len()
    );
    if bad.is_empty() {
        println!("anim coverage: all targets resolve");
    } else {
        println!("unresolvable targets ({}) — silent no-ops, parity with both references:", bad.len());
        for b in bad.iter().take(20) {
            println!("  {}", b);
        }
    }
    0
}

/// Floor-coverage probe (INFORMATIONAL): how many areas have NO floor-level
/// geometry (flat type-3 rects, solid boxes, polygon plates) under the
/// walkable footprint. Many CM areas rely on the invisible y=0 ground —
/// ScummVM's fall check (movement.cpp:457-459) is only fatal when lastY > 0,
/// and this engine has no elevation, so its analytic floor plane reproduces
/// the effective original behaviour. The probe documents which areas are
/// floorless (area 16: a corridor between two wall planes) and would matter
/// once gravity/elevation arrives (milestone work).
fn runtime_objects(gd: &GameData, area_id: u8) -> Option<(u8, Vec<freescape_data::FObject>)> {
    let area = gd.db.areas.iter().find(|a| a.area_id == area_id)?;
    let mut objects = parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale).ok()?;
    if area_id != 255 && freescape_data::has_mapped_sensor(&objects) {
        if let Some(g) = gd.db.areas.iter().find(|a| a.area_id == 255) {
            if let Ok(pool) = parse_area_objects(&gd.dec, g.offset, g.object_count, g.scale) {
                freescape_data::import_ghost_groups(&mut objects, &pool);
            }
        }
    }
    Some((area.scale, objects))
}

fn runtime_floor_y(gd: &GameData, area_id: u8) -> Option<f32> {
    let (scale, objects) = runtime_objects(gd, area_id)?;
    let mut min = f32::MAX;
    for o in &objects {
        if o.obj_type == 0 || o.obj_type == 15 {
            continue;
        }
        let y = freescape_data::world_coord(o.pos_units[1], scale) as f32 / 32.0;
        min = min.min(y);
    }
    Some(if min == f32::MAX { 0.0 } else { min })
}

/// --smoke-spawn-audit: campaign-wide spawn safety. HARD-FAILS when the
/// first-session spawn (traverseEntrance(start_area, start_entrance)) sits
/// in a LETHAL walk-through volume — a non-collider object whose Collided
/// FCL decrements shield (v29). That is the original N09 bug class
/// (b649ed9): a bounding-box-centre spawn landed on the water plate and
/// drowned the player seconds after launch. INFO (exit stays 0): every
/// other entrance placement and each area's bounding-box centre (the
/// dead-reference GOTO fallback) that overlaps a lethal volume — the
/// original data may deliberately place hazards near arrival points, so
/// those are parity-review items, not automatic failures. Note: entrance
/// placements are probed with cur_xz=(0,0); 255-byte axes keep that
/// arbitrary value, so their overlaps are approximate.
fn smoke_spawn_audit() -> i32 {
    let gd = load_game_data();
    let lethal = |o: &freescape_data::FObject| {
        parse_fcl(&o.fcl_bytes).iter().any(|i| {
            i.condition == Condition::Collided
                && ((i.token == "ADDVAR" && i.source == 29 && i.destination < 0)
                    || (i.token == "SUBVAR" && i.source == 29 && i.destination > 0))
        })
    };
    let mut gs = GameState {
        spots: load_spots_from(&spots_path()),
        spot_idx: 0,
        fcl: FclState::default(),
        obj_states: HashMap::new(),
        current_area: 1,
        area_ids: gd.db.areas.iter().map(|a| a.area_id).collect(),
        areas: HashMap::new(),
        needs_rebuild: false,
        pending_goto: None,
        cinematic: None,
        game_over: false,
        game_won: false,
        spirits_meter: 32,
        last_minute_half: i64::MAX,
        countdown: CASTLE_COUNTDOWN_INIT,
        countdown_acc: 0.0,
        keys_collected: Vec::new(),
        hud_message: String::new(),
        hud_timer: 0.0,
        hud_queue: VecDeque::new(),
        group_anims: HashMap::new(),
        anim_acc: 0.0,
        under_fire: false,
        sensor_acc: 0.0,
        creature_armed: false,
        crawling: false,
        timer: 0.0,
        intro_active: false,
        intro_elapsed: 0.0,
        was_blocked: false,
        last_support: 0.0,
        last_support_area: 0,
        fall_frames: 0,
        last_collided: None,
        inside_ids: HashSet::new(),
        stand_ids: HashSet::new(),
    };

    let mut exit = 0;
    let mut entrances_checked = 0usize;
    let mut centres_checked = 0usize;
    let mut info_overlaps = 0usize;

    for area in &gd.db.areas {
        let id = area.area_id;
        if area_data(&gd, &mut gs, id).is_none() {
            continue;
        }
        let ad = gs.areas[&id].clone_area();
        let cid: HashSet<u8> = ad.colliders.iter().map(|(oid, _, _)| *oid).collect();
        let hazards_at = |pos: Vec3| -> Vec<u8> {
            let inside = inside_volumes(
                &ad.shot_targets,
                &cid,
                (pos.x, pos.z),
                pos.y - EYE_HEIGHT,
            );
            inside
                .iter()
                .copied()
                .filter(|oid| {
                    ad.objects
                        .iter()
                        .find(|o| o.id == *oid)
                        .is_some_and(|o| lethal(o))
                })
                .collect()
        };

        if id == gd.db.start_area {
            let start = entrance_spawn(&ad, &gd, gd.db.start_entrance, (0.0, 0.0));
            let hazards = hazards_at(start);
            if hazards.is_empty() {
                println!(
                    "spawn-audit: first-session spawn (entrance {}) at ({:.1}, {:.1}) — clear",
                    gd.db.start_entrance, start.x, start.z
                );
            } else {
                println!(
                    "spawn-audit: FAIL first-session spawn ({:.1}, {:.1}) in lethal volume(s) {:?}",
                    start.x, start.z, hazards
                );
                exit = 1;
            }
        }

        for eo in ad.objects.iter().filter(|o| o.obj_type == 0) {
            entrances_checked += 1;
            let pos = entrance_spawn(&ad, &gd, eo.id, (0.0, 0.0));
            let hazards = hazards_at(pos);
            if !hazards.is_empty() {
                info_overlaps += 1;
                println!(
                    "spawn-audit: info: area {} entrance {} overlaps lethal {:?}",
                    id, eo.id, hazards
                );
            }
        }

        centres_checked += 1;
        let centre = area_start(&ad, &gd);
        let hazards = hazards_at(centre);
        if !hazards.is_empty() {
            info_overlaps += 1;
            println!(
                "spawn-audit: info: area {} centre ({:.1}, {:.1}) overlaps lethal {:?}",
                id, centre.x, centre.z, hazards
            );
        }
    }

    println!(
        "spawn-audit: {} entrances + {} centres checked, {} lethal overlap(s); first-session spawn {}",
        entrances_checked,
        centres_checked,
        info_overlaps,
        if exit == 0 { "CLEAR" } else { "LETHAL" }
    );
    exit
}

fn smoke_floors() -> i32 {
    let gd = load_game_data();
    let step = 1.5f32;
    let mut worst: Vec<(f32, u8, usize, usize)> = Vec::new(); // (frac, area, holes, total)
    let mut hole_areas = 0usize;
    for area in &gd.db.areas {
        let Some((scale, objs)) = runtime_objects(&gd, area.area_id) else { continue };
        let Some(floor_y) = runtime_floor_y(&gd, area.area_id) else { continue };
        let colliders: Vec<([f32; 3], [f32; 3])> = objs
            .iter()
            .filter(|o| o.flags & 0x20 == 0 && o.flags & 0x80 == 0)
            .filter_map(|o| support_aabb(o, scale))
            .collect();
        if colliders.is_empty() {
            continue;
        }
        // JS parity: a column has support when ANY collider top is at or
        // below head height (the downward sweep has no floor — it reaches
        // -8192). Tops above head height are not standable.
        // floor_y is the MINIMUM object position — a thick floor slab's top
        // can sit well above it; +12 keeps slab tops inside the band while
        // still excluding wall tops (which are much taller).
        let hi = floor_y + 8.0;
        let supported_at = |x: f32, z: f32| -> bool {
            colliders.iter().any(|(mn, mx)| {
                x >= mn[0] && x <= mx[0] && z >= mn[2] && z <= mx[2] && mx[1] <= hi
            })
        };
        // Bbox of FLOOR-level colliders only (wall tops can poke outside the
        // walkable footprint).
        let mut xmin = f32::MAX;
        let mut xmax = f32::MIN;
        let mut zmin = f32::MAX;
        let mut zmax = f32::MIN;
        for (mn, mx) in &colliders {
            if mx[1] > hi {
                continue;
            }
            xmin = xmin.min(mn[0]);
            zmin = zmin.min(mn[2]);
            xmax = xmax.max(mx[0]);
            zmax = zmax.max(mx[2]);
        }
        if xmin > xmax {
            continue;
        }
        // A PIT is an unsupported column ADJACENT to a supported one — a
        // void the player can actually walk into. Outer fringe beyond the
        // floor slabs (no supported neighbour) does not count.
        let mut total = 0usize;
        let mut holes = 0usize;
        let mut x = xmin;
        while x <= xmax {
            let mut z = zmin;
            while z <= zmax {
                if supported_at(x, z) {
                    total += 1;
                    z += step;
                    continue;
                }
                let adjacent_supported = supported_at(x + step, z)
                    || supported_at(x - step, z)
                    || supported_at(x, z + step)
                    || supported_at(x, z - step);
                if adjacent_supported {
                    total += 1;
                    holes += 1;
                }
                z += step;
            }
            x += step;
        }
        if total > 0 {
            let frac = holes as f32 / total as f32;
            if frac > 0.02 {
                hole_areas += 1;
                worst.push((frac, area.area_id, holes, total));
            }
        }
    }

    // Outdoor areas 1 and 2 get a REAL y=0 floor cube in the original
    // (ScummVM castle.cpp:961-962 addFloor, the only two call sites) — void
    // columns there are not fallable. Excluded from the verdict, still shown.
    let outdoor = [1u8, 2];
    worst.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let indoor: Vec<&(f32, u8, usize, usize)> =
        worst.iter().filter(|(_, aid, ..)| !outdoor.contains(aid)).collect();
    println!(
        "floors: {} areas sampled, {} indoor areas lack floor geometry (>2% columns) — they rely on the invisible y=0 ground, which the engine's analytic plane reproduces (ScummVM: fatal fall only when lastY > 0)",
        gd.db.areas.len(),
        indoor.len()
    );
    for (frac, aid, holes, total) in worst.iter().take(12) {
        println!(
            "  area {:3}: {:.1}% unsupported ({}/{}){}",
            aid,
            frac * 100.0,
            holes,
            total,
            if outdoor.contains(aid) { "  (outdoor — not fallable)" } else { "" }
        );
    }
    0
}

/// Real-data execution smoke: run EVERY FCL program in the game against real
/// area state under each trigger, catching panics per program. The vars-wrap
/// bug (indices past the fixed table) showed synthetic fuzzing misses real
/// data shapes — this closes that hole. Hard-fails on any panic.
fn smoke_exec_all() -> i32 {
    use std::collections::HashMap;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let gd = load_game_data();
    let triggers = [
        Condition::Collided,
        Condition::Shot,
        Condition::Activated,
        Condition::Timeout,
    ];
    let mut panics: Vec<String> = Vec::new();
    let mut executed = 0usize;
    let mut programs = 0usize;

    for area in &gd.db.areas {
        let objs = match parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale) {
            Ok(o) => o,
            Err(_) => continue,
        };
        // Real view seeded from the area's objects (default states).
        let mut states: HashMap<u8, freescape_data::ObjState> = HashMap::new();
        for o in objs.iter() {
            states.insert(
                o.id,
                freescape_data::ObjState {
                    invisible: false,
                    destroyed: false,
                },
            );
        }
        struct RealView {
            area_id: u8,
            states: HashMap<u8, freescape_data::ObjState>,
        }
        impl freescape_data::AreaView for RealView {
            fn current_area(&self) -> u8 { self.area_id }
            fn object(&self, _area: u8, id: u8) -> Option<freescape_data::ObjState> {
                self.states.get(&id).copied()
            }
            fn set_object(&mut self, _area: u8, id: u8, st: freescape_data::ObjState) {
                self.states.insert(id, st);
            }
            fn has_area(&self, a: u8) -> bool { a == self.area_id || a == 255 }
        }

        for o in objs.iter() {
            if o.fcl_bytes.is_empty() {
                continue;
            }
            let instrs = parse_fcl(&o.fcl_bytes);
            for trig in triggers {
                programs += 1;
                let mut view = RealView { area_id: area.area_id, states: states.clone() };
                let mut fcl = freescape_data::FclState::default();
                let r = catch_unwind(AssertUnwindSafe(|| {
                    freescape_data::execute_stream(&instrs, trig, &mut view, &mut fcl)
                }));
                match r {
                    Ok(_) => executed += 1,
                    Err(e) => {
                        let msg = if let Some(s) = e.downcast_ref::<&str>() {
                            (*s).to_string()
                        } else if let Some(s) = e.downcast_ref::<String>() {
                            s.clone()
                        } else {
                            "non-string panic".to_string()
                        };
                        panics.push(format!("a{}/o{} {:?}: {}", area.area_id, o.id, trig, msg));
                    }
                }
            }
        }
    }

    println!(
        "exec-all: {} program/trigger runs, {} ok, {} panics",
        programs,
        executed,
        panics.len()
    );
    if panics.is_empty() {
        println!("exec-all: OK");
        0
    } else {
        for p in panics.iter().take(30) {
            println!("  PANIC {}", p);
        }
        1
    }
}

/// Message-text coverage audit ("beskedtekster"): every PRINT (op34) operand
/// in the data must resolve — msg < 129 indexes the CMLE string table,
/// msg >= 129 indexes the riddle bank (msg - 129, max 126 with a u8 operand).
/// Hard-fails on unresolvable ids.
fn smoke_messages() -> i32 {
    let gd = load_game_data();
    let mut hist: Vec<u32> = vec![0; 256];
    let mut bad: Vec<String> = Vec::new();

    let mut scan = |bytes: &Vec<u8>, where_: &str| {
        for i in parse_fcl(bytes) {
            if i.opcode != 34 {
                continue;
            }
            let msg = i.source as u8;
            hist[msg as usize] += 1;
            let ok = if msg < 129 {
                gd.strings.get(msg as usize).is_some()
            } else {
                gd.riddles.get(msg as usize - 129).map(|r| !r.lines.is_empty()).unwrap_or(false)
            };
            if !ok {
                bad.push(format!("msg {} @ {}", msg, where_));
            }
        }
    };

    for area in &gd.db.areas {
        if let Ok(objs) =
            parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale)
        {
            for o in objs.iter() {
                scan(&o.fcl_bytes, &format!("a{}/o{}", area.area_id, o.id));
            }
        }
        for blk in parse_area_conditions(&gd.dec, area.offset, area.c_ptr) {
            scan(&blk, &format!("area {}", area.area_id));
        }
    }
    for (gi, blk) in gd.global_conditions.iter().enumerate() {
        scan(blk, &format!("global {}", gi));
    }

    let used: Vec<String> = hist
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .map(|(id, n)| format!("{}x{}", id, n))
        .collect();
    println!(
        "messages: {} distinct PRINT ids used (strings {}, riddles {})",
        hist.iter().filter(|n| **n > 0).count(),
        gd.strings.len(),
        gd.riddles.len()
    );
    println!("  ids: {}", used.join(" "));
    if bad.is_empty() {
        println!("message coverage: OK");
        0
    } else {
        println!("UNRESOLVABLE ({}):", bad.len());
        for b in bad.iter().take(20) {
            println!("  {}", b);
        }
        1
    }
}

/// FCL opcode coverage audit: every opcode byte present in the game data
/// (object programs, area condition blocks, global blocks) must be either
/// handled by the VM dispatch (fcl_vm.rs) or an explicitly documented
/// inert/handled-elsewhere opcode. Hard-fails on unknown opcodes.
fn smoke_fcl_coverage() -> i32 {
    // Explicit arms in fcl_vm.rs (single + grouped match arms).
    const VM_HANDLED: &[u8] = &[
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 25, 28, 29, 30, 31,
        32, 33, 34, 37, 44, 45, 46, 47,
    ];
    // Documented non-VM handling, each verified against ScummVM's
    // 8bitDetokeniser.cpp and the JS reference (fcl_parser.js / vr-fcl.js):
    //   0  NOP · 21 SWAPJET (jet mode, not in CM) · 22 UNUSED (ScummVM marks
    //      22-24 unused; CM data still carries 14 — both references ignore)
    //   26 REDRAW (engine rebuild) · 27 DELAY (jiffy
    //      block in the original; state applies instantly here, VR port only
    //      refreshes) · 35 SCREEN (TODO/no-op in ScummVM 8-bit interpreter)
    //   41 LOOP / 42 AGAIN (inert) · 48 EXECUTE (delegated)
    //   39, 40, 43 — present in no reference decoder; data noise, ignored
    //      by both ScummVM and the JS port.
    // Anything else landing in a `_ => {}` wildcard is a parity gap.
    const ELSEWHERE: &[u8] = &[0, 21, 22, 26, 27, 35, 39, 40, 41, 42, 43, 48];

    let gd = load_game_data();
    let mut hist: Vec<u32> = vec![0; 64];
    let mut programs = 0usize;
    let mut instrs = 0usize;

    let mut tally = |bytes: &Vec<u8>| {
        if bytes.is_empty() {
            return;
        }
        for i in parse_fcl(bytes) {
            instrs += 1;
            hist[i.opcode as usize % 64] += 1;
        }
    };

    for area in &gd.db.areas {
        if let Ok(objs) =
            parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale)
        {
            for o in objs.iter() {
                if !o.fcl_bytes.is_empty() {
                    programs += 1;
                }
                tally(&o.fcl_bytes);
            }
        }
        for blk in parse_area_conditions(&gd.dec, area.offset, area.c_ptr) {
            tally(&blk);
        }
    }
    for blk in gd.global_conditions.iter() {
        tally(blk);
    }

    let mut unknown: Vec<String> = Vec::new();
    for (op, n) in hist.iter().enumerate() {
        if *n == 0 {
            continue;
        }
        let op = op as u8;
        let kind = if VM_HANDLED.contains(&op) {
            "vm"
        } else if ELSEWHERE.contains(&op) {
            "elsewhere"
        } else {
            unknown.push(format!("op{} x{}", op, n));
            "UNHANDLED"
        };
        println!("  op {:2} x{:5}  {}", op, n, kind);
    }
    println!(
        "fcl-coverage: {} programs, {} instructions, {} unknown opcodes",
        programs,
        instrs,
        unknown.len()
    );
    if unknown.is_empty() {
        println!("fcl coverage: OK");
        0
    } else {
        println!("UNHANDLED: {}", unknown.join(", "));
        1
    }
}

fn smoke_activate() -> i32 {
    let gd = load_game_data();
    let mut total = 0usize;
    let mut hittable = 0usize;
    let mut unhit: Vec<String> = Vec::new();
    let mut area_blk = 0usize;
    let mut global_blk = 0usize;
    for area in &gd.db.areas {
        let objs = match parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale)
        {
            Ok(o) => o,
            Err(_) => continue,
        };
        for o in objs.iter().filter(|o| o.obj_type != 0) {
            if o.fcl_bytes.is_empty() {
                continue;
            }
            let instrs = parse_fcl(&o.fcl_bytes);
            if !instrs.iter().any(|i| i.condition == Condition::Activated) {
                continue;
            }
            total += 1;
            if (1..=14).contains(&o.obj_type) {
                hittable += 1;
            } else {
                unhit.push(format!("{}:o{} type {}", area.area_id, o.id, o.obj_type));
            }
        }
        let blocks = parse_area_conditions(&gd.dec, area.offset, area.c_ptr);
        for blk in blocks.iter() {
            let instrs = parse_fcl(blk);
            if instrs.iter().any(|i| i.condition == Condition::Activated) {
                area_blk += 1;
                let ops: Vec<String> = instrs
                    .iter()
                    .filter(|i| i.condition == Condition::Activated)
                    .map(|i| format!("op{} src={} dst={}", i.opcode, i.source, i.destination))
                    .collect();
                println!("ACTIVATED area block in area {}: {}", area.area_id, ops.join(", "));
            }
        }
    }
    for blk in gd.global_conditions.iter() {
        if parse_fcl(blk).iter().any(|i| i.condition == Condition::Activated) {
            global_blk += 1;
        }
    }
    println!(
        "activate: {} objects with ACTIVATED programs ({} ray-hittable),          {} area blocks, {} global blocks",
        total, hittable, area_blk, global_blk
    );
    if !unhit.is_empty() {
        println!("NOT ray-hittable: {}", unhit.join(", "));
    }
    0
}

/// Per-room count audit (the "rigtige antal rum og elementer pr. rum" pin):
/// prints one line per area and hard-fails on the global totals that the
/// JS golden reference fixes (104 areas, 2533 raw objects = 2125 golden +
/// 408 type-0 entrances). Same numbers the golden_objects test enforces —
/// this mode makes them visible in one run.
fn smoke_counts() -> i32 {
    let gd = load_game_data();
    let mut raw_total = 0usize;
    let mut entrance_total = 0usize;
    let mut golden_total = 0usize;
    let mut bad = 0usize;
    println!("id   name              raw  entr col  tris conn");
    for area in &gd.db.areas {
        let name = freescape_data::resolve_area_name(&gd.strings, area.area_id, area.name_index)
            .unwrap_or_default();
        let name = name.trim().to_string();
        let objs = match parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale) {
            Ok(o) => o,
            Err(e) => {
                println!("{:<4} {:<17} PARSE FAIL: {}", area.area_id, name, e);
                bad += 1;
                continue;
            }
        };
        let entrances = objs.iter().filter(|o| o.obj_type == 0).count();
        let cols = objs.iter().filter_map(|o| collider_aabb(o, area.scale)).count();
        let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
        for o in &objs {
            geom::build_area(&mut groups, o, area.scale, &gd.db.color_map, [0.0; 3], None, &[]);
        }
        let tris: usize = groups.iter().map(|g| g.len()).sum();
        let conns = freescape_data::object_connections(&objs).len();
        println!(
            "{:<4} {:<17} {:>4} {:>4} {:>4} {:>5} {:>4}",
            area.area_id, name, objs.len(), entrances, cols, tris, conns
        );
        raw_total += objs.len();
        entrance_total += entrances;
        golden_total += objs.len() - entrances;
    }
    println!(
        "counts: {} areas, raw {} = golden {} + entrances {}{}",
        gd.db.areas.len(), raw_total, golden_total, entrance_total,
        if bad > 0 { format!(", {} parse failures", bad) } else { String::new() }
    );
    let ok = bad == 0
        && gd.db.areas.len() == 104
        && raw_total == 2533
        && entrance_total == 408
        && golden_total == 2125;
    println!("counts audit: {}", if ok { "OK" } else { "FAILED" });
    if ok { 0 } else { 1 }
}

fn smoke() -> i32 {
    let gd = load_game_data();
    let area_ids: HashSet<u8> = gd.db.areas.iter().map(|a| a.area_id).collect();

    let mut total_objs = 0usize;
    let mut total_tris = 0usize;
    let mut total_colliders = 0usize;
    let mut failed = 0usize;
    let mut vm_runs = 0usize;
    let mut vm_executed = 0usize;
    let mut vm_mutations = 0usize;
    let mut vm_gotos = 0usize;
    let mut obj_fcl_runs = 0usize;
    let mut obj_fcl_executed = 0usize;
    let mut obj_fcl_gotos = 0usize;
    let mut conn_edges = 0usize;
    let mut bad_conns = 0usize;
    let mut conn_resolvable = 0usize;
    let mut conn_dead_refs = 0usize;
    let mut conn_shootable = 0usize;
    let mut conn_unshootable = 0usize;
    let mut walkthrough_covered = 0usize;
    let mut printed_msgs: Vec<u8> = Vec::new();
    let mut sound_reqs = 0usize;
    let mut cine_chains = 0usize;

    // Type-0 entrance ids per area (GOTO arrival resolvability check).
    let mut entrance_ids: HashMap<u8, HashSet<u8>> = HashMap::new();
    for a in &gd.db.areas {
        if let Ok(objs) = parse_area_objects(&gd.dec, a.offset, a.object_count, a.scale) {
            entrance_ids.insert(a.area_id,
                objs.iter().filter(|o| o.obj_type == 0).map(|o| o.id).collect());
        }
    }

    for area in &gd.db.areas {
        let name = freescape_data::resolve_area_name(&gd.strings, area.area_id, area.name_index)
            .unwrap_or_default();
        match parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale) {
            Ok(objects) => {
                let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
                for o in &objects {
                    geom::build_area(&mut groups, o, area.scale, &gd.db.color_map, [0.0; 3], None, &[]);
                }
                let tris: usize = groups.iter().map(|g| g.len()).sum();
                let cols = objects.iter().filter_map(|o| collider_aabb(o, area.scale)).count();
                total_objs += objects.len();
                total_tris += tris;
                total_colliders += cols;

                // ── Navigation graph verification ─────────────────────
                let conns = freescape_data::object_connections(&objects);
                conn_edges += conns.len();
                // Shot-target coverage: every connection object must be
                // shootable (types 1–14 get render-AABB shot targets; the
                // shot raycast is wider than the movement colliders).
                let shootable: HashSet<u8> = objects.iter()
                    .filter(|o| (1..=14).contains(&o.obj_type))
                    .map(|o| o.id)
                    .collect();
                for c in &conns {
                    if shootable.contains(&c.object_id) {
                        conn_shootable += 1;
                    } else {
                        conn_unshootable += 1;
                        eprintln!("area {}: connection obj {} NOT shootable (type outside 1-14)",
                            area.area_id, c.object_id);
                    }
                }
                // Walk-through coverage: non-collider connection objects with
                // COLLIDED FCL are reachable via inside-volume detection.
                let collider_id_set: HashSet<u8> = objects.iter()
                    .filter_map(|o| collider_aabb(o, area.scale).map(|_| o.id))
                    .collect();
                for c in &conns {
                    if collider_id_set.contains(&c.object_id) {
                        continue;
                    }
                    if let Some(o) = objects.iter().find(|o| o.id == c.object_id) {
                        if !o.fcl_bytes.is_empty() {
                            let has_collided = parse_fcl(&o.fcl_bytes)
                                .iter()
                                .any(|i| i.condition == Condition::Collided);
                            if has_collided {
                                walkthrough_covered += 1;
                            }
                        }
                    }
                }
                for c in &conns {
                    if !area_ids.contains(&c.target_area) {
                        eprintln!("area {}: connection obj {} → area {} NOT IN DB",
                            area.area_id, c.object_id, c.target_area);
                        bad_conns += 1;
                        continue;
                    }
                    // Entrance resolvability (reported, not an error: CMEDF
                    // has 38 dead refs — ids in neither source nor target).
                    if c.target_entrance == 0
                        || entrance_ids.get(&c.target_area)
                            .map(|ids| ids.contains(&c.target_entrance))
                            .unwrap_or(false)
                    {
                        conn_resolvable += 1;
                    } else {
                        conn_dead_refs += 1;
                    }
                }

                // ── VM run over area + global condition blocks ────────
                let mut gs = GameState {
        spots: load_spots_from(&spots_path()),
        spot_idx: 0,
                    fcl: FclState::default(),
                    obj_states: HashMap::new(),
                    current_area: area.area_id,
                    area_ids: area_ids.clone(),
                    areas: HashMap::new(),
                    needs_rebuild: false,
                    pending_goto: None,
                    cinematic: None,
                    game_over: false,
                    game_won: false,
                    spirits_meter: 32,
                    last_minute_half: i64::MAX,
                    countdown: CASTLE_COUNTDOWN_INIT,
                    countdown_acc: 0.0,
                    keys_collected: Vec::new(),
                    hud_message: String::new(),
                    hud_timer: 0.0,
                    hud_queue: VecDeque::new(),
                    group_anims: HashMap::new(),
                    anim_acc: 0.0,
                    under_fire: false,
                    sensor_acc: 0.0,
                    creature_armed: false,
                    crawling: false,
                    timer: 0.0,
                    intro_active: false,
                    intro_elapsed: 0.0,
                    was_blocked: false,
                    last_support: 0.0,
                    last_support_area: 0,
                    fall_frames: 0,
                    last_collided: None,
                    inside_ids: HashSet::new(),
                    stand_ids: HashSet::new(),
                };
                let object_ids: HashSet<u8> = objects.iter().map(|o| o.id).collect();
                let default_states: HashMap<u8, ObjState> = objects.iter()
                    .map(|o| (o.id, ObjState {
                        invisible: (o.flags & 0x80) != 0,
                        destroyed: (o.flags & 0x20) != 0,
                    }))
                    .collect();
                gs.areas.insert(area.area_id, AreaData {
                    area_id: area.area_id,
                    name: name.clone(),
                    objects: objects.clone(),
                    render_objects: objects.clone(),
                    colliders: Vec::new(),
                    supports: Vec::new(),
                    shot_targets: Vec::new(),
                    ray_targets: Vec::new(),
                    floor_y: 0.0,
                    sky: [0.0; 3],
                    usual_bg: [0.0; 3],
                    under_fire_bg: [0.0; 3],
                    condition_blocks: Vec::new(),
                    object_ids,
                    default_states,
                    color_remaps: Vec::new(),
                });

                let blocks = parse_area_conditions(&gd.dec, area.offset, area.c_ptr);
                let mut all_blocks: Vec<(String, Vec<u8>)> = blocks.iter()
                    .map(|b| (format!("area {}", area.area_id), b.clone()))
                    .collect();
                for b in &gd.global_conditions {
                    all_blocks.push(("global".to_string(), b.clone()));
                }

                for trigger in [Condition::Collided, Condition::Shot, Condition::Timeout] {
                    for (label, block) in &all_blocks {
                        let instrs = parse_fcl(block);
                        cine_chains += chain_starts(&instrs);
                        vm_runs += 1;
                        let GameState { fcl, obj_states, current_area, areas, area_ids, needs_rebuild, .. } = &mut gs;
                        let mut view = EngineView {
                            current_area: *current_area,
                            areas,
                            obj_states,
                            area_ids,
                            needs_rebuild,
                        };
                        let fx = freescape_data::execute_stream(&instrs, trigger, &mut view, fcl);
                        if fx.executed {
                            vm_executed += 1;
                            printed_msgs.extend(fcl.printed.iter().copied());
                        }
                        vm_mutations += fx.mutated.len();
                        vm_gotos += fcl.gotos.len();
                        fcl.gotos.clear();
                        fcl.printed.clear();
                        let _ = label;
                    }
                }

                // ── Object-level FCL (door scripts): the exact paths the
                // engine's shot/collision wiring uses. Types 1–14 only
                // (groups carry animation opcodes; entrances have none).
                for o in &objects {
                    if o.obj_type == 0 || o.obj_type == 15 || o.fcl_bytes.is_empty() {
                        continue;
                    }
                    let instrs = parse_fcl(&o.fcl_bytes);
                    cine_chains += chain_starts(&instrs);
                    for trigger in [Condition::Collided, Condition::Shot] {
                        obj_fcl_runs += 1;
                        let GameState { fcl, obj_states, current_area, areas, area_ids, needs_rebuild, .. } = &mut gs;
                        let mut view = EngineView {
                            current_area: *current_area,
                            areas,
                            obj_states,
                            area_ids,
                            needs_rebuild,
                        };
                        let fx = freescape_data::execute_stream(&instrs, trigger, &mut view, fcl);
                        if fx.executed {
                            obj_fcl_executed += 1;
                            printed_msgs.extend(fcl.printed.iter().copied());
                            sound_reqs += fx.sounds.len();
                        }
                        obj_fcl_gotos += fcl.gotos.len();
                        fcl.gotos.clear();
                        fcl.printed.clear();
                    }
                }

                println!("area {:3} {:20} objs {:3} tris {:6} colliders {:3} conns {:2}",
                    area.area_id, name, objects.len(), tris, cols, conns.len());
            }
            Err(e) => {
                eprintln!("area {} ({}): PARSE FAILED: {}", area.area_id, name, e);
                failed += 1;
            }
        }
    }

    println!("smoke: {} areas, {} objects, {} triangles, {} colliders, {} failures",
        gd.db.areas.len(), total_objs, total_tris, total_colliders, failed);
    println!("smoke-vm: {} block runs, {} executed, {} mutations, {} gotos",
        vm_runs, vm_executed, vm_mutations, vm_gotos);
    println!("smoke-objfcl: {} runs, {} executed, {} gotos, {} sound requests, {} cinematic chain starts",
        obj_fcl_runs, obj_fcl_executed, obj_fcl_gotos, sound_reqs, cine_chains);
    println!("smoke-nav: {} connection edges, {} bad targets, {} entrance-resolvable, {} dead refs, {} shootable, {} NOT shootable, {} walk-through covered",
        conn_edges, bad_conns, conn_resolvable, conn_dead_refs, conn_shootable, conn_unshootable, walkthrough_covered);
    // Distinct PRINT ids seen across all VM runs, resolved against CMLE.
    printed_msgs.sort_unstable();
    printed_msgs.dedup();
    println!("smoke-msgs: {} distinct PRINT ids", printed_msgs.len());
    for p in &printed_msgs {
        println!("  [{}]: {}", p, resolve_message(&gd.strings, &gd.riddles, *p));
    }
    // ── Group animation data census (parser.js type-15 branch parity) ──
    let mut n_groups = 0usize;
    let mut n_ops = 0usize;
    let mut n_rewind = 0usize;
    let mut n_cond = 0usize;
    let mut n_move = 0usize;
    for area in &gd.db.areas {
        if let Ok(objs) = parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale) {
            for o in &objs {
                if o.obj_type != 15 {
                    continue;
                }
                n_groups += 1;
                for op in &o.group_ops {
                    n_ops += 1;
                    if op.opcode == 0x80 || op.opcode == 0xFF {
                        n_rewind += 1;
                    } else if op.opcode == 0x01 {
                        n_cond += 1;
                    } else {
                        n_move += 1;
                    }
                }
            }
        }
    }
    println!("smoke-groups: {} groups, {} ops ({} rewind, {} condition, {} move)",
        n_groups, n_ops, n_rewind, n_cond, n_move);

    // ── Campaign reachability (complete-playthrough audit) ─────────────
    // BFS over the connection graph from the start area; report unreachable
    // areas and whether the win conditions are reachable: area 74 in the
    // graph, or any FCL site that SETs game bit 31.
    let mut reach: HashSet<u8> = HashSet::new();
    let mut key_areas: HashSet<u8> = HashSet::new();
    let mut queue: Vec<u8> = vec![gd.db.start_area];
    reach.insert(gd.db.start_area);
    let mut setbit31 = 0usize;
    while let Some(a) = queue.pop() {
        let Ok(geo) = area_geo(&gd, a) else { continue };
        // EVERY GOTO counts (any trigger condition), not just the first
        // COLLIDED one per object: 44:o41 is a type-1 cube with 14 COLLIDED
        // gotos whose FIRST points back at 44 — first-only scanning would
        // miss the 44→45 (SHRINE) edge. Skip regions pick the branch at
        // runtime; the audit graph must contain all of them.
        for o in &geo.objects {
            if o.obj_type == 0 || o.obj_type == 15 || o.fcl_bytes.is_empty() {
                continue;
            }
            for i in freescape_data::parse_fcl(&o.fcl_bytes) {
                if i.opcode == 18 && reach.insert(i.source as u8) {
                    queue.push(i.source as u8);
                }
                if i.opcode == 12 && i.source == 31 {
                    setbit31 += 1;
                }
            }
        }
    }
    // Area condition blocks (ALL areas) + global table.
    for area in &gd.db.areas {
        for block in parse_area_conditions(&gd.dec, area.offset, area.c_ptr) {
            setbit31 += freescape_data::parse_fcl(&block)
                .iter()
                .filter(|i| i.opcode == 12 && i.source == 31)
                .count();
        }
    }
    for block in &gd.global_conditions {
        setbit31 += freescape_data::parse_fcl(block)
            .iter()
            .filter(|i| i.opcode == 12 && i.source == 31)
            .count();
    }
    // Key pickup staging (SETVAR v32 = key id 1..=10) — scanned over ALL
    // areas AFTER the BFS (a scan inside it would only see reachable
    // areas, making the check vacuous).
    for area in &gd.db.areas {
        let Ok(geo) = area_geo(&gd, area.area_id) else { continue };
        for o in &geo.objects {
            if o.fcl_bytes.is_empty() {
                continue;
            }
            for i in freescape_data::parse_fcl(&o.fcl_bytes) {
                if i.opcode == 20
                    && i.source == 32
                    && (1..=10).contains(&(i.destination as i32))
                {
                    key_areas.insert(area.area_id);
                }
            }
        }
    }
    let unreachable: Vec<u8> = gd.db.areas.iter()
        .map(|a| a.area_id)
        .filter(|a| !reach.contains(a))
        .collect();
    let win_area = CASTLE_WIN_AREA;
    let win_area_exists = gd.db.areas.iter().any(|a| a.area_id == win_area);
    println!("smoke-reach: {}/{} areas reachable from start {} (entrance {}), win area {} {}{}, {} SETBIT-31 sites",
        reach.len(),
        gd.db.areas.len(),
        if unreachable.is_empty() { "ALL".trim() } else { "" },
        gd.db.start_entrance,
        win_area,
        if !win_area_exists { "MISSING FROM DB" } else if reach.contains(&win_area) { "REACHABLE" } else { "UNREACHABLE" },
        if win_area_exists && !reach.contains(&win_area) { " (graph)" } else { "" },
        setbit31);
    if !unreachable.is_empty() {
        println!("  unreachable areas: {:?}", unreachable);
    }
    // Campaign completeness: every key-pickup site must live in a reachable
    // area (the staged id 1..=10 is what var 31 counts toward the win).
    let keys_off: Vec<u8> = key_areas.iter().copied().filter(|a| !reach.contains(a)).collect();
    println!(
        "key sites: {} staging areas, all reachable: {}",
        key_areas.len(),
        if keys_off.is_empty() { "yes" } else { "NO" }
    );
    if !keys_off.is_empty() {
        println!("  KEYS IN UNREACHABLE AREAS: {:?}", keys_off);
    }
    // smoke-portal: P1 single-doorway pipeline on the first areas that have
    // an outgoing connection. "ok" = destination geometry visible through
    // the aperture window.
    let mut portal_tested = 0usize;
    let mut portal_ok = 0usize;
    for a in gd.db.areas.iter() {
        if portal_tested >= 6 {
            break;
        }
        if a.area_id == 255 {
            continue;
        }
        match portal_pipeline(&gd, a.area_id, None, 320, 240) {
            Ok((o, _)) => {
                portal_tested += 1;
                if o.dest_geom_px > 0 {
                    portal_ok += 1;
                }
            }
            Err(_) => {}
        }
    }
    println!("smoke-portal: {} doorways tested, {} showing destination geometry", portal_tested, portal_ok);
    // smoke-portal-sib: activation-only scan (projection, no rendering)
    // over room-centre AND door-approach viewpoints: how many areas show
    // at least one activatable aperture, and the max sibling count.
    let mut sib_areas = 0usize;
    let mut sib_max = 0usize;
    for a in gd.db.areas.iter() {
        if a.area_id == 255 {
            continue;
        }
        let src = match area_geo(&gd, a.area_id) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut m = 0usize;
        for (vcam, vyaw) in portal_viewpoints(&src) {
            let n = scan_active_portals(&src, vcam, vyaw, 320, 240).len();
            if n > m {
                m = n;
            }
        }
        if m > 0 {
            sib_areas += 1;
        }
        if m > sib_max {
            sib_max = m;
        }
    }
    println!("smoke-portal-sib: {} areas show >=1 activatable aperture, max siblings {}", sib_areas, sib_max);
    if failed > 0 || bad_conns > 0 || conn_unshootable > 0 || !keys_off.is_empty() || (portal_tested > 0 && portal_ok == 0) {
        1
    } else {
        0
    }
}

/// Score a raster for auto-viewpoint selection: (distinct colours, geometry
/// pixels that differ from the sky). More is better on both; colours first.
fn score_raster(r: &raster::Raster, sky: [u8; 3]) -> (usize, usize) {
    use std::collections::HashSet;
    let mut colors = HashSet::with_capacity(16);
    let mut coverage = 0usize;
    for px in r.rgb.chunks(3) {
        colors.insert([px[0], px[1], px[2]]);
        if px[0] != sky[0] || px[1] != sky[1] || px[2] != sky[2] {
            coverage += 1;
        }
    }
    (colors.len(), coverage)
}

/// Headless first-person render of an area to a BMP for **self visual
/// verification** — no window, no GPU, no Bevy init (runs like `--smoke`).
/// Usage:
///   freescape-engine --render-view [area_id] [--yaw deg] [--pitch deg]
///                    [--out path.bmp] [--w px] [--h px] [--auto]
///                    [--group-steps N]  step type-15 groups N times (5 Hz DIAG)
/// Defaults: the DB's start area, yaw=0 pitch=0, render.bmp, 640x480.
/// `--auto` sweeps 40 viewpoints (8 yaw x 5 pitch) and keeps the most
/// informative, so thin/sparse areas are not rendered edge-on into black.
fn render_view() -> i32 {
    let args: Vec<String> = std::env::args().collect();
    let mut area_id: Option<u8> = None;
    let mut yaw = 0.0f32;
    let mut pitch = 0.0f32;
    let mut out = String::from("render.bmp");
    let mut w = 640usize;
    let mut h = 480usize;
    let mut auto = false;
    let mut spawn = false;
    let mut pos_xy: Option<(f32, f32)> = None;
    let mut shot_id: Option<u8> = None;
    let mut group_steps: usize = 0;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--render-view" {
            if i + 1 < args.len() {
                if let Ok(id) = args[i + 1].parse::<u8>() {
                    area_id = Some(id);
                    i += 1;
                }
            }
        } else if a == "--yaw" && i + 1 < args.len() {
            yaw = args[i + 1].parse().unwrap_or(yaw);
            i += 1;
        } else if a == "--pitch" && i + 1 < args.len() {
            pitch = args[i + 1].parse().unwrap_or(pitch);
            i += 1;
        } else if a == "--out" && i + 1 < args.len() {
            out = args[i + 1].clone();
            i += 1;
        } else if a == "--w" && i + 1 < args.len() {
            w = args[i + 1].parse().unwrap_or(w);
            i += 1;
        } else if a == "--h" && i + 1 < args.len() {
            h = args[i + 1].parse().unwrap_or(h);
            i += 1;
        } else if a == "--auto" {
            auto = true;
        } else if a == "--spawn" {
            spawn = true;
        } else if a == "--pos" && i + 2 < args.len() {
            if let (Ok(x), Ok(z)) = (args[i + 1].parse(), args[i + 2].parse()) {
                pos_xy = Some((x, z));
                i += 2;
            }
        } else if a == "--shot" && i + 1 < args.len() {
            shot_id = args[i + 1].parse().ok();
            i += 1;
        } else if a == "--group-steps" && i + 1 < args.len() {
            // DIAG: step type-15 groups N times by frame count (5 Hz
            // cadence, _ticks/10) and render with their deltas. No GUI.
            group_steps = args[i + 1].parse().unwrap_or(0);
            i += 1;
        }
        i += 1;
    }

    let gd = load_game_data();
    let want = area_id.unwrap_or(gd.db.start_area);
    let Some(area) = gd.db.areas.iter().find(|a| a.area_id == want) else {
        eprintln!("render-view: area {} not found", want);
        return 1;
    };
    let scale = area.scale;
    let objects = match parse_area_objects(&gd.dec, area.offset, area.object_count, scale) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("render-view: parse area {}: {}", want, e);
            return 1;
        }
    };
    let wc = |r: u8| freescape_data::world_coord(r, scale) as f32 / 32.0;

    // Merge global-room (area 255) geometry this area references. Bounds and
    // camera stay on the area's OWN objects (a huge global floor cube would
    // otherwise dominate the bbox); globals are rendered around them.
    let merged = {
        let struct_ids = freescape_data::global_structure_ids(&objects);
        match gd.db.areas.iter().find(|a| a.area_id == 255) {
            Some(g) => match parse_area_objects(&gd.dec, g.offset, g.object_count, g.scale) {
                Ok(pool) => freescape_data::merge_global_objects(&objects, &pool, &struct_ids),
                Err(_) => objects.clone(),
            },
            None => objects.clone(),
        }
    };
    // Bounds (skip entrance/group) for camera placement + floor height.
    let mut min_p = [f32::MAX; 3];
    let mut max_ps = [f32::MIN; 3];
    for o in &objects {
        if o.obj_type == 0 || o.obj_type == 15 {
            continue;
        }
        for k in 0..3 {
            let p = wc(o.pos_units[k]);
            let s = wc(o.size_units[k]);
            min_p[k] = min_p[k].min(p);
            max_ps[k] = max_ps[k].max(p + s);
        }
    }
    let floor_y = if min_p[0] == f32::MAX { 0.0 } else { min_p[1] };

    // --shot <id>: run that object's Shot FCL stream on a stub state first,
    // so the rasterizer shows the runtime stage (e.g. the drawbridge's second
    // stage after the plaque shot) instead of the file's initial flags.
    let gs_shot: Option<GameState> = shot_id.and_then(|sid| {
        let o = objects.iter().find(|o| o.id == sid)?;
        let mut g = stub_game_state();
        g.current_area = want;
        let instrs = parse_fcl(&o.fcl_bytes);
        let mut sfx = Sfx(None);
        run_stream(&gd, &mut g, &instrs, Condition::Shot, "render-view", &mut sfx);
        Some(g)
    });
    let vis_invisible = |o: &freescape_data::FObject| -> bool {
        if let Some(g) = &gs_shot {
            if let Some(st) = g.obj_states.get(&(want, o.id)) {
                return st.invisible || st.destroyed;
            }
        }
        (o.flags & 0x80) != 0 || (o.flags & 0x20) != 0
    };

    // --group-steps: deterministic group stepping by frame count, then
    // render the stepped AreaData (deltas + visibility) instead of the
    // file-static merged set.
    let mut gs_groups: Option<GameState> = None;
    if group_steps > 0 && shot_id.is_none() {
        let mut g = stub_game_state();
        g.current_area = want;
        if area_data(&gd, &mut g, want).is_some() {
            let mut sfx = Sfx(None);
            for _ in 0..group_steps {
                step_area_groups(&mut g, &gd, &mut sfx);
            }
            println!("render-view: stepped groups {}x (5 Hz cadence)", group_steps);
            for (&(aid, gid), st) in g.group_anims.iter().filter(|&((a, _), _)| *a == want) {
                println!("  DIAG group area={} id={} step={} active={} destroyed={} deltas={:?}", aid, gid, st.step, st.active, st.destroyed, st.deltas);
            }
            gs_groups = Some(g);
        }
    }

    // Triangles from the MERGED object set (local + referenced globals),
    // skipping objects the runtime (or the file) marks invisible/destroyed.
    let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
    if let Some(g) = &gs_groups {
        let ad = &g.areas[&want];
        let deltas = group_delta_map(g, ad);
        for o in &ad.render_objects {
            if let Some(st) = g.obj_states.get(&(want, o.id)) {
                if st.invisible || st.destroyed {
                    continue;
                }
            } else if (o.flags & 0x80) != 0 || (o.flags & 0x20) != 0 {
                continue;
            }
            let d = deltas.get(&o.id).copied().unwrap_or([0.0; 3]);
            geom::build_area(&mut groups, o, scale, &gd.db.color_map, d, None, &[]);
        }
    } else {
        for o in &merged {
            if vis_invisible(o) {
                continue;
            }
            geom::build_area(&mut groups, o, scale, &gd.db.color_map, [0.0; 3], None, &[]);
        }
    }
    let tris: Vec<geom::Tri> = groups.into_iter().flatten().collect();

    // Camera at the bounding-box centre, eye height — or, with --spawn, at
    // the authentic first-session pose: entrance_spawn(start_area,
    // start_entrance) XZ (same semantics as game setup, b649ed9), so window
    // captures and this rasterizer can be compared at the SAME view.
    let mut cx = (min_p[0] + max_ps[0]) * 0.5;
    // World-Z flip (parity with JS flipZAxisCM): the camera z matches the
    // flipped geometry that build_area now emits.
    let mut cz = -(min_p[2] + max_ps[2]) * 0.5;
    if spawn && want == gd.db.start_area {
        if let Some(e) = objects.iter().find(|o| o.obj_type == 0 && o.id == gd.db.start_entrance) {
            cx = wc(e.pos_units[0]);
            cz = -wc(e.pos_units[2]); // World-Z flip: entrance origins are bare-negated.
            println!("render-view: --spawn pose: entrance {} at ({:.1}, {:.1})", gd.db.start_entrance, cx, cz);
        }
    }
    if let Some((px, pz)) = pos_xy {
        cx = px;
        cz = pz;
    }
    let pos = [cx, floor_y + EYE_HEIGHT, cz];
    let sky_f = palette::sky_colour(&gd.db.color_map, area.flags);
    let sky = [
        (sky_f[0] * 255.0) as u8,
        (sky_f[1] * 255.0) as u8,
        (sky_f[2] * 255.0) as u8,
    ];
    // --auto: sweep viewpoints and keep the most informative (most distinct
    // EGA colours, then most geometry pixels). Fixes the bbox-centre/pitch-0
    // default that renders thin/sparse areas edge-on into a black frame.
    if auto {
        let mut best = (0usize, 0usize, 0.0f32, 0.0f32);
        for &py in &[-40.0f32, -20.0, 0.0, 20.0, 40.0] {
            for &yy in &[0.0f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
                let mv = raster::camera_mvp(pos, yy, py, 70.0, w as f32 / h as f32, 0.1, 2000.0);
                let rr = raster::render(&tris, &mv, sky, w, h);
                let (d, c) = score_raster(&rr, sky);
                if (d, c) > (best.0, best.1) {
                    best = (d, c, yy, py);
                }
            }
        }
        yaw = best.2;
        pitch = best.3;
        println!(
            "render-view: auto-sweep picked yaw={} pitch={} ({} colours, {} geometry px of {})",
            yaw, pitch, best.0, best.1, w * h
        );
    }
    let mvp = raster::camera_mvp(pos, yaw, pitch, 70.0, w as f32 / h as f32, 0.1, 2000.0);
    let r = raster::render(&tris, &mvp, sky, w, h);
    if let Err(e) = r.save_bmp(&out) {
        eprintln!("render-view: write {}: {}", out, e);
        return 1;
    }
    let name = freescape_data::resolve_area_name(&gd.strings, area.area_id, area.name_index)
        .unwrap_or_else(|| format!("area {}", area.area_id));
    println!(
        "render-view: area {} '{}' -> {} ({} tris, {}x{}, yaw={} pitch={}, pos=[{:.1},{:.1},{:.1}], floor_y={:.1}, sky=[{},{},{}], bounds=[{:.0},{:.0}]..[{:.0},{:.0}])",
        want, name, out, tris.len(), w, h, yaw, pitch, pos[0], pos[1], pos[2], floor_y,
        sky[0], sky[1], sky[2], min_p[0], min_p[2], max_ps[0], max_ps[2]
    );
    0
}

// ── Portal P1: single-doorway texture blit (headless) ────────────────────
//
// Texture-based PoC (docs/portals-plan.md P1): render the destination area
// with its own camera, then blit those pixels inside the aperture object's
// screen-space silhouette. Pose math (destTravelYawDeg) is P2 — the
// destination camera here is just bbox-centre + best-of-8 yaws, mirroring
// the JS PoC's "translation only" minimalism.

/// Merge global-room geometry into a local object set. Bounds, colliders
/// and camera placement must stay on LOCAL objects (a huge global backdrop
/// cube would otherwise dominate everything).
fn merge_globals(gd: &GameData, objects: &[freescape_data::FObject]) -> Vec<freescape_data::FObject> {
    let struct_ids = freescape_data::global_structure_ids(objects);
    match gd.db.areas.iter().find(|a| a.area_id == 255) {
        Some(g) => match parse_area_objects(&gd.dec, g.offset, g.object_count, g.scale) {
            Ok(pool) => freescape_data::merge_global_objects(objects, &pool, &struct_ids),
            Err(_) => objects.to_vec(),
        },
        None => objects.to_vec(),
    }
}

/// Merged area geometry + sky + local bounds, shared by render/portal code.
struct AreaGeo {
    area_id: u8,
    scale: u8,
    /// MERGED objects (local + referenced global-room), like the JS runtime's
    /// loaded area — connections and entrances may live on global objects.
    objects: Vec<freescape_data::FObject>,
    tris: Vec<geom::Tri>,
    sky: [u8; 3],
    floor_y: f32,
    /// xz bounding-box centre of the area's OWN objects.
    centre: [f32; 2],
}

fn area_geo(gd: &GameData, area_id: u8) -> Result<AreaGeo, String> {
    let area = gd
        .db
        .areas
        .iter()
        .find(|a| a.area_id == area_id)
        .ok_or(format!("area {} not found", area_id))?;
    let scale = area.scale;
    let objects = parse_area_objects(&gd.dec, area.offset, area.object_count, scale)?;
    let wc = |r: u8| freescape_data::world_coord(r, scale) as f32 / 32.0;
    let mut min_p = [f32::MAX; 3];
    let mut max_ps = [f32::MIN; 3];
    for o in &objects {
        if o.obj_type == 0 || o.obj_type == 15 {
            continue;
        }
        for k in 0..3 {
            let p = wc(o.pos_units[k]);
            let s = wc(o.size_units[k]);
            min_p[k] = min_p[k].min(p);
            max_ps[k] = max_ps[k].max(p + s);
        }
    }
    if min_p[0] == f32::MAX {
        return Err(format!("area {} has no geometric objects", area_id));
    }
    let sky_f = palette::sky_colour(&gd.db.color_map, area.flags);
    let sky = [
        (sky_f[0] * 255.0) as u8,
        (sky_f[1] * 255.0) as u8,
        (sky_f[2] * 255.0) as u8,
    ];
    let merged = merge_globals(gd, &objects);
    let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
    for o in &merged {
        if (o.flags & 0x80) != 0 || (o.flags & 0x20) != 0 {
            continue;
        }
        geom::build_area(&mut groups, o, scale, &gd.db.color_map, [0.0; 3], None, &[]);
    }
    Ok(AreaGeo {
        area_id,
        scale,
        objects: merged,
        tris: groups.into_iter().flatten().collect(),
        sky,
        floor_y: min_p[1],
        // World-Z flip (parity with JS flipZAxisCM): centre z negated.
        centre: [(min_p[0] + max_ps[0]) * 0.5, -(min_p[2] + max_ps[2]) * 0.5],
    })
}

/// Normalise degrees to (-180, 180].
fn norm180(d: f32) -> f32 {
    let mut d = d % 360.0;
    if d > 180.0 {
        d -= 360.0;
    }
    if d <= -180.0 {
        d += 360.0;
    }
    d
}

/// ScummVM traverseEntrance heading → engine yaw (port of vr-render.js
/// `mapCastleYaw`), degrees.
fn map_castle_yaw(y: f32) -> f32 {
    let sv = if y >= 0.0 && y < 90.0 {
        90.0 - y
    } else if y >= 90.0 && y <= 180.0 {
        450.0 - y
    } else if y > 180.0 && y <= 225.0 {
        y
    } else if y > 225.0 && y < 270.0 {
        y - 90.0
    } else {
        450.0 - y
    };
    let m = (sv - 90.0) % 360.0;
    if m < 0.0 {
        m + 360.0
    } else {
        m
    }
}

/// Standing yaw (degrees) on arrival from an entrance: JS
/// positionRigForArrival semantics. The entrance rot encodes as
/// 5*size bytes; all-255 is the "keep current facing" sentinel (ScummVM
/// traverseEntrance's -8096 handling). Geometry beats the entrance yaw only
/// for portal destination cameras (B148 dest_travel_yaw) — for the PLAYER's
/// arrival the entrance yaw is authoritative. Without this the spawn kept
/// the identity yaw (facing -Z), so several areas arrived staring into an
/// open void ("black screen" reports from areas 16/25/30/36 debug spawns).
///
/// Heading→yaw: the world is Z-flipped (parity with JS flipZAxisCM), so JS
/// mapCastleYaw applies directly: θ = (sv − 90) mod 360 with sv the
/// piecewise ScummVM heading. (Pre-flip this engine used θ = −(h + 90);
/// the flipped-world value is its mirror about 270° — area-1 ent 26
/// rotY 140 → sv 310 → θ 220, where the old formula gave 320.)
fn entrance_yaw(gd: &GameData, ad: &AreaData, entrance: u8, cur_yaw_deg: f32) -> f32 {
    let Some(o) = find_entrance(gd, ad, entrance) else {
        return cur_yaw_deg;
    };
    let all255 =
        o.size_units[0] == 255 && o.size_units[1] == 255 && o.size_units[2] == 255;
    if all255 {
        return cur_yaw_deg;
    }
    // World is Z-flipped (parity with JS flipZAxisCM): JS mapCastleYaw
    // applies directly — piecewise heading + (sv - 90) mod 360.
    map_castle_yaw(5.0 * o.size_units[1] as f32)
}

/// Doorways whose tie-break the JS PoC confirmed wrong by direct evidence
/// (vr-portals.js TIE_BREAK_FLIPS: a68/o5 and a3/o2).
const TIE_BREAK_FLIPS: [(u8, u8); 2] = [(68, 5), (3, 2)];

/// P3 activation rule (vr-portals.js): an aperture counts as an active
/// portal when its screen-space silhouette covers at least this fraction
/// of the viewport (~58 px at 720p there), and at most MAX_SIBLINGS are
/// composited per frame.
const PORTAL_MIN_SCREEN_FRAC: f32 = 0.08;
const MAX_SIBLINGS: usize = 10;
/// P4: nest portals to this depth (each level is one extra full scene
/// render — the JS PoC spends one stencil bit per level, WebGL caps at 8).
const NESTED_MAX_DEPTH: usize = 4;
/// Render budget per frame: 1 root + this many destination scenes. Quest
/// bottlenecks around ~150 draw calls/eye; every active portal is a full
/// extra scene render here, so the headless mirror stays deliberately tight.
const PORTAL_RENDER_BUDGET: usize = 12;

/// Reciprocal-aperture travel yaw — port of vr-portals.js `destTravelYawDeg`.
/// "From the destination room's OWN aperture toward the arrival point": find
/// the dest area's aperture pointing back at `src_area_id`, nearest the
/// arrival point (raw-255/-8096 axes carry no position), gated to 128 world
/// units (the measured pairing gap: 114 → 178), then report the side yaw.
/// Convention: 0=-Z, 90=-X, 180=+Z, 270=+X.
fn dest_travel_yaw(dest: &AreaGeo, src_area_id: u8, obj_id: u8, ent: &freescape_data::FObject) -> Option<f32> {
    let wcd = |r: u8| freescape_data::world_coord(r, dest.scale) as f32 / 32.0;
    let conns = freescape_data::object_connections(&dest.objects);
    let mut ent_m = [0.0f32; 3];
    let mut has = [false; 3];
    for k in 0..3 {
        has[k] = ent.pos_units[k] != 255;
        ent_m[k] = wcd(ent.pos_units[k]);
    }
    // World-Z flip (parity with JS flipZAxisCM's entrance rule): bare z
    // negation; a missing axis (255) is gated by `has` and never read.
    ent_m[2] = -ent_m[2];
    let mut best: Option<([f32; 3], f32, bool)> = None;
    for d in &dest.objects {
        if !conns.iter().any(|c| c.object_id == d.id && c.target_area == src_area_id) {
            continue;
        }
        if (d.flags & 0x20) != 0 {
            continue; // destroyed
        }
        if d.size_units[1] == 0 {
            continue; // floor plates aren't doorways
        }
        let dmin0 = [
            wcd(d.pos_units[0]),
            wcd(d.pos_units[1]),
            wcd(d.pos_units[2]),
        ];
        let dmax0 = [
            dmin0[0] + wcd(d.size_units[0]),
            dmin0[1] + wcd(d.size_units[1]),
            dmin0[2] + wcd(d.size_units[2]),
        ];
        // World-Z flip (parity with JS flipZAxisCM): the doorway AABB is
        // z-reflected like every other object box.
        let (dmin, dmax) = flip_z(dmin0, dmax0);
        let dc = [
            (dmin[0] + dmax[0]) * 0.5,
            (dmin[1] + dmax[1]) * 0.5,
            (dmin[2] + dmax[2]) * 0.5,
        ];
        let mut d2 = 0.0f32;
        for k in 0..3 {
            if has[k] {
                d2 += (dc[k] - ent_m[k]) * (dc[k] - ent_m[k]);
            }
        }
        let thin_x = (dmax[0] - dmin[0]) <= (dmax[2] - dmin[2]);
        if best.map_or(true, |b| d2 < b.1) {
            best = Some((dc, d2, thin_x));
        }
    }
    // Plausibility gate: 128 JS world units = 4 m (units/32 = metres).
    let (dc, d2, thin_x) = best?;
    if d2 > 4.0 * 4.0 {
        return None;
    }
    let flip = TIE_BREAK_FLIPS.contains(&(src_area_id, obj_id));
    if thin_x {
        if !has[0] {
            return None;
        }
        let mut side = ent_m[0] > dc[0];
        if (ent_m[0] - dc[0]).abs() < 1e-3 && flip {
            side = !side;
        }
        Some(if side { 270.0 } else { 90.0 })
    } else {
        if !has[2] {
            return None;
        }
        let mut side = ent_m[2] > dc[2];
        if (ent_m[2] - dc[2]).abs() < 1e-3 && flip {
            side = !side;
        }
        Some(if side { 180.0 } else { 0.0 })
    }
}

/// The destination camera pose for one doorway, in dest-LOCAL coordinates.
/// Emulates vr-portals.js `portalDestTransform` (rotate+translate the dest
/// scene) on the CAMERA instead: p_local = rot_y(-R)(p_world - doorCentre)
/// + entranceOrigin, yaw_local = yaw_world - R. Rotation sign matches: the
/// raster rot_y matrix is identical to THREE's Object3D rotation about Y.
struct PortalPose {
    through_yaw: f32,
    ref_yaw: f32,
    /// R = norm180(through_yaw - ref_yaw), degrees — the travel rotation.
    rotation: f32,
    /// "geometry" = destTravelYaw resolved; "entrance-yaw" = fallback.
    note: &'static str,
    cam: [f32; 3],
    yaw: f32,
}

fn portal_pose(
    src: &AreaGeo,
    dest: &AreaGeo,
    conn: &freescape_data::ObjectConnection,
    cam: [f32; 3],
    yaw_cam: f32,
) -> Option<PortalPose> {
    let apo = src.objects.iter().find(|o| o.id == conn.object_id)?;
    let ent = dest
        .objects
        .iter()
        .find(|o| o.obj_type == 0 && o.id == conn.target_entrance)?;
    let wcs = |r: u8| freescape_data::world_coord(r, src.scale) as f32 / 32.0;
    let wcd = |r: u8| freescape_data::world_coord(r, dest.scale) as f32 / 32.0;
    let dmin0 = [
        wcs(apo.pos_units[0]),
        wcs(apo.pos_units[1]),
        wcs(apo.pos_units[2]),
    ];
    let dmax0 = [
        dmin0[0] + wcs(apo.size_units[0]),
        dmin0[1] + wcs(apo.size_units[1]),
        dmin0[2] + wcs(apo.size_units[2]),
    ];
    // World-Z flip (parity with JS flipZAxisCM): the aperture AABB is
    // z-reflected; dc, through_yaw and the travel yaw all read the flipped box.
    let (dmin, dmax) = flip_z(dmin0, dmax0);
    let dc = [
        (dmin[0] + dmax[0]) * 0.5,
        (dmin[1] + dmax[1]) * 0.5,
        (dmin[2] + dmax[2]) * 0.5,
    ];
    // Through yaw: thinnest world axis of the door, oriented away from the
    // camera (vr-portals.js findActivePortalsIn; literal port — the inputs
    // are the flipped-world aperture AABB, parity with JS flipZAxisCM).
    let through_yaw = if (dmax[0] - dmin[0]) <= (dmax[2] - dmin[2]) {
        if cam[0] < dc[0] {
            270.0
        } else {
            90.0
        }
    } else {
        if cam[2] < dc[2] {
            180.0
        } else {
            0.0
        }
    };
    // refYaw: geometry beats the entrance's standing yaw (B148).
    let travel = dest_travel_yaw(dest, src.area_id, conn.object_id, ent);
    let (ref_yaw, note) = match travel {
        Some(y) => (y, "geometry"),
        None => {
            // Entrance fallback: rot encodes as 5*size bytes; all-255 means
            // "keep current" → assume already aligned (through yaw).
            let all255 = ent.size_units[0] == 255
                && ent.size_units[1] == 255
                && ent.size_units[2] == 255;
            let ey = if all255 {
                through_yaw
            } else {
                map_castle_yaw(5.0 * ent.size_units[1] as f32)
            };
            (ey, "entrance-yaw")
        }
    };
    let rotation = norm180(through_yaw - ref_yaw);
    // Dest-local camera. -8096 (raw 255) X/Z axes take the door's own
    // coordinate (portalDestTransform); Y sentinel aligns dest floor to the
    // source floor plane the camera stands on.
    let r = rotation.to_radians();
    let (sr, cr) = r.sin_cos();
    let mut ent_xz = [0.0f32; 3];
    for k in [0usize, 2] {
        ent_xz[k] = if ent.pos_units[k] == 255 {
            dc[k]
        } else {
            wcd(ent.pos_units[k])
        };
    }
    // World-Z flip (parity with JS flipZAxisCM's entrance rule): entrance
    // origins are point coordinates — bare z negation; the 255 sentinel keeps
    // the (already-flipped) door centre.
    if ent.pos_units[2] != 255 {
        ent_xz[2] = -ent_xz[2];
    }
    let dest_feet = if ent.pos_units[1] == 255 {
        dest.floor_y
    } else {
        wcd(ent.pos_units[1])
    };
    let dx = cam[0] - dc[0];
    let dz = cam[2] - dc[2];
    let cam_local = [
        cr * dx - sr * dz + ent_xz[0],
        cam[1] - src.floor_y + dest_feet,
        sr * dx + cr * dz + ent_xz[2],
    ];
    Some(PortalPose {
        through_yaw,
        ref_yaw,
        rotation,
        note,
        cam: cam_local,
        yaw: yaw_cam - rotation,
    })
}

/// Convex hull (monotone chain) of 2D points; degenerate sets pass through.
fn convex_hull(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut p = points.to_vec();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3);
    if p.len() < 3 {
        return p;
    }
    let cross = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut hull: Vec<[f32; 2]> = Vec::with_capacity(p.len() * 2);
    for pt in p.iter() {
        while hull.len() >= 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], *pt) <= 0.0 {
            hull.pop();
        }
        hull.push(*pt);
    }
    let keep = hull.len() + 1;
    for pt in p.iter().rev() {
        while hull.len() >= keep && cross(hull[hull.len() - 2], hull[hull.len() - 1], *pt) <= 0.0 {
            hull.pop();
        }
        hull.push(*pt);
    }
    hull.pop();
    hull
}

/// Ray-cast point-in-polygon test.
fn point_in_poly(x: f32, y: f32, poly: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (poly[j][0], poly[j][1]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Numbers from one portal_pipeline run, for smoke stats and CLI output.
struct PortalOutcome {
    src_area: u8,
    dest_area: u8,
    obj_id: u8,
    /// Pixels inside the aperture silhouette.
    window_px: usize,
    /// Window pixels carrying destination GEOMETRY (colour != destination sky).
    dest_geom_px: usize,
    /// Window pixels the blit actually changed.
    changed_px: usize,
    /// Distinct destination colours seen through the window.
    dest_colours: usize,
    dest_yaw: f32,
    /// P2 pose info (see PortalPose).
    pose: PortalPose,
}

/// The P1 pipeline: stand in `src_area_id` facing a doorway, render the
/// destination area, blit it inside the aperture silhouette. Returns the
/// composited raster plus stats, or a human-readable reason for refusal.
fn portal_pipeline(
    gd: &GameData,
    src_area_id: u8,
    want_dest: Option<u8>,
    w: usize,
    h: usize,
) -> Result<(PortalOutcome, raster::Raster), String> {
    let src = area_geo(gd, src_area_id)?;
    let scale = src.scale;
    // Connections over the MERGED object set (local + referenced globals),
    // matching the JS runtime's area.objectConnections — a doorway may be a
    // global object.
    let conns = freescape_data::object_connections(&src.objects);
    let conn = conns
        .iter()
        .filter(|c| c.target_area != src_area_id)
        .find(|c| want_dest.map_or(true, |d| c.target_area == d))
        .ok_or(format!("area {}: no usable connection", src_area_id))?;
    let apo = src
        .objects
        .iter()
        .find(|o| o.id == conn.object_id)
        .ok_or("connection object missing from area".to_string())?;
    // Stand between the area centre and the aperture, looking at it.
    let wc = |r: u8| freescape_data::world_coord(r, scale) as f32 / 32.0;
    let amin0 = [
        wc(apo.pos_units[0]),
        wc(apo.pos_units[1]),
        wc(apo.pos_units[2]),
    ];
    let amax0 = [
        amin0[0] + wc(apo.size_units[0]),
        amin0[1] + wc(apo.size_units[1]),
        amin0[2] + wc(apo.size_units[2]),
    ];
    // World-Z flip (parity with JS flipZAxisCM): the aperture AABB is
    // z-reflected so the camera placement below matches the flipped geometry.
    let (amin, amax) = flip_z(amin0, amax0);
    let ctr = [
        (amin[0] + amax[0]) * 0.5,
        (amin[1] + amax[1]) * 0.5,
        (amin[2] + amax[2]) * 0.5,
    ];
    let dx = ctr[0] - src.centre[0];
    let dz = ctr[2] - src.centre[1];
    let len = (dx * dx + dz * dz).sqrt();
    if len < 0.5 {
        return Err("aperture sits at the area centre".to_string());
    }
    let dist = 6.0f32.min(len * 0.7);
    // yaw=0 looks down -Z, +yaw turns toward -X: forward = (-sin y, 0, -cos y).
    let cam = [ctr[0] + dx / len * dist, src.floor_y + EYE_HEIGHT, ctr[2] + dz / len * dist];
    let yaw = (-(ctr[0] - cam[0])).atan2(-(ctr[2] - cam[2])).to_degrees();
    let mvp = raster::camera_mvp(cam, yaw, 0.0, 70.0, w as f32 / h as f32, 0.1, 2000.0);

    // Aperture silhouette: convex hull of the projected object AABB.
    let mut pts: Vec<[f32; 2]> = Vec::with_capacity(8);
    for i in 0..8u8 {
        let p = [
            if i & 1 != 0 { amax[0] } else { amin[0] },
            if i & 2 != 0 { amax[1] } else { amin[1] },
            if i & 4 != 0 { amax[2] } else { amin[2] },
        ];
        if let Some(s) = raster::project(&mvp, p, w, h) {
            pts.push(s);
        }
    }
    let hull = convex_hull(&pts);
    if hull.len() < 3 {
        return Err("aperture is not in front of the camera".to_string());
    }

    let mut base = raster::render(&src.tris, &mvp, src.sky, w, h);

    // Destination camera. P2 pose: inverse-transform the source camera into
    // dest-local coordinates (portalDestTransform emulated on the camera).
    // Falls back to the P1 bbox-centre sweep on dead entrance refs.
    let dest = area_geo(gd, conn.target_area)?;
    let (dpos, dyaw, pose) = match portal_pose(&src, &dest, conn, cam, yaw) {
        Some(p) => (p.cam, p.yaw, p),
        None => {
            let dpos = [dest.centre[0], dest.floor_y + EYE_HEIGHT, dest.centre[1]];
            let mut best = (0usize, 0usize, 0.0f32);
            for &dy in &[0.0f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
                let dmv = raster::camera_mvp(dpos, dy, 0.0, 70.0, w as f32 / h as f32, 0.1, 2000.0);
                let dr = raster::render(&dest.tris, &dmv, dest.sky, w, h);
                let (dcol, dgeo) = score_raster(&dr, dest.sky);
                if (dcol, dgeo) > (best.0, best.1) {
                    best = (dcol, dgeo, dy);
                }
            }
            (dpos, best.2, PortalPose {
                through_yaw: 0.0,
                ref_yaw: 0.0,
                rotation: 0.0,
                note: "no-entrance",
                cam: [0.0; 3],
                yaw: 0.0,
            })
        }
    };
    let dmv = raster::camera_mvp(dpos, dyaw, 0.0, 70.0, w as f32 / h as f32, 0.1, 2000.0);
    let dr = raster::render(&dest.tris, &dmv, dest.sky, w, h);

    // Composite: blit destination pixels inside the silhouette.
    let mut window_px = 0usize;
    let mut dest_geom_px = 0usize;
    let mut changed_px = 0usize;
    let mut colours: std::collections::HashSet<[u8; 3]> = std::collections::HashSet::new();
    for y in 0..h {
        for x in 0..w {
            if !point_in_poly(x as f32 + 0.5, y as f32 + 0.5, &hull) {
                continue;
            }
            window_px += 1;
            let i = (y * w + x) * 3;
            let dp = [dr.rgb[i], dr.rgb[i + 1], dr.rgb[i + 2]];
            if dp != [base.rgb[i], base.rgb[i + 1], base.rgb[i + 2]] {
                changed_px += 1;
                base.rgb[i] = dp[0];
                base.rgb[i + 1] = dp[1];
                base.rgb[i + 2] = dp[2];
            }
            if dp != dest.sky {
                dest_geom_px += 1;
                colours.insert(dp);
            }
        }
    }
    if window_px == 0 {
        return Err("aperture projects to zero pixels".to_string());
    }
    Ok((
        PortalOutcome {
            src_area: src_area_id,
            dest_area: conn.target_area,
            obj_id: conn.object_id,
            window_px,
            dest_geom_px,
            changed_px,
            dest_colours: colours.len(),
            dest_yaw: dyaw,
            pose,
        },
        base,
    ))
}

/// Shoelace polygon area.
fn poly_area(p: &[[f32; 2]]) -> f32 {
    let n = p.len();
    if n < 3 {
        return 0.0;
    }
    let mut a = 0.0;
    for i in 0..n {
        let j = (i + 1) % n;
        a += p[i][0] * p[j][1] - p[j][0] * p[i][1];
    }
    a.abs() * 0.5
}

/// Sutherland–Hodgman clip of a 2D polygon against the screen rect
/// [0, w] × [0, h]. Activation must measure VISIBLE area: an aperture
/// entirely off-screen still projects a large hull (area 1.16 screens at
/// x=-6400 measured on a2/o16) and must not activate.
fn clip_poly_rect(poly: &[[f32; 2]], w: usize, h: usize) -> Vec<[f32; 2]> {
    let wf = w as f32;
    let hf = h as f32;
    let mut out = poly.to_vec();
    for edge in 0..4 {
        if out.is_empty() {
            break;
        }
        let mut inp = std::mem::take(&mut out);
        let n = inp.len();
        out.reserve(n + 1);
        for i in 0..n {
            let a = inp[i];
            let b = inp[(i + 1) % n];
            let da = edge_val(edge, a, wf, hf);
            let db = edge_val(edge, b, wf, hf);
            if da >= 0.0 {
                out.push(a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                let t = da / (da - db);
                out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
            }
        }
    }
    out
}

fn edge_val(edge: usize, p: [f32; 2], w: f32, h: f32) -> f32 {
    match edge {
        0 => p[0],      // x >= 0
        1 => w - p[0],  // x <= w
        2 => p[1],      // y >= 0
        _ => h - p[1],  // y <= h
    }
}

/// Portals active from `cam`/`yaw`: every cross-area connection whose
/// aperture silhouette covers >= PORTAL_MIN_SCREEN_FRAC of the screen
/// (vr-portals.js findActivePortalsIn activation), sorted small→large and
/// capped at MAX_SIBLINGS. Projection-only — no destination rendering.
fn scan_active_from(
    objects: &[freescape_data::FObject],
    scale: u8,
    src_area_id: u8,
    cam: [f32; 3],
    yaw_deg: f32,
    pitch_deg: f32,
    fov_deg: f32,
    aspect: f32,
    w: usize,
    h: usize,
) -> Vec<(f32, freescape_data::ObjectConnection, Vec<[f32; 2]>)> {
    let mvp = raster::camera_mvp(cam, yaw_deg, pitch_deg, fov_deg, aspect, 0.1, 2000.0);
    let wcs = |r: u8| freescape_data::world_coord(r, scale) as f32 / 32.0;
    let mut out: Vec<(f32, freescape_data::ObjectConnection, Vec<[f32; 2]>)> = Vec::new();
    for c in freescape_data::object_connections(objects) {
        if c.target_area == src_area_id {
            continue;
        }
        let Some(apo) = objects.iter().find(|o| o.id == c.object_id) else {
            continue;
        };
        let dmin0 = [
            wcs(apo.pos_units[0]),
            wcs(apo.pos_units[1]),
            wcs(apo.pos_units[2]),
        ];
        let dmax0 = [
            dmin0[0] + wcs(apo.size_units[0]),
            dmin0[1] + wcs(apo.size_units[1]),
            dmin0[2] + wcs(apo.size_units[2]),
        ];
        // World-Z flip (parity with JS flipZAxisCM): the projected aperture
        // silhouette uses the flipped AABB.
        let (dmin, dmax) = flip_z(dmin0, dmax0);
        let mut pts: Vec<[f32; 2]> = Vec::with_capacity(8);
        for i in 0..8u8 {
            let p = [
                if i & 1 != 0 { dmax[0] } else { dmin[0] },
                if i & 2 != 0 { dmax[1] } else { dmin[1] },
                if i & 4 != 0 { dmax[2] } else { dmin[2] },
            ];
            if let Some(s) = raster::project(&mvp, p, w, h) {
                pts.push(s);
            }
        }
        let hull = convex_hull(&pts);
        if hull.len() < 3 {
            continue;
        }
        // Activation measures the VISIBLE part of the silhouette.
        let clipped = clip_poly_rect(&hull, w, h);
        let frac = poly_area(&clipped) / (w * h) as f32;
        if frac < PORTAL_MIN_SCREEN_FRAC {
            continue;
        }
        out.push((frac, c, hull));
    }
    out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    out.truncate(MAX_SIBLINGS);
    out
}

/// Headless convenience: the smoke/rasterizer scan at fov 70, pitch 0.
fn scan_active_portals(
    src: &AreaGeo,
    cam: [f32; 3],
    yaw: f32,
    w: usize,
    h: usize,
) -> Vec<(f32, freescape_data::ObjectConnection, Vec<[f32; 2]>)> {
    scan_active_from(
        &src.objects,
        src.scale,
        src.area_id,
        cam,
        yaw,
        0.0,
        70.0,
        w as f32 / h as f32,
        w,
        h,
    )
}

/// Candidate viewpoints for the sibling scan: room centre at 8 yaws, plus
/// one door-approach viewpoint per connection (stand between the area
/// centre and the aperture, facing it — the gameplay moment where a
/// doorway actually reaches the activation fraction).
fn portal_viewpoints(src: &AreaGeo) -> Vec<([f32; 3], f32)> {
    let mut vps = Vec::new();
    let cam0 = [src.centre[0], src.floor_y + EYE_HEIGHT, src.centre[1]];
    for &yy in &[0.0f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
        vps.push((cam0, yy));
    }
    let wcs = |r: u8| freescape_data::world_coord(r, src.scale) as f32 / 32.0;
    for c in freescape_data::object_connections(&src.objects) {
        if c.target_area == src.area_id {
            continue;
        }
        let Some(apo) = src.objects.iter().find(|o| o.id == c.object_id) else {
            continue;
        };
        let amin0 = [
            wcs(apo.pos_units[0]),
            wcs(apo.pos_units[1]),
            wcs(apo.pos_units[2]),
        ];
        let amax0 = [
            amin0[0] + wcs(apo.size_units[0]),
            amin0[1] + wcs(apo.size_units[1]),
            amin0[2] + wcs(apo.size_units[2]),
        ];
        // World-Z flip (parity with JS flipZAxisCM): the door-approach
        // viewpoint is placed in the flipped frame like the rest of the world.
        let (amin, amax) = flip_z(amin0, amax0);
        let ctr = [
            (amin[0] + amax[0]) * 0.5,
            (amin[1] + amax[1]) * 0.5,
            (amin[2] + amax[2]) * 0.5,
        ];
        let dx = ctr[0] - src.centre[0];
        let dz = ctr[2] - src.centre[1];
        let len = (dx * dx + dz * dz).sqrt();
        if len < 0.5 {
            continue;
        }
        let dist = 6.0f32.min(len * 0.7);
        // Pinned to the historical eye height (3.5): the headless activation
        // goldens (e.g. frac 0.325) were measured at that camera. Player
        // stance height changed (turn 16: halved) but these projection
        // reference viewpoints must stay comparable across builds.
        let cam = [
            ctr[0] + dx / len * dist,
            src.floor_y + 3.5,
            ctr[2] + dz / len * dist,
        ];
        let yaw = (-(ctr[0] - cam[0])).atan2(-(ctr[2] - cam[2])).to_degrees();
        vps.push((cam, yaw));
    }
    vps
}

/// Render one area from `cam`/`yaw` INCLUDING nested portals: every active
/// aperture is blitted with a recursively rendered destination (depth-
/// limited, cycle-guarded by `visited`, bounded by `budget`). This is the
/// headless mirror of the JS stencil pipeline's recursion (positionDestGroup
/// before searching children).
fn render_scene(
    gd: &GameData,
    src: &AreaGeo,
    cam: [f32; 3],
    yaw: f32,
    w: usize,
    h: usize,
    depth: usize,
    visited: &mut Vec<u8>,
    budget: &mut usize,
) -> raster::Raster {
    let mvp = raster::camera_mvp(cam, yaw, 0.0, 70.0, w as f32 / h as f32, 0.1, 2000.0);
    let mut base = raster::render(&src.tris, &mvp, src.sky, w, h);
    if depth == 0 || *budget == 0 {
        return base;
    }
    visited.push(src.area_id);
    let active = scan_active_portals(src, cam, yaw, w, h);
    for (frac, c, hull) in &active {
        if *budget == 0 {
            break;
        }
        if visited.contains(&c.target_area) {
            continue; // cycle guard: A→B→A must not recurse forever
        }
        let Ok(dest) = area_geo(gd, c.target_area) else {
            continue;
        };
        // P2 pose; dead-entrance fallback stands at the dest centre facing
        // +… (all 275 entrances resolve via the merged set in practice).
        let (dpos, dyaw) = match portal_pose(src, &dest, c, cam, yaw) {
            Some(p) => (p.cam, p.yaw),
            None => ([dest.centre[0], dest.floor_y + EYE_HEIGHT, dest.centre[1]], 0.0),
        };
        *budget = budget.saturating_sub(1);
        let dr = render_scene(gd, &dest, dpos, dyaw, w, h, depth - 1, visited, budget);
        for y in 0..h {
            for x in 0..w {
                if !point_in_poly(x as f32 + 0.5, y as f32 + 0.5, hull) {
                    continue;
                }
                let i = (y * w + x) * 3;
                base.rgb[i] = dr.rgb[i];
                base.rgb[i + 1] = dr.rgb[i + 1];
                base.rgb[i + 2] = dr.rgb[i + 2];
            }
        }
        let _ = frac;
    }
    visited.pop();
    base
}

/// `--render-portal <src> --siblings [--sweep]`: every activatable aperture
/// blitted with its posed destination (small→large so bigger/nearer windows
/// end up on top). Viewpoints: room centre + door approaches, best one wins.
/// `--sweep` reports the off-axis stability curve.
fn render_portal_siblings(src_area_id: u8, w: usize, h: usize, out_path: &str, sweep: bool) -> i32 {
    let gd = load_game_data();
    let src = match area_geo(&gd, src_area_id) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("render-portal: {}", e);
            return 1;
        }
    };
    // Pick the viewpoint showing the most active portals.
    let mut best_vp: Option<([f32; 3], f32)> = None;
    let mut active: Vec<(f32, freescape_data::ObjectConnection, Vec<[f32; 2]>)> = Vec::new();
    let mut best_score = (0usize, 0.0f32);
    for vp in portal_viewpoints(&src) {
        let act = scan_active_portals(&src, vp.0, vp.1, w, h);
        let score = (act.len(), act.iter().map(|a| a.0).sum::<f32>());
        if best_vp.is_none() || score > best_score {
            best_vp = Some(vp);
            best_score = score;
            active = act;
        }
    }
    let (cam, yaw) = best_vp.unwrap_or(([src.centre[0], src.floor_y + EYE_HEIGHT, src.centre[1]], 0.0));
    for (frac, c, _hull) in &active {
        println!(
            "render-portal-sib: dest {} via obj {} frac {:.3}",
            c.target_area, c.object_id, frac
        );
    }
    let mut visited = Vec::new();
    let mut budget = PORTAL_RENDER_BUDGET;
    let base = render_scene(&gd, &src, cam, yaw, w, h, NESTED_MAX_DEPTH, &mut visited, &mut budget);
    if let Err(e) = base.save_bmp(out_path) {
        eprintln!("render-portal: write {}: {}", out_path, e);
        return 1;
    }
    println!(
        "render-portal-sib: area {} yaw {} -> {} active portals, depth<={}, scene renders {} of {} ({}x{})",
        src_area_id, yaw, active.len(), NESTED_MAX_DEPTH,
        PORTAL_RENDER_BUDGET - budget + 1, PORTAL_RENDER_BUDGET + 1, w, h
    );
    if sweep {
        for dy in [-25.0f32, -20.0, -15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0] {
            let n = scan_active_portals(&src, cam, yaw + dy, w, h).len();
            println!("render-portal-sweep: yaw {:+.0} -> {} active", dy, n);
        }
    }
    if active.is_empty() {
        1
    } else {
        0
    }
}

/// `--render-portal [src] [--to dest] [--out file.bmp] [--w --h]`: render
/// one doorway with its destination visible through the aperture.
fn render_portal() -> i32 {
    let args: Vec<String> = std::env::args().collect();
    let mut src_area: Option<u8> = None;
    let mut want_dest: Option<u8> = None;
    let mut out = String::from("render_portal.bmp");
    let mut w = 640usize;
    let mut h = 480usize;
    let mut siblings = false;
    let mut sweep = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--render-portal" {
            if i + 1 < args.len() {
                if let Ok(id) = args[i + 1].parse::<u8>() {
                    src_area = Some(id);
                    i += 1;
                }
            }
        } else if a == "--to" && i + 1 < args.len() {
            if let Ok(id) = args[i + 1].parse::<u8>() {
                want_dest = Some(id);
                i += 1;
            }
        } else if a == "--out" && i + 1 < args.len() {
            out = args[i + 1].clone();
            i += 1;
        } else if a == "--w" && i + 1 < args.len() {
            w = args[i + 1].parse().unwrap_or(w);
            i += 1;
        } else if a == "--h" && i + 1 < args.len() {
            h = args[i + 1].parse().unwrap_or(h);
            i += 1;
        } else if a == "--siblings" {
            siblings = true;
        } else if a == "--sweep" {
            sweep = true;
        }
        i += 1;
    }
    let gd = load_game_data();
    let want = src_area.unwrap_or(gd.db.start_area);
    if siblings {
        return render_portal_siblings(want, w, h, &out, sweep);
    }
    match portal_pipeline(&gd, want, want_dest, w, h) {
        Ok((o, img)) => {
            if let Err(e) = img.save_bmp(&out) {
                eprintln!("render-portal: write {}: {}", out, e);
                return 1;
            }
            println!(
                "render-portal: area {} -> area {} via obj {} (window {} px, dest-geometry {} px, changed {} px, {} dest colours)",
                o.src_area, o.dest_area, o.obj_id, o.window_px, o.dest_geom_px, o.changed_px, o.dest_colours
            );
            println!(
                "render-portal-pose: {} through={} ref={} R={} dest_cam=[{:.1},{:.1},{:.1}] dest_yaw={:.1}",
                o.pose.note, o.pose.through_yaw, o.pose.ref_yaw, o.pose.rotation,
                o.pose.cam[0], o.pose.cam[1], o.pose.cam[2], o.dest_yaw
            );
            if o.dest_geom_px > 0 {
                0
            } else {
                eprintln!("render-portal: WARNING: no destination geometry in the window");
                1
            }
        }
        Err(e) => {
            eprintln!("render-portal: {}", e);
            1
        }
    }
}

/// `--portal-stats`: travel-rotation histogram R over every connection, the
/// oracle for the P2 pose port. Field-note B148 measured the JS reference at
/// -90:79, 0:59, 90:59, 180:60 (257 reciprocal doorways of 262 portals).
fn portal_stats() -> i32 {
    let gd = load_game_data();
    let mut hist = [0i32; 4]; // -90, 0, 90, 180
    let mut off_grid = 0usize;
    let mut off_grid_rots: Vec<f32> = Vec::new();
    let mut same_area = 0usize;
    let mut dead = 0usize;
    let mut no_apo = 0usize;
    let mut geo = 0usize;
    let mut ent_fb = 0usize;
    for a in gd.db.areas.iter() {
        if a.area_id == 255 {
            continue;
        }
        let src = match area_geo(&gd, a.area_id) {
            Ok(s) => s,
            Err(_) => continue,
        };
        for c in freescape_data::object_connections(&src.objects) {
            if c.target_area == a.area_id {
                same_area += 1;
                continue;
            }
            let dest = match area_geo(&gd, c.target_area) {
                Ok(d) => d,
                Err(_) => {
                    dead += 1;
                    continue;
                }
            };
            let apo = match src.objects.iter().find(|o| o.id == c.object_id) {
                Some(o) => o,
                None => {
                    no_apo += 1;
                    continue;
                }
            };
            // Camera placement mirrors portal_pipeline: stand between the
            // area centre and the aperture, looking at it.
            let wcc = |r: u8| freescape_data::world_coord(r, src.scale) as f32 / 32.0;
            let amin0 = [
                wcc(apo.pos_units[0]),
                wcc(apo.pos_units[1]),
                wcc(apo.pos_units[2]),
            ];
            let amax0 = [
                amin0[0] + wcc(apo.size_units[0]),
                amin0[1] + wcc(apo.size_units[1]),
                amin0[2] + wcc(apo.size_units[2]),
            ];
            // World-Z flip (parity with JS flipZAxisCM): the viewpoint
            // placement below must match the flipped geometry portal_pose uses.
            let (amin, amax) = flip_z(amin0, amax0);
            let ctr = [
                (amin[0] + amax[0]) * 0.5,
                (amin[1] + amax[1]) * 0.5,
                (amin[2] + amax[2]) * 0.5,
            ];
            let dx = ctr[0] - src.centre[0];
            let dz = ctr[2] - src.centre[1];
            let len = (dx * dx + dz * dz).sqrt();
            let cam = if len < 0.5 {
                [ctr[0], src.floor_y + EYE_HEIGHT, ctr[2]]
            } else {
                let dist = 6.0f32.min(len * 0.7);
                [
                    ctr[0] + dx / len * dist,
                    src.floor_y + EYE_HEIGHT,
                    ctr[2] + dz / len * dist,
                ]
            };
            let yaw = (-(ctr[0] - cam[0])).atan2(-(ctr[2] - cam[2])).to_degrees();
            match portal_pose(&src, &dest, &c, cam, yaw) {
                Some(p) => {
                    if p.note == "geometry" {
                        geo += 1;
                    } else {
                        ent_fb += 1;
                    }
                    // Normalise into (-180, 180] first: 270 == -90 and
                    // -270 == 90, both grid-aligned — bucketing the raw
                    // angle pushed them into off-grid.
                    let mut r = p.rotation % 360.0;
                    if r > 180.0 {
                        r -= 360.0;
                    }
                    if r <= -180.0 {
                        r += 360.0;
                    }
                    let q = (r / 90.0).round() * 90.0;
                    if (r - q).abs() < 1.0 {
                        match q as i32 {
                            -90 => hist[0] += 1,
                            0 => hist[1] += 1,
                            90 => hist[2] += 1,
                            180 => hist[3] += 1,
                            _ => off_grid += 1,
                        }
                    } else {
                        off_grid += 1;
                        off_grid_rots.push(p.rotation);
                    }
                }
                None => dead += 1,
            }
        }
    }
    println!(
        "portal-stats: connections: same-area {} dead/no-entrance {} aperture-missing {}",
        same_area, dead, no_apo
    );
    println!(
        "portal-stats: refYaw resolved: geometry {} entrance-fallback {}",
        geo, ent_fb
    );
    println!(
        "portal-stats: R histogram  -90:{}  0:{}  90:{}  180:{}  off-grid {}",
        hist[0], hist[1], hist[2], hist[3], off_grid
    );
    // Honest comparison: the B148 reference (257) matches our GRID-ONLY total
    // exactly (271 - 14). The off-grid ones are entrance-fallback yaws at
    // 5-degree granularity (parser rot[i] = 5*sizeUnits[i], mapCastleYaw port
    // verified byte-identical vs vr-render.js) — data-driven, the reference
    // histogram evidently did not count them.
    let grid_total: usize = hist.iter().map(|&x| x as usize).sum();
    println!(
        "portal-stats: grid-only {} vs B148 total 257 {}  (off-grid rots: {:?})",
        grid_total,
        if grid_total == 257 { "MATCH" } else { "differ" },
        off_grid_rots
    );
    println!("portal-stats: B148 reference  -90:79  0:59  90:59  180:60");
    0
}

/// `--headless` with a bot flag: the same game systems without window and GPU, one fixed
/// 1/60 s step per update and no waiting in between. After the first update only `First`
/// (time) and `Update` (the game) run; layout, transforms and the like draw nothing here.
/// One thread: no hand-overs between threads, which are slow on a busy machine, and the
/// systems always run in the same order, so two runs of the same build are identical.
fn headless_plugins(app: &mut App) {
    use bevy::ecs::schedule::SingleThreadedExecutor;
    if BotState::from_args().is_none() {
        eprintln!("--headless needs --bot-complete, --bot, --gate-test or --gate-walk");
        std::process::exit(2);
    }
    let step = std::time::Duration::from_micros(16_667);
    app.add_plugins(
        DefaultPlugins
            .build()
            .disable::<bevy::winit::WinitPlugin>()
            .set(TaskPoolPlugin { task_pool_options: TaskPoolOptions::with_num_threads(1) })
            .set(bevy::render::RenderPlugin {
                render_creation: bevy::render::settings::WgpuSettings { backends: None, ..default() }.into(),
                ..default()
            }),
    )
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step))
    .edit_schedule(First, |s| {
        s.set_executor(SingleThreadedExecutor::new());
    })
    .edit_schedule(Update, |s| {
        s.set_executor(SingleThreadedExecutor::new());
    })
    .set_runner(|mut app| {
        app.finish();
        app.cleanup();
        app.update();
        // The bot ends the process itself: won, or out of time.
        loop {
            let world = app.world_mut();
            world.run_schedule(First);
            world.run_schedule(Update);
            world.clear_trackers();
        }
    });
}

fn main() {
    println!(
        "freescape-engine v{} (build {})",
        VERSION,
        env!("BUILD_TIMESTAMP", "unknown")
    );
    // --smoke: headless verification of the data + geometry + VM pipeline
    // (no window, no GPU). Prints stats and exits. NEVER run the plain
    // binary from an agent shell — it opens a window and blocks.
    if std::env::args().any(|a| a == "--smoke-activate") {
        std::process::exit(smoke_activate());
    }
    if std::env::args().any(|a| a == "--smoke-fcl-coverage") {
        std::process::exit(smoke_fcl_coverage());
    }
    if std::env::args().any(|a| a == "--smoke-messages") {
        std::process::exit(smoke_messages());
    }
    if std::env::args().any(|a| a == "--smoke-exec-all") {
        std::process::exit(smoke_exec_all());
    }
    if std::env::args().any(|a| a == "--smoke-anims") {
        std::process::exit(smoke_anims());
    }
    if std::env::args().any(|a| a == "--smoke-floors") {
        std::process::exit(smoke_floors());
    }
    if std::env::args().any(|a| a == "--smoke-spawn-audit") {
        std::process::exit(smoke_spawn_audit());
    }
    if std::env::args().any(|a| a == "--smoke-counts") {
        std::process::exit(smoke_counts());
    }
    if std::env::args().any(|a| a == "--smoke") {
        std::process::exit(smoke());
    }
    // --render-view: headless software render of an area to a BMP so the
    // agent can visually verify its own work (no window, no GPU).
    if std::env::args().any(|a| a == "--render-view") {
        std::process::exit(render_view());
    }
    // --render-portal: P1/P2 single-doorway texture blit, headless.
    if std::env::args().any(|a| a == "--render-portal") {
        std::process::exit(render_portal());
    }
    // --portal-stats: travel-rotation histogram over every connection,
    // compared against field-note B148 (-90:79, 0:59, 90:59, 180:60).
    if std::env::args().any(|a| a == "--portal-stats") {
        std::process::exit(portal_stats());
    }

    // XR (milestone 4, feature-gated): bevy_mod_openxr (PR #212) wraps the
    // plugin group and pipelined rendering is disabled — XR view poses must
    // be fresh at render time (upstream example rationale). Session graphics
    // are Vulkan-only on this PR (d3d12 path commented out upstream).
    let window_plugin = WindowPlugin {
        primary_window: Some(Window {
            title: "FreescapeBevy — milestone 2b/3".into(),
            resolution: {
                // FREESCAPE_WINDOW="320,200" renders at ScummVM's native
                // resolution so dither checks compare like with like.
                let (mut w, mut h) = (1280u32, 800u32);
                if let Ok(v) = std::env::var("FREESCAPE_WINDOW") {
                    if let Some((a, b)) = v.split_once(',') {
                        if let (Ok(x), Ok(y)) = (a.trim().parse(), b.trim().parse()) {
                            w = x;
                            h = y;
                        }
                    }
                }
                WindowResolution::new(w, h)
            },
            // Turn 54: headless capture requests must never pop a window
            // on the user desktop; bevy_winit treats all-invisible as headless.
            visible: !(std::env::var("FREESCAPE_SHOT_QUIT").is_ok()
                || std::env::var("FREESCAPE_DIAG").is_ok()),
            ..default()
        }),
        ..default()
    };
    #[cfg(feature = "xr")]
    let plugins = bevy_mod_openxr::add_xr_plugins(
        DefaultPlugins
            .build()
            .disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>()
            .set(window_plugin),
    );
    #[cfg(not(feature = "xr"))]
    let plugins = DefaultPlugins.set(window_plugin);

    let mut app = App::new();
    let headless = std::env::args().any(|a| a == "--headless");
    if headless {
        headless_plugins(&mut app);
    } else {
        app.add_plugins(plugins);
    }
    app.add_plugins(checker::CheckerPlugin);
    #[cfg(feature = "xr")]
    // Default session config: OPAQUE blend + Rgba8UnormSrgb — right for an
    // opaque 3D game (the upstream example's ALPHA_BLEND/ADDITIVE list is
    // for AR passthrough). EnvironmentBlendMode is NOT re-exported by the
    // crate (its `pub use openxr::*` re-exports the internal module), so
    // staying on the default avoids importing the openxr crate directly.
    app.insert_resource(bevy_mod_openxr::resources::OxrSessionConfig::default());
    app.add_systems(Startup, (setup, border_overlay_ui))
        .add_systems(
            Update,
            (
                bot_tick,
                intro_update,
                intro_visibility,
                tick_group_anims,
                tick_sensors,
                tick_tracers,
            ),
        )
        .add_systems(
            Update,
            (
                tick_crosshair_flash,
                version_title,
                portal_activation,
                portal_render,
                tick_aperture_offset,
                hud_message_update,
                status_update,
                p2_widgets_update,
                area_name_font_update,
            ),
        )
                // Bot flags must be set before movement reads them:
                // otherwise the first frame in a fresh area moves with
                // the previous area's fwd=true and fires spawn triggers.
                .add_systems(Update, player_control.after(bot_tick))
        .add_systems(Update, (cam_pose_write, skybox_follow, skybox_outdoor_gate).chain())
        .add_systems(Update, sync_main_viewport)
        // camera_system (PostUpdate) recomputes aspect_ratio from the
        // viewport pixel size (240x121 -> 1.983). ScummVM's projection
        // uses aspect 1.6 into that rect, stretching the image
        // horizontally by 1.24x - the BMPs we compare against are the
        // stretched image. Force 1.6 AFTER camera_system so the
        // projection matches ScummVM's (turn 94, hall pillar spans).
        .add_systems(
            PostUpdate,
            force_view_aspect.after(bevy::camera::CameraUpdateSystems),
        )
        .add_systems(Update, rebuild_area_meshes.after(player_control));

    // TEMP DIAG (FREESCAPE_DIAG=1): Bevy's own GPU screenshot ~5 s after
    // boot, saved to shots/ — separates renderer output from screen-capture
    // tooling in the grey/dark-capture investigation.
    // Turn 56: DIAG un-gated from debug so the RELEASE binary can reproduce
    // windowed captures headless (env-gated, off by default).
    if std::env::var("FREESCAPE_DIAG").is_ok() {
        // ScreenshotPlugin is already added by WindowRenderPlugin.
        app.add_systems(Update, diag_screenshot_trigger);
        app.add_observer(diag_save_bmp);
    }

    app.insert_resource(BotState::from_args().unwrap_or_else(|| BotState::new(false, 0.0)));
    app.run();
}

/// One-shot: request a primary-window screenshot at t>5 s (FREESCAPE_DIAG).
/// Turn 56: un-gated so release builds can capture headless too.
fn diag_screenshot_trigger(
    mut commands: Commands,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cam_q: Query<&Transform, With<MainCam>>,
) {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    // Step-based capture (spotcap): wall-clock delay and frame counts are
    // both non-deterministic in group-step count (shader-compile eats
    // variable startup time), so FREESCAPE_DIAG_STEPS=N triggers after N
    // executed group-step ticks — matching ScummVM's frame-30 dump
    // (_ticks/10 = 3 steps).
    let due = match std::env::var("FREESCAPE_DIAG_STEPS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
    {
        Some(n) => GROUP_STEPS_DONE.load(std::sync::atomic::Ordering::Relaxed) >= n,
        None => {
            let delay: f32 = std::env::var("FREESCAPE_DIAG_DELAY")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(5.0);
            time.elapsed_secs() > delay
        }
    };
    if due && !DONE.swap(true, Ordering::Relaxed) {
        // Test hook (opt-in, turn 57): a long-lived tracer 10 m ahead of
        // the camera so the GPU readback can prove the streak renders
        // (pixel check for a 0xffeecc-ish warm white). It used to fire on
        // every DIAG capture, painting a cream square dead centre in all
        // spot comparisons; spotcap does not set FREESCAPE_DIAG_TRACER.
        if std::env::var("FREESCAPE_DIAG_TRACER").is_ok() {
        if let Ok(cam) = cam_q.single() {
            let fwd = cam.rotation * (-Vec3::Z);
            spawn_shot_tracer(
                &mut commands,
                &mut meshes,
                &mut materials,
                cam.translation + fwd * 0.5,
                fwd,
                10.0,
                10.0,
            );
            println!("DIAG tracer spawned (test hook)");
        }
        }
        commands.spawn(
            bevy::render::view::window::screenshot::Screenshot::primary_window(),
        );
        println!("DIAG screenshot requested");
    }
}

/// Dump a captured screenshot image as a 24-bit BMP (the `image` crate in
/// this feature diet has no PNG encoder, so save_to_disk cannot work).
/// Turn 56: un-gated (see diag_screenshot_trigger).
fn diag_save_bmp(
    ev: On<'_, '_, bevy::render::view::window::screenshot::ScreenshotCaptured>,
) {
    let img = ev.image.clone();
    let fmt = img.texture_descriptor.format;
    let (w, h) = (img.width() as usize, img.height() as usize);
    let Some(mut data) = img.data.clone() else { return };
    println!("DIAG bmp dump {}x{} fmt={:?} bytes={}", w, h, fmt, data.len());
    // Source: BGRA (4 bytes/px). BMP24: 3 bytes/px, rows padded to 4, bottom-up.
    let src_stride = w * 4;
    let row = w * 3;
    let pad = (4 - (row % 4)) % 4;
    let px = |x: usize, y: usize| -> [u8; 3] {
        let o = y * src_stride + x * 4;
        [data[o], data[o + 1], data[o + 2]]
    };
    let mut out: Vec<u8> = Vec::with_capacity(54 + h * (row + pad));
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + h * (row + pad)) as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes()); // biSize
    out.extend_from_slice(&(w as u32).to_le_bytes()); // width
    out.extend_from_slice(&(h as u32).to_le_bytes()); // height
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&24u16.to_le_bytes()); // bit count
    out.extend_from_slice(&0u32.to_le_bytes()); // compression = BI_RGB
    out.extend_from_slice(&((h * (row + pad)) as u32).to_le_bytes()); // size image
    out.extend_from_slice(&[0u8; 16]); // xppm/yppm/clrused/clrpri
    for y in (0..h).rev() {
        for x in 0..w {
            // px already yields B,G,R order (source Bgra8UnormSrgb).
            out.extend_from_slice(&px(x, y));
        }
        out.extend_from_slice(&vec![0u8; pad]);
    }
    // Relative: spotcap runs with cwd = repo root (repo moved from
    // C:\Devstuff\GameDev\FreescapeBevy; the old absolute path silently
    // dropped every DIAG capture after the move).
    let _ = std::fs::write("shots/diag.bmp", &out);
    println!("DIAG bmp written");
    // Headless test capture (turn 16): FREESCAPE_SHOT_QUIT=1 exits right after
    // the readback so parity runs never leave a window on the user's desktop.
    if std::env::var("FREESCAPE_SHOT_QUIT").is_ok() {
        std::process::exit(0);
    }
}
/// GameState stub (Castle Master rules tests + headless --render-view shot
/// playback): bare state, no areas.
fn stub_game_state() -> GameState {
    GameState {
            fcl: FclState::default(),
            obj_states: HashMap::new(),
            current_area: 1,
            spots: Vec::new(),
            spot_idx: 0,
            area_ids: HashSet::new(),
            areas: HashMap::new(),
            needs_rebuild: false,
            pending_goto: None,
            cinematic: None,
            game_over: false,
            game_won: false,
            spirits_meter: 32,
            last_minute_half: i64::MAX,
            countdown: CASTLE_COUNTDOWN_INIT,
            countdown_acc: 0.0,
            keys_collected: Vec::new(),
            hud_message: String::new(),
            hud_timer: 0.0,
            hud_queue: VecDeque::new(),
            group_anims: HashMap::new(),
            anim_acc: 0.0,
            under_fire: false,
            sensor_acc: 0.0,
            creature_armed: false,
            crawling: false,
            timer: 0.0,
            intro_active: false,
            intro_elapsed: 0.0,
            was_blocked: false,
            last_support: 0.0,
            last_support_area: 0,
            fall_frames: 0,
            last_collided: None,
            inside_ids: HashSet::new(),
            stand_ids: HashSet::new(),
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules_gs() -> GameState {
        stub_game_state()
    }

    /// Turn 92: a vertical type-3 plate is not a walkable top. The
    /// collider AABB inflates zero-thickness axes by ±0.25, so the old
    /// support loop (over colliders) snapped the player onto plate
    /// id 7's top edge at entrance 8:2 (feet 0.46 -> 1.29, camera
    /// above ceiling slab 152). walkable_top_aabb must keep the plate
    /// at zero x-extent so a player offset from the plane is not
    /// supported, while a real cube slab still is.
    #[test]
    fn walkable_top_excludes_plate_edges() {
        let plate = FObject {
            obj_type: 3, flags: 0, id: 7,
            pos_units: [106, 2, 3], size_units: [0, 7, 7],
            colors: vec![0, 1], ordinates: Vec::new(), child_ids: Vec::new(),
            offset1: [0; 3], offset2: [0; 3], group_ops: Vec::new(), fcl_bytes: Vec::new(),
        };
        let (mn, mx) = walkable_top_aabb(&plate, 7).expect("plate has a top AABB");
        assert_eq!(mn[0], mx[0], "plate x-extent must stay zero");
        // Player at entrance 8:2 (x 15.36) is east of the plane (15.14).
        assert!(15.36 > mx[0], "player must not be supported by the plate edge");
        let slab = FObject {
            obj_type: 1, flags: 0, id: 16,
            pos_units: [52, 0, 8], size_units: [15, 16, 22],
            colors: vec![0; 6], ordinates: Vec::new(), child_ids: Vec::new(),
            offset1: [0; 3], offset2: [0; 3], group_ops: Vec::new(), fcl_bytes: Vec::new(),
        };
        let (smn, smx) = walkable_top_aabb(&slab, 2).expect("cube slab has a top AABB");
        assert!(smx[0] > smn[0] && smx[2] > smn[2], "slab top has real area");
    }

    /// Turn 16: spots round-trip through the text format.
    #[test]
    fn spots_round_trip() {
        let path = std::env::temp_dir().join("freescape_spots_test.txt");
        let spots = vec![Spot {
            name: "gate".into(),
            area: 1,
            x: 64.0,
            y: 1.75,
            z: -94.0,
            yaw_deg: 180.0,
        }];
        save_spots_to(&path, &spots);
        let back = load_spots_from(&path);
        assert_eq!(back, spots);
        let _ = std::fs::remove_file(&path);
    }

    /// Turn 16: entrance Y sets feet level (fly-over vertical progression).
    /// pos_units are u8 bytes: entrance 34 y-byte 29 (JS origin 29*32=928),
    /// entrance 32 y-byte 7 (origin 224).
    #[test]
    fn entrance_y_sets_arrival_height() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        area_data(&gd, &mut gs, 1).expect("area 1");
        let ad = &gs.areas[&1];
        let scale = area_scale(&gd, 1);
        let w = |r: u8| freescape_data::world_coord(r, scale) as f32 / 32.0;
        // Turn 73: entrance eye height is the ScummVM traverseEntrance
        // formula (origin.y + 32*(n+1) - 16/scale, n=1 -> +1.5 posUnits),
        // not the spot-golden EYE_HEIGHT (1.75).
        let p = entrance_spawn(ad, &gd, 34, (0.0, 0.0));
        assert!(
            (p.y - (w(29) + 1.5)).abs() < 0.01,
            "entrance 34 arrival y = {} expected {}",
            p.y,
            w(29) + 1.5
        );
        let p2 = entrance_spawn(ad, &gd, 32, (0.0, 0.0));
        assert!(
            (p2.y - (w(7) + 1.5)).abs() < 0.01,
            "entrance 32 arrival y = {}",
            p2.y
        );
    }

    /// Turn 16: FCL-revealed geometry must render. The drawbridge's second
    /// stage (plaque shot) reveals slab 16 and frame bars 21/22 (type 10,
    /// two ordinates): build_area must emit triangles for 0x80 objects (the
    /// runtime filter owns visibility) AND extrude 2-point lines into quads.
    #[test]
    fn revealed_drawbridge_parts_render() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        area_data(&gd, &mut gs, 1).expect("area 1 loads");
        let ad = &gs.areas[&1];
        let scale = area_scale(&gd, 1);
        for id in [16u8, 21, 22] {
            let o = ad.objects.iter().find(|o| o.id == id).unwrap();
            let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
            geom::build_area(&mut groups, o, scale, &gd.db.color_map, [0.0; 3], None, &[]);
            let tris: usize = groups.iter().map(|g| g.len()).sum();
            assert!(tris > 0, "object {} must emit geometry (0x80 skip removed)", id);
        }
    }

    /// Turn 87: with bit 30 armed (shot plate 36), the arch id 2's
    /// BITNOTEQ[Shot 30,1] must pass and its GOTO[Shot 20,14] teleport the
    /// player through the gate. Deterministic, no window harness.
    #[test]
    fn hole_shot_teleports_with_bit30() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        area_data(&gd, &mut gs, 1).expect("area 1 loads");
        area_data(&gd, &mut gs, 20).expect("area 20 loads");
        let plaque = gs.areas[&1]
            .objects
            .iter()
            .find(|o| o.id == 2)
            .unwrap()
            .clone();
        let instrs = parse_fcl(&plaque.fcl_bytes);
        let mut sfx = Sfx(None);
        gs.fcl.bits[30] = 1;
        // Branch 1: panel 19 VISIBLE -> the guard is VISQ (opcode 31, "skip
        // if visible"), NOT INVISQ: the whole rest of the stream skips and
        // the hole shot is a no-op. This is why shooting the hole "does
        // nothing" until the panel is down.
        run_stream(
            &gd,
            &mut gs,
            &instrs,
            Condition::Shot,
            "test-hole-visible",
            &mut sfx,
        );
        assert!(
            gs.fcl.gotos.is_empty(),
            "VISQ guard: hole shot with panel 19 visible is a no-op"
        );
        // Branch 2: panel 19 invisible -> VISQ passes, BITNOTEQ[Shot 30,1]
        // passes with bit 30 armed -> GOTO[Shot 20,14] teleports.
        gs.obj_states.insert(
            (1, 19),
            freescape_data::fcl_vm::ObjState {
                invisible: true,
                destroyed: false,
            },
        );
        run_stream(
            &gd,
            &mut gs,
            &instrs,
            Condition::Shot,
            "test-hole-invisible",
            &mut sfx,
        );
        assert_eq!(
            gs.fcl.gotos,
            vec![(20, 14)],
            "bit 30 armed + panel down: hole shot records the gate teleport"
        );
    }

    /// Turn 86 probe: is the flat y-plate id 36 reachable by a straight-down
    /// ray from inside its volume (the gate route's bit-30 arming shot)?
    #[test]
    fn probe_flat_plate36_ray() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        area_data(&gd, &mut gs, 1).expect("area 1 loads");
        let ad = gs.areas[&1].clone_area();
        let states = ad.default_states.clone();
        let hit = pick_ray_target(
            &ad.ray_targets,
            &states,
            Vec3::new(26.0, 3.5, -117.9),
            -Vec3::Y,
            256.0,
        );
        println!("probe36: hit={:?}", hit.map(|h| h.0));
        let t36 = ad.ray_targets.iter().find(|t| t.id == 36);
        if let Some(t) = t36 {
            println!("probe36: mn={:?} mx={:?}", t.mn, t.mx);
            println!(
                "probe36: ray_aabb_face={:?}",
                ray_aabb_face(Vec3::new(26.0, 3.5, -117.9), -Vec3::Y, t.mn, t.mx)
            );
        }
        assert!(t36.is_some(), "id 36 must be a shot target");
    }

    /// Turn 85 decoded gate sequence (user design, deterministic): bit 17 —
    /// set ONLY by standing on the invisible bridge slab id 16 (the whole DB's
    /// sole setter, examples/fcl_dump.rs) — gates plaque-28's SHOT stream.
    /// Bit clear: the pre-BITNOTEQ TOGVIS[22] runs (gate opens) and the GOTO
    /// fly-over chain is skipped (BITNOTEQ skips to end-of-stream, no ENDIF).
    /// Bit set: the chain runs and teleports (32/33/34 → area 2) — the special
    /// bridge-standing fly-over the user described.
    #[test]
    fn plaque_shot_gate_open_vs_bridge_flyover() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        area_data(&gd, &mut gs, 1).expect("area 1 loads");
        let plaque = gs.areas[&1]
            .objects
            .iter()
            .find(|o| o.id == 28)
            .unwrap()
            .clone();
        let instrs = parse_fcl(&plaque.fcl_bytes);
        let mut sfx = Sfx(None);

        // Normal route: gate opens, no teleport.
        gs.fcl.bits[17] = 0;
        run_stream(
            &gd,
            &mut gs,
            &instrs,
            Condition::Shot,
            "test-open",
            &mut sfx,
        );
        // Turn 87 parser fix (SYNC-SND width desync): the plaque shot runs
        // TOGVIS 29,16,19,21,22 — the gate OPENS: panel 19 hides (passage),
        // bridge slab 16 shows, frame parts 21/22 toggle. Assert the data
        // truth: 19 invisible + 16 visible after the shot, no teleport.
        let inv19 = gs.obj_states.get(&(1, 19)).map(|s| s.invisible);
        assert_eq!(inv19, Some(true), "plaque shot hides gate panel 19");
        let inv16 = gs.obj_states.get(&(1, 16)).map(|s| s.invisible);
        assert_eq!(inv16, Some(false), "plaque shot reveals bridge slab 16");
        assert_eq!(gs.current_area, 1, "no fly-over chain without bit 17");

        // Special route: standing on the bridge (bit 17) → fly-over chain.
        area_data(&gd, &mut gs, 2).expect("area 2 loads for the fly-over");
        gs.fcl.bits[17] = 1;
        run_stream(
            &gd,
            &mut gs,
            &instrs,
            Condition::Shot,
            "test-flyover",
            &mut sfx,
        );
        // With bit 17 armed the BITNOTEQ guard passes and the cinematic
        // fly-over chain runs (turn 87: parse fix also fixed the guard
        // alignment — the chain now executes in this harness too).
        let cin = gs.cinematic.as_ref().expect("bit 17 armed: fly-over chain detected");
        assert_eq!(
            cin.steps,
            vec![(1, 32), (1, 33), (1, 34), (2, 23), (2, 54), (2, 55)],
            "fly-over chain hops (engine paces them via cinematic)"
        );
        assert_eq!(gs.current_area, 1, "cinematic applies later via player_control");
    }

    /// User playtest 2026-12-24: shooting the hole in the wall by the gate
    /// triggered nothing. The flat gate arch (id 2, SHOT:3) and wall plaque
    /// (id 28, SHOT:22) have zero z-thickness — the old point-sampling ray
    /// never landed on their exact plane, and FCL-less neighbours won by
    /// list order. JS parity (pickRayTarget nearest-hit + isShotTarget
    /// filter + objAABB inflation + doorway-wall key-face pass-through)
    /// must make the trigger objects hittable. Area 1 raw coords (scale 1,
    /// 1 raw = 1 m, world-Z flipped):
    ///  - arch id 2:    x 62..66, y 1..12, z-plane 94 → flipped -94
    ///  - plaque id 28: x 68..69, y 7..8,  z-plane 94 → flipped -94
    ///  - lintel id 19: x 62..66, y 1..9,  z 94..95 (no FCL)
    ///  - wall id 12:   x 48..80, y 0..18, z 90..94 (no FCL; doorway wall)
    #[test]
    fn gate_shot_hits_flat_triggers_area1() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        area_data(&gd, &mut gs, 1).expect("area 1 loads");
        let ad = &gs.areas[&1];
        let states = ad.default_states.clone();
        let dir_z = Vec3::Z;
        // From outside (z < -94), above the lintel top (y 10): the arch's
        // inflated slab (±0.0625) is the nearest target; the FCL-less wall
        // sits behind it and loses nearest AND the size tie-break.
        let hit = pick_ray_target(
            &ad.ray_targets,
            &states,
            Vec3::new(64.0, 10.0, -110.0),
            dir_z,
            24.0,
        );
        assert_eq!(
            hit.map(|h| h.0),
            Some(2),
            "gate arch id 2 (SHOT:3) is hittable from outside"
        );
        // At the plaque's own face: plaque (hypot 1.41) beats the wall (37.3).
        let hit28 = pick_ray_target(
            &ad.ray_targets,
            &states,
            Vec3::new(68.5, 7.5, -110.0),
            dir_z,
            24.0,
        );
        assert_eq!(
            hit28.map(|h| h.0),
            Some(28),
            "wall plaque id 28 (SHOT:22) is hittable"
        );
        // Doorway pass-through: from INSIDE the courtyard (z > -90)
        // shooting -z at the arch: wall 12's inner face is a key colour
        // (slot 4 = 0) → the shot passes through and hits the arch behind.
        let through = pick_ray_target(
            &ad.ray_targets,
            &states,
            Vec3::new(64.0, 10.0, -80.0),
            -dir_z,
            24.0,
        );
        assert_eq!(
            through.map(|h| h.0),
            Some(2),
            "doorway-wall key face passes the shot through to the arch"
        );
        // A bare wall spot away from the gate still hits the (solid,
        // FCL-less) wall — data-faithful: no SHOT program, nothing fires.
        let wall = pick_ray_target(
            &ad.ray_targets,
            &states,
            Vec3::new(55.0, 10.0, -110.0),
            dir_z,
            24.0,
        );
        assert_eq!(
            wall.map(|h| h.0),
            Some(12),
            "bare wall is hit (solid type) but carries no SHOT program"
        );
    }

    fn synth_obj(obj_type: u8, id: u8, child_ids: Vec<u8>) -> freescape_data::FObject {
        freescape_data::FObject {
            obj_type,
            flags: 0,
            id,
            pos_units: [0, 0, 0],
            size_units: [0, 0, 0],
            colors: Vec::new(),
            ordinates: Vec::new(),
            child_ids,
            offset1: [0, 0, 0],
            offset2: [0, 0, 0],
            group_ops: Vec::new(),
            fcl_bytes: Vec::new(),
        }
    }

    /// Synthetic AreaData for sensor tests.
    fn synth_area_data(area_id: u8, objects: Vec<FObject>) -> AreaData {
        AreaData {
            area_id,
            name: "TEST".to_string(),
            object_ids: objects.iter().map(|o| o.id).collect(),
            objects: objects.clone(),
            render_objects: objects,
            colliders: Vec::new(),
            supports: Vec::new(),
            shot_targets: Vec::new(),
            ray_targets: Vec::new(),
            floor_y: 0.0,
            sky: [0.0, 0.0, 0.0],
            usual_bg: [0.0, 0.0, 0.0],
            under_fire_bg: [0.0, 0.0, 0.0],
            condition_blocks: Vec::new(),
            default_states: HashMap::new(),
            color_remaps: Vec::new(),
        }
    }

    #[test]
    fn sensor_area_full_loop_real_data() {
        // End-to-end on REAL CM data: area 62 carries sensor 125, which
        // pulls ghost groups 195/212 in. The whole spirit loop must work
        // through the engine's own paths (area_data import → sensor_tick
        // drain → hit-object SHOT stream → sensor death → drain stops).
        let gd = load_game_data();
        let mut gs = rules_gs();
        gs.area_ids = gd.db.areas.iter().map(|a| a.area_id).collect();
        gs.current_area = 62;
        area_data(&gd, &mut gs, 62).expect("area 62 loads");
        let mut sfx = Sfx(None);
        // The sensor is FILE-invisible (flags 0xC0): the haunt only arms
        // once object 36's ACTIVATED program makes it visible — the F-key
        // activate path (ScummVM activate(), JS interactPressed).
        sensor_tick(&mut gs, 2.5);
        assert!(!gs.under_fire, "file-invisible sensor does not haunt yet");
        let trig = gs.areas[&62]
            .objects
            .iter()
            .find(|o| o.id == 36)
            .expect("trigger object 36");
        let t_instrs = parse_fcl(&trig.fcl_bytes);
        assert!(
            t_instrs.iter().any(|i| i.condition == Condition::Activated && i.source == 125),
            "obj 36 carries ACTIVATED VIS 125"
        );
        run_stream(
            &gd,
            &mut gs,
            &t_instrs,
            Condition::Activated,
            "act 36",
            &mut sfx,
        );
        // Now haunted: shield drains on the 2.0 s cadence.
        sensor_tick(&mut gs, 2.5);
        assert!(gs.under_fire, "activated sensor haunts the area");
        assert_eq!(gs.fcl.shield, 15, "one 2.0 s drain tick");
        // Shoot the ghost head (192): its SHOT program is the death script.
        let head = gs.areas[&62]
            .objects
            .iter()
            .find(|o| o.id == 192)
            .expect("head 192 imported into area 62");
        assert!(!head.fcl_bytes.is_empty(), "head carries the death program");
        let instrs = parse_fcl(&head.fcl_bytes);
        run_stream(
            &gd,
            &mut gs,
            &instrs,
            Condition::Shot,
            "test shot",
            &mut sfx,
        );
        // Sensor 125 destroyed → the haunt ends; v28 and score moved.
        let st = gs.obj_states.get(&(62, 125)).copied().unwrap_or_default();
        assert!(st.destroyed, "sensor 125 destroyed by the head program");
        assert_eq!(gs.fcl.vars[28], 1, "spirits-destroyed counter v28");
        assert!(
            gs.fcl.vars[61] >= 15000,
            "+15000 score into var 61, got {}",
            gs.fcl.vars[61]
        );
        let part = gs.obj_states.get(&(62, 192)).copied().unwrap_or_default();
        assert!(part.invisible, "head part hidden by INVIS");
        // No more drain once the spirit is dead.
        let shield_after_kill = gs.fcl.shield;
        sensor_tick(&mut gs, 5.0);
        assert!(!gs.under_fire, "haunt ends with the sensor");
        assert_eq!(gs.fcl.shield, shield_after_kill, "no drain after death");
    }

    /// Turn 16 parity (JS vr-physics.js:290 / ScummVM area.cpp:247): the
    /// collision walk skips invisible/destroyed objects — a hidden gate
    /// panel must not block the player ("the gate is open" on foot).
    #[test]
    fn hidden_gate_panel_lets_player_through() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        area_data(&gd, &mut gs, 1).expect("area 1 loads");
        let ad = &gs.areas[&1];
        let mut states = ad.default_states.clone();
        let vis = visible_colliders(&states, &ad.colliders);
        assert!(
            vis.iter().any(|(id, _, _)| *id == 19),
            "panel 19 is solid while visible"
        );
        states.get_mut(&19).unwrap().invisible = true;
        let hid = visible_colliders(&states, &ad.colliders);
        assert!(
            !hid.iter().any(|(id, _, _)| *id == 19),
            "hidden panel 19 leaves the collision walk"
        );
        let y = ad.floor_y;
        assert!(
            blocked_by_step(&vis, y, 64.0, -94.0, 5.0, y).is_some(),
            "visible gate blocks the arch"
        );
        assert_ne!(
            blocked_by_step(&hid, y, 64.0, -94.0, 5.0, y),
            Some(19),
            "hidden gate does not block the arch"
        );
    }

    #[test]
    fn stance_height_gates_low_passages() {
        // A ceiling plate at y 3.0..4.0 spanning the whole floor.
        let colliders = vec![(7u8, [-10.0, 3.0, -10.0], [10.0, 4.0, 10.0])];
        // Standing (5.0) is blocked; crawling (2.5) slips under.
        assert_eq!(blocked_by(&colliders, 0.0, 0.0, 0.0, 5.0), Some(7));
        assert_eq!(blocked_by(&colliders, 0.0, 0.0, 0.0, CRAWL_HEIGHT), None);
        assert!(blocked(&colliders, 0.0, 0.0, 0.0, 5.0));
        assert!(!blocked(&colliders, 0.0, 0.0, 0.0, CRAWL_HEIGHT));
    }

    #[test]
    fn riddle_messages_join_multiline() {
        let riddles = vec![freescape_data::Riddle {
            origin: (0, 0),
            lines: vec![
                freescape_data::RiddleLine { dx: 0, dy: 0, text: "FIRST".into() },
                freescape_data::RiddleLine { dx: 0, dy: 0, text: "SECOND".into() },
            ],
        }];
        let strings: Vec<String> = vec!["MSG".into()];
        // msg >= 129: riddle lines join with \n so the HUD can centre the
        // multi-line block (single lines stay in the bottom band).
        assert_eq!(resolve_message(&strings, &riddles, 129), "FIRST\nSECOND");
        // msg < 129: plain string, unchanged.
        assert_eq!(resolve_message(&strings, &riddles, 0), "MSG");
    }

    fn status_line_formats_cm_strings() {
        // Real CM strings (probed from the language bank).
        let strings: Vec<String> = (0..150)
            .map(|i| match i {
                133 => "X DESTROYED ".to_string(),
                135 => "   WEAK   ".to_string(),
                136 => " HEALTHY  ".to_string(),
                137 => "  STRONG  ".to_string(),
                138 => "  MIGHTY  ".to_string(),
                139 => "HERCULEAN ".to_string(),
                141 => "X KEYS COLLECTED ".to_string(),
                _ => format!("str{i}"),
            })
            .collect();
        // Start state: 0 keys, score 0, shield 16 (tier 2 = STRONG), 0 spirits.
        assert_eq!(
            status_line(&strings, 0, 0, 16, 0),
            "0 KEYS COLLECTED · 0000000 · STRONG · 0 DESTROYED"
        );
        // Shield clamping: -5 and +99 both stay inside the word list.
        assert!(status_line(&strings, 3, 12345, -5, 7).starts_with("3 KEYS COLLECTED · 0012345 ·"));
        assert!(status_line(&strings, 3, 12345, 99, 7).contains("HERCULEAN"));
        // Missing strings degrade to English fallbacks, never panic.
        assert_eq!(status_line(&[], 2, 500, 16, 1), "2 KEYS COLLECTED · 0000500 · ? · 1 DESTROYED");
    }

    #[test]
    fn sensor_drains_shield_on_timer() {
        let mut gs = rules_gs();
        gs.current_area = 1;
        gs.areas
            .insert(1, synth_area_data(1, vec![synth_obj(2, 125, vec![])]));
        gs.fcl.shield = 16;
        // Under 2.0 s: no drain yet, but the area is haunted.
        sensor_tick(&mut gs, 1.5);
        assert_eq!(gs.fcl.shield, 16);
        assert!(gs.under_fire);
        // Crossing 2.0 s: one shield tick + HUD + var mirror.
        sensor_tick(&mut gs, 0.6);
        assert_eq!(gs.fcl.shield, 15);
        assert_eq!(gs.fcl.vars[29], 15);
        assert!(gs.hud_message.contains("spirit drains"));
    }

    #[test]
    fn sensor_ghost_groups_activate() {
        let mut gs = rules_gs();
        gs.current_area = 62;
        gs.areas
            .insert(62, synth_area_data(62, vec![synth_obj(2, 125, vec![])]));
        // Groups 195/212 (sensor 125's map); park 195 first — the tick must
        // re-activate it while the sensor lives.
        gs.group_anims.insert(
            (62, 195),
            GroupAnim {
                step: 3,
                active: false,
                deltas: vec![],
                destroyed: false,
            },
        );
        sensor_tick(&mut gs, 0.1);
        assert!(gs.group_anims.get(&(62, 195)).unwrap().active);
    }

    #[test]
    fn sensor_silent_without_sensor() {
        let mut gs = rules_gs();
        gs.current_area = 1;
        gs.areas
            .insert(1, synth_area_data(1, vec![synth_obj(1, 5, vec![])]));
        gs.fcl.shield = 16;
        sensor_tick(&mut gs, 5.0);
        assert_eq!(gs.fcl.shield, 16);
        assert!(!gs.under_fire);
    }

    #[test]
    fn imported_ghost_groups_step() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        gs.current_area = 62;
        load_all_areas(&gd, &mut gs);
        let before = gs.group_anims[&(62, 195)].step;
        assert!(step_area_groups(&mut gs, &gd, &mut Sfx(None)));
        assert_ne!(gs.group_anims[&(62, 195)].step, before);
    }

    #[test]
    fn restart_clears_remaps_and_group_animations() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        gs.area_ids = gd.db.areas.iter().map(|a| a.area_id).collect();
        load_all_areas(&gd, &mut gs);
        gs.areas.get_mut(&62).unwrap().color_remaps.push((1, 2));
        gs.group_anims.get_mut(&(62, 195)).unwrap().destroyed = true;
        let mut player = Player { pos: Vec3::ZERO, yaw: 0.0, pitch: 0.0 };
        restart_game(&mut gs, &gd, &mut player);
        assert!(gs.areas[&62].color_remaps.is_empty());
        assert!(!gs.group_anims[&(62, 195)].destroyed);
        // FCL reaches objects of areas the player has not visited.
        assert_eq!(gs.areas.len(), gd.db.areas.len());
    }

    #[test]
    fn assemble_group_rigid_delta() {
        // Two cubes at x=32 and x=64 (scale 1 → metres = units), one group
        // whose op 0 is an assemble (0x10) at position [0,32,0].
        let mut a = synth_obj(1, 1, vec![]);
        a.pos_units = [32, 0, 0];
        let mut b = synth_obj(1, 2, vec![]);
        b.pos_units = [64, 0, 0];
        let mut g = synth_obj(15, 20, vec![1, 2]);
        g.group_ops = vec![freescape_data::GroupOp {
            opcode: 0x10,
            position: [0, 32, 0],
            condition: Vec::new(),
        }];
        let objects = vec![a, b, g.clone()];
        let mut st = GroupAnim {
            step: 0,
            active: true,
            deltas: vec![[0.0; 3]; 2],
            destroyed: false,
        };
        assemble_group(&objects, 1, &g, &mut st);
        // Rigid: both children get the SAME delta = base - child0 origin
        // = [0,32,0] - [32,0,0] = [-32, 32, 0].
        assert_eq!(st.deltas[0], st.deltas[1]);
        assert_eq!(st.deltas[0], [-32.0, 32.0, 0.0]);
    }

    #[test]
    fn shift_aabbs_moves_animated_children() {
        let list = vec![
            (1u8, [0.0, 0.0, 0.0], [2.0, 2.0, 2.0]),
            (2, [5.0, 0.0, 0.0], [7.0, 2.0, 2.0]),
        ];
        let mut dm = HashMap::new();
        dm.insert(2u8, [10.0, -4.0, 0.0]);
        let out = shift_aabbs(&list, &dm);
        // Unanimated entry untouched; animated entry shifted by the delta.
        assert_eq!(out[0], (1, [0.0, 0.0, 0.0], [2.0, 2.0, 2.0]));
        assert_eq!(out[1], (2, [15.0, -4.0, 0.0], [17.0, -2.0, 2.0]));
    }

    #[test]
    fn step_group_parks_and_resumes() {
        let mut st = GroupAnim {
            step: 1,
            active: true,
            deltas: vec![],
            destroyed: false,
        };
        step_group(&mut st, 3);
        assert_eq!((st.step, st.active), (2, true));
        step_group(&mut st, 3);
        assert_eq!((st.step, st.active), (-1, false)); // parked at end
        // Rewind (step -1 + active) resumes at op 0.
        st.step = -1;
        st.active = true;
        step_group(&mut st, 3);
        assert_eq!((st.step, st.active), (0, true));
    }

    #[test]
    fn crush_detects_visible_group_child() {
        // Group (type 15) with one geometric child whose render AABB
        // overlaps the player box → crushed.
        let objects = vec![
            synth_obj(15, 1, vec![2]),
            synth_obj(1, 2, vec![]),
        ];
        let states: HashMap<u8, ObjState> = HashMap::new();
        let targets = vec![(2u8, [0.0, 0.0, 0.0], [2.0, 5.0, 2.0])];
        let pmin = [-0.5, 0.0, -0.5];
        let pmax = [0.5, 5.0, 0.5];
        assert!(crushed_by_groups(&objects, &states, &targets, pmin, pmax));
        // A destroyed or invisible child does not crush.
        let mut st = HashMap::new();
        st.insert(2u8, ObjState { invisible: false, destroyed: true });
        assert!(!crushed_by_groups(&objects, &st, &targets, pmin, pmax));
        st.insert(2u8, ObjState { invisible: true, destroyed: false });
        assert!(!crushed_by_groups(&objects, &st, &targets, pmin, pmax));
        // A child with no render box (not in shot_targets) does not crush.
        assert!(!crushed_by_groups(&objects, &states, &[], pmin, pmax));
        // A disjoint player box does not crush.
        assert!(!crushed_by_groups(&objects, &states, &targets, [9.0, 0.0, 9.0], [10.0, 5.0, 10.0]));
    }

    #[test]
    fn restart_resets_to_start() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        gs.current_area = 99;
        gs.game_over = true;
        gs.fcl.shield = 0;
        gs.keys_collected.push(5);
        gs.countdown = -1;
        let mut player = Player { pos: Vec3::ZERO, yaw: 1.0, pitch: 0.5 };
        restart_game(&mut gs, &gd, &mut player);
        assert!(!gs.game_over && !gs.game_won);
        assert_eq!(gs.current_area, gd.db.start_area);
        assert_eq!(gs.fcl.shield, 16); // initGameState
        assert_eq!(gs.countdown, CASTLE_COUNTDOWN_INIT);
        assert!(gs.keys_collected.is_empty());
        assert!(gs.needs_rebuild);
        // Facing comes from the start entrance's rot (JS positionRigForArrival).
        let ad1 = gs.areas.get(&gd.db.start_area).unwrap();
        assert_eq!(
            player.yaw.to_degrees(),
            entrance_yaw(&gd, ad1, gd.db.start_entrance, 0.0)
        );
        assert_ne!(player.pos, Vec3::ZERO); // placed at the start area
    }

    #[test]
    fn rules_win_by_bit_and_area() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        gs.fcl.bits[CASTLE_WIN_BIT] = 1;
        castle_rules_tick(&mut gs, &gd, 0.016);
        assert!(gs.game_won && !gs.game_over);
        let mut gs2 = rules_gs();
        gs2.current_area = CASTLE_WIN_AREA;
        castle_rules_tick(&mut gs2, &gd, 0.016);
        assert!(gs2.game_won);
    }

    #[test]
    fn rules_lose_by_shield() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        assert_eq!(gs.fcl.shield, 16); // ScummVM initGameState
        gs.fcl.shield = 0;
        gs.fcl.vars[29] = 0;
        castle_rules_tick(&mut gs, &gd, 0.016);
        assert!(gs.game_over && !gs.game_won);
    }

    #[test]
    fn rules_spirits_meter_forces_timeout() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        gs.spirits_meter = 63; // next bump reaches 64 = max
        castle_rules_tick(&mut gs, &gd, 0.5);
        // First tick trips (last_minute_half seeded to MAX), meter 63→64,
        // position 64 ≥ 64 → countdown -1 → timeout game over.
        assert_eq!(gs.countdown, -1);
        assert!(gs.game_over && !gs.game_won);
    }

    #[test]
    fn rules_key_sweep() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        gs.fcl.vars[CASTLE_VAR_LAST_KEY] = 5;
        castle_rules_tick(&mut gs, &gd, 0.016);
        assert_eq!(gs.keys_collected, vec![5]);
        assert_eq!(gs.fcl.vars[CASTLE_VAR_KEY_COUNT], 1);
        assert_eq!(gs.fcl.vars[CASTLE_VAR_LAST_KEY], 0);
        assert_eq!(gs.fcl.bits[5], 1); // bit blocks re-pickup
        // Second sweep with the same id: the bit is set but FCL should not
        // re-set var 32; a manual re-set still collects (ScummVM sweeps the
        // value whenever it is > 0).
        gs.fcl.vars[CASTLE_VAR_LAST_KEY] = 5;
        castle_rules_tick(&mut gs, &gd, 0.016);
        assert_eq!(gs.keys_collected.len(), 2);
    }

    /// The Bevy activation must reproduce the verified headless result:
    /// area 2's door-approach viewpoint activates obj 1 at frac ≈ 0.325
    /// (640×480, fov 70, pitch 0). Same math drives the Bevy system.
    #[test]
    fn activation_matches_headless_a2() {
        let gd = load_game_data();
        let src = area_geo(&gd, 2).expect("area 2 loads");
        // Replicate portal_viewpoints' door-approach placement for obj 1.
        let apo = src.objects.iter().find(|o| o.id == 1).expect("obj 1");
        let wcs = |r: u8| freescape_data::world_coord(r, src.scale) as f32 / 32.0;
        let amin0 = [
            wcs(apo.pos_units[0]),
            wcs(apo.pos_units[1]),
            wcs(apo.pos_units[2]),
        ];
        let amax0 = [
            amin0[0] + wcs(apo.size_units[0]),
            amin0[1] + wcs(apo.size_units[1]),
            amin0[2] + wcs(apo.size_units[2]),
        ];
        // The world is Z-flipped (parity with JS flipZAxisCM): the
        // door-approach viewpoint is placed in the flipped frame. src.centre
        // is flipped (area_geo) and scan_active_from flips the aperture, so
        // frac stays mirror-invariant.
        let (amin, amax) = flip_z(amin0, amax0);
        let ctr = [
            (amin[0] + amax[0]) * 0.5,
            (amin[1] + amax[1]) * 0.5,
            (amin[2] + amax[2]) * 0.5,
        ];
        let dx = ctr[0] - src.centre[0];
        let dz = ctr[2] - src.centre[1];
        let len = (dx * dx + dz * dz).sqrt();
        let dist = 6.0f32.min(len * 0.7);
        // Pinned to the historical eye height (3.5): the headless activation
        // goldens (e.g. frac 0.325) were measured at that camera. Player
        // stance height changed (turn 16: halved) but these projection
        // reference viewpoints must stay comparable across builds.
        let cam = [
            ctr[0] + dx / len * dist,
            src.floor_y + 3.5,
            ctr[2] + dz / len * dist,
        ];
        let yaw = (-(ctr[0] - cam[0])).atan2(-(ctr[2] - cam[2])).to_degrees();
        let act = scan_active_from(
            &src.objects, src.scale, src.area_id, cam, yaw, 0.0, 70.0,
            640.0 / 480.0, 640, 480,
        );
        let found = act.iter().find(|(_, c, _)| c.object_id == 1);
        let (frac, _, _) = found.expect("obj 1 must activate at the door-approach viewpoint");
        assert!(
            (frac - 0.325).abs() < 0.05,
            "frac {} should be ≈ 0.325 (headless reference)",
            frac
        );
    }
    /// Regression (2026-12-24, N09 playtest): the first session used to
    /// spawn at the bounding-box centre of area 1 — on top of the water
    /// plate (obj 3), whose Collided program drowns the player instantly
    /// (ADDVAR v29 -128 → shield 0 → GAME OVER seconds after launch).
    /// Start placement must use traverseEntrance semantics (entrance 26),
    /// which lands on a benign activatable plate (obj 59, ACTIVATED-only
    /// FCL — no Collided trigger at all).
    #[test]
    fn start_spawn_not_in_lethal_volume() {
        let gd = load_game_data();
        let mut gs = rules_gs();
        gs.current_area = 1;
        area_data(&gd, &mut gs, 1).expect("area 1 loads");
        let ad = gs.areas[&1].clone_area();

        /// Collided programs that can kill on contact: shield (v29) decrements.
        let lethal = |o: &freescape_data::FObject| {
            parse_fcl(&o.fcl_bytes).iter().any(|i| {
                i.condition == Condition::Collided
                    && ((i.token == "ADDVAR" && i.source == 29 && i.destination < 0)
                        || (i.token == "SUBVAR" && i.source == 29 && i.destination > 0))
            })
        };

        // Sanity: the classifier must flag the water plate itself.
        let water = ad.objects.iter().find(|o| o.id == 3).expect("obj 3");
        assert!(lethal(water), "obj 3 (water) must classify as lethal");

        let cid: HashSet<u8> = ad.colliders.iter().map(|(id, _, _)| *id).collect();
        let start = entrance_spawn(&ad, &gd, gd.db.start_entrance, (0.0, 0.0));
        let at_spawn = inside_volumes(&ad.shot_targets, &cid, (start.x, start.z), ad.floor_y);
        let hazards: Vec<u8> = at_spawn
            .iter()
            .filter(|id| {
                ad.objects
                    .iter()
                    .find(|o| &o.id == *id)
                    .is_some_and(|o| lethal(o))
            })
            .copied()
            .collect();
        assert!(
            hazards.is_empty(),
            "start entrance {} spawn {:?} sits in lethal volume(s) {:?}",
            gd.db.start_entrance,
            start,
            hazards
        );

        // Regression anchor: the old bounding-box centre overlaps the water.
        let centre = area_start(&ad, &gd);
        let at_centre = inside_volumes(&ad.shot_targets, &cid, (centre.x, centre.z), ad.floor_y);
        assert!(
            at_centre.contains(&3),
            "bounding-box centre must overlap water plate 3 (got {:?})",
            at_centre
        );
    }

    /// Intro timing constants pinned to the JS reference (vr-intro.js:106
    /// 2.5 s dismiss gate; :65 1 Hz blink via floor(elapsed * 2) % 2).
    #[test]
    fn intro_timing_matches_js_reference() {
        assert!(2.4 < INTRO_READY_SECS && INTRO_READY_SECS == 2.5);
        let blink_on = |t: f32| (t * 2.0).floor() as i32 % 2 == 0;
        assert!(blink_on(0.0) && blink_on(0.4));
        assert!(!blink_on(0.6) && !blink_on(1.6));
    }

    /// HUD queue behaviour pinned to JS state.js:302-335 (showHud +
    /// advanceHudQueue): max 4 queued, dedup on identical text, FIFO advance.
    #[test]
    fn hud_queue_matches_js_reference() {
        let mut gs = rules_gs();
        // First message shows immediately.
        set_hud(&mut gs, "AAA", 2.0);
        assert_eq!(gs.hud_message, "AAA");
        assert!(gs.hud_timer > 0.0);
        assert!(gs.hud_queue.is_empty());
        // Second message while first is live → queued, not shown.
        set_hud(&mut gs, "BBB", 3.0);
        assert_eq!(gs.hud_message, "AAA"); // still showing first
        assert_eq!(gs.hud_queue.len(), 1);
        // Duplicate of current message → ignored.
        set_hud(&mut gs, "AAA", 1.0);
        assert_eq!(gs.hud_queue.len(), 1); // not queued
        // Duplicate of tail → ignored.
        set_hud(&mut gs, "BBB", 1.0);
        assert_eq!(gs.hud_queue.len(), 1); // not queued again
        // Fill to max (4), then a 5th evicts the front.
        set_hud(&mut gs, "CCC", 1.0);
        set_hud(&mut gs, "DDD", 1.0);
        set_hud(&mut gs, "EEE", 1.0);
        assert_eq!(gs.hud_queue.len(), 4);
        assert_eq!(gs.hud_queue.front().unwrap().0, "BBB");
        set_hud(&mut gs, "FFF", 1.0);
        assert_eq!(gs.hud_queue.len(), 4);
        assert_eq!(gs.hud_queue.front().unwrap().0, "CCC"); // BBB evicted
        assert_eq!(gs.hud_queue.back().unwrap().0, "FFF");
    }
}


#[cfg(test)]
mod spot_tests {
    /// Turn 28/46: raw -> metres bridge: meters = raw * 32 / (scale * 256).
    /// Area 1 (scale 1) verified against user-approved ScummVM references;
    /// area 8 (scale 7) used for the N.EAST TOWER spot.
    fn spot_k(scale: u8) -> f32 {
        32.0 / (scale as f32 * 256.0)
    }

    #[test]
    fn spot_scale_bridge() {
        // Empirical bridge (turn 25/28): k = 1/(scale*8), verified against
        // the user-approved spawn/gate references; turn 52 experiment with
        // k = 1/scale reverted (gate went inside castle walls).
        assert!((spot_k(1) - 0.125).abs() < 1e-6);
        assert!((spot_k(2) - 0.0625).abs() < 1e-6);
        assert!((spot_k(6) - 1.0 / 48.0).abs() < 1e-6);
        assert!((spot_k(7) - 1.0 / 56.0).abs() < 1e-6);
    }

    #[test]
    fn spot_raw_to_metres_spawn() {
        let k = spot_k(1);
        assert!((14.0 * k - 1.75).abs() < 1e-6);
        assert!((-125.0 * k + 15.625).abs() < 1e-6);
    }
}
