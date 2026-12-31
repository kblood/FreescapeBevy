//! The one resource through which a non-keyboard input device drives the
//! player. VR (`xr.rs`) fills it every frame before `player_control` reads it;
//! on the desktop it stays at its default and changes nothing.

use bevy::prelude::*;
use freescape_data::rules::Gait;

/// What the player asks for this frame, already in world space and mesh units.
/// Button fields are edges: true for exactly one frame per press.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct ControlIntent {
    /// A device drives the player; movement keys are ignored while set.
    pub active: bool,
    /// The game world is frozen (VR menu open).
    pub paused: bool,
    /// Horizontal unit direction to walk in, or zero.
    pub move_dir: Vec3,
    /// Walking speed, mesh units per second, analog deflection included.
    pub move_speed: f32,
    /// Physical head movement to run through collision, mesh units.
    /// `player_control` takes it; what stays here was not consumed.
    pub step: Option<Vec3>,
    /// World-space origin and unit direction for shooting and activating.
    /// None means along the view.
    pub aim: Option<(Vec3, Vec3)>,
    pub shoot: bool,
    pub activate: bool,
    /// Crawl, walk or run from now on. The rules may refuse to stand up.
    pub gait: Option<Gait>,
    /// Leave the title plate or the end screen for a new game, as the princess (true) or the prince.
    pub hero: Option<bool>,
    /// Restart the game from the menu.
    pub restart: bool,
}

/// The hero chosen on the title plate or the end screen. The original has the keys 1 and 2, and
/// takes a click on the left or the right half of the screen (castle.cpp:2453, 2509). `click` is
/// how far to the right it was, 0 to 1.
pub fn chosen_hero(keys: &ButtonInput<KeyCode>, click: Option<f32>, intent: &ControlIntent) -> Option<bool> {
    let any = |k: [KeyCode; 2]| keys.any_just_pressed(k);
    if any([KeyCode::Digit1, KeyCode::Numpad1]) {
        return Some(false);
    }
    if any([KeyCode::Digit2, KeyCode::Numpad2]) {
        return Some(true);
    }
    click.map(|x| x > 0.5).or(intent.hero)
}

/// Run condition for the systems that advance the game world.
pub fn not_paused(intent: Res<ControlIntent>) -> bool {
    !intent.paused
}

/// Controls hint shown when play starts.
pub fn controls_hint(intent: &ControlIntent) -> &'static str {
    if intent.active {
        "Left stick: walk (grip: run)\nRight stick: turn\nRight trigger: shoot   B: use\nX: crawl / walk / run   Y: menu"
    } else {
        "WASD: go | CLICK: capture mouse (look) | LMB: shoot | F: use | C: crawl | SHIFT: walk/run | ESC: release"
    }
}
