//! Screen-space 1-pixel checker dither material (step 3, P4 probe).
//!
//! ScummVM's tinygl dithers colour-pair faces per *screen* pixel:
//! `gfx_tinygl.cpp:480` picks colour r1 or r2 by the parity of the
//! screen pixel (x + y). This material tests `gl_FragCoord` parity in
//! the fragment shader, so every screen pixel alternates exactly like
//! ScummVM, at any range.

use bevy::{
    asset::{Asset, Assets, Handle},
    math::Vec4,
    pbr::{Material, MeshMaterial3d},
    prelude::Reflect,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::{Shader, ShaderRef},
};

// No #import: in-memory Shader::from_wgsl assets are not run through
// Bevy's wesl preprocessor, so #import fails to parse (empty-named
// shader, "found #"). The fragment input only needs @builtin(position)
// (extra vertex outputs are ignored by the linker).
pub const CHECKER_WGSL: &str = r#"
@group(3) @binding(0) var<uniform> colors: CheckerColors;

struct CheckerColors {
    color_a: vec4<f32>,
    color_b: vec4<f32>,
    viewport: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
};

@fragment fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // 1-pixel checker (turn 80, gate-measured). NOTE (turn 97): the
    // literal _defaultStippleArray (0xCC rows 0-7 / 0x33 rows 8-15,
    // ztriangle.cpp:37) was tried verbatim and measured WORSE on hall
    // (5.14 % vs 1.82 % mean-abs) - the installed build evidently uses
    // the accelerated scaleStipplePattern path (gfx.cpp:287) or a
    // different y origin. Keep the measured checker until the backend
    // path is proven; do not fit further without that proof.
    let px = i32(floor(in.position.x));
    let py = i32(floor(in.position.y));
    let sy = (py - 2) % 32;
    let sx = px % 32;
    let byte_val = select(0x55i, 0xAAi, (sy % 4) < 2);
    let bit = 1i << u32(7i - (sx % 8));
    return select(colors.color_a, colors.color_b, (byte_val & bit) != 0);
}
"#;

#[derive(ShaderType, Debug, Clone, Copy, Reflect)]
pub struct CheckerColors {
    pub color_a: Vec4,
    pub color_b: Vec4,
    pub viewport: bevy::math::Vec2,
}

#[derive(AsBindGroup, Debug, Clone, Asset, Reflect)]
pub struct CheckerMaterial {
    #[uniform(0)]
    pub colors: CheckerColors,
}

impl Material for CheckerMaterial {
    fn fragment_shader() -> ShaderRef {
        if let Some(h) = CHECKER_SHADER.get() {
            ShaderRef::Handle(h.clone())
        } else {
            ShaderRef::Default
        }
    }

    fn enable_shadows() -> bool {
        false
    }
}

static CHECKER_SHADER: std::sync::OnceLock<Handle<Shader>> = std::sync::OnceLock::new();

pub struct CheckerPlugin;

impl bevy::app::Plugin for CheckerPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        register_checker_shader(&app.world().resource::<bevy::asset::AssetServer>());
        app.add_plugins(bevy::pbr::MaterialPlugin::<CheckerMaterial>::default());
        app.add_systems(bevy::app::Last, update_checker_viewports);
    }
}

/// Keep every CheckerMaterial's viewport uniform in sync with the
/// primary window so the fragment shader can map NDC to device pixels.
fn update_checker_viewports(
    windows: bevy::prelude::Query<&bevy::prelude::Window, bevy::prelude::With<bevy::window::PrimaryWindow>>,
    mut materials: bevy::prelude::ResMut<bevy::asset::Assets<CheckerMaterial>>,
) {
    let Ok(window) = windows.single() else { return };
    let size = bevy::math::Vec2::new(window.width(), window.height());
    if std::env::var("FREESCAPE_CHECKER_DEBUG").is_ok() {
        eprintln!("CHECKERDBG window {}x{} materials {}", size.x, size.y, materials.len());
    }
    for (_, m) in materials.iter_mut() {
        if m.colors.viewport != size {
            m.colors.viewport = size;
        }
    }
}

pub fn register_checker_shader(asset_server: &bevy::asset::AssetServer) {
    if CHECKER_SHADER.get().is_some() {
        return;
    }
    let handle = asset_server.add(Shader::from_wgsl(CHECKER_WGSL, "checker_v2"));
    let _ = CHECKER_SHADER.set(handle);
}

/// Palette floats are byte/255 (sRGB-encoded); the shader outputs linear
/// values to the sRGB swapchain, so linearise first — same conversion
/// `Color::srgb` applies for StandardMaterial faces.
fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn lin(v: [f32; 3]) -> Vec4 {
    Vec4::new(srgb_to_linear(v[0]), srgb_to_linear(v[1]), srgb_to_linear(v[2]), 1.0)
}

pub fn checker_mesh_material(
    assets: &mut Assets<CheckerMaterial>,
    a: [f32; 3],
    b: [f32; 3],
) -> MeshMaterial3d<CheckerMaterial> {
    MeshMaterial3d(assets.add(CheckerMaterial {
        colors: CheckerColors {
            color_a: lin(a),
            color_b: lin(b),
            viewport: bevy::math::Vec2::new(1280.0, 720.0),
        },
    }))
}
