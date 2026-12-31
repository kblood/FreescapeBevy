//! VR through OpenXR (feature `xr`, started with `--xr` or `FREESCAPE_XR=1`).
//!
//! # How the scene hangs together
//!
//! * One mesh unit is 1/32 raw Freescape unit. The area scene is NOT attached
//!   to the headset: area meshes, sky, ground and tracers are ordinary world
//!   entities on render layer 0 with an identity parent, the same ones the
//!   desktop camera draws.
//! * The headset lives under one entity, `XrTrackingRoot`. Its transform is the
//!   player rig: translation = floor under the player, rotation = body yaw,
//!   scale = mesh units per real metre. `sync_root` writes it after
//!   `player_control`; area changes and entrance yaw end up here, never in the
//!   head pose.
//! * The eyes are children of the root and carry [`EyeCamera`] (0 = left,
//!   1 = right) next to `Camera3d` and the asymmetric `XrProjection`. They see
//!   layer 0 and [`VR_LAYER`]. `bevy_mod_openxr` replaces their view once more
//!   in the render world just before drawing, so anything that must match an eye
//!   exactly has to be done in a shader from the view uniform.
//! * Hands, laser and panels are children of the root on [`VR_LAYER`], which
//!   the desktop camera does not see. The desktop window stays the normal game
//!   view, following the head.
//!
//! # Per frame
//!
//! PreUpdate: OpenXR actions -> [`Pads`]; tracked poses -> [`Tracked`]
//! entities; `drive` turns both into `ControlIntent`. Update: `player_control`,
//! then `sync_root`. PostUpdate: visuals.
//!
//! Everything except [`openxr_input`] is independent of OpenXR and also runs in
//! the offscreen harness (`--render-vr`).

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy_mod_xr::camera::{XrCamera, XrProjection};
use bevy_mod_xr::session::{XrState, XrTrackingRoot};
use bevy_mod_xr::spaces::XrSpaceLocationFlags;
use std::f32::consts::{FRAC_PI_2, PI};

use crate::control::ControlIntent;
use crate::messages::Kind;
use crate::{GameData, GameState, MainCam, Player};
use freescape_data::rules::Gait;

mod panels;
mod visuals;

/// Render layer only the eyes see.
pub const VR_LAYER: usize = 8;

/// Marks the camera of one eye: 0 = left, 1 = right.
#[derive(Component, Clone, Copy, Debug)]
pub struct EyeCamera(#[allow(dead_code, reason = "tells the eyes apart for portals")] pub u32);

/// Mesh units per real metre for a player whose height was not measured.
const DEFAULT_SCALE: f32 = 28.0 / 32.0;
/// Eye height the rig is sized for, mesh units: standing in an area of scale 1.
const STAND_EYE: f32 = 48.0 / 32.0;
/// Measured eye heights accepted as "standing", metres.
const STAND_RANGE: std::ops::RangeInclusive<f32> = 1.2..=2.1;
/// Delay between the first tracked frame and measuring the player, seconds.
const CALIBRATE_AFTER: f32 = 1.2;
/// Head movement smaller than this is not worth a collision step, metres.
const STEP_MIN: f32 = 0.02;
/// A head jump larger than this in one frame is a recentre, metres.
const STEP_JUMP: f32 = 0.5;

/// Mesh units per second at full stick.
const CRAWL_SPEED: f32 = 50.0 / 32.0;
const WALK_SPEED: f32 = 100.0 / 32.0;
const RUN_SPEED: f32 = 400.0 / 32.0;

const STICK_DEADZONE: f32 = 0.15;
const SNAP_AT: f32 = 0.7;
const SNAP_REARM: f32 = 0.5;
const SNAP_ANGLE: f32 = PI / 6.0;
const SMOOTH_TURN: f32 = FRAC_PI_2;
const SHOT_COOLDOWN: f32 = 10.0 / 60.0;
/// The end screen ignores the trigger this long, so the shot that was on its
/// way does not skip it.
const END_READY: f32 = 1.0;

const VIGNETTE_RATE: f32 = 8.0;

// ── Controller input ───────────────────────────────────────────────────────

/// One controller as read from the runtime.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pad {
    pub stick: Vec2,
    pub trigger: f32,
    pub squeeze: f32,
    /// X on the left hand, A on the right.
    pub primary: bool,
    /// Y on the left hand, B on the right.
    pub secondary: bool,
    pub menu: bool,
    /// The runtime delivers no input from this controller.
    pub asleep: bool,
}

/// Both controllers, `[left, right]`.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Pads(pub [Pad; 2]);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Input {
    Stick,
    Trigger,
    Squeeze,
    Primary,
    Secondary,
    Menu,
    Aim,
    Grip,
    Haptic,
}

const LEFT: &str = "/user/hand/left";
const RIGHT: &str = "/user/hand/right";

/// Suggested bindings per interaction profile. A runtime rejects a whole
/// profile over a single path it does not know.
const PROFILES: &[(&str, &[(Input, &str, &str)])] = &[
    (
        "/interaction_profiles/oculus/touch_controller",
        &[
            (Input::Stick, LEFT, "/input/thumbstick"),
            (Input::Stick, RIGHT, "/input/thumbstick"),
            (Input::Trigger, LEFT, "/input/trigger/value"),
            (Input::Trigger, RIGHT, "/input/trigger/value"),
            (Input::Squeeze, LEFT, "/input/squeeze/value"),
            (Input::Squeeze, RIGHT, "/input/squeeze/value"),
            (Input::Primary, LEFT, "/input/x/click"),
            (Input::Primary, RIGHT, "/input/a/click"),
            (Input::Secondary, LEFT, "/input/y/click"),
            (Input::Secondary, RIGHT, "/input/b/click"),
            (Input::Menu, LEFT, "/input/menu/click"),
            (Input::Aim, LEFT, "/input/aim/pose"),
            (Input::Aim, RIGHT, "/input/aim/pose"),
            (Input::Grip, LEFT, "/input/grip/pose"),
            (Input::Grip, RIGHT, "/input/grip/pose"),
            (Input::Haptic, LEFT, "/output/haptic"),
            (Input::Haptic, RIGHT, "/output/haptic"),
        ],
    ),
    (
        "/interaction_profiles/valve/index_controller",
        &[
            (Input::Stick, LEFT, "/input/thumbstick"),
            (Input::Stick, RIGHT, "/input/thumbstick"),
            (Input::Trigger, LEFT, "/input/trigger/value"),
            (Input::Trigger, RIGHT, "/input/trigger/value"),
            (Input::Squeeze, LEFT, "/input/squeeze/value"),
            (Input::Squeeze, RIGHT, "/input/squeeze/value"),
            (Input::Primary, LEFT, "/input/a/click"),
            (Input::Primary, RIGHT, "/input/a/click"),
            (Input::Secondary, LEFT, "/input/b/click"),
            (Input::Secondary, RIGHT, "/input/b/click"),
            (Input::Aim, LEFT, "/input/aim/pose"),
            (Input::Aim, RIGHT, "/input/aim/pose"),
            (Input::Grip, LEFT, "/input/grip/pose"),
            (Input::Grip, RIGHT, "/input/grip/pose"),
            (Input::Haptic, LEFT, "/output/haptic"),
            (Input::Haptic, RIGHT, "/output/haptic"),
        ],
    ),
    (
        "/interaction_profiles/khr/simple_controller",
        &[
            (Input::Trigger, LEFT, "/input/select/click"),
            (Input::Trigger, RIGHT, "/input/select/click"),
            (Input::Menu, LEFT, "/input/menu/click"),
            (Input::Menu, RIGHT, "/input/menu/click"),
            (Input::Aim, LEFT, "/input/aim/pose"),
            (Input::Aim, RIGHT, "/input/aim/pose"),
            (Input::Grip, LEFT, "/input/grip/pose"),
            (Input::Grip, RIGHT, "/input/grip/pose"),
            (Input::Haptic, LEFT, "/output/haptic"),
            (Input::Haptic, RIGHT, "/output/haptic"),
        ],
    ),
];

/// Player preferences, changed from the VR menu.
#[derive(Debug, Clone, Copy)]
struct Options {
    smooth_turn: bool,
    vignette: bool,
    /// Swaps the roles of the two controllers.
    left_handed: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { smooth_turn: false, vignette: true, left_handed: false }
    }
}

/// An analog control read as a button, with hysteresis.
#[derive(Debug, Default, Clone, Copy)]
struct Latch(bool);

impl Latch {
    /// `Some(true)` when pressed this frame, `Some(false)` when released.
    fn update(&mut self, value: f32) -> Option<bool> {
        let down = if self.0 { value > 0.4 } else { value > 0.6 };
        (down != self.0).then(|| {
            self.0 = down;
            down
        })
    }

    fn pressed(&mut self, down: bool) -> bool {
        self.update(down as u8 as f32) == Some(true)
    }
}

/// What the controllers ask for this frame, before the game state decides
/// what it means. "main" is the shooting hand, "off" the other.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct PadFrame {
    /// x = right, y = forward; length is the deflection past the deadzone.
    walk: Vec2,
    /// Radians to turn left (+) or right (-).
    turn: f32,
    turning: f32,
    main_trigger: bool,
    off_trigger: bool,
    /// Off-hand grip pressed (true) or released (false) this frame.
    run_hold: Option<bool>,
    main_grip: bool,
    activate: bool,
    stance: bool,
    menu: bool,
}

#[derive(Debug, Default)]
struct InputMap {
    trigger: [Latch; 2],
    squeeze: [Latch; 2],
    activate: Latch,
    stance: Latch,
    menu: Latch,
    snapped: bool,
    /// `[left, right]`: what the controller holds down now was pressed when it
    /// did not count, and is no press.
    waking: [bool; 2],
}

impl InputMap {
    fn step(&mut self, pads: &Pads, opts: &Options, dt: f32) -> PadFrame {
        let [mut off, mut main] = pads.0;
        if opts.left_handed {
            std::mem::swap(&mut off, &mut main);
        }
        let [mut off_waking, mut main_waking] = self.waking;
        if opts.left_handed {
            std::mem::swap(&mut off_waking, &mut main_waking);
        }
        self.waking = pads.0.map(|p| p.asleep);
        let mag = off.stick.length();
        let walk = if mag > STICK_DEADZONE {
            off.stick / mag * ((mag - STICK_DEADZONE) / (1.0 - STICK_DEADZONE)).min(1.0)
        } else {
            Vec2::ZERO
        };
        let x = main.stick.x;
        let (mut turn, mut turning) = (0.0, 0.0);
        if opts.smooth_turn {
            if x.abs() > STICK_DEADZONE {
                turning = ((x.abs() - STICK_DEADZONE) / (1.0 - STICK_DEADZONE)).min(1.0);
                turn = -x.signum() * turning * SMOOTH_TURN * dt;
            }
        } else if x.abs() > SNAP_AT {
            if !self.snapped && !main_waking {
                turn = -x.signum() * SNAP_ANGLE;
            }
            self.snapped = true;
        } else if x.abs() < SNAP_REARM {
            self.snapped = false;
        }
        let run_hold = self.squeeze[0].update(off.squeeze);
        PadFrame {
            walk,
            turn,
            turning,
            main_trigger: self.trigger[1].update(main.trigger) == Some(true) && !main_waking,
            off_trigger: self.trigger[0].update(off.trigger) == Some(true) && !off_waking,
            run_hold,
            main_grip: self.squeeze[1].update(main.squeeze) == Some(true) && !main_waking,
            activate: self.activate.pressed(main.secondary) && !main_waking,
            stance: self.stance.pressed(off.primary) && !off_waking,
            menu: self.menu.pressed(off.secondary || off.menu || main.menu)
                && !off_waking
                && !main_waking,
        }
    }
}

// ── Rig ────────────────────────────────────────────────────────────────────

fn wrap_angle(a: f32) -> f32 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

/// Compass direction of a pose, also when it looks straight up or down.
fn heading(rot: Quat) -> f32 {
    let mut f = rot * Vec3::NEG_Z;
    if f.y.abs() > 0.98 {
        f = rot * Vec3::Y * -f.y.signum();
    }
    (-f.x).atan2(-f.z)
}

fn yaw_quat(yaw: f32) -> Quat {
    Quat::from_rotation_y(yaw)
}

/// The player rig: how the tracked room sits in the game world.
#[derive(Debug)]
struct Rig {
    /// Direction the room's -Z points in the world.
    yaw: f32,
    /// Mesh units per metre when standing.
    scale: f32,
    /// Metres added to tracked heights, for a player who sits.
    lift: f32,
    /// Extra scale that brings the eyes to the game's eye height in this stance
    /// and area. Crawling shrinks the whole rig, so head and hands stay in
    /// proportion.
    stance: f32,
    /// Latest head pose in the room, metres.
    head: Vec3,
    head_rot: Quat,
    /// Head position that corresponds to `Player::pos`. It trails `head`
    /// while the game cannot move the player, so leaning still works then.
    anchor: Vec3,
    /// Head position handed to `player_control` this frame.
    offered: Option<Vec3>,
    /// Head position whose step the game refused. It is not asked again until the head moves on,
    /// or a player who leans on a wall would keep bumping into it.
    refused: Option<Vec3>,
    /// Yaw written to the player this frame. A different value afterwards
    /// means the game turned the player.
    written_yaw: f32,
    area: Option<u8>,
    /// Seconds since tracking started; None before the first head pose.
    tracked_for: Option<f32>,
    calibrated: bool,
}

impl Default for Rig {
    fn default() -> Self {
        Rig {
            yaw: 0.0,
            scale: DEFAULT_SCALE,
            lift: 0.0,
            stance: 1.0,
            head: Vec3::ZERO,
            head_rot: Quat::IDENTITY,
            anchor: Vec3::ZERO,
            offered: None,
            refused: None,
            written_yaw: 0.0,
            area: None,
            tracked_for: None,
            calibrated: false,
        }
    }
}

impl Rig {
    fn units_per_metre(&self) -> f32 {
        self.scale * self.stance
    }

    /// Takes the head pose of this frame. The first one lines the room up
    /// with the way the player already faces.
    fn track(&mut self, head: Vec3, head_rot: Quat, player_yaw: f32, dt: f32) {
        match self.tracked_for.as_mut() {
            None => {
                self.yaw = player_yaw - heading(head_rot);
                self.anchor = head;
                self.tracked_for = Some(0.0);
            }
            Some(t) => {
                *t += dt;
                let jump = head - self.head;
                if jump.length() > STEP_JUMP {
                    self.anchor += jump;
                }
            }
        }
        self.head = head;
        self.head_rot = head_rot;
    }

    /// Sizes the world to the player: standing eyes end up at the game's eye
    /// height. A player who sits keeps the default size and is raised instead.
    /// Returns true if the player was standing.
    fn calibrate(&mut self) -> bool {
        self.calibrated = true;
        let standing = STAND_RANGE.contains(&self.head.y);
        if standing {
            self.scale = STAND_EYE / self.head.y;
            self.lift = 0.0;
        } else {
            self.scale = DEFAULT_SCALE;
            self.lift = STAND_EYE / DEFAULT_SCALE - self.head.y;
        }
        standing
    }

    fn ease_stance(&mut self, eye_offset: f32, dt: f32) {
        self.stance += (eye_offset / STAND_EYE - self.stance) * (1.0 - 0.001f32.powf(dt));
    }

    fn head_world_rot(&self) -> Quat {
        yaw_quat(self.yaw) * self.head_rot
    }

    /// Physical movement the game has not followed yet, mesh units.
    fn pending_step(&mut self) -> Option<Vec3> {
        let mut d = self.head - self.anchor;
        d.y = 0.0;
        let again = self.refused.is_some_and(|r| (self.head - r).with_y(0.0).length() <= STEP_MIN);
        self.offered = (d.length() > STEP_MIN && !again).then_some(self.head);
        self.offered
            .map(|_| yaw_quat(self.yaw) * (d * self.units_per_metre()))
    }

    /// Follows what the game did to the player this frame. `left` is the part of the offered step
    /// it did not do, mesh units. While the game is `running` a wall refused it: then the room slides
    /// along, so the head stays outside of the wall however far the player really goes
    /// (enforceHeadCollision in vr-physics.js). Else the player may look around freely.
    fn after_control(
        &mut self,
        player_yaw: f32,
        area: u8,
        eye_offset: f32,
        left: Option<Vec3>,
        running: bool,
    ) {
        if let Some(head) = self.offered.take() {
            let left = left.filter(|_| !running).unwrap_or_default();
            self.anchor = head - yaw_quat(-self.yaw) * left / self.units_per_metre();
            self.refused = (left != Vec3::ZERO).then_some(head);
        }
        let turned = wrap_angle(player_yaw - self.written_yaw);
        let new_area = self.area.replace(area).is_some_and(|a| a != area);
        if new_area {
            self.stance = eye_offset / STAND_EYE;
        }
        if turned.abs() > 1e-4 || new_area {
            self.yaw = wrap_angle(self.yaw + turned);
            self.anchor = self.head;
            self.refused = None;
        }
        self.written_yaw = player_yaw;
    }

    /// World transform of the tracking root. The head stands exactly over the
    /// player, plus whatever `anchor` still trails behind.
    fn root(&self, player_pos: Vec3, eye_offset: f32) -> Transform {
        let s = self.units_per_metre();
        let rot = yaw_quat(self.yaw);
        let mut t = player_pos - rot * (Vec3::new(self.anchor.x, 0.0, self.anchor.z) * s);
        t.y = player_pos.y - eye_offset + self.lift * s;
        Transform { translation: t, rotation: rot, scale: Vec3::splat(s) }
    }

    /// Turns about the head: what is in front of the eyes stays in place.
    fn turn(&mut self, angle: f32) {
        self.yaw = wrap_angle(self.yaw + angle);
    }

    /// Right hip in room coordinates, metres.
    fn hip(&self, side: f32) -> Vec3 {
        let mut hip =
            self.head + yaw_quat(heading(self.head_rot)) * Vec3::new(0.3 * side, -0.6, 0.0);
        hip.y = hip.y.max(0.05 - self.lift);
        hip
    }
}

// ── State ──────────────────────────────────────────────────────────────────

/// Set while a headset shows the game.
#[derive(Resource, Default)]
struct XrLive(bool);

/// A tracked pose; the entity's `Transform` is the pose in the room.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Tracked {
    Head,
    /// Where the controller points, `0` = left hand.
    Aim(usize),
    /// Where the controller is held.
    Grip(usize),
}

#[derive(Debug, Default)]
struct Hand {
    aim: Option<Transform>,
    grip: Option<Transform>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuItem {
    Resume,
    Turn,
    Vignette,
    Hand,
    Calibrate,
    Restart,
    Quit,
}

const MENU: [MenuItem; 7] = [
    MenuItem::Resume,
    MenuItem::Turn,
    MenuItem::Vignette,
    MenuItem::Hand,
    MenuItem::Calibrate,
    MenuItem::Restart,
    MenuItem::Quit,
];

/// All VR state that outlives a frame.
#[derive(Resource, Default)]
struct Vr {
    rig: Rig,
    input: InputMap,
    opts: Options,
    /// Room pose of the open menu.
    menu: Option<Transform>,
    hover: Option<usize>,
    /// The gait to ask the game for as soon as it runs.
    ask: Option<Gait>,
    holstered: bool,
    cooldown: f32,
    /// Seconds left of the weapon flash.
    flash: f32,
    ended_for: f32,
    vignette_target: f32,
    vignette: f32,
    hands: [Hand; 2],
    /// Length of the laser in metres, and whether it touches something.
    laser: Option<(f32, bool)>,
}

impl Vr {
    /// Index of the shooting hand.
    fn main_hand(&self) -> usize {
        if self.opts.left_handed { 0 } else { 1 }
    }
}

/// World-space ray of a pose in the room.
fn world_ray(root: &Transform, pose: &Transform) -> (Vec3, Vec3) {
    (
        root.transform_point(pose.translation),
        root.rotation * (pose.rotation * Vec3::NEG_Z),
    )
}

/// Metres between a stopped hand and the wall.
const HAND_GAP: f32 = 0.02;

/// The place of a hand in the room, or of the wall between it and the head. The real hand goes on;
/// the one in the game does not follow.
fn stop_at_wall(play: &crate::Play, root: &Transform, head: Vec3, hand: Vec3) -> Vec3 {
    let world = |p| crate::play::to_world(root.transform_point(p));
    let Some((_, far)) = play.game.arm_stop(&play.world, world(head), world(hand)) else {
        return hand;
    };
    let metres = far / 32.0 / root.scale.x;
    head + (hand - head).normalize_or_zero() * (metres - HAND_GAP).max(0.0)
}

/// Where a ray meets a panel: panel coordinates with the origin top left, and
/// the distance along the ray.
fn panel_hit(panel: &Transform, size: Vec2, origin: Vec3, dir: Vec3) -> Option<(Vec2, f32)> {
    let o = panel.rotation.inverse() * ((origin - panel.translation) / panel.scale.x);
    let d = panel.rotation.inverse() * dir;
    if d.z >= -1e-4 || o.z <= 0.0 {
        return None;
    }
    let t = -o.z / d.z;
    let uv = Vec2::new((o.x + d.x * t) / size.x + 0.5, 0.5 - (o.y + d.y * t) / size.y);
    (uv.cmpge(Vec2::ZERO).all() && uv.cmple(Vec2::ONE).all()).then_some((uv, t * panel.scale.x))
}

/// Turns controllers and head pose into the frame's `ControlIntent`.
#[allow(clippy::too_many_arguments)]
fn drive(
    time: Res<Time>,
    pads: Res<Pads>,
    gd: Res<GameData>,
    play: Res<crate::Play>,
    mut gs: ResMut<GameState>,
    mut player: ResMut<Player>,
    mut vr: ResMut<Vr>,
    mut intent: ResMut<ControlIntent>,
    tracked: Query<(&Tracked, &Transform, &XrSpaceLocationFlags)>,
    mut exit: MessageWriter<AppExit>,
) {
    let vr = &mut *vr;
    let dt = time.delta_secs();
    *intent = ControlIntent { active: true, ..default() };

    let mut head = None;
    vr.hands = default();
    for (part, pose, flags) in &tracked {
        // Runtimes keep reporting a rotation, and a guessed position, for a
        // controller the cameras lose for a moment.
        let pose = flags.rotation_tracked.then_some(*pose);
        match *part {
            Tracked::Head => head = pose,
            Tracked::Aim(h) => vr.hands[h].aim = pose,
            Tracked::Grip(h) => vr.hands[h].grip = pose,
        }
    }
    if vr.rig.tracked_for.is_none() {
        vr.input.waking = [true; 2];
        // The game starts running; a headset is easier at a walk.
        vr.ask = Some(Gait::Walk);
    }
    if let Some(head) = head {
        vr.rig.track(head.translation, head.rotation, player.yaw, dt);
    }
    if vr.rig.tracked_for.is_none() {
        // Nothing to show or steer with yet.
        return;
    }
    if !vr.rig.calibrated && vr.rig.tracked_for.is_some_and(|t| t > CALIBRATE_AFTER) {
        let standing = vr.rig.calibrate();
        println!(
            "xr: eye height {:.2} m ({}), {:.3} units/m",
            vr.rig.head.y,
            if standing { "standing" } else { "sitting, view raised" },
            vr.rig.scale
        );
    }
    let eye = crate::eye_offset(&gd, &gs);
    vr.rig.ease_stance(eye, dt);

    let pad = vr.input.step(&pads, &vr.opts, dt);
    let ended = gs.ending.is_some();
    let playing = !gs.intro_active && !ended;
    vr.ended_for = if ended { vr.ended_for + dt } else { 0.0 };
    vr.cooldown = (vr.cooldown - dt).max(0.0);
    vr.flash = (vr.flash - dt).max(0.0);
    let main = vr.main_hand();

    // Menu. A press that opens, closes or clicks it does nothing else.
    let menu_was_open = vr.menu.is_some();
    if !playing {
        vr.menu = None;
    } else if pad.menu {
        vr.menu = if menu_was_open {
            None
        } else {
            let facing = yaw_quat(heading(vr.rig.head_rot));
            Some(Transform {
                translation: vr.rig.head + facing * Vec3::new(0.0, -0.1, -2.0),
                rotation: facing,
                scale: Vec3::ONE,
            })
        };
    }

    if vr.menu.is_none() {
        vr.rig.turn(pad.turn);
    }
    let root = vr.rig.root(player.pos, eye);
    if vr.menu.is_none() && playing && !play.in_cut() {
        let head = vr.rig.head;
        for hand in &mut vr.hands {
            if let Some(aim) = &mut hand.aim {
                aim.translation = stop_at_wall(&play, &root, head, aim.translation);
            }
        }
    }
    let aim = vr.hands[main].aim.map(|p| world_ray(&root, &p));

    vr.hover = None;
    vr.laser = None;
    if let Some((origin, dir)) = aim {
        let hit = match &vr.menu {
            Some(menu) => {
                let hit = panel_hit(&root.mul_transform(*menu), panels::BIG_SIZE, origin, dir);
                vr.hover = hit.and_then(|(uv, _)| panels::menu_row(uv));
                hit.map(|(_, t)| t)
            }
            None => crate::aim_distance(&play, origin, dir),
        };
        vr.laser = Some(match hit {
            Some(t) => (t / root.scale.x, true),
            None => (5.0, false),
        });
    }
    if menu_was_open && vr.menu.is_some() && (pad.main_trigger || pad.off_trigger) {
        match vr.hover.map(|i| MENU[i]) {
            Some(MenuItem::Resume) => vr.menu = None,
            Some(MenuItem::Turn) => vr.opts.smooth_turn = !vr.opts.smooth_turn,
            Some(MenuItem::Vignette) => vr.opts.vignette = !vr.opts.vignette,
            Some(MenuItem::Hand) => {
                vr.opts.left_handed = !vr.opts.left_handed;
                // The trigger that clicked is still down, in its new role.
                vr.input.waking = [true; 2];
            }
            Some(MenuItem::Calibrate) => {
                vr.rig.calibrate();
                vr.menu = None;
            }
            Some(MenuItem::Restart) => {
                intent.restart = true;
                vr.ask = Some(Gait::Walk);
                vr.menu = None;
            }
            Some(MenuItem::Quit) => {
                exit.write(AppExit::Success);
            }
            None => {}
        }
    }
    let menu_involved = menu_was_open || vr.menu.is_some();
    intent.paused = vr.menu.is_some();

    // The head is the player's view; the body only decides where the room is.
    let head_rot = vr.rig.head_world_rot();
    player.yaw = heading(head_rot);
    player.pitch = (head_rot * Vec3::NEG_Z).y.clamp(-1.0, 1.0).asin().clamp(-1.5, 1.5);
    vr.rig.written_yaw = player.yaw;
    if !playing || menu_involved {
        vr.rig.refused = None;
    }
    intent.step = vr.rig.pending_step();
    intent.aim = aim;

    // The left hand chooses the prince and the right hand the princess, as they stand on the panel.
    let (left, right) = if main == 0 { (pad.main_trigger, pad.off_trigger) } else { (pad.off_trigger, pad.main_trigger) };
    intent.hero = (left || right).then_some(right).filter(|_| gs.intro_active || vr.ended_for > END_READY);

    // Letting go counts in the menu too, or the player runs on afterwards.
    if pad.run_hold == Some(false) && gs.gait == Gait::Run || !playing {
        vr.ask = Some(Gait::Walk);
    }
    let mut walking = 0.0;
    if playing && !menu_involved {
        if pad.stance {
            vr.ask = Some(match gs.gait {
                Gait::Crawl => Gait::Walk,
                Gait::Walk => Gait::Run,
                Gait::Run => Gait::Crawl,
            });
        }
        if pad.run_hold == Some(true) {
            vr.ask = Some(Gait::Run);
        }
        intent.gait = vr.ask.take().filter(|g| *g != gs.gait);
        // Walk where the head looks; lying down, where the off hand points.
        let mut walk_yaw = player.yaw;
        if (head_rot * Vec3::Y).y < 0.5 {
            if let Some(p) = vr.hands[1 - main].aim {
                walk_yaw = heading(root.rotation * p.rotation);
            }
        }
        walking = pad.walk.length();
        intent.move_dir = (yaw_quat(walk_yaw) * Vec3::new(pad.walk.x, 0.0, -pad.walk.y))
            .normalize_or_zero();
        intent.move_speed = walking
            * match gs.gait {
                Gait::Crawl => CRAWL_SPEED,
                Gait::Walk => WALK_SPEED,
                Gait::Run => RUN_SPEED,
            };
        if pad.main_grip {
            let hip = vr.rig.hip(if main == 1 { 1.0 } else { -1.0 });
            if vr.hands[main].grip.is_some_and(|g| g.translation.distance(hip) < 0.30) {
                vr.holstered = !vr.holstered;
                let text = if vr.holstered { "Weapon holstered" } else { "Weapon drawn" };
                gs.messages.push(text, Kind::Notice);
            }
        }
        if pad.main_trigger && !vr.holstered && aim.is_some() && vr.cooldown == 0.0 {
            intent.shoot = true;
            vr.cooldown = SHOT_COOLDOWN;
            vr.flash = 0.08;
        }
        intent.activate = pad.activate;
    }
    vr.vignette_target = if vr.opts.vignette && vr.menu.is_none() {
        walking.max(pad.turning)
    } else {
        0.0
    };
}

/// Hands the controls back when the headset stops showing the game.
fn release(mut vr: ResMut<Vr>, mut intent: ResMut<ControlIntent>, mut pads: ResMut<Pads>) {
    if intent.active {
        *intent = default();
        *pads = default();
        vr.menu = None;
        vr.input = default();
        vr.ask = None;
        // The next session may use another room origin.
        vr.rig.tracked_for = None;
    }
}

/// Moves the tracking root to where the game put the player, and tells the
/// doorways where that brings the head.
fn sync_root(
    mut vr: ResMut<Vr>,
    player: Res<Player>,
    gs: Res<GameState>,
    gd: Res<GameData>,
    play: Res<crate::Play>,
    intent: Res<ControlIntent>,
    mut look: ResMut<crate::portals::Look>,
    mut root: Query<&mut Transform, With<XrTrackingRoot>>,
) {
    if vr.rig.tracked_for.is_none() {
        return;
    }
    let eye = crate::eye_offset(&gd, &gs);
    let running = !intent.paused && !gs.intro_active && gs.ending.is_none() && !play.in_cut();
    vr.rig.after_control(player.yaw, gs.current_area, eye, intent.step, running);
    let at = vr.rig.root(player.pos, eye);
    look.head = Some(Transform {
        translation: at.transform_point(vr.rig.head),
        rotation: vr.rig.head_world_rot(),
        scale: Vec3::ONE,
    });
    if let Ok(mut t) = root.single_mut() {
        *t = at;
    }
}

/// Finishes the eye cameras `bevy_mod_openxr` spawns with each session.
fn setup_eyes(
    mut commands: Commands,
    mut eyes: Query<(Entity, &XrCamera, &mut Projection), Added<XrCamera>>,
) {
    for (e, cam, mut proj) in &mut eyes {
        if let Projection::Custom(custom) = proj.as_mut() {
            if let Some(p) = custom.get_mut::<XrProjection>() {
                p.near = 0.02;
            }
        }
        commands.entity(e).insert((
            EyeCamera(cam.0),
            // The flat EGA palette must reach the display as it is.
            bevy::core_pipeline::tonemapping::Tonemapping::None,
            RenderLayers::from_layers(&[0, VR_LAYER]),
        ));
    }
}

/// The eyes clear to the area's sky, including the under-fire background.
fn eye_background(
    main: Query<&Camera, (With<MainCam>, Without<EyeCamera>)>,
    mut eyes: Query<&mut Camera, With<EyeCamera>>,
) {
    let Ok(main) = main.single() else { return };
    for mut cam in &mut eyes {
        cam.clear_color = main.clear_color.clone();
    }
}

/// While the eyes look, rooms are picked for a freely moving head and the
/// ground dither is fixed to the ground.
fn look_with_both_eyes(live: Res<XrLive>, mut look: ResMut<crate::portals::Look>) {
    if look.stereo != live.0 {
        look.stereo = live.0;
        look.head = None;
    }
}

fn is_live(live: Res<XrLive>) -> bool {
    live.0
}

/// The VR game, whatever delivers the poses.
struct VrGamePlugin;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct DriveSet;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VisualSet;

impl Plugin for VrGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<XrLive>()
            .init_resource::<Pads>()
            .init_resource::<Vr>()
            .add_systems(
                PreUpdate,
                (
                    drive.run_if(is_live),
                    release.run_if(bevy::ecs::schedule::common_conditions::not(is_live)),
                )
                    .chain()
                    .in_set(DriveSet)
                    .run_if(resource_exists::<Player>),
            )
            .add_systems(
                Update,
                sync_root
                    .after(crate::player_control)
                    .run_if(is_live)
                    .run_if(resource_exists::<Player>),
            )
            .add_systems(PostUpdate, (setup_eyes, eye_background))
            .add_systems(PreUpdate, look_with_both_eyes)
            .configure_sets(
                PostUpdate,
                VisualSet
                    .before(bevy::transform::TransformSystems::Propagate)
                    .before(bevy::ui::UiSystems::Prepare)
                    .run_if(resource_exists::<Player>),
            )
            .add_plugins((visuals::VisualsPlugin, panels::PanelsPlugin));
    }
}

// ── Startup ────────────────────────────────────────────────────────────────

const NO_HEADSET: &str = "VR: no OpenXR headset found, playing on the desktop";

/// Shown once in the game when VR was asked for and is not there.
#[derive(Resource)]
struct FallbackNotice;

fn show_notice(mut commands: Commands, mut gs: ResMut<GameState>) {
    if !gs.intro_active {
        gs.messages.push(NO_HEADSET, Kind::Story);
        commands.remove_resource::<FallbackNotice>();
    }
}

fn openxr_plugins(window: WindowPlugin) -> bevy::app::PluginGroupBuilder {
    use bevy_mod_openxr::{exts::OxrExtensions, features, init::OxrInitPlugin, types};
    // Eye poses must be fresh when rendering starts, hence no pipelining.
    bevy_mod_openxr::add_xr_plugins(
        DefaultPlugins
            .build()
            .disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>(),
    )
    // Last: `add_xr_plugins` may bring window settings of its own.
    .set(window)
    .set(OxrInitPlugin {
        app_info: types::AppInfo {
            name: "Castle Master".into(),
            version: types::Version(0, 9, 7),
        },
        exts: OxrExtensions::default(),
        ..default()
    })
    .disable::<features::handtracking::HandTrackingPlugin>()
}

/// Adds the default plugins with OpenXR on top, and the VR game if a headset
/// is there. Otherwise the app is left as an ordinary desktop game.
pub fn add_default_plugins(app: &mut App, mut window: WindowPlugin) {
    if let Some(w) = window.primary_window.as_mut() {
        // The mirror must not hold the headset back to the monitor's rate.
        w.present_mode = bevy::window::PresentMode::AutoNoVsync;
    }
    app.add_plugins(openxr_plugins(window));
    if !finish_startup(app) {
        let mut windows = app.world_mut().query::<&mut Window>();
        for mut w in windows.iter_mut(app.world_mut()) {
            w.present_mode = default();
        }
    }
}

/// Returns whether a headset was found.
fn finish_startup(app: &mut App) -> bool {
    let found = app
        .world()
        .get_resource::<XrState>()
        .is_some_and(|s| *s != XrState::Unavailable);
    if !found {
        eprintln!("{NO_HEADSET}.");
        eprintln!("Connect the headset and start its PC software, then start the game again with --xr.");
        app.insert_resource(FallbackNotice);
        app.add_systems(
            Update,
            show_notice.run_if(resource_exists::<FallbackNotice>.and_then(resource_exists::<GameState>)),
        );
        return false;
    }
    // Keep rendering at headset rate when the window has no focus.
    app.insert_resource(bevy::winit::WinitSettings::continuous());
    // If the runtime refuses the session, the crate's session systems miss
    // their resources. That must leave the desktop game running.
    app.set_error_handler(bevy::ecs::error::warn);
    app.add_plugins((VrGamePlugin, openxr_input::OpenXrInputPlugin));
    true
}

/// Actions, poses and haptics of the OpenXR runtime.
mod openxr_input {
    use super::*;
    use bevy_mod_openxr::{
        action_binding::{OxrSendActionBindings, OxrSuggestActionBinding},
        action_set_attaching::OxrAttachActionSet,
        action_set_syncing::{OxrActionSetSyncSet, OxrSyncActionSet},
        openxr_session_running,
        resources::OxrInstance,
        session::OxrSession,
    };
    use bevy_mod_xr::session::{XrPreDestroySession, XrSessionCreated, session_available};
    use bevy_mod_xr::spaces::XrSpaceSyncSet;
    use openxr::{Action, ActionSet, Haptic, Path, Posef, Vector2f};

    #[derive(Resource)]
    struct Actions {
        set: ActionSet,
        hands: [Path; 2],
        stick: Action<Vector2f>,
        trigger: Action<f32>,
        squeeze: Action<f32>,
        primary: Action<bool>,
        secondary: Action<bool>,
        menu: Action<bool>,
        aim: Action<Posef>,
        grip: Action<Posef>,
        haptic: Action<Haptic>,
    }

    impl Actions {
        fn new(instance: &OxrInstance) -> openxr::Result<Actions> {
            let hands = [instance.string_to_path(LEFT)?, instance.string_to_path(RIGHT)?];
            let set = instance.create_action_set("game", "Castle Master", 0)?;
            Ok(Actions {
                stick: set.create_action("stick", "Walk and turn", &hands)?,
                trigger: set.create_action("trigger", "Shoot", &hands)?,
                squeeze: set.create_action("squeeze", "Run and holster", &hands)?,
                primary: set.create_action("primary", "Crawl, walk, run", &hands)?,
                secondary: set.create_action("secondary", "Use and menu", &hands)?,
                menu: set.create_action("menu", "Menu", &hands)?,
                aim: set.create_action("aim", "Aim", &hands)?,
                grip: set.create_action("grip", "Hand", &hands)?,
                haptic: set.create_action("haptic", "Vibration", &hands)?,
                hands,
                set,
            })
        }

        fn raw(&self, input: Input) -> openxr::sys::Action {
            match input {
                Input::Stick => self.stick.as_raw(),
                Input::Trigger => self.trigger.as_raw(),
                Input::Squeeze => self.squeeze.as_raw(),
                Input::Primary => self.primary.as_raw(),
                Input::Secondary => self.secondary.as_raw(),
                Input::Menu => self.menu.as_raw(),
                Input::Aim => self.aim.as_raw(),
                Input::Grip => self.grip.as_raw(),
                Input::Haptic => self.haptic.as_raw(),
            }
        }
    }

    pub struct OpenXrInputPlugin;

    impl Plugin for OpenXrInputPlugin {
        fn build(&self, app: &mut App) {
            app.add_systems(Startup, create_actions.run_if(session_available))
                .add_systems(
                    OxrSendActionBindings,
                    suggest_bindings.run_if(resource_exists::<Actions>),
                )
                .add_systems(XrSessionCreated, session_created)
                .add_systems(XrPreDestroySession, session_gone)
                .add_systems(
                    PreUpdate,
                    (
                        request_sync
                            .before(OxrActionSetSyncSet)
                            .run_if(openxr_session_running)
                            .run_if(resource_exists::<Actions>),
                        read_pads
                            .after(OxrActionSetSyncSet)
                            .before(DriveSet)
                            .run_if(openxr_session_running)
                            .run_if(resource_exists::<Actions>),
                        update_live.before(DriveSet),
                    ),
                )
                .configure_sets(PreUpdate, DriveSet.after(XrSpaceSyncSet))
                .configure_sets(
                    PostUpdate,
                    VisualSet.after(bevy_mod_openxr::render::update_views),
                )
                .add_systems(
                    Update,
                    shot_haptics
                        .run_if(openxr_session_running)
                        .run_if(resource_exists::<Actions>),
                );
        }
    }

    fn create_actions(mut commands: Commands, instance: Res<OxrInstance>) {
        match Actions::new(&instance) {
            Ok(a) => commands.insert_resource(a),
            Err(e) => error!("xr: controllers unavailable: {e}"),
        }
    }

    fn suggest_bindings(actions: Res<Actions>, mut out: MessageWriter<OxrSuggestActionBinding>) {
        for (profile, bindings) in PROFILES {
            for (input, hand, path) in *bindings {
                out.write(OxrSuggestActionBinding {
                    action: actions.raw(*input),
                    interaction_profile: (*profile).into(),
                    bindings: vec![format!("{hand}{path}").into()],
                });
            }
        }
    }

    fn session_created(
        mut commands: Commands,
        session: Option<Res<OxrSession>>,
        actions: Option<Res<Actions>>,
        mut attach: MessageWriter<OxrAttachActionSet>,
    ) {
        let Some(session) = session else {
            eprintln!("VR: the headset refused the session, playing on the desktop.");
            commands.insert_resource(FallbackNotice);
            return;
        };
        match session.create_reference_space(openxr::ReferenceSpaceType::VIEW, Isometry3d::IDENTITY) {
            Ok(space) => {
                commands.spawn((space.0, Tracked::Head));
            }
            Err(e) => error!("xr: no head pose: {e}"),
        }
        let Some(actions) = actions else { return };
        attach.write(OxrAttachActionSet(actions.set.clone()));
        for (h, path) in actions.hands.iter().enumerate() {
            for (action, part) in
                [(&actions.aim, Tracked::Aim(h)), (&actions.grip, Tracked::Grip(h))]
            {
                match session.create_action_space(action, *path, Isometry3d::IDENTITY) {
                    Ok(space) => {
                        commands.spawn((space, part));
                    }
                    Err(e) => error!("xr: no pose for {part:?}: {e}"),
                }
            }
        }
    }

    /// The spaces die with their session.
    fn session_gone(
        mut commands: Commands,
        tracked: Query<Entity, With<Tracked>>,
        mut live: ResMut<XrLive>,
    ) {
        live.0 = false;
        for e in &tracked {
            commands.entity(e).despawn();
        }
    }

    fn update_live(
        state: Option<Res<XrState>>,
        session: Option<Res<OxrSession>>,
        mut live: ResMut<XrLive>,
    ) {
        live.0 = openxr_session_running(state, session);
    }

    fn request_sync(actions: Res<Actions>, mut out: MessageWriter<OxrSyncActionSet>) {
        out.write(OxrSyncActionSet(actions.set.clone()));
    }

    /// Inactive actions (controller asleep, system menu open) read as zero.
    fn read_pads(actions: Res<Actions>, session: Res<OxrSession>, mut pads: ResMut<Pads>) {
        fn get<T: openxr::ActionInput + Default>(
            a: &Action<T>,
            s: &OxrSession,
            hand: Path,
        ) -> T {
            a.state(s, hand).ok().filter(|v| v.is_active).map(|v| v.current_state).unwrap_or_default()
        }
        for (pad, hand) in pads.0.iter_mut().zip(actions.hands) {
            let stick = get(&actions.stick, &session, hand);
            *pad = Pad {
                stick: Vec2::new(stick.x, stick.y),
                trigger: get(&actions.trigger, &session, hand),
                squeeze: get(&actions.squeeze, &session, hand),
                primary: get(&actions.primary, &session, hand),
                secondary: get(&actions.secondary, &session, hand),
                menu: get(&actions.menu, &session, hand),
                asleep: !actions.trigger.state(&session, hand).is_ok_and(|v| v.is_active),
            };
        }
    }

    fn shot_haptics(
        intent: Res<ControlIntent>,
        vr: Res<Vr>,
        actions: Res<Actions>,
        session: Res<OxrSession>,
    ) {
        if intent.shoot {
            let pulse = openxr::HapticVibration::new()
                .amplitude(0.6)
                .duration(openxr::Duration::from_nanos(60_000_000))
                .frequency(openxr::FREQUENCY_UNSPECIFIED);
            let _ = actions.haptic.apply_feedback(&session, actions.hands[vr.main_hand()], &pulse);
        }
    }
}

pub mod harness;

#[cfg(test)]
mod tests;
