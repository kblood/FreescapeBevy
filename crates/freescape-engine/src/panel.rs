//! The parts of the panel that move: strength, spirits, keys and the flag, over the picture of the
//! border and in the same way as it.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;
use bevy::window::PrimaryWindow;
use freescape_data::bin_img::EGA_PALETTE;
use freescape_data::panel::{Panel, SCREEN, Shown};

use crate::flat::FlatMaterial;
use crate::{BorderCam, GameState, files};

/// Distance from the camera: before the border, behind the letters.
const AWAY: f32 = 0.245;
/// Ticks of the rules one picture of the flag stays.
const FLAG_TICKS: u32 = 10;

#[derive(Resource)]
pub struct Meters {
    panel: Panel,
    mesh: Handle<Mesh>,
    entity: Entity,
    /// What the mesh shows, and the shape of the window it is for.
    now: Option<(Shown, f32)>,
}

/// Without CME.EXE, or without a border, there is nothing to show.
pub fn load(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<FlatMaterial>>) {
    if crate::fullscreen_mode() || std::env::var("FREESCAPE_BORDER_OVERLAY").as_deref() == Ok("0") {
        return;
    }
    let Some(panel) = files::read("CME.EXE").and_then(|exe| Panel::load(&exe)) else { return };
    let mesh = meshes.add(mesh_of(&[], 1.0));
    let entity = commands
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(materials.add(FlatMaterial::new(Color::WHITE))),
            RenderLayers::layer(1),
            NoFrustumCulling,
        ))
        .id();
    commands.insert_resource(Meters { panel, mesh, entity, now: None });
}

pub fn update(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    meters: Option<ResMut<Meters>>,
    gs: Res<GameState>,
    window: Single<&Window, With<PrimaryWindow>>,
    cam: Single<Entity, With<BorderCam>>,
) {
    let Some(mut meters) = meters else { return };
    let of = |n: i32| n.max(0) as usize;
    let shown = Shown {
        strength: of(gs.strength.0),
        spirits: of(gs.spirits_at),
        keys: gs.keys,
        flag: (gs.ticks / FLAG_TICKS % 4) as usize,
    };
    let now = Some((shown, window.width() / window.height().max(1.0)));
    if meters.now == now {
        return;
    }
    if meters.now.is_none() {
        commands.entity(meters.entity).insert(ChildOf(*cam));
    }
    meters.now = now;
    let screen = meters.panel.draw(shown);
    let _ = meshes.insert(&meters.mesh, mesh_of(&screen, window.width() / window.height().max(1.0)));
}

/// One rectangle for every run of pixels of one colour, before a camera with the border's 75 degrees.
fn mesh_of(screen: &[Option<u8>], aspect: f32) -> Mesh {
    let high = (75f32.to_radians() / 2.0).tan() * AWAY;
    let wide = high * aspect;
    let place = |x: usize, y: usize| {
        let (x, y) = (x as f32 / SCREEN.0 as f32, y as f32 / SCREEN.1 as f32);
        [(x * 2.0 - 1.0) * wide, (1.0 - y * 2.0) * high, -AWAY]
    };
    let (mut places, mut colours) = (Vec::new(), Vec::new());
    for (y, row) in screen.chunks(SCREEN.0).enumerate() {
        let mut x = 0;
        for run in row.chunk_by(|a, b| a == b) {
            let end = x + run.len();
            if let Some(c) = run[0] {
                let [r, g, b] = EGA_PALETTE[c as usize & 15];
                let corners = [(x, y), (end, y), (end, y + 1), (x, y), (end, y + 1), (x, y + 1)];
                places.extend(corners.map(|(x, y)| place(x, y)));
                colours.extend([Color::srgb_u8(r, g, b).to_linear().to_f32_array(); 6]);
            }
            x = end;
        }
    }
    // An empty mesh is not drawn, and so does not have the pipeline ready.
    if places.is_empty() {
        places = vec![[0.0; 3]; 3];
        colours = vec![[0.0; 4]; 3];
    }
    let normals = vec![[0.0, 0.0, 1.0]; places.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}
