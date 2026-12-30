#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! FreescapeBevy engine: Castle Master with Bevy, on the desktop and in a headset.
//!
//! What happens in the game is decided by [`freescape_data::rules`] alone. [`play`] feeds it the
//! player's input and the time, and turns the outcome into [`GameState`] and [`Player`], which
//! the renderer ([`portals`]), the panels and VR (`xr`) read.
//!
//! Usage: `freescape-engine [area_id]` (default: the DB's start area).
//! `--smoke*` runs headless verification (no window, no GPU), `--headless` plays a list of
//! inputs (see [`script`]).
//! `--xr` plays in a headset (build with `--features xr`, see `xr.rs`).
//! Data is read from `tests/data/` at the workspace root.

use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    text::{FontSize, TextColor, TextFont},
    ecs::schedule::common_conditions::not,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowResolution},
};
use freescape_data::rules::{Ending, Gait, GameEvent};
use freescape_data::{
    CastleDb, Condition, FObject, ObjState, parse_area_objects, parse_dos_db, parse_fcl,
    parse_global_conditions, rolling_xor_decrypt,
};
use messages::{Kind, Messages};
use play::{Play, PlayerInput};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

mod checks;
mod control;
mod geom;
mod messages;
mod palette;
mod play;
mod portals;
mod raster;
mod script;
#[cfg(feature = "audio")]
mod sfx;
#[cfg(test)]
mod tests;
#[cfg(feature = "xr")]
mod xr;
#[cfg(not(feature = "audio"))]
/// Audio-disabled build (deploy without libasound2-dev): the bank is always
/// None — the engine already treats that as the silent headless path.
mod sfx {
    pub const BUMP: u8 = 32;
    pub struct SoundBank;
    impl SoundBank {
        pub fn new() -> Option<SoundBank> {
            None
        }
        pub fn stop_all(&mut self) {}
        pub fn play(&mut self, _id: u8) {}
    }
}
/// Mouse sensitivity.
const SENS: f32 = 0.0022;
/// User-visible version: bump on every release the user installs (turn 86).
pub const VERSION: &str = "0.9.7";

/// How far a tracer or the VR laser reaches at most, mesh units.
const SHOT_RANGE: f32 = 256.0;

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

/// An empty mesh with a tracer's material: has the pipeline ready, so that
/// the first shot is seen too.
fn warm_up_tracer(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = Mesh::new(
        bevy::render::render_resource::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 3]);
    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            cull_mode: None,
            ..default()
        })),
        bevy::camera::visibility::NoFrustumCulling,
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

#[derive(Component)]
struct MainCam;

#[derive(Component)]
struct BorderCam;

/// The mesh of the room the player is in.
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
    /// GEOMETRY only.
    render_objects: Vec<freescape_data::FObject>,
    /// Members of the area's groups: they can move.
    movable: Vec<u8>,
    /// (object id, min, max) of types 1–14, which the camera keeps away from.
    shot_targets: Vec<(u8, [f32; 3], [f32; 3])>,
    sky: [f32; 3],
    /// Header underFireBg, mapped through the DB colour map.
    /// Haunted areas keep sky+usual remapped to under-fire continuously
    /// (vr-ghosts.js setUnderFireRemap; ScummVM _underFireFrames flicker
    /// deliberately not emulated — VR comfort).
    under_fire_bg: [f32; 3],
    /// Default runtime state per object id, from the file flag bits.
    default_states: HashMap<u8, ObjState>,
    /// Persistent SPFX colour remaps (EGA idx -> EGA idx), per area.
    /// Applied in geom::build_area; cleared only on fresh area load
    /// (area_data), matching ScummVM's area-owned _colorRemaps.
    color_remaps: Vec<(u8, u8)>,
}

/// What the renderer, the panels and VR know about the game. Nothing here decides anything:
/// [`play::Play::show`] copies it from the rules after every frame. Tools that only draw may
/// write to it while the game stands still.
#[derive(Resource)]
struct GameState {
    /// Saved test spots: F5 stores the current pose, F9 cycles through them.
    spots: Vec<Spot>,
    spot_idx: usize,
    current_area: u8,
    areas: HashMap<u8, AreaData>,
    /// Object states that may differ from the file: (area, id).
    obj_states: HashMap<(u8, u8), ObjState>,
    /// How far members of groups are from their first place, mesh units: (area, id).
    moved: HashMap<(u8, u8), [f32; 3]>,
    /// Set when the area or an object changed.
    needs_rebuild: bool,
    ending: Option<Ending>,
    /// Strength left, and its maximum.
    strength: (i32, i32),
    keys: usize,
    score: i32,
    /// Spirits destroyed.
    spirits: i32,
    gait: Gait,
    crawling: bool,
    /// A ghost haunts the current area.
    under_fire: bool,
    messages: Messages,
    /// Clock of the rules when the player last bumped into something.
    bumped: u32,
    /// Intro/title-plate state (JS vr-intro.js parity): active from launch
    /// until any key/click dismisses it after INTRO_READY_SECS.
    intro_active: bool,
    intro_elapsed: f32,
}

impl GameState {
    /// All areas as the file has them.
    fn new(gd: &GameData) -> GameState {
        let mut gs = GameState {
            spots: Vec::new(),
            spot_idx: 0,
            current_area: gd.db.start_area,
            areas: HashMap::new(),
            obj_states: HashMap::new(),
            moved: HashMap::new(),
            needs_rebuild: true,
            ending: None,
            strength: (0, 1),
            keys: 0,
            score: 0,
            spirits: 0,
            gait: Gait::Run,
            crawling: false,
            under_fire: false,
            messages: Messages::default(),
            bumped: 0,
            intro_active: false,
            intro_elapsed: 0.0,
        };
        for a in &gd.db.areas {
            area_data(gd, &mut gs, a.area_id);
        }
        gs
    }

    /// An object as it is now, None when the area has none with this id.
    fn object(&self, area: u8, id: u8) -> Option<ObjState> {
        let first = self.areas.get(&area)?.default_states.get(&id)?;
        Some(self.obj_states.get(&(area, id)).copied().unwrap_or(*first))
    }

    /// For tools that show a state without playing to it.
    fn set_object(&mut self, area: u8, id: u8, state: ObjState) {
        self.obj_states.insert((area, id), state);
        self.needs_rebuild = true;
    }

    /// States of the current area's objects.
    fn states_here(&self) -> HashMap<u8, ObjState> {
        let ids = self.areas.get(&self.current_area).into_iter().flat_map(|ad| ad.default_states.keys());
        ids.filter_map(|id| Some((*id, self.object(self.current_area, *id)?))).collect()
    }
}

/// How far the moving objects of an area are from their first place, by id.
fn group_delta_map(gs: &GameState, ad: &AreaData) -> HashMap<u8, [f32; 3]> {
    ad.movable
        .iter()
        .filter_map(|id| Some((*id, *gs.moved.get(&(ad.area_id, *id))?)))
        .filter(|(_, d)| *d != [0.0; 3])
        .collect()
}

/// An entrance of an area; the shared ones of area 255 belong to every area.
fn entrance_of(gd: &GameData, area: u8, entrance: u8) -> Option<FObject> {
    [area, 255].into_iter().find_map(|id| {
        let a = gd.db.areas.iter().find(|a| a.area_id == id)?;
        let objects = parse_area_objects(&gd.dec, a.offset, a.object_count, a.scale).ok()?;
        objects.into_iter().find(|o| o.obj_type == 0 && o.id == entrance)
    })
}

/// [`entrance_of`] for an area that is loaded.
fn find_entrance(gd: &GameData, ad: &AreaData, entrance: u8) -> Option<FObject> {
    let local = ad.objects.iter().find(|o| o.obj_type == 0 && o.id == entrance);
    local.cloned().or_else(|| entrance_of(gd, 255, entrance))
}

/// Heading and pitch of an entrance in the rules' degrees, None when the player keeps looking
/// the same way (`traverseEntrance`, movement.cpp:184-192).
fn entrance_heading(turn: [u8; 3]) -> Option<[f32; 2]> {
    let [pitch, yaw, _] = turn.map(|b| 5.0 * b as f32);
    (turn != [255; 3]).then(|| [450.0 - yaw, pitch.min(90.0)])
}

/// Heading of an entrance as the engine's yaw, both in degrees.
fn map_castle_yaw(y: f32) -> f32 {
    (360.0 - y).rem_euclid(360.0)
}

/// Where a player who comes through an entrance looks, degrees.
#[cfg(any(test, feature = "xr"))]
fn entrance_yaw(gd: &GameData, ad: &AreaData, entrance: u8, now: f32) -> f32 {
    match find_entrance(gd, ad, entrance) {
        Some(o) if o.size_units != [255; 3] => map_castle_yaw(5.0 * o.size_units[1] as f32),
        _ => now,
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
        // they take part in shot targets and rendering like anything else.
        if area_id != 255 && freescape_data::has_mapped_sensor(&objects) {
            if let Some(g) = gd.db.areas.iter().find(|a| a.area_id == 255) {
                if let Ok(pool) =
                    parse_area_objects(&gd.dec, g.offset, g.object_count, g.scale)
                {
                    freescape_data::import_ghost_groups(&mut objects, &pool);
                }
            }
        }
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
        let sky = palette::sky_colour(&gd.db.color_map, area.flags);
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
        // the source for targets and states above; only geometry sees the
        // merged set.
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
        let mut movable: Vec<u8> = objects.iter().flat_map(|o| o.child_ids.iter().copied()).collect();
        movable.sort_unstable();
        movable.dedup();
        let ad_new = AreaData {
            area_id,
            name,
            objects,
            render_objects,
            movable,
            shot_targets,
            sky,
            under_fire_bg: palette::bg_colour(&gd.db.color_map, area.under_fire_bg),
            default_states,
            color_remaps: Vec::new(),
        };
        gs.areas.insert(area_id, ad_new);
    }
    Some(())
}

/// Area scale lookup helper.
fn area_scale(gd: &GameData, area_id: u8) -> u8 {
    gd.db.areas.iter().find(|a| a.area_id == area_id).map(|a| a.scale).unwrap_or(1)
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

/// FREESCAPE_FULLSCREEN=1: no border, no HUD/intro, scene viewport =
/// the whole window (the 3D view fills the screen).
fn fullscreen_mode() -> bool {
    std::env::var("FREESCAPE_FULLSCREEN").map(|v| v != "0").unwrap_or(false)
}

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

/// P1 border overlay (turn 19): the decoded CME.DAT border drawn as a
/// screen-space mesh parented to the camera. Quads are grouped per palette
/// colour (<= 16 meshes) so plain ColorMaterials work without any texture
/// upload path. Transparent = palette index 0 or inside VIEW_RECT.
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

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    script: Option<Res<script::Script>>,
    windows: Single<&Window, With<PrimaryWindow>>,
) {
    let gd = load_game_data();
    let font = std::fs::read(data_dir().join("CME.EXE"))
        .ok()
        .and_then(|exe| freescape_data::unpack::load_font_glyphs(&exe));
    let font_present = font.is_some();
    if std::env::var("FREESCAPE_FONT_DEBUG").is_ok() {
        eprintln!("FONTDBG data_dir={} font_present={}", data_dir().display(), font_present);
    }
    commands.insert_resource(GameFont(font));
    commands.insert_resource(AreaNameShown(String::new()));
    let mut play = Play::new(&gd);
    let mut gs = GameState::new(&gd);
    gs.spots = load_spots_from(&spots_path());
    // FREESCAPE_NO_INTRO=1 boots straight into gameplay (deterministic
    // capture-loop / CI aid; input injection into the winit window is
    // flaky from scripts).
    gs.intro_active = script.is_none() && std::env::var("FREESCAPE_NO_INTRO").is_err();
    // `freescape-engine 28` starts in another area, for a look around.
    // Not with a list of inputs: that is a game that counts.
    let wanted = std::env::args().nth(1).filter(|_| script.is_none());
    if let Some(area) = wanted.and_then(|s| s.parse().ok()) {
        let first = play.world.entrance_ids(area).next();
        if let Some(entrance) = first {
            println!("starting in area {area} at entrance {entrance}: not a game that counts");
            play.put(area, entrance, None);
        }
    }
    let mut player = Player { pos: Vec3::ZERO, yaw: 0.0, pitch: 0.0 };
    play.show(&mut gs, &mut player, true, true);
    let ad = &gs.areas[&gs.current_area];
    println!("area {} ({}): {} objects", ad.area_id, ad.name, ad.objects.len());
    let sky = ad.sky;
    let start = player.pos;

    commands.insert_resource(gd);
    commands.insert_resource(gs);
    commands.insert_resource(play);
    commands.insert_resource(player);
    commands.insert_resource(ShotFlash::default());
    // Audio device probe: None (silent) when no device — headless-safe.
    commands.insert_resource(Sfx(if script.is_some() { None } else { sfx::SoundBank::new() }));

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

#[derive(Resource)]
struct Player {
    pos: Vec3,
    yaw: f32,
    pitch: f32,
}

/// Synthesised SFX bank (None = no audio device, silent).
#[derive(Resource)]
struct Sfx(pub Option<sfx::SoundBank>);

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
    let (left, most) = gs.strength;
    let ratio = left.clamp(0, most) as f32 / most.max(1) as f32;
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
        gs.keys,
        gs.score,
        gs.strength.0,
        gs.spirits,
    );
    for mut t in status_q.iter_mut() {
        if t.0 != line {
            t.0 = line.clone();
        }
    }
}

/// Takes over the sky colour after an area change or an FCL command.
fn refresh_sky(mut gs: ResMut<GameState>, mut cam_q: Query<&mut Camera, With<MainCam>>) {
    if !gs.needs_rebuild {
        return;
    }
    gs.needs_rebuild = false;
    if let Some(ad) = gs.areas.get(&gs.current_area) {
        let [r, g, b] = ad.sky;
        for mut cam in cam_q.iter_mut() {
            cam.clear_color = ClearColorConfig::Custom(Color::srgb(r, g, b));
        }
    }
}

/// Height of the player's eye (`Player::pos`) above the feet, mesh units.
#[cfg(any(feature = "xr", test))]
fn eye_offset(gd: &GameData, gs: &GameState) -> f32 {
    (if gs.crawling { 1.0 } else { 2.0 }) - 0.5 / area_scale(gd, gs.current_area).max(1) as f32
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

/// The game's own text for an ending.
fn ending_text(gd: &GameData, ending: Ending) -> String {
    use freescape_data::rules::message;
    let index = match ending {
        Ending::Won => 5,
        Ending::Timeout => message::TIMEOUT,
        Ending::NoStrength => message::NO_STRENGTH,
        Ending::Crushed => message::CRUSHED,
        Ending::Fallen => message::FALLEN,
    };
    let text = resolve_message(&gd.strings, &gd.riddles, index);
    text.trim().to_string()
}

/// Ticks between two thuds of a player who keeps walking against a wall.
const BUMP_REST: u32 = 25;

/// Tell the player what the rules say has happened: messages, sounds and colours. The state of
/// the game comes from [`Play::show`].
fn report(gd: &GameData, gs: &mut GameState, sfx: &mut Sfx, events: &[GameEvent], ticks: u32) {
    let ending = events.iter().find_map(|e| match e {
        GameEvent::Ended(ending) => Some(*ending),
        _ => None,
    });
    let trace = std::env::var("FREESCAPE_TRACE").is_ok();
    let (mut sounds, mut bump) = (Vec::new(), false);
    for event in events {
        let mut say = |index: u8| {
            let text = resolve_message(&gd.strings, &gd.riddles, index);
            let text = text.trim();
            println!("  message {index}: {}", text.replace('\n', " / "));
            // The text of the end comes last
            if ending.is_none() || !(1..=4).contains(&index) {
                gs.messages.push(text, Messages::kind_of(index));
            }
        };
        match *event {
            GameEvent::Message(index) => say(index),
            GameEvent::Riddle(page) => say(129 + page),
            GameEvent::Sound { id, .. } => sounds.push(id),
            GameEvent::Bump => {
                if ticks.abs_diff(gs.bumped) >= BUMP_REST {
                    bump = true;
                    gs.bumped = ticks;
                }
            }
            GameEvent::Spfx { area, src, dst } => {
                let header = gd.db.areas.iter().find(|a| a.area_id == area);
                if let (Some(h), Some(ad)) = (header, gs.areas.get_mut(&area)) {
                    let (usual, fire) = (h.usual_bg, h.under_fire_bg);
                    freescape_data::apply_spfx(&mut ad.color_remaps, usual, fire, src, dst);
                    gs.needs_rebuild = true;
                }
            }
            GameEvent::Goto { .. } | GameEvent::Key(_) | GameEvent::Hurt { .. } | GameEvent::Ended(_) => {
                println!("  {event:?} at {:.1} s", ticks as f32 / 50.0);
            }
            _ if trace => println!("  {event:?}"),
            _ => {}
        }
    }
    // The first sound of a script cuts what still rings (instruction.cpp:357-365)
    if let (Some(bank), false) = (sfx.0.as_mut(), sounds.is_empty()) {
        bank.stop_all();
        for id in sounds {
            bank.play(id);
        }
    }
    // The player's own sounds cut nothing (movement.cpp:1048, kTypeMovement)
    if let (Some(bank), true) = (sfx.0.as_mut(), bump) {
        bank.play(sfx::BUMP);
    }
    if let Some(ending) = ending {
        gs.messages.push_last(&format!("{}\nR: play again", ending_text(gd, ending)));
    }
}

/// Bring the picture of the game up to date after something was done in it.
fn follow(
    play: &mut Play,
    gd: &GameData,
    gs: &mut GameState,
    player: &mut Player,
    sfx: &mut Sfx,
    turned: bool,
) {
    play.find_cuts(gd);
    let events = play.take_events();
    report(gd, gs, sfx, &events, play.game.ticks());
    let turned = std::mem::take(&mut play.turned) || turned;
    play.show(gs, player, turned, !events.is_empty());
}

/// One frame of the game. The keyboard, VR, scripts and tests all play through this.
fn play_frame(
    play: &mut Play,
    gd: &GameData,
    gs: &mut GameState,
    player: &mut Player,
    sfx: &mut Sfx,
    input: &mut PlayerInput,
    seconds: f32,
) {
    let turned = play.advance(input, seconds);
    follow(play, gd, gs, player, sfx, turned);
}

/// A new game, as ScummVM starts one after the end screen (freescape.cpp:785-788).
fn restart_game(play: &mut Play, gd: &GameData, gs: &mut GameState, player: &mut Player, sfx: &mut Sfx) {
    play.restart(gd);
    gs.messages.clear();
    gs.obj_states.clear();
    gs.moved.clear();
    gs.bumped = 0;
    gs.needs_rebuild = true;
    for ad in gs.areas.values_mut() {
        ad.color_remaps.clear();
    }
    println!("  RESTART");
    follow(play, gd, gs, player, sfx, true);
}

/// What a hand or the crosshair points at, as a distance. The rules pick it, as they do for a
/// shot: the laser and the streak of a shot end where something can be hit.
fn aim_distance(play: &Play, origin: Vec3, dir: Vec3) -> Option<f32> {
    let (_, far) = play.game.ray(&play.world, play::to_world(origin), [dir.x, dir.y, -dir.z]);
    (far.is_finite() && !play.in_cut()).then_some(far / 32.0)
}

/// Turns keys, mouse and [`control::ControlIntent`] into the frame's [`PlayerInput`] and plays it.
fn player_control(
    (mut commands, mut meshes, mut materials): (
        Commands,
        ResMut<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
    ),
    gd: Res<GameData>,
    mut play: ResMut<Play>,
    mut gs: ResMut<GameState>,
    mut player: ResMut<Player>,
    mut sfx: ResMut<Sfx>,
    mut flash: ResMut<ShotFlash>,
    mut intent: ResMut<control::ControlIntent>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_btn: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    mut standing: Local<Option<Gait>>,
) {
    // The title plate owns the screen until any key or click after INTRO_READY_SECS (JS
    // attachDesktopDismiss); the game has not begun.
    if gs.intro_active {
        let pressed = keys.get_just_pressed().next().is_some()
            || mouse_btn.just_pressed(MouseButton::Left)
            || intent.confirm;
        if gs.intro_elapsed >= INTRO_READY_SECS && pressed {
            gs.intro_active = false;
            gs.messages.push("Welcome to Castle Master", Kind::Story);
            gs.messages.push(control::controls_hint(&intent), Kind::Story);
        }
        return;
    }
    let again = [KeyCode::KeyR, KeyCode::Enter, KeyCode::Space].iter().any(|k| keys.just_pressed(*k));
    if intent.restart || gs.ending.is_some() && (again || intent.confirm) {
        restart_game(&mut play, &gd, &mut gs, &mut player, &mut sfx);
        gs.messages.push(control::controls_hint(&intent), Kind::Story);
        return;
    }

    // A click captures the cursor, Escape lets it go. Walking works without; looking and
    // shooting with the mouse do not.
    let grabbed = cursor.grab_mode != CursorGrabMode::None;
    let click = mouse_btn.just_pressed(MouseButton::Left);
    if click && !grabbed {
        cursor.grab_mode = CursorGrabMode::Locked;
    }
    if keys.just_pressed(KeyCode::Escape) && grabbed {
        cursor.grab_mode = CursorGrabMode::None;
    }
    if grabbed && !play.in_cut() {
        player.yaw -= motion.delta.x * SENS;
        player.pitch = (player.pitch - motion.delta.y * SENS).clamp(-1.5, 1.5);
    }

    let mut input = PlayerInput {
        view: Some([player.yaw, player.pitch]),
        gait: intent.gait,
        activate: keys.just_pressed(KeyCode::KeyF) || intent.activate,
        shoot: click && grabbed || intent.shoot,
        step: intent.step.take(),
        ..default()
    };
    if gs.gait != Gait::Crawl {
        *standing = Some(gs.gait);
    }
    if keys.just_pressed(KeyCode::KeyC) {
        input.gait = Some(match gs.gait {
            Gait::Crawl => standing.unwrap_or(Gait::Run),
            _ => Gait::Crawl,
        });
    } else if keys.just_pressed(KeyCode::ShiftLeft) {
        input.gait = Some(if gs.gait == Gait::Run { Gait::Walk } else { Gait::Run });
    }
    if intent.active {
        let (sin, cos) = player.yaw.sin_cos();
        let dir = intent.move_dir;
        let relative = Vec2::new(dir.x * cos - dir.z * sin, -dir.x * sin - dir.z * cos);
        let share = (intent.move_speed / play::speed(gs.gait)).min(1.0);
        input.walk = relative.normalize_or_zero() * share;
    } else {
        let axis = |plus: KeyCode, minus: KeyCode| {
            keys.pressed(plus) as i32 as f32 - keys.pressed(minus) as i32 as f32
        };
        let walk = Vec2::new(axis(KeyCode::KeyD, KeyCode::KeyA), axis(KeyCode::KeyW, KeyCode::KeyS));
        input.walk = walk.normalize_or_zero();
    }

    let forward = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0) * Vec3::NEG_Z;
    let (origin, dir) = intent.aim.unwrap_or((player.pos, forward));
    let mut hit = SHOT_RANGE;
    if input.shoot || input.activate {
        hit = aim_distance(&play, origin, dir).unwrap_or(SHOT_RANGE);
        input.target = intent.aim.map(|_| origin + dir * hit);
    }
    play_frame(&mut play, &gd, &mut gs, &mut player, &mut sfx, &mut input, time.delta_secs());
    intent.step = input.step;

    if input.shoot {
        flash.0 = 0.14;
        // A streak from the hand to what the crosshair is on (JS spawnShotTracer)
        let from = match intent.aim {
            Some(_) => origin + dir * (hit * 0.5).min(0.5),
            None => {
                let right = Quat::from_rotation_y(player.yaw) * Vec3::X;
                origin + forward * 0.1875 - Vec3::Y * 0.125 + right * 0.125
            }
        };
        let way = origin + dir * hit - from;
        let far = way.length();
        spawn_shot_tracer(&mut commands, &mut meshes, &mut materials, from, way, far, TRACER_LIFE);
    }
}

/// Puts the desktop camera at the player's eyes.
fn place_camera(
    gs: Res<GameState>,
    player: Res<Player>,
    time: Res<Time>,
    mut cam_q: Query<(&mut Transform, &mut Camera), With<MainCam>>,
    mut told: Local<u32>,
) {
    let (Some(ad), Ok((mut t, mut cam))) = (gs.areas.get(&gs.current_area), cam_q.single_mut()) else {
        return;
    };
    // Render-only eye separation (ScummVM area.cpp:749): the eye keeps the near plane and one
    // unit away from the sides of walls. 3 world units outdoors, 1.5 indoors (CAMOUTDBG, turn 93).
    let separation = if matches!(gs.current_area, 1 | 2) { 3.0 / 32.0 } else { 1.5 / 32.0 };
    let (states, moved) = (gs.states_here(), group_delta_map(&gs, ad));
    let walls: Vec<_> = ad
        .shot_targets
        .iter()
        .filter(|(id, ..)| !states.get(id).is_some_and(|s| s.invisible || s.destroyed))
        .map(|&(id, mn, mx)| {
            let d = moved.get(&id).copied().unwrap_or_default();
            (id, std::array::from_fn(|i| mn[i] + d[i]), std::array::from_fn(|i| mx[i] + d[i]))
        })
        .collect();
    t.translation = separate_camera_from_wall(&walls, player.pos, separation);
    t.rotation = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0);
    if *told < 12 && std::env::var("FREESCAPE_CAM_DEBUG").is_ok() {
        *told += 1;
        println!("CAMDBG pos={:?} yaw_deg={} pitch={}", t.translation, player.yaw.to_degrees(), player.pitch);
    }
    // Haunted areas keep the under-fire background and shake the view (JS applyShake 0.4); the
    // original's flicker at 5-10 Hz is left out on purpose.
    let [r, g, b] = if gs.under_fire { ad.under_fire_bg } else { ad.sky };
    cam.clear_color = ClearColorConfig::Custom(Color::srgb(r, g, b));
    if gs.under_fire {
        let jitter = |k: f32| ((time.elapsed_secs() * 61.0 + k).sin() * 43758.547).fract() - 0.5;
        t.translation.x += jitter(1.0) * 0.8;
        t.translation.z += jitter(7.3) * 0.8;
    }
}

/// Saved test spots (F5) and poses from the environment, for comparisons with ScummVM. Going
/// to one breaks the rules, so only debug builds can.
fn debug_poses(
    keys: Res<ButtonInput<KeyCode>>,
    gd: Res<GameData>,
    mut play: ResMut<Play>,
    mut gs: ResMut<GameState>,
    mut player: ResMut<Player>,
    mut sfx: ResMut<Sfx>,
    mut started: Local<bool>,
) {
    // Spots are in ScummVM's world units with y at the feet: applySpotByName puts the eyes 14 higher.
    const EYES: f32 = 14.0;
    if keys.just_pressed(KeyCode::F5) {
        let p = player.pos * 32.0;
        let spot = Spot {
            name: format!("spot{}", gs.spots.len() + 1),
            area: gs.current_area,
            x: p.x,
            y: p.y - EYES,
            z: p.z,
            yaw_deg: player.yaw.to_degrees(),
        };
        println!("spot saved: {}", spot.name);
        gs.spots.push(spot);
        save_spots_to(&spots_path(), &gs.spots);
    }
    if !cfg!(debug_assertions) {
        return;
    }
    let mut go: Option<Spot> = None;
    if keys.just_pressed(KeyCode::F9) && !gs.spots.is_empty() {
        gs.spot_idx = (gs.spot_idx + 1) % gs.spots.len();
        go = Some(gs.spots[gs.spot_idx].clone());
    }
    let mut turned = false;
    if !std::mem::replace(&mut *started, true) {
        if std::env::var("FREESCAPE_SPOT_DUMP").is_ok() {
            for s in &gs.spots {
                println!("SPOT {} {} {} {} {} {}", s.name, s.area, s.x, s.y, s.z, s.yaw_deg);
            }
        }
        if let Ok(v) = std::env::var("FREESCAPE_CAM") {
            let p: Vec<f32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            if let [x, y, z, yaw, ..] = p[..] {
                play.game.place(play::to_world(Vec3::new(x, y, z)));
                player.yaw = yaw.to_radians();
            }
        }
        if let Ok(v) = std::env::var("FREESCAPE_SPOT_LOAD") {
            go = gs.spots.iter().find(|s| s.name == v).cloned();
        }
        // FREESCAPE_ENTRANCE_LOAD="area:id" arrives as a script's GOTO does
        let entrance = std::env::var("FREESCAPE_ENTRANCE_LOAD").ok();
        let entrance = entrance.as_deref().and_then(|v| v.split_once(':'));
        if let Some((Ok(area), Ok(id))) = entrance.map(|(a, e)| (a.parse::<u8>(), e.parse::<u8>())) {
            play.put(area, id, None);
            turned = true;
            let number = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<f32>().ok());
            if let Some(dz) = number("FREESCAPE_ENTRANCE_DZ") {
                let eyes = play.eyes() + Vec3::Z * dz;
                play.put(area, id, Some(eyes));
            }
            if let Some(yaw) = number("FREESCAPE_ENTRANCE_YAW") {
                let [yaw, pitch] = play::to_angles([yaw.to_radians(), 0.0]);
                play.game.look(yaw, pitch);
            }
            println!("entrance loaded: area {area} entrance {id} eyes {:?}", play.eyes());
        }
    }
    if let Some(s) = go {
        let entrance = play.world.entrance_ids(s.area).next().unwrap_or(0);
        play.put(s.area, entrance, Some(Vec3::new(s.x, s.y + EYES, s.z) / 32.0));
        let [yaw, pitch] = play::to_angles([s.yaw_deg.to_radians(), 0.0]);
        play.game.look(yaw, pitch);
        turned = true;
        println!("spot loaded: {} ({})", s.name, s.area);
    }
    if turned {
        follow(&mut play, &gd, &mut gs, &mut player, &mut sfx, true);
    }
}

fn hud_message_update(
    mut text_q: Query<(&mut Text, &mut Visibility), With<HudText>>,
    mut gs: ResMut<GameState>,
    intent: Res<control::ControlIntent>,
    time: Res<Time>,
) {
    if !intent.paused && !gs.intro_active {
        gs.messages.tick(time.delta_secs());
    }
    let text = gs.messages.text();
    for (mut t, mut vis) in text_q.iter_mut() {
        if t.0 != text {
            t.0 = text.to_string();
        }
        *vis = if text.is_empty() { Visibility::Hidden } else { Visibility::Visible };
    }
}

/// A `--smoke*` or `--render*` argument, or one of the bot that is gone, for when no mode has
/// taken it.
fn unknown_headless_mode(mut args: impl Iterator<Item = String>) -> Option<String> {
    args.find(|a| ["--smoke", "--render", "--bot", "--gate"].iter().any(|m| a.starts_with(m)))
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
    if let Some(check) = std::env::args().find_map(|a| checks::by_flag(&a)) {
        std::process::exit(check());
    }
    // --render-view: headless software render of an area to a BMP so the
    // agent can visually verify its own work (no window, no GPU).
    if std::env::args().any(|a| a == "--render-view") {
        std::process::exit(checks::render_view());
    }
    // --render-portals [dir]: pictures through doorways and what they cost, on
    // the real renderer but without a window.
    if std::env::args().any(|a| a == "--render-portals") {
        std::process::exit(portals::harness::render_portals());
    }
    // --portal-stats: every doorway that is open at the start of the game.
    if std::env::args().any(|a| a == "--portal-stats") {
        std::process::exit(portals::harness::portal_stats());
    }

    // --headless <inputs>: play a list of inputs without a window.
    if std::env::args().any(|a| a == "--headless") {
        std::process::exit(script::headless());
    }

    // --xr / FREESCAPE_XR=1: play in a headset. Without it, or without a
    // headset, the game is the plain desktop game.
    let want_xr = std::env::args().any(|a| a == "--xr")
        || std::env::var("FREESCAPE_XR").is_ok_and(|v| v != "0");
    #[cfg(feature = "xr")]
    {
        // Headless checks of the VR code; neither opens a window nor
        // contacts the OpenXR runtime in use.
        if std::env::args().any(|a| a == "--smoke-xr") {
            std::process::exit(xr::harness::smoke_fallback());
        }
        if std::env::args().any(|a| a == "--render-vr") {
            std::process::exit(xr::harness::render_vr());
        }
    }
    // A headless mode this build does not have must not open the game window.
    if let Some(flag) = unknown_headless_mode(std::env::args().skip(1)) {
        eprintln!("{flag}: this build has no such mode (VR modes need --features xr)");
        std::process::exit(2);
    }
    #[cfg(not(feature = "xr"))]
    if want_xr {
        eprintln!("--xr: this build has no VR support (build with --features xr). Starting the desktop game.");
    }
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
    let mut app = App::new();
    #[cfg(feature = "xr")]
    if want_xr {
        xr::add_default_plugins(&mut app, window_plugin);
    } else {
        app.add_plugins(DefaultPlugins.set(window_plugin));
    }
    #[cfg(not(feature = "xr"))]
    app.add_plugins(DefaultPlugins.set(window_plugin));
    add_game(&mut app);
    app.run();
}

/// Everything of the game that does not depend on how the app is shown.
fn add_game(app: &mut App) {
    app.init_resource::<control::ControlIntent>();
    app.add_plugins(portals::WorldPlugin);
    app.add_systems(Startup, (setup, border_overlay_ui, warm_up_tracer))
        .add_systems(
            Update,
            (
                intro_update,
                intro_visibility,
                tick_tracers,
            ),
        )
        .add_systems(
            Update,
            (
                tick_crosshair_flash,
                version_title,
                hud_message_update,
                status_update,
                p2_widgets_update,
                area_name_font_update,
            ),
        )
        .add_systems(
            Update,
            (debug_poses.run_if(not(resource_exists::<script::Script>)), player_control, place_camera)
                .chain()
                .run_if(control::not_paused),
        )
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
        .add_systems(Update, refresh_sky.after(player_control).before(place_camera));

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
}

/// One-shot: request a primary-window screenshot at t>5 s (FREESCAPE_DIAG).
/// Turn 56: un-gated so release builds can capture headless too.
fn diag_screenshot_trigger(
    mut commands: Commands,
    play: Res<Play>,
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
        .and_then(|v| v.parse::<u32>().ok())
    {
        Some(n) => play.game.ticks() / 10 >= n,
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
