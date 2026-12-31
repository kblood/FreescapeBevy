//! Headless checks of the VR code: `--smoke-xr` and `--render-vr [area] [dir]`.
//! Neither opens a window, needs a headset or talks to the OpenXR runtime in
//! use.

use bevy::app::PluginsState;
use bevy::camera::RenderTarget;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::time::TimeUpdateStrategy;
use bevy_mod_xr::camera::{Fov, calculate_projection};
use std::path::PathBuf;
use std::time::Duration;

use super::*;
use crate::Sfx;
use crate::play::{self, Play};
use freescape_data::rules::GameEvent;

/// Runs what `App::run` does before its first frame.
fn start(app: &mut App) {
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();
}

fn desktop_window() -> WindowPlugin {
    WindowPlugin {
        primary_window: Some(Window {
            resolution: bevy::window::WindowResolution::new(1280, 800),
            visible: false,
            ..default()
        }),
        ..default()
    }
}

/// The OpenXR loader ignores `XR_RUNTIME_JSON` in an elevated process and
/// would load the user's runtime instead.
fn elevated() -> bool {
    cfg!(windows)
        && std::process::Command::new("whoami.exe")
            .args(["/groups", "/fo", "csv"])
            .output()
            .map_or(true, |o| {
                let text = String::from_utf8_lossy(&o.stdout);
                ["S-1-16-12288", "S-1-16-16384"].iter().any(|sid| text.contains(sid))
            })
}

/// Asks for VR where no runtime can be loaded: the game must come up as the
/// desktop game. Returns the number of failures.
pub fn smoke_fallback() -> i32 {
    if elevated() {
        eprintln!("smoke-xr: not run, an elevated process cannot be kept off the real runtime");
        return 1;
    }
    // SAFETY: nothing else runs yet.
    unsafe { std::env::set_var("XR_RUNTIME_JSON", "no-such-openxr-runtime.json") };
    let mut app = App::new();
    app.add_plugins(
        openxr_plugins(desktop_window()).disable::<bevy::winit::WinitPlugin>(),
    );
    let mut failures = 0;
    let mut check = |ok: bool, what: &str| {
        println!("smoke-xr: {} {what}", if ok { "ok  " } else { "FAIL" });
        failures += !ok as i32;
    };
    let found = finish_startup(&mut app);
    check(!found, "no headset reported");
    if found {
        return 1;
    }
    crate::add_game(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
    start(&mut app);
    app.update();
    app.insert_resource(Sfx(None));
    for _ in 0..30 {
        app.update();
    }
    check(!app.world().contains_resource::<Vr>(), "VR game not installed");
    check(*app.world().resource::<ControlIntent>() == default(), "desktop controls untouched");
    app.world_mut().resource_mut::<GameState>().intro_active = false;
    for _ in 0..5 {
        app.update();
    }
    check(app.world().resource::<GameState>().messages.text() == NO_HEADSET, "player is told in the game");
    let desktop_ready = app
        .world()
        .contains_resource::<bevy::render::renderer::RenderDevice>();
    check(desktop_ready, "renderer is up");
    let mut windows = app.world_mut().query::<&Window>();
    let ours = windows.single(app.world()).is_ok_and(|w| w.width() == 1280.0 && !w.transparent);
    check(ours, "the game's own window settings are used");
    println!("smoke-xr: {failures} failures");
    failures
}

const EYE_SIZE: UVec2 = UVec2::new(960, 1000);
const HALF_IPD: f32 = 0.0315;

/// The game in a pretend headset.
struct Rehearsal {
    app: App,
    head: Transform,
    /// Aim pose of each hand.
    hands: [Transform; 2],
    images: Vec<(&'static str, Handle<Image>)>,
    out: PathBuf,
    failures: i32,
}

#[derive(Resource, Default)]
struct Captured(Vec<(Entity, Image)>);

impl Rehearsal {
    fn new(area: Option<u8>, out: PathBuf) -> Self {
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(desktop_window())
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>(),
        );
        crate::add_game(&mut app);
        app.add_plugins(VrGamePlugin);
        app.insert_resource(XrLive(true))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(16_667)))
            .init_resource::<Captured>();
        start(&mut app);

        let world = app.world_mut();
        let root = world.spawn(XrTrackingRoot).id();
        let mut targets = world.resource_mut::<Assets<Image>>();
        let mut image = |size: UVec2| targets.add(visuals::screen_image(size));
        let images = vec![
            ("left", image(EYE_SIZE)),
            ("right", image(EYE_SIZE)),
            ("desktop", image(UVec2::new(1280, 800))),
        ];
        let flags = XrSpaceLocationFlags { position_tracked: true, rotation_tracked: true };
        for eye in 0..2 {
            // Asymmetric like a real headset: wider towards the outside.
            let (l, r) = if eye == 0 { (-0.86, 0.70) } else { (-0.70, 0.86) };
            world.spawn((
                XrCamera(eye),
                RenderTarget::Image(images[eye as usize].1.clone().into()),
                Projection::custom(XrProjection {
                    near: 0.02,
                    projection_matrix: calculate_projection(
                        0.02,
                        Fov { angle_left: l, angle_right: r, angle_down: -0.82, angle_up: 0.78 },
                    ),
                }),
                ChildOf(root),
            ));
        }
        for part in [
            Tracked::Head,
            Tracked::Aim(0),
            Tracked::Aim(1),
            Tracked::Grip(0),
            Tracked::Grip(1),
        ] {
            world.spawn((part, Transform::default(), flags, ChildOf(root)));
        }
        let mut me = Rehearsal {
            app,
            head: Transform::from_xyz(0.3, 1.7, 0.2),
            hands: [
                Transform::from_xyz(0.05, 1.3, -0.15).with_rotation(Quat::from_rotation_x(-0.2)),
                Transform::from_xyz(0.55, 1.35, -0.15).with_rotation(Quat::from_rotation_x(-0.15)),
            ],
            images,
            out,
            failures: 0,
        };
        me.run(1);
        me.app.insert_resource(Sfx(None));
        // Show the desktop picture in an image too, there is no window.
        let desktop: RenderTarget = me.images[2].1.clone().into();
        let world = me.app.world_mut();
        let mut window_cams =
            world.query_filtered::<&mut RenderTarget, Or<(With<MainCam>, With<crate::BorderCam>)>>();
        for mut target in window_cams.iter_mut(world) {
            *target = desktop.clone();
        }
        if let Some(area) = area {
            me.goto(area);
        }
        me
    }

    fn run(&mut self, frames: usize) {
        for _ in 0..frames {
            let (head, hands) = (self.head, self.hands);
            let world = self.app.world_mut();
            let mut tracked = world.query::<(&Tracked, &mut Transform)>();
            for (part, mut t) in tracked.iter_mut(world) {
                *t = match *part {
                    Tracked::Head => head,
                    Tracked::Aim(h) => hands[h],
                    Tracked::Grip(h) => hands[h] * Transform::from_xyz(0.0, 0.0, 0.05),
                };
            }
            let mut eyes = world.query::<(&XrCamera, &mut Transform)>();
            for (eye, mut t) in eyes.iter_mut(world) {
                let x = if eye.0 == 0 { -HALF_IPD } else { HALF_IPD };
                *t = head * Transform::from_xyz(x, 0.0, 0.0);
            }
            self.app.update();
        }
    }

    /// Holds a pad state for some frames, then lets go for two.
    fn press(&mut self, hand: usize, pad: Pad, frames: usize) {
        self.app.world_mut().resource_mut::<Pads>().0[hand] = pad;
        self.run(frames);
        self.app.insert_resource(Pads::default());
        self.run(2);
    }

    fn play(&self) -> &Play {
        self.app.world().resource::<Play>()
    }

    fn gs(&self) -> &GameState {
        self.app.world().resource::<GameState>()
    }

    /// Ends all messages at once.
    fn quiet(&mut self) {
        let mut gs = self.app.world_mut().resource_mut::<GameState>();
        gs.messages.clear();
        self.run(5);
    }

    fn player(&self) -> (Vec3, f32) {
        let p = self.app.world().resource::<Player>();
        (p.pos, p.yaw)
    }

    /// Puts the player at a wall and turns the head to it: walks each way in a copy of the game and
    /// takes the first where something holds the player up that is not a door, a moat or a fall.
    fn face_wall(&mut self) -> bool {
        let (at, yaw) = self.player();
        let arm = 0.5 * self.vr().rig.units_per_metre();
        let mut play = self.app.world_mut().resource_mut::<Play>();
        let walk = |turn: f32| {
            let ahead = yaw_quat(yaw + turn) * Vec3::NEG_Z;
            let way = {
                let [x, _, z] = play::to_world(ahead);
                let long = x.hypot(z);
                [x / long, z / long]
            };
            let mut game = play.game.clone();
            let mut from = at;
            for _ in 0..3000 {
                game.smooth_move(&play.world, way, 0.02);
                let now = play::to_mesh(game.position());
                if game.area(&play.world) != play.game.area(&play.world) || game.ending().is_some() {
                    return None;
                }
                if (now - from).length() < 1e-3 {
                    let hand = play::to_world(now + ahead * arm);
                    let stop = game.arm_stop(&play.world, game.position(), hand);
                    return stop.filter(|_| (now.y - at.y).abs() < 0.01).map(|_| (turn, now));
                }
                from = now;
            }
            None
        };
        let Some((turn, to)) = (0..16).find_map(|i| walk(i as f32 * PI / 8.0)) else { return false };
        play.game.place(play::to_world(to));
        self.head.rotate_y(turn);
        self.run(3);
        true
    }

    /// A direction in the room as one in the game.
    fn player_ahead(&self, ahead: Vec3) -> Vec3 {
        yaw_quat(self.vr().rig.yaw) * ahead
    }

    fn vr(&self) -> &Vr {
        self.app.world().resource::<Vr>()
    }

    fn check(&mut self, ok: bool, what: &str) {
        println!("render-vr: {} {what}", if ok { "ok  " } else { "FAIL" });
        self.failures += !ok as i32;
    }

    /// Goes through the entrance of the area that turns the player the most, of those with room to
    /// walk and step aside behind them. Returns the expected yaw.
    fn goto(&mut self, area: u8) -> Option<f32> {
        let yaw = self.player().1;
        let world = self.app.world_mut();
        let gd = world.resource::<GameData>();
        let ad = world.resource::<GameState>().areas.get(&area)?;
        let play = world.resource::<Play>();
        let w = &play.world;
        let roomy = |entrance: u8| {
            let mut game = play.game.clone();
            game.goto(w, area, entrance);
            if !game.embedded_in(w).is_empty() {
                return false;
            }
            let (sin, cos) = game.view_angles()[0].to_radians().sin_cos();
            [[cos, sin], [sin, -cos]].into_iter().all(|direction| {
                let before = play::to_mesh(game.position());
                let stays = (0..5).all(|_| {
                    game.smooth_move(w, direction, 0.1);
                    !game.events().iter().any(|e| matches!(e, GameEvent::Goto { .. }))
                });
                let way = play::to_mesh(game.position()) - before;
                // Straight on, not sliding along something
                stays && way.dot(Vec3::new(direction[0], 0.0, -direction[1])) > 0.99 * way.length().max(1.0)
            })
        };
        let mut best: Option<(u8, f32)> = None;
        for e in w.entrance_ids(area).filter(|e| roomy(*e)) {
            let to = crate::entrance_yaw(gd, ad, e, yaw.to_degrees()).to_radians();
            let turned = wrap_angle(to - yaw).abs();
            if best.is_none_or(|(_, b)| turned > wrap_angle(b - yaw).abs() + 0.01) {
                best = Some((e, to));
            }
        }
        let (entrance, to) = best?;
        println!("render-vr: to area {area} through entrance {entrance}");
        world.resource_mut::<Play>().put(area, entrance, None);
        Some(to)
    }

    /// Where the head is drawn against where the game has the player.
    fn check_head_on_player(&mut self, what: &str) {
        let (pos, yaw) = self.player();
        let head = self.head;
        let world = self.app.world_mut();
        let mut roots = world.query_filtered::<&Transform, With<XrTrackingRoot>>();
        let root = *roots.single(world).expect("one root");
        let at = root.transform_point(head.translation);
        let off = Vec2::new(at.x - pos.x, at.z - pos.z).length();
        let limit = STEP_MIN * root.scale.x + 1e-3;
        self.check(off <= limit, &format!("{what}: head over the player (off by {off:.4})"));
        let dyaw = wrap_angle(heading(root.rotation * head.rotation) - yaw).abs();
        self.check(dyaw < 1e-3, &format!("{what}: head and player face the same way"));
        self.check(
            (at.y - pos.y).abs() < 0.05,
            &format!("{what}: eye height {:.3} (game {:.3})", at.y, pos.y),
        );
    }

    fn capture(&mut self, name: &str) {
        let world = self.app.world_mut();
        world.resource_mut::<Captured>().0.clear();
        let shots: Vec<_> = self
            .images
            .iter()
            .map(|(view, image)| {
                let shot = world
                    .spawn(Screenshot::image(image.clone()))
                    .observe(|ev: On<ScreenshotCaptured>, mut got: ResMut<Captured>| {
                        got.0.push((ev.entity, ev.image.clone()));
                    })
                    .id();
                (*view, shot)
            })
            .collect();
        for _ in 0..200 {
            self.run(1);
            if self.app.world().resource::<Captured>().0.len() == shots.len() {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let got = std::mem::take(&mut self.app.world_mut().resource_mut::<Captured>().0);
        let mut pixels: Vec<Vec<u8>> = Vec::new();
        for (view, shot) in shots {
            let Some(img) = got.iter().find(|(e, _)| *e == shot).map(|(_, i)| i) else {
                self.check(false, &format!("{name}: {view} picture captured"));
                return;
            };
            let data = img.data.clone().unwrap_or_default();
            let colors: std::collections::HashSet<[u8; 3]> =
                data.chunks_exact(4).step_by(7).map(|p| [p[0], p[1], p[2]]).collect();
            self.check(colors.len() > 3, &format!("{name}: {view} shows {} colours", colors.len()));
            let rgb: Vec<u8> = data.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
            let path = self.out.join(format!("{name}-{view}.png"));
            if let Err(e) = image::save_buffer(
                &path,
                &rgb,
                img.width(),
                img.height(),
                image::ExtendedColorType::Rgb8,
            ) {
                self.check(false, &format!("{}: {e}", path.display()));
            }
            pixels.push(data);
        }
        self.check(pixels[0] != pixels[1], &format!("{name}: eyes see different pictures"));
    }

    /// Points the right hand at a spot of the open menu.
    fn point_at_row(&mut self, row: usize) {
        let Some(menu) = self.vr().menu else { return };
        let v = (112.0 + 72.0 * row as f32 + 32.0) / 640.0;
        let target = menu.transform_point(Vec3::new(0.1, (0.5 - v) * panels::BIG_SIZE.y, 0.0));
        self.hands[1].look_at(target, Vec3::Y);
    }
}

/// Plays through a VR session without a headset, on the real renderer, and
/// saves both eyes and the desktop picture. Returns the number of failures.
pub fn render_vr() -> i32 {
    let args: Vec<String> = std::env::args().skip_while(|a| a != "--render-vr").skip(1).collect();
    let area = args.first().and_then(|a| a.parse().ok());
    let out: PathBuf = args.get(1).map_or_else(|| "shots/vr".into(), PathBuf::from);
    if let Err(e) = std::fs::create_dir_all(&out) {
        eprintln!("render-vr: {}: {e}", out.display());
        return 1;
    }
    let trigger = Pad { trigger: 1.0, ..default() };
    let mut r = Rehearsal::new(area, out);

    // Title. Shaders and pictures load in real time, not in game time.
    for _ in 0..60 {
        r.run(1);
        std::thread::sleep(Duration::from_millis(20));
    }
    r.run(150);
    r.capture("1-title");
    let calibrated = r.vr().rig.calibrated && (r.vr().rig.scale - STAND_EYE / 1.7).abs() < 1e-3;
    r.check(calibrated, "player measured at 1.70 m");
    r.press(0, trigger, 3);
    let started = !r.gs().intro_active && !r.play().game.is_princess();
    r.check(started, "the left trigger starts the game as the prince");
    r.run(20);
    r.capture("2-welcome");
    r.quiet();
    r.capture("3-play");
    r.check_head_on_player("start");

    // Walk, look aside, step aside.
    let before = r.player().0;
    r.press(0, Pad { stick: Vec2::Y, ..default() }, 30);
    let (after, yaw) = r.player();
    let walked = after - before;
    let forward = yaw_quat(yaw) * Vec3::NEG_Z;
    r.check(
        walked.with_y(0.0).dot(forward) > 0.3,
        &format!("stick walks forward ({:.2} units)", walked.with_y(0.0).length()),
    );
    r.head.rotate_y(0.5);
    r.run(2);
    r.check_head_on_player("head turned");
    let before = r.player().0;
    r.head.translation.x += 0.2;
    r.run(3);
    let stepped = (r.player().0 - before).with_y(0.0).length();
    r.check(
        (stepped - 0.2 * r.vr().rig.units_per_metre()).abs() < 0.03,
        &format!("a 0.20 m step moves the player {stepped:.3} units"),
    );
    r.check_head_on_player("after a step");
    r.head.rotate_y(-0.5);
    r.run(2);

    // Snap turn: the world turns about the head.
    let (pos, yaw) = r.player();
    r.press(1, Pad { stick: Vec2::X, ..default() }, 10);
    let (pos2, yaw2) = r.player();
    r.check(
        (wrap_angle(yaw2 - yaw) + SNAP_ANGLE).abs() < 1e-3 && pos.distance(pos2) < 0.05,
        &format!(
            "one flick turns once ({:.2} deg) and does not move the player",
            wrap_angle(yaw2 - yaw).to_degrees()
        ),
    );
    r.check_head_on_player("after a turn");
    r.press(1, Pad { stick: Vec2::NEG_X, ..default() }, 10);

    // Shoot.
    r.app.world_mut().resource_mut::<Pads>().0[1] = trigger;
    r.run(2);
    let mut tracers = r.app.world_mut().query_filtered::<(), With<crate::Tracer>>();
    let shots = tracers.iter(r.app.world()).count();
    r.check(shots > 0, "trigger shoots");
    r.capture("4-shot");
    r.app.insert_resource(Pads::default());
    r.run(30);

    // Menu.
    let y = Pad { secondary: true, ..default() };
    r.press(0, y, 2);
    r.point_at_row(1);
    r.run(3);
    let hover = r.vr().hover;
    r.check(hover == Some(1), &format!("laser picks a menu row ({hover:?})"));
    let before = r.player().0;
    r.press(0, Pad { stick: Vec2::Y, ..default() }, 20);
    let still = before == r.player().0;
    r.check(still, "the game waits while the menu is open");
    r.capture("5-menu");
    r.press(1, trigger, 2);
    let smooth = r.vr().opts.smooth_turn;
    r.check(smooth, "menu switches the turning mode");
    r.press(1, trigger, 2);
    r.press(0, y, 2);
    let closed = r.vr().menu.is_none();
    r.check(closed, "menu closes");
    r.hands[1].rotation = Quat::from_rotation_x(-0.15);

    // Crawl: X goes walk -> run -> crawl.
    let x = Pad { primary: true, ..default() };
    r.press(0, x, 2);
    let running = r.gs().gait == Gait::Run;
    r.press(0, x, 2);
    let crawling = r.gs().crawling;
    r.check(running && crawling, "X runs, then crawls");
    r.run(90);
    r.check_head_on_player("crawling");
    r.capture("6-crawl");
    r.press(0, x, 2);
    let up = !r.gs().crawling;
    r.check(up, "X stands up again");
    r.run(90);
    r.quiet();
    r.check_head_on_player("standing again");

    // Another area, through an entrance that turns the player.
    let to = if r.gs().current_area == 2 { 1 } else { 2 };
    let expected = r.goto(to);
    r.run(3);
    let yaw = r.player().1;
    let there = r.gs().current_area == to;
    r.check(there, "area changed");
    r.check(
        expected.is_some_and(|e| wrap_angle(e - yaw).abs() < 0.02),
        &format!("player faces the entrance direction ({:.1} deg)", yaw.to_degrees()),
    );
    r.check_head_on_player("new area");
    r.run(20);
    r.capture("7-area");

    // Go to the nearest wall, then really lean and reach half a metre into it.
    let (hand, head) = (r.hands[1], r.head);
    let mut found = r.face_wall();
    if !found {
        // Out in the WILDERNESS every wall is behind the moat or far away
        r.goto(2);
        r.run(3);
        found = r.face_wall();
    }
    r.check(found, "a wall to walk to");
    let ahead = yaw_quat(heading(r.head.rotation)) * Vec3::NEG_Z;
    r.hands[1].translation = r.head.translation + ahead * 0.5 - Vec3::Y * 0.1;
    r.press(0, Pad { stick: Vec2::Y, ..default() }, 20);
    r.quiet();
    let from_head = |hand: Vec3| (hand - r.head.translation).length();
    let real = from_head(r.hands[1].translation);
    let reached = r.vr().hands[1].aim.map_or(0.0, |a| from_head(a.translation));
    r.check(reached < real - 0.05, &format!("a wall stops the hand at {reached:.2} of {real:.2} m"));
    let before = r.player().0;
    let area = r.gs().current_area;
    for _ in 0..25 {
        r.head.translation += ahead * 0.02;
        r.hands[1].translation += ahead * 0.02;
        r.run(1);
    }
    let gone = (r.player().0 - before).with_y(0.0).dot(r.player_ahead(ahead)) / r.vr().rig.units_per_metre();
    r.check(gone < 0.25, &format!("a wall stops the head: leaned 0.50 m, got {gone:.2} m into it"));
    let same = r.gs().current_area == area;
    r.check(same, "leaning does not leave the area");
    r.check_head_on_player("leaning into a wall");
    r.capture("7-wall");
    (r.hands[1], r.head) = (hand, head);
    r.run(3);

    // The menu stops the game and its camera, but not the head: the rooms
    // behind the doorways must follow the head all the way round.
    r.press(0, y, 2);
    let ahead = r.head;
    let mut views: Vec<Vec<u8>> = Vec::new();
    let mut most = (0, ahead);
    for step in 0..12 {
        r.head = ahead.with_rotation(Quat::from_rotation_y(step as f32 * PI / 6.0) * ahead.rotation);
        r.run(1);
        let rooms = r.app.world().resource::<crate::portals::InView>().0.iter().map(|n| n.object).collect::<Vec<_>>();
        if rooms.len() > most.0 {
            most = (rooms.len(), r.head);
        }
        if !views.contains(&rooms) {
            views.push(rooms);
        }
    }
    r.check(
        r.vr().menu.is_some() && views.len() > 1 && most.0 > 0,
        &format!("doorways follow the head behind the menu ({} views, up to {} rooms)", views.len(), most.0),
    );
    r.head = most.1;
    r.run(2);
    r.capture("7-area-menu");
    r.head = ahead;
    r.press(0, y, 2);

    // Walk with the vignette on.
    r.app.world_mut().resource_mut::<Pads>().0[0] = Pad { stick: Vec2::Y, ..default() };
    r.run(30);
    r.capture("8-vignette");
    r.app.insert_resource(Pads::default());

    // End and restart.
    // The spirits take the castle after a little over an hour.
    r.app.world_mut().resource_scope(|_, mut play: Mut<Play>| {
        let Play { world, game, .. } = &mut *play;
        game.pass_ticks(world, 31 * 120 * 50);
    });
    r.run(10);
    r.press(1, trigger, 2);
    let held = r.gs().ending.is_some();
    r.check(held, "a trigger pull right at the end is ignored");
    r.run(70);
    r.capture("9-end");
    r.press(1, trigger, 2);
    let restarted = r.gs().ending.is_none() && r.play().game.is_princess();
    r.check(restarted, "the right trigger starts again as the princess");
    r.run(90);
    r.check_head_on_player("restarted");

    // Headset off: controls and dither return to the desktop.
    r.app.insert_resource(XrLive(false));
    r.run(2);
    let released = *r.app.world().resource::<ControlIntent>() == default();
    r.check(released, "taking the headset off releases the controls");
    println!("render-vr: {} failures, pictures in {}", r.failures, r.out.display());
    r.failures
}
