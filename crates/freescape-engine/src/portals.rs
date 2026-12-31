//! Drawing the castle: the room the player is in, and through every open
//! doorway the room behind it as it is right now, and the rooms behind that.
//!
//! There are no extra cameras or passes. A room seen through a doorway is an
//! ordinary mesh, posed so that its entrance meets the doorway, and
//! `portals/world.wesl` cuts every room to its doorway per pixel along the
//! view ray. So it works for any camera, and for each eye by itself.
//!
//! This is only a picture: walking through is up to the game's own triggers.
//!
//! * [`doorway`] decides what is an opening and where the far room belongs.
//! * [`view`] picks the rooms in view.
//! * [`surface`] builds the meshes.
//! * [`show_world`] keeps the entities up to date. It reads the game state and
//!   notices changed objects by itself.
//!
//! `FREESCAPE_PORTALS=0` switches the view through doorways off.

pub mod doorway;
#[cfg(not(target_family = "wasm"))]
pub mod harness;
mod surface;
#[cfg(test)]
mod tests;
pub mod view;

use bevy::asset::embedded_asset;
use bevy::camera::visibility::{NoFrustumCulling, VisibilitySystems};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use crate::{AreaMesh, GameData, GameState, MainCam};
use doorway::Opening;
use view::{Node, Viewer};

/// Rooms drawn besides the one the player is in.
pub const MAX_NODES: usize = 8;
/// Doorways in a row one can look through.
pub const MAX_DEPTH: usize = 4;
/// Corners of a doorway.
const MAX_EDGES: usize = 6;

/// How the world is looked at.
#[derive(Resource, Debug, Clone)]
pub struct Look {
    /// Show rooms behind open doorways.
    pub portals: bool,
    /// Two eyes look around freely, instead of one camera with a known field
    /// of view.
    pub stereo: bool,
    /// The tracked head in the world. It can be away from the main camera: the
    /// camera rests while the game does, keeps off walls and shakes under fire.
    pub head: Option<Transform>,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            portals: std::env::var("FREESCAPE_PORTALS").as_deref() != Ok("0"),
            stereo: false,
            head: None,
        }
    }
}

#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
struct NodeUniform {
    plane: Vec4,
    parent: u32,
    edge_count: u32,
    first: u32,
    end: u32,
    edges: [Vec4; MAX_EDGES],
}

impl NodeUniform {
    fn new(node: &Node) -> Self {
        let n = node.normal;
        let middle = node.shape.iter().sum::<Vec3>() / node.shape.len() as f32;
        let mut edges = [Vec4::ZERO; MAX_EDGES];
        let corners = node.shape.len().min(MAX_EDGES);
        for (i, edge) in edges.iter_mut().take(corners).enumerate() {
            let a = node.shape[i];
            let m = n.cross(node.shape[(i + 1) % node.shape.len()] - a).normalize_or_zero();
            let m = if m.dot(middle - a) < 0.0 { -m } else { m };
            *edge = m.extend(m.dot(a));
        }
        NodeUniform {
            plane: n.extend(n.dot(node.shape[0])),
            parent: node.parent as u32,
            edge_count: corners as u32,
            edges,
            ..default()
        }
    }
}

#[derive(ShaderType, Debug, Clone, PartialEq)]
struct WorldUniform {
    palette: [Vec4; 48],
    nodes: [NodeUniform; MAX_NODES],
    sky: Vec4,
    room: u32,
    root_end: u32,
    dither_cell: f32,
}

/// Material of all castle surfaces.
#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
#[bind_group_data(WorldKey)]
pub struct WorldMaterial {
    #[uniform(0)]
    uniform: WorldUniform,
    portals: bool,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorldKey {
    portals: bool,
}

impl From<&WorldMaterial> for WorldKey {
    fn from(m: &WorldMaterial) -> Self {
        WorldKey { portals: m.portals }
    }
}

impl Material for WorldMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://freescape_engine/portals/world.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // The shader leaves out the sides that are not seen.
        descriptor.primitive.cull_mode = None;
        if key.bind_group_data.portals
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("PORTALS".into());
        }
        Ok(())
    }
}

/// What is known of a room as long as nothing in it changes.
struct Room {
    signature: u64,
    mesh: Handle<Mesh>,
    openings: Arc<Vec<Opening>>,
}

/// The entities and assets the world is drawn with.
#[derive(Resource)]
struct Shown {
    rooms: HashMap<u8, Room>,
    /// The room the player is in; its material without and with doorways.
    root: Entity,
    root_materials: [Handle<WorldMaterial>; 2],
    /// Mountains around the player outdoors.
    panorama: Entity,
    slots: Vec<Slot>,
    /// Behind a room with a sky: without and with mountains.
    skies: [Handle<Mesh>; 2],
    /// Uniform of all materials but for `room` and `sky`.
    table: WorldUniform,
    nodes: Vec<Node>,
}

struct Slot {
    room: Entity,
    sky: Entity,
    material: Handle<WorldMaterial>,
}

/// The rooms currently shown through doorways, for checks.
#[derive(Resource, Debug, Default, Clone)]
pub struct InView(pub Vec<Node>);

/// Part of everything [`doorway`] and [`surface`] read that can change.
fn signature(gs: &GameState, area: u8, deltas: &HashMap<u8, [f32; 3]>) -> Option<u64> {
    let ad = gs.areas.get(&area)?;
    let mut h = DefaultHasher::new();
    for o in &ad.render_objects {
        let st = doorway::state_of(gs, ad, o.id);
        (st.invisible, st.destroyed).hash(&mut h);
        if let Some(d) = deltas.get(&o.id) {
            (o.id, d.map(f32::to_bits)).hash(&mut h);
        }
    }
    ad.color_remaps.hash(&mut h);
    Some(h.finish())
}

/// Brings the mesh and the doorways of a room up to date.
fn refresh_room(
    rooms: &mut HashMap<u8, Room>,
    meshes: &mut Assets<Mesh>,
    gd: &GameData,
    gs: &GameState,
    area: u8,
) {
    let Some(ad) = gs.areas.get(&area) else { return };
    let deltas = crate::group_delta_map(gs, ad);
    let Some(signature) = signature(gs, area, &deltas) else { return };
    if rooms.get(&area).is_some_and(|r| r.signature == signature) {
        return;
    }
    let openings = Arc::new(doorway::openings(gd, gs, ad, &deltas));
    let lenders = openings.iter().filter(|o| o.panel.is_some()).map(|o| o.object).collect();
    let mesh = surface::area_mesh(gd, gs, ad, &deltas, &lenders);
    match rooms.get_mut(&area) {
        Some(room) => {
            // A new asset would leave a frame without the room.
            let _ = meshes.insert(&room.mesh, mesh);
            room.signature = signature;
            room.openings = openings;
        }
        None => {
            rooms.insert(area, Room { signature, mesh: meshes.add(mesh), openings });
        }
    }
}

fn sky_colour(gd: &GameData, gs: &GameState, area: u8) -> Option<Vec4> {
    // Index 0 is the key colour: indoors there is no sky to draw.
    let hdr = gd.db.areas.iter().find(|a| a.area_id == area)?;
    let [r, g, b] = gs.areas.get(&area)?.sky;
    (hdr.flags & 0x0F != 0).then(|| Color::srgb(r, g, b).to_linear().to_vec4())
}

fn spawn_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<WorldMaterial>>,
) {
    let table = WorldUniform {
        palette: surface::palette_colours(),
        nodes: default(),
        sky: Vec4::W,
        room: 0,
        root_end: 0,
        dither_cell: 0.0,
    };
    let picture = crate::files::read("BG_RAW.bin")
        .or_else(|| freescape_data::unpack::load_background(&crate::files::read("CME.EXE")?))
        .and_then(|raw| freescape_data::bin_img::decode_planar_rows(&raw, 0, 18, 504))
        .filter(|_| std::env::var("FREESCAPE_SKYBOX").as_deref() != Ok("0"));
    let picture = picture.as_deref();
    let mut material = |portals| {
        materials.add(WorldMaterial { uniform: table.clone(), portals })
    };
    let root_materials = [material(false), material(true)];
    let empty = meshes.add(surface::backdrop_mesh(None, false));
    let mut part = |material: &Handle<WorldMaterial>, mesh: Handle<Mesh>| {
        commands
            .spawn((Mesh3d(mesh), MeshMaterial3d(material.clone()), Transform::default()))
            .id()
    };
    let root = part(&root_materials[0], empty.clone());
    let panorama = part(&root_materials[0], meshes.add(surface::backdrop_mesh(picture, false)));
    // Draws nothing, but has the pipeline ready before the first doorway.
    let warm_up = part(&root_materials[1], empty.clone());
    let slots: Vec<Slot> = (0..MAX_NODES)
        .map(|_| {
            let material = material(true);
            Slot {
                room: part(&material, empty.clone()),
                sky: part(&material, empty.clone()),
                material,
            }
        })
        .collect();
    commands.entity(root).insert(AreaMesh);
    commands.entity(panorama).insert(NoFrustumCulling);
    commands.entity(warm_up).insert(NoFrustumCulling);
    for slot in &slots {
        commands.entity(slot.room).insert(Visibility::Hidden);
        commands.entity(slot.sky).insert((Visibility::Hidden, NoFrustumCulling));
    }
    let skies = [None, picture].map(|p| meshes.add(surface::backdrop_mesh(p, true)));
    commands.insert_resource(Shown {
        rooms: HashMap::new(),
        root,
        root_materials,
        panorama,
        slots,
        skies,
        table,
        nodes: Vec::new(),
    });
}

/// First and one past the last node whose doorway is in this room; doorways of
/// one room are always neighbours in the list.
fn doorways_of(nodes: &[Node], room: usize) -> (u32, u32) {
    let first = nodes.iter().position(|n| n.parent == room).unwrap_or(0);
    let count = nodes.iter().filter(|n| n.parent == room).count();
    (first as u32, (first + count) as u32)
}

/// What can be seen from this pose of the main camera; in VR, of the head.
fn viewer(camera: &Transform, projection: &Projection, stereo: bool) -> Viewer {
    let head = camera.translation;
    let forward = camera.forward().as_vec3();
    if stereo {
        // The eyes are some 3 cm to either side.
        let side = camera.right().as_vec3() * 0.06;
        return Viewer { eyes: vec![head, head - side, head + side], forward, half_angle: 1.75 };
    }
    let half_angle = match projection {
        Projection::Perspective(p) => {
            let up = (p.fov / 2.0).tan();
            (up * up * (1.0 + p.aspect_ratio.max(1.6).powi(2))).sqrt().atan()
        }
        _ => 1.0,
    };
    Viewer { eyes: vec![head], forward, half_angle }
}

type Surface = (
    &'static mut Mesh3d,
    &'static mut MeshMaterial3d<WorldMaterial>,
    &'static mut Transform,
    &'static mut Visibility,
);

/// Shows the player's room and every room in view, as the game has them now.
fn show_world(
    gd: Res<GameData>,
    gs: Res<GameState>,
    look: Res<Look>,
    shown: ResMut<Shown>,
    mut in_view: ResMut<InView>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    camera: Single<(&Transform, &Projection), With<MainCam>>,
    mut surfaces: Query<Surface, Without<MainCam>>,
) {
    let shown = shown.into_inner();
    let (camera, projection) = *camera;
    let camera = look.head.as_ref().unwrap_or(camera);
    let rooms = &mut shown.rooms;
    refresh_room(rooms, &mut meshes, &gd, &gs, gs.current_area);
    let nodes = if look.portals {
        let viewer = viewer(camera, projection, look.stereo);
        // The far side of each doorway is checked for changes once a frame.
        let mut fresh = vec![gs.current_area];
        view::rooms_in_view(&viewer, gs.current_area, |area| {
            if !fresh.contains(&area) {
                refresh_room(rooms, &mut meshes, &gd, &gs, area);
                fresh.push(area);
            }
            rooms.get(&area).map(|r| r.openings.clone()).unwrap_or_default()
        })
    } else {
        Vec::new()
    };
    // Rooms at the end of a row have not been asked for their doorways.
    for node in &nodes {
        refresh_room(rooms, &mut meshes, &gd, &gs, node.area);
    }

    let dither_cell = if look.stereo { 2.0 * doorway::UNIT } else { 0.0 };
    if shown.nodes != nodes || shown.table.dither_cell != dither_cell {
        shown.table.dither_cell = dither_cell;
        for (i, (slot, node)) in shown.table.nodes.iter_mut().zip(&nodes).enumerate() {
            *slot = NodeUniform::new(node);
            (slot.first, slot.end) = doorways_of(&nodes, i + 1);
        }
        shown.table.root_end = doorways_of(&nodes, 0).1;
        let mut put = |handle: &Handle<WorldMaterial>, room: usize, sky: Vec4| {
            if let Some(mut m) = materials.get_mut(handle) {
                m.uniform = WorldUniform { room: room as u32, sky, ..shown.table.clone() };
            }
        };
        for handle in &shown.root_materials {
            put(handle, 0, Vec4::W);
        }
        for (i, node) in nodes.iter().enumerate() {
            let sky = sky_colour(&gd, &gs, node.area).unwrap_or(Vec4::W);
            put(&shown.slots[i].material, i + 1, sky);
        }
        in_view.0.clone_from(&nodes);
    }

    // Writes only what differs, so that unchanged entities cost nothing.
    let mut show = |e: Entity, visible: bool, mesh: Option<&Handle<Mesh>>, at: Transform| {
        let Ok((mut m, _, mut t, mut v)) = surfaces.get_mut(e) else { return };
        v.set_if_neq(if visible { Visibility::Visible } else { Visibility::Hidden });
        if visible {
            t.set_if_neq(at);
            if let Some(mesh) = mesh
                && m.0 != *mesh
            {
                m.0 = mesh.clone();
            }
        }
    };
    let around = Transform::from_translation(camera.translation);
    let here = shown.rooms.get(&gs.current_area).map(|r| &r.mesh);
    show(shown.root, here.is_some(), here, Transform::IDENTITY);
    show(shown.panorama, matches!(gs.current_area, 1 | 2), None, around);
    for (i, slot) in shown.slots.iter().enumerate() {
        let node = nodes.get(i);
        let mesh = node.and_then(|n| shown.rooms.get(&n.area)).map(|r| &r.mesh);
        show(slot.room, mesh.is_some(), mesh, node.map(|n| n.place).unwrap_or_default());
        let sky = node.filter(|n| sky_colour(&gd, &gs, n.area).is_some());
        let mesh = sky.map(|n| &shown.skies[matches!(n.area, 1 | 2) as usize]);
        let at = around.with_rotation(node.map(|n| n.place.rotation).unwrap_or_default());
        show(slot.sky, mesh.is_some(), mesh, at);
    }
    let material = &shown.root_materials[!nodes.is_empty() as usize];
    for e in [shown.root, shown.panorama] {
        if let Ok((_, mut m, ..)) = surfaces.get_mut(e)
            && m.0 != *material
        {
            m.0 = material.clone();
        }
    }
    shown.nodes = nodes;
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "portals/world.wesl");
        app.add_plugins(MaterialPlugin::<WorldMaterial>::default())
            .init_resource::<Look>()
            .init_resource::<InView>()
            .add_systems(Startup, spawn_world)
            .add_systems(
                PostUpdate,
                show_world
                    .run_if(resource_exists::<GameState>)
                    .before(TransformSystems::Propagate)
                    .before(VisibilitySystems::CalculateBounds),
            );
    }
}
