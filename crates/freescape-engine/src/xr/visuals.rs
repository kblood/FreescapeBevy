//! Hands, laser, weapon, vignette, and the quads the panels are shown on.
//! All of them are children of the tracking root, in metres.

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use std::f32::consts::FRAC_PI_2;

use super::*;

/// Unlit, drawn over the scene regardless of depth: a panel half inside a wall
/// is worse than a panel in front of it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct OverlayMaterial {
    /// Straight alpha.
    #[uniform(0)]
    pub color: LinearRgba,
    /// x: 1 = fade towards the centre of the quad (vignette).
    #[uniform(1)]
    pub params: Vec4,
    /// Premultiplied alpha, as a UI camera leaves it.
    #[texture(2)]
    #[sampler(3)]
    pub texture: Option<Handle<Image>>,
    /// Higher is drawn later.
    pub order: f32,
}

impl Material for OverlayMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://freescape_engine/xr/overlay.wgsl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn depth_bias(&self) -> f32 {
        self.order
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
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_compare = Some(CompareFunction::Always);
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}

const ORDER_VIGNETTE: f32 = -1000.0;
const ORDER_HAND: f32 = 100.0;
const ORDER_LASER: f32 = 200.0;
const ORDER_PANEL: f32 = 300.0;
const ORDER_DOT: f32 = 400.0;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Hand body, `0` = left.
    Hand(usize),
    Wrist(usize),
    Laser,
    Dot,
    Rock,
    /// Ring at the hip where the weapon is put away.
    Holster,
    Vignette,
    Panel(panels::Panel),
}

const VIGNETTE_SIZE: f32 = 5.5;

pub struct VisualsPlugin;

impl Plugin for VisualsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "overlay.wgsl");
        app.add_plugins(MaterialPlugin::<OverlayMaterial>::default())
            .add_systems(
                PostUpdate,
                (spawn_parts, place_parts).chain().in_set(VisualSet).run_if(is_live),
            );
    }
}

fn spawn_parts(
    mut commands: Commands,
    root: Query<Entity, With<XrTrackingRoot>>,
    parts: Query<(), With<Part>>,
    screens: Option<Res<panels::Screens>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<OverlayMaterial>>,
) {
    let (Ok(root), Some(screens), true) = (root.single(), screens, parts.is_empty()) else {
        return;
    };
    // Cones and cylinders point along +Y; controllers point along -Z.
    let forward = Quat::from_rotation_x(-FRAC_PI_2);
    let mut spawn = |part: Part, mesh: Mesh, color: Srgba, order: f32, texture, params: Vec4| {
        commands.spawn((
            part,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(OverlayMaterial {
                color: color.into(),
                params,
                texture,
                order,
            })),
            Visibility::Hidden,
            RenderLayers::layer(VR_LAYER),
            ChildOf(root),
        ));
    };
    let hex = |c: &str| Srgba::hex(c).unwrap_or(Srgba::WHITE);
    for (hand, color) in [(0, "66aaff"), (1, "ff8866")] {
        spawn(
            Part::Hand(hand),
            Mesh::from(Cone { radius: 0.035, height: 0.14 }).rotated_by(forward),
            hex(color),
            ORDER_HAND + 1.0,
            None,
            Vec4::ZERO,
        );
        spawn(
            Part::Wrist(hand),
            Mesh::from(Sphere::new(0.04)),
            hex(color) * 0.7 + Srgba::BLACK * 0.3,
            ORDER_HAND,
            None,
            Vec4::ZERO,
        );
    }
    spawn(
        Part::Laser,
        Mesh::from(Cylinder::new(0.0015, 1.0))
            .rotated_by(forward)
            .translated_by(Vec3::new(0.0, 0.0, -0.5)),
        hex("66ddff").with_alpha(0.7),
        ORDER_LASER,
        None,
        Vec4::ZERO,
    );
    spawn(Part::Dot, Mesh::from(Sphere::new(1.0)), hex("ffeebb"), ORDER_DOT, None, Vec4::ZERO);
    spawn(
        Part::Rock,
        Mesh::from(Sphere::new(0.045)),
        hex("886644"),
        ORDER_HAND + 2.0,
        None,
        Vec4::ZERO,
    );
    spawn(
        Part::Holster,
        Mesh::from(Torus::new(0.07, 0.08)),
        hex("ffeebb").with_alpha(0.6),
        ORDER_HAND - 1.0,
        None,
        Vec4::ZERO,
    );
    spawn(
        Part::Vignette,
        Mesh::from(Rectangle::new(VIGNETTE_SIZE, VIGNETTE_SIZE)),
        Srgba::BLACK.with_alpha(0.0),
        ORDER_VIGNETTE,
        None,
        Vec4::X,
    );
    for (panel, image) in &screens.0 {
        let size = panel.size();
        spawn(
            Part::Panel(*panel),
            Mesh::from(Rectangle::new(size.x, size.y)),
            Srgba::WHITE,
            ORDER_PANEL,
            Some(image.clone()),
            Vec4::ZERO,
        );
    }
}

/// Midpoint of the eyes, falling back to the tracked head.
fn head_pose(vr: &Vr, eyes: &Query<(&EyeCamera, &Transform), Without<Part>>) -> Transform {
    let mut iter = eyes.iter();
    match (iter.next(), iter.next()) {
        (Some((_, a)), Some((_, b))) => Transform {
            translation: a.translation.midpoint(b.translation),
            rotation: a.rotation.slerp(b.rotation, 0.5),
            scale: Vec3::ONE,
        },
        _ => Transform::from_translation(vr.rig.head).with_rotation(vr.rig.head_rot),
    }
}

pub fn place_parts(
    time: Res<Time>,
    mut vr: ResMut<Vr>,
    gs: Res<GameState>,
    eyes: Query<(&EyeCamera, &Transform), Without<Part>>,
    mut parts: Query<(
        &Part,
        &mut Transform,
        &mut Visibility,
        &MeshMaterial3d<OverlayMaterial>,
    )>,
    mut materials: ResMut<Assets<OverlayMaterial>>,
    mut plate: Local<Option<f32>>,
) {
    let dt = time.delta_secs();
    let vr = &mut *vr;
    vr.vignette += (vr.vignette_target - vr.vignette) * (dt * VIGNETTE_RATE).min(1.0);
    if vr.vignette_target == 0.0 && vr.vignette < 0.01 {
        vr.vignette = 0.0;
    }
    let vr = &*vr;
    let head = head_pose(vr, &eyes);
    let at_head = |x: f32, y: f32, z: f32| head * Transform::from_xyz(x, y, z);
    let main = vr.main_hand();
    let showing_big = panels::Panel::Big.visible(vr, &gs);
    let side = if main == 1 { 1.0 } else { -1.0 };
    let hip = vr.rig.hip(side);

    // Title and end plates hang in the room and turn after the player only
    // when the player looks away from them.
    let facing = heading(head.rotation);
    let plate_yaw = if showing_big && vr.menu.is_none() {
        let yaw = plate.get_or_insert(facing);
        let off = wrap_angle(facing - *yaw);
        let slack = off.signum() * off.abs().min(0.6);
        *yaw = wrap_angle(*yaw + (off - slack) * (dt * 6.0).min(1.0));
        *yaw
    } else {
        *plate = None;
        facing
    };

    for (part, mut transform, mut visibility, material) in &mut parts {
        let mut alpha = None;
        let placed = match *part {
            Part::Hand(h) => vr.hands[h].aim.map(|p| p * Transform::from_xyz(0.0, 0.0, 0.03)),
            Part::Wrist(h) => vr.hands[h].aim.map(|p| p * Transform::from_xyz(0.0, 0.0, 0.11)),
            Part::Laser => match (vr.hands[main].aim, vr.laser) {
                (Some(p), Some((len, _))) if !vr.holstered || vr.menu.is_some() => {
                    Some(p.with_scale(Vec3::new(1.0, 1.0, len)))
                }
                _ => None,
            },
            Part::Dot => match (vr.hands[main].aim, vr.laser) {
                (Some(p), Some((len, true))) if !vr.holstered || vr.menu.is_some() => {
                    // Constant size to the eye.
                    let at = p.transform_point(Vec3::new(0.0, 0.0, -len));
                    let radius = (at.distance(head.translation) * 0.005).max(0.002);
                    Some(Transform::from_translation(at).with_scale(Vec3::splat(radius)))
                }
                _ => None,
            },
            Part::Rock if vr.holstered => Some(Transform::from_translation(hip)),
            Part::Rock => vr.hands[main].aim.map(|p| p * Transform::from_xyz(0.0, 0.0, -0.05)),
            Part::Holster => vr.hands[main]
                .grip
                .filter(|g| g.translation.distance(hip) < 0.5)
                .map(|_| Transform::from_translation(hip)),
            Part::Vignette => {
                alpha = Some(vr.vignette);
                (vr.vignette > 0.0).then(|| at_head(0.0, 0.0, -1.0))
            }
            Part::Panel(panel) => panel.visible(vr, &gs).then(|| match panel {
                panels::Panel::Hud => at_head(0.0, -0.58, -1.6),
                panels::Panel::Message => at_head(0.0, -0.18, -1.6),
                panels::Panel::Big => vr.menu.unwrap_or_else(|| {
                    let rot = yaw_quat(plate_yaw);
                    Transform::from_translation(head.translation + rot * Vec3::new(0.0, 0.0, -1.8))
                        .with_rotation(rot)
                }),
            }),
        };
        visibility.set_if_neq(if placed.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(t) = placed {
            *transform = t;
        }
        if *part == Part::Rock {
            let lit = vr.flash > 0.0;
            let color: LinearRgba = Srgba::hex(if lit { "ffeecc" } else { "886644" })
                .unwrap_or(Srgba::WHITE)
                .into();
            if materials.get(&material.0).is_some_and(|m| m.color != color)
                && let Some(mut m) = materials.get_mut(&material.0)
            {
                m.color = color;
            }
        }
        if let Some(a) = alpha
            && materials.get(&material.0).is_some_and(|m| m.color.alpha != a)
            && let Some(mut m) = materials.get_mut(&material.0)
        {
            m.color.alpha = a;
        }
    }
}

/// An image a UI camera can draw on and a panel can show.
pub fn screen_image(size: UVec2) -> Image {
    let mut image = Image::new_target_texture(
        size.x,
        size.y,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.asset_usage = RenderAssetUsages::default();
    image
}
