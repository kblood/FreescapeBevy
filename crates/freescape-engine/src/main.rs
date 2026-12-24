#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! FreescapeBevy engine — milestone 1: render a Castle Master area flat-shaded
//! with the EGA palette and walk around in first person.
//!
//! Usage: `freescape-engine [area_id]` (default: the DB's start area).
//! Data is read from `tests/data/` at the workspace root.

use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowResolution},
};
use freescape_data::{CastleDb, parse_area_objects, parse_dos_db, rolling_xor_decrypt};
use std::path::PathBuf;

mod geom;
mod palette;

/// Eye height above the area floor, in metres (Freescape units / 32).
const EYE_HEIGHT: f32 = 3.5;
/// Walk speed, metres per second.
const SPEED: f32 = 14.0;
/// Mouse sensitivity.
const SENS: f32 = 0.0022;

#[derive(Resource)]
struct World {
    /// Player position; y is derived (floor + EYE_HEIGHT).
    pos: Vec3,
    yaw: f32,
    pitch: f32,
    /// Area floor height (lowest object bottom).
    floor_y: f32,
    /// Solid AABBs of the area: (min, max) per collider.
    colliders: Vec<([f32; 3], [f32; 3])>,
}

/// Player collision radius in metres.
const PLAYER_RADIUS: f32 = 0.9;
/// Player height above the floor for collision (eye + headroom).
const PLAYER_HEIGHT: f32 = 5.0;

/// Solid collider AABB for an object, or None if it doesn't block walking.
///
/// NOTE (castle-ir): the JS port distinguishes `solidBox` from the raw render
/// extent; milestone 1 uses the render AABB. Refine when FCL portals land.
fn collider_aabb(o: &freescape_data::FObject, scale: u8) -> Option<([f32; 3], [f32; 3])> {
    use freescape_data::world_coord;
    let w = |r: u8| world_coord(r, scale) as f32 / 32.0;
    let mn = [w(o.pos_units[0]), w(o.pos_units[1]), w(o.pos_units[2])];
    let mx = [
        mn[0] + w(o.size_units[0]),
        mn[1] + w(o.size_units[1]),
        mn[2] + w(o.size_units[2]),
    ];
    match o.obj_type {
        1 => Some((mn, mx)), // cube: fully solid
        3 => {
            // rectangle: walls block, floors/ceilings (sy == 0) don't
            if o.size_units[1] == 0 {
                return None;
            }
            // inflate the zero-thickness axis so the wall is solid
            let mut mn2 = mn;
            let mut mx2 = mx;
            for a in 0..3 {
                if mx[a] - mn[a] < 0.01 {
                    mn2[a] -= 0.25;
                    mx2[a] += 0.25;
                }
            }
            Some((mn2, mx2))
        }
        4..=9 => Some((mn, mx)), // pyramids: bounding box blocks
        _ => None,
    }
}

/// Would a player AABB centred at (x, z) overlap any collider?
fn blocked(colliders: &[([f32; 3], [f32; 3])], floor_y: f32, x: f32, z: f32) -> bool {
    let pmin = [x - PLAYER_RADIUS, floor_y, z - PLAYER_RADIUS];
    let pmax = [x + PLAYER_RADIUS, floor_y + PLAYER_HEIGHT, z + PLAYER_RADIUS];
    for (mn, mx) in colliders {
        if pmin[0] < mx[0] && pmax[0] > mn[0]
            && pmin[1] < mx[1] && pmax[1] > mn[1]
            && pmin[2] < mx[2] && pmax[2] > mn[2]
        {
            return true;
        }
    }
    false
}

#[derive(Component)]
struct MainCam;

fn data_dir() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // crates/freescape-engine → workspace root
    manifest.join("../../tests/data").canonicalize().unwrap_or(manifest.join("../../tests/data"))
}

fn load_db() -> (Vec<u8>, CastleDb) {
    let dir = data_dir();
    let raw = std::fs::read(dir.join("CMEDF")).expect("tests/data/CMEDF missing");
    let dec = rolling_xor_decrypt(&raw, 24);
    let db = parse_dos_db(&dec).expect("CMEDF parse failed");
    (dec, db)
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (dec, db) = load_db();

    // Area selection: first CLI arg = area id, else the DB's start area.
    let want: u8 = std::env::args().skip(1).next().and_then(|s| s.parse().ok())
        .unwrap_or(db.start_area);
    let area = db.areas.iter()
        .find(|a| a.area_id == want)
        .unwrap_or_else(|| panic!("area id {want} not in DB"));

    // Area name from the language file.
    let lang_raw = std::fs::read(data_dir().join("CMLE")).expect("tests/data/CMLE missing");
    let lang_dec = rolling_xor_decrypt(&lang_raw, 24);
    let strings = freescape_data::read_lang_strings(&lang_dec, 0x11, 400);
    let name = freescape_data::resolve_area_name(&strings, area.area_id, area.name_index)
        .unwrap_or_else(|| format!("area {}", area.area_id));

    let objects = parse_area_objects(&dec, area.offset, area.object_count, area.scale)
        .expect("area objects parse failed");
    println!("area {} ({}): {} objects", area.area_id, name, objects.len());

    // Build triangles grouped by mapped EGA colour.
    let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
    for o in &objects {
        geom::build_area(&mut groups, o, area.scale, &db.color_map);
    }
    let tri_count: usize = groups.iter().map(|g| g.len()).sum();
    println!("triangles: {tri_count}");

    // One entity per colour group.
    for (ci, tris) in groups.into_iter().enumerate() {
        if tris.is_empty() {
            continue;
        }
        let mut positions: Vec<[f32; 3]> = Vec::with_capacity(tris.len() * 3);
        let mut normals: Vec<[f32; 3]> = Vec::with_capacity(tris.len() * 3);
        for t in &tris {
            // Flat normal per triangle.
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

        let [r, g, b] = palette::EGA_PALETTE[ci];
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                // Freescape has no lighting model: a little emissive keeps the
                // flat colours readable even where the sun doesn't reach.
                emissive: bevy::color::LinearRgba::rgb(r * 0.45, g * 0.45, b * 0.45),
                perceptual_roughness: 1.0,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.0, 0.0),
        ));
    }

    // Sky: camera clear colour from the area flags.
    let sky = palette::sky_colour(&db.color_map, area.flags);
    println!("sky from flags {:02X} → {:?}", area.flags, sky);

    // Player start: centre of the area's bounding box.
    let mut min = Vec3::splat(f32::MAX);
    let mut max = Vec3::splat(f32::MIN);
    for o in &objects {
        if o.obj_type == 0 || o.obj_type == 15 {
            continue;
        }
        let p = Vec3::new(
            freescape_data::world_coord(o.pos_units[0], area.scale) as f32 / 32.0,
            freescape_data::world_coord(o.pos_units[1], area.scale) as f32 / 32.0,
            freescape_data::world_coord(o.pos_units[2], area.scale) as f32 / 32.0,
        );
        let s = Vec3::new(
            freescape_data::world_coord(o.size_units[0], area.scale) as f32 / 32.0,
            freescape_data::world_coord(o.size_units[1], area.scale) as f32 / 32.0,
            freescape_data::world_coord(o.size_units[2], area.scale) as f32 / 32.0,
        );
        min = min.min(p);
        max = max.max(p + s);
    }
    let centre = (min + max) * 0.5;
    println!("area bounds: {:?} .. {:?}", min, max);

    // Solid colliders from geometry objects.
    let colliders: Vec<([f32; 3], [f32; 3])> = objects.iter()
        .filter_map(|o| collider_aabb(o, area.scale))
        .collect();
    println!("colliders: {}", colliders.len());

    // Spawn safety: if the centre is inside a collider, nudge along +x/-x.
    let mut start = Vec3::new(centre.x, min.y + EYE_HEIGHT, centre.z);
    if blocked(&colliders, min.y, start.x, start.z) {
        for &dx in &[4.0f32, -4.0, 8.0, -8.0, 12.0, -12.0] {
            start.x += dx;
            if !blocked(&colliders, min.y, start.x, start.z) {
                break;
            }
            start.x -= dx;
        }
    }

    commands.insert_resource(World {
        pos: start,
        yaw: 0.0,
        pitch: 0.0,
        floor_y: min.y,
        colliders,
    });

    commands.spawn((
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(sky[0], sky[1], sky[2])),
            ..default()
        },
        MainCam,
        Transform::from_translation(start),
    ));

    // Sun: Freescape is unlit, but a soft directional light gives the flat
    // faces some depth; emissive carries the base colour.
    commands.spawn((
        DirectionalLight {
            illuminance: 1800.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_xyzw(-0.5, 0.3, -0.4, 0.7).normalize()),
    ));
}

fn player_control(
    mut world: ResMut<World>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    mut query: Query<&mut Transform, With<MainCam>>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    mouse_btn: Res<ButtonInput<MouseButton>>,
) {
    // Capture the cursor on click; release with Escape.
    let grabbed = cursor.grab_mode != CursorGrabMode::None;
    if mouse_btn.just_pressed(MouseButton::Left) && !grabbed {
        cursor.grab_mode = CursorGrabMode::Locked;
    }
    if keys.just_pressed(KeyCode::Escape) && grabbed {
        cursor.grab_mode = CursorGrabMode::None;
    }

    if !grabbed {
        return;
    }

    world.yaw -= motion.delta.x * SENS;
    world.pitch = (world.pitch - motion.delta.y * SENS).clamp(-1.5, 1.5);

    let mut dir = Vec3::ZERO;
    // Bevy camera looks down -Z; yaw 0 faces -Z.
    let forward = Vec3::new(-world.yaw.sin(), 0.0, -world.yaw.cos());
    let right = Vec3::new(-world.yaw.cos(), 0.0, world.yaw.sin());
    if keys.pressed(KeyCode::KeyW) { dir += forward; }
    if keys.pressed(KeyCode::KeyS) { dir -= forward; }
    if keys.pressed(KeyCode::KeyA) { dir -= right; }
    if keys.pressed(KeyCode::KeyD) { dir += right; }
    if dir.length_squared() > 0.0 {
        let step = dir.normalize() * SPEED * time.delta_secs();
        // Axis-separated movement: slide along walls.
        if !blocked(&world.colliders, world.floor_y, world.pos.x + step.x, world.pos.z) {
            world.pos.x += step.x;
        }
        if !blocked(&world.colliders, world.floor_y, world.pos.x, world.pos.z + step.z) {
            world.pos.z += step.z;
        }
    }
    world.pos.y = world.floor_y + EYE_HEIGHT;

    if let Ok(mut t) = query.single_mut() {
        t.translation = world.pos;
        t.rotation = Quat::from_euler(EulerRot::YXZ, world.yaw, world.pitch, 0.0);
    }
}

/// Headless smoke test: parse the DB, build every area's geometry, print
/// stats. Exit code 0 = all areas parsed and meshed. No window, no GPU.
fn smoke() -> i32 {
    let (dec, db) = load_db();
    let lang_raw = std::fs::read(data_dir().join("CMLE")).expect("CMLE missing");
    let lang_dec = rolling_xor_decrypt(&lang_raw, 24);
    let strings = freescape_data::read_lang_strings(&lang_dec, 0x11, 400);

    let mut total_objs = 0usize;
    let mut total_tris = 0usize;
    let mut total_colliders = 0usize;
    let mut failed = 0usize;
    for area in &db.areas {
        let name = freescape_data::resolve_area_name(&strings, area.area_id, area.name_index)
            .unwrap_or_default();
        match parse_area_objects(&dec, area.offset, area.object_count, area.scale) {
            Ok(objects) => {
                let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
                for o in &objects {
                    geom::build_area(&mut groups, o, area.scale, &db.color_map);
                }
                let tris: usize = groups.iter().map(|g| g.len()).sum();
                let cols = objects.iter().filter_map(|o| collider_aabb(o, area.scale)).count();
                total_objs += objects.len();
                total_tris += tris;
                total_colliders += cols;
                println!("area {:3} {:20} objs {:3} tris {:6} colliders {:3}", area.area_id, name, objects.len(), tris, cols);
            }
            Err(e) => {
                eprintln!("area {} ({}): PARSE FAILED: {}", area.area_id, name, e);
                failed += 1;
            }
        }
    }
    println!("smoke: {} areas, {} objects, {} triangles, {} colliders, {} failures",
        db.areas.len(), total_objs, total_tris, total_colliders, failed);
    if failed > 0 { 1 } else { 0 }
}

fn main() {
    // --smoke: headless verification of the data + geometry pipeline (no
    // window, no GPU). Prints stats and exits. NEVER run the plain binary
    // from an agent shell — it opens a window and blocks.
    if std::env::args().any(|a| a == "--smoke") {
        std::process::exit(smoke());
    }

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "FreescapeBevy — milestone 1".into(),
                resolution: WindowResolution::new(1280, 720),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, player_control)
        .run();
}