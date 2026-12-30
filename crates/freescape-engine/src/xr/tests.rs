use super::*;
use bevy::ecs::system::RunSystemOnce;

const DT: f32 = 1.0 / 72.0;

fn pads(left: Pad, right: Pad) -> Pads {
    Pads([left, right])
}

fn stick(x: f32, y: f32) -> Pad {
    Pad { stick: Vec2::new(x, y), ..default() }
}

fn close(a: Vec3, b: Vec3) {
    assert!(a.distance(b) < 1e-4, "{a} != {b}");
}

#[test]
fn bindings_are_well_formed_and_unique() {
    use std::collections::HashSet;
    let mut profiles = HashSet::new();
    for (profile, bindings) in PROFILES {
        assert!(profile.starts_with("/interaction_profiles/"));
        assert!(profiles.insert(*profile), "{profile} listed twice");
        let (mut paths, mut roles) = (HashSet::new(), HashSet::new());
        for (input, hand, path) in *bindings {
            let kind = match input {
                Input::Haptic => "/output/",
                _ => "/input/",
            };
            assert!(path.starts_with(kind), "{profile} {input:?}: {path}");
            assert!(paths.insert((hand, path)), "{profile}: {hand}{path} used twice");
            assert!(roles.insert((input, hand)), "{profile}: {input:?} bound twice on {hand}");
        }
    }
}

#[test]
fn every_profile_can_play() {
    for (profile, bindings) in PROFILES {
        let has = |i: Input, h: &str| bindings.iter().any(|(input, hand, _)| *input == i && *hand == h);
        for hand in [LEFT, RIGHT] {
            for i in [Input::Trigger, Input::Aim, Input::Grip, Input::Haptic] {
                assert!(has(i, hand), "{profile} lacks {i:?} on {hand}");
            }
        }
        assert!(has(Input::Menu, LEFT) || has(Input::Secondary, LEFT), "{profile} has no menu button");
        // The basic profile has neither sticks nor face buttons.
        if !profile.ends_with("simple_controller") {
            for hand in [LEFT, RIGHT] {
                for i in [Input::Stick, Input::Squeeze, Input::Primary, Input::Secondary] {
                    assert!(has(i, hand), "{profile} lacks {i:?} on {hand}");
                }
            }
        }
    }
}

#[test]
fn touch_buttons_exist_on_their_hand() {
    // x/y are only on the left Touch controller, a/b only on the right.
    let (_, bindings) = PROFILES[0];
    for (_, hand, path) in bindings {
        if path.contains("/x/") || path.contains("/y/") || path.contains("/menu/") {
            assert_eq!(*hand, LEFT, "{path}");
        }
        if path.contains("/a/") || path.contains("/b/") {
            assert_eq!(*hand, RIGHT, "{path}");
        }
    }
}

#[test]
fn walk_stick_has_a_rescaled_deadzone() {
    let mut m = InputMap::default();
    let o = Options::default();
    assert_eq!(m.step(&pads(stick(0.1, 0.1), default()), &o, DT).walk, Vec2::ZERO);
    let full = m.step(&pads(stick(0.0, 1.0), default()), &o, DT).walk;
    assert!((full - Vec2::Y).length() < 1e-5);
    let just = m.step(&pads(stick(0.0, 0.16), default()), &o, DT).walk;
    assert!(just.y > 0.0 && just.y < 0.02, "no jump at the edge: {just}");
    // A square-gated stick never exceeds full speed.
    let corner = m.step(&pads(stick(1.0, 1.0), default()), &o, DT).walk;
    assert!((corner.length() - 1.0).abs() < 1e-5);
}

#[test]
fn snap_turn_fires_once_per_flick() {
    let mut m = InputMap::default();
    let o = Options::default();
    let mut turn = |x: f32| m.step(&pads(default(), stick(x, 0.0)), &o, DT).turn;
    assert_eq!(turn(0.6), 0.0);
    assert_eq!(turn(0.9), -SNAP_ANGLE, "right turns clockwise");
    assert_eq!(turn(1.0), 0.0);
    assert_eq!(turn(0.6), 0.0);
    assert_eq!(turn(0.8), 0.0, "wobble near the threshold does not repeat");
    assert_eq!(turn(0.0), 0.0);
    assert_eq!(turn(-0.9), SNAP_ANGLE);
}

#[test]
fn smooth_turn_is_a_rate() {
    let mut m = InputMap::default();
    let o = Options { smooth_turn: true, ..default() };
    let mut total = 0.0;
    for _ in 0..72 {
        total += m.step(&pads(default(), stick(1.0, 0.0)), &o, DT).turn;
    }
    assert!((total + SMOOTH_TURN).abs() < 1e-3, "{total}");
    assert_eq!(m.step(&pads(default(), stick(0.1, 0.0)), &o, DT).turn, 0.0);
}

#[test]
fn buttons_are_edges_with_hysteresis() {
    let mut m = InputMap::default();
    let o = Options::default();
    let mut pull = |t: f32| {
        m.step(&pads(default(), Pad { trigger: t, ..default() }), &o, DT).main_trigger
    };
    let fired: Vec<bool> = [0.3, 0.7, 1.0, 0.5, 0.7, 0.3, 0.7].into_iter().map(&mut pull).collect();
    assert_eq!(fired, [false, true, false, false, false, false, true]);
}

#[test]
fn each_button_does_its_own_thing() {
    let o = Options::default();
    let one = |l: Pad, r: Pad| InputMap::default().step(&pads(l, r), &o, DT);
    let none = PadFrame::default();
    let d = Pad::default;
    assert_eq!(one(d(), d()), none);
    assert_eq!(one(d(), Pad { trigger: 1.0, ..d() }), PadFrame { main_trigger: true, ..none });
    assert_eq!(one(Pad { trigger: 1.0, ..d() }, d()), PadFrame { off_trigger: true, ..none });
    assert_eq!(one(d(), Pad { squeeze: 1.0, ..d() }), PadFrame { main_grip: true, ..none });
    assert_eq!(one(Pad { squeeze: 1.0, ..d() }, d()), PadFrame { run_hold: Some(true), ..none });
    assert_eq!(one(d(), Pad { secondary: true, ..d() }), PadFrame { activate: true, ..none });
    assert_eq!(one(Pad { primary: true, ..d() }, d()), PadFrame { stance: true, ..none });
    assert_eq!(one(Pad { secondary: true, ..d() }, d()), PadFrame { menu: true, ..none });
    assert_eq!(one(Pad { menu: true, ..d() }, d()), PadFrame { menu: true, ..none });
    assert_eq!(one(d(), Pad { primary: true, ..d() }), none, "A is free");
}

#[test]
fn run_is_held() {
    let mut m = InputMap::default();
    let o = Options::default();
    let mut grip = |s: f32| m.step(&pads(Pad { squeeze: s, ..default() }, default()), &o, DT).run_hold;
    assert_eq!([grip(1.0), grip(1.0), grip(0.0), grip(0.0)], [Some(true), None, Some(false), None]);
}

#[test]
fn left_handed_swaps_the_controllers() {
    let o = Options { left_handed: true, ..default() };
    let f = InputMap::default().step(
        &pads(Pad { trigger: 1.0, ..default() }, stick(0.0, 1.0)),
        &o,
        DT,
    );
    assert!(f.main_trigger && !f.off_trigger);
    assert!((f.walk - Vec2::Y).length() < 1e-5);
}

#[test]
fn heading_follows_yaw_at_any_pitch() {
    for yaw in [-3.0f32, -1.2, 0.0, 0.7, 2.5] {
        for pitch in [-FRAC_PI_2, -1.5, -0.4, 0.0, 0.9, 1.5, FRAC_PI_2] {
            let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
            let d = wrap_angle(heading(q) - yaw).abs();
            assert!(d < 1e-3, "yaw {yaw} pitch {pitch}: {}", heading(q));
        }
    }
}

const EYE: f32 = 1.5;

fn rig_at(head: Vec3, head_yaw: f32, player_yaw: f32) -> Rig {
    let mut rig = Rig::default();
    rig.track(head, yaw_quat(head_yaw), player_yaw, DT);
    rig.calibrate();
    rig.written_yaw = player_yaw;
    rig.after_control(player_yaw, 1, EYE, None, false);
    rig
}

#[test]
fn room_lines_up_with_the_player() {
    let rig = rig_at(Vec3::new(0.7, 1.6, -0.4), 1.1, -0.6);
    let pos = Vec3::new(12.0, EYE, -5.0);
    let root = rig.root(pos, EYE);
    close(root.transform_point(rig.head), pos);
    assert!(wrap_angle(heading(rig.head_world_rot()) + 0.6).abs() < 1e-5);
}

#[test]
fn standing_player_gets_the_game_eye_height() {
    for h in [1.3, 1.6, 1.9] {
        let rig = rig_at(Vec3::new(0.0, h, 0.0), 0.0, 0.0);
        let root = rig.root(Vec3::new(0.0, EYE, 0.0), EYE);
        assert!((root.transform_point(rig.head).y - EYE).abs() < 1e-5);
        assert!(root.translation.y.abs() < 1e-6, "real floor is the game floor");
    }
}

#[test]
fn sitting_player_is_raised_not_blown_up() {
    let rig = rig_at(Vec3::new(0.0, 0.9, 0.0), 0.0, 0.0);
    assert_eq!(rig.scale, DEFAULT_SCALE);
    let root = rig.root(Vec3::new(0.0, EYE, 0.0), EYE);
    assert!((root.transform_point(rig.head).y - EYE).abs() < 1e-5);
}

#[test]
fn crawling_shrinks_to_the_crawl_eye() {
    let mut rig = rig_at(Vec3::new(0.4, 1.7, 0.1), 0.0, 0.0);
    for _ in 0..200 {
        rig.ease_stance(EYE - 1.0, DT);
    }
    // Player::pos drops by 1.0 and so does the eye offset.
    let pos = Vec3::new(3.0, EYE - 1.0, 4.0);
    let root = rig.root(pos, EYE - 1.0);
    let head = root.transform_point(rig.head);
    assert!((head - pos).length() < 5e-3, "{head}");
}

#[test]
fn turning_pivots_about_the_head() {
    let mut rig = rig_at(Vec3::new(1.2, 1.7, -0.9), 0.3, 0.0);
    let pos = Vec3::new(5.0, EYE, 5.0);
    let before = heading(rig.head_world_rot());
    rig.turn(-SNAP_ANGLE);
    close(rig.root(pos, EYE).transform_point(rig.head), pos);
    assert!((wrap_angle(heading(rig.head_world_rot()) - before) + SNAP_ANGLE).abs() < 1e-5);
}

#[test]
fn real_steps_become_game_steps() {
    let mut rig = rig_at(Vec3::new(0.0, 1.5, 0.0), 0.0, FRAC_PI_2);
    assert!(rig.pending_step().is_none());
    // Half a metre forwards in the room is -X in the world here.
    let mut pos = Vec3::new(0.0, EYE, 0.0);
    for i in 1..=5 {
        rig.track(Vec3::new(0.0, 1.5, -0.1 * i as f32), Quat::IDENTITY, 0.0, DT);
        let step = rig.pending_step().expect("a step");
        pos += step;
        rig.after_control(rig.written_yaw, 1, EYE, None, false);
        close(rig.root(pos, EYE).transform_point(rig.head), pos);
    }
    close(pos, Vec3::new(-0.5, EYE, 0.0));
}

#[test]
fn leaning_works_while_the_game_ignores_steps() {
    let mut rig = rig_at(Vec3::new(0.0, 1.5, 0.0), 0.0, 0.0);
    let pos = Vec3::new(0.0, EYE, 0.0);
    rig.track(Vec3::new(0.3, 1.5, 0.0), Quat::IDENTITY, 0.0, DT);
    let step = rig.pending_step();
    rig.after_control(0.0, 1, EYE, step, false);
    close(rig.root(pos, EYE).transform_point(rig.head), Vec3::new(0.3, EYE, 0.0));
    // The wall is not asked again until the head moves on.
    assert!(rig.pending_step().is_none());
    rig.after_control(0.0, 1, EYE, None, false);
    rig.track(Vec3::new(0.4, 1.5, 0.0), Quat::IDENTITY, 0.0, DT);
    close(rig.pending_step().expect("asked again"), Vec3::new(0.4, 0.0, 0.0));
}

/// The player really walks a metre into a wall: the room slides, the head stays where the game has
/// the player, and one step back leaves the wall at once.
#[test]
fn the_head_stays_out_of_a_wall() {
    let mut rig = rig_at(Vec3::new(0.0, 1.5, 0.0), 0.0, 0.7);
    let pos = Vec3::new(4.0, EYE, 2.0);
    for i in 1..=10 {
        rig.track(Vec3::new(0.0, 1.5, -0.1 * i as f32), Quat::IDENTITY, 0.0, DT);
        let step = rig.pending_step();
        assert!(step.is_some());
        rig.after_control(rig.written_yaw, 1, EYE, step, true);
        close(rig.root(pos, EYE).transform_point(rig.head), pos);
    }
    rig.track(Vec3::new(0.0, 1.5, -0.9), Quat::IDENTITY, 0.0, DT);
    let back = rig.pending_step().expect("free to step back");
    assert!((back.length() - 0.1 * rig.units_per_metre()).abs() < 1e-4);
}

#[test]
fn half_a_step_is_followed_half_way() {
    let mut rig = rig_at(Vec3::new(0.0, 1.5, 0.0), 0.0, FRAC_PI_2);
    rig.track(Vec3::new(0.2, 1.5, -0.4), Quat::IDENTITY, 0.0, DT);
    // A wall lets the part along x through.
    let step = rig.pending_step().expect("a step");
    let pos = Vec3::new(step.x, EYE, 0.0);
    rig.after_control(rig.written_yaw, 1, EYE, Some(step.with_x(0.0)), false);
    close(rig.root(pos, EYE).transform_point(rig.head), step.with_y(EYE));
}

#[test]
fn recentring_does_not_move_the_player() {
    let mut rig = rig_at(Vec3::new(0.0, 1.5, 0.0), 0.0, 0.0);
    rig.track(Vec3::new(2.0, 1.5, 1.0), Quat::IDENTITY, 0.0, DT);
    assert!(rig.pending_step().is_none());
    let pos = Vec3::new(1.0, EYE, 1.0);
    close(rig.root(pos, EYE).transform_point(rig.head), pos);
}

#[test]
fn entrance_yaw_turns_the_room_not_the_head() {
    let mut rig = rig_at(Vec3::new(0.8, 1.5, 0.5), 0.9, 0.2);
    let head_rot = rig.head_rot;
    // The game puts the player elsewhere, facing 2.0.
    rig.after_control(2.0, 7, EYE + 0.25, None, false);
    assert_eq!(rig.head_rot, head_rot);
    assert!(wrap_angle(heading(rig.head_world_rot()) - 2.0).abs() < 1e-5);
    // Eyes sit higher in areas of a larger scale, at once.
    let pos = Vec3::new(-3.0, EYE + 0.25, 9.0);
    close(rig.root(pos, EYE + 0.25).transform_point(rig.head), pos);
}

#[test]
fn aim_ray_comes_from_the_hand() {
    let root = Transform::from_xyz(10.0, 0.0, 0.0)
        .with_rotation(yaw_quat(FRAC_PI_2))
        .with_scale(Vec3::splat(2.0));
    let (origin, dir) = world_ray(&root, &Transform::from_xyz(0.0, 1.0, -1.0));
    close(origin, Vec3::new(8.0, 2.0, 0.0));
    close(dir, Vec3::NEG_X);
}

#[test]
fn laser_hits_menu_rows() {
    let panel = Transform::from_xyz(0.0, 3.0, -4.0).with_scale(Vec3::splat(2.0));
    let size = panels::BIG_SIZE;
    let hit = |x: f32, y: f32| panel_hit(&panel, size, Vec3::new(x, y, 0.0), Vec3::NEG_Z);
    let (uv, t) = hit(0.0, 3.0).expect("centre");
    assert!((uv - Vec2::splat(0.5)).length() < 1e-5 && (t - 4.0).abs() < 1e-5);
    // Top left corner of the panel.
    let (uv, _) = hit(-size.x + 0.01, 3.0 + size.y - 0.01).expect("corner");
    assert!(uv.x < 0.01 && uv.y < 0.01, "{uv}");
    assert!(hit(size.x + 0.01, 3.0).is_none());
    assert!(panel_hit(&panel, size, Vec3::new(0.0, 3.0, 0.0), Vec3::Z).is_none());
    assert!(panel_hit(&panel, size, Vec3::new(0.0, 3.0, -9.0), Vec3::Z).is_none(), "from behind");

    let row = |y: f32| panels::menu_row(Vec2::new(0.5, y / 640.0));
    assert_eq!(row(60.0), None);
    for i in 0..MENU.len() {
        assert_eq!(row(112.0 + 72.0 * i as f32 + 32.0), Some(i));
    }
    assert_eq!(row(112.0 + 68.0), None, "gap between rows");
    assert_eq!(panels::menu_row(Vec2::new(0.02, 0.5)), None);
}

#[test]
fn long_messages_shrink_to_fit() {
    assert_eq!(panels::message_size("KEY COLLECTED (1/10)"), 56.0);
    let long = "word ".repeat(60);
    assert!(panels::message_size(&long) < 48.0);
}

#[test]
fn what_a_waking_controller_holds_is_no_press() {
    let o = Options::default();
    let held = Pad {
        stick: Vec2::X,
        trigger: 1.0,
        squeeze: 1.0,
        primary: true,
        secondary: true,
        menu: true,
        asleep: false,
    };
    let mut m = InputMap::default();
    let asleep = Pad { asleep: true, ..default() };
    m.step(&pads(asleep, asleep), &o, DT);
    let f = m.step(&pads(Pad { stick: Vec2::ZERO, ..held }, held), &o, DT);
    // Holding the run grip is a state, not a press.
    assert_eq!(f, PadFrame { run_hold: Some(true), ..default() });
    m.step(&pads(default(), default()), &o, DT);
    let f = m.step(&pads(default(), held), &o, DT);
    assert!(f.main_trigger && f.main_grip && f.activate && f.menu && f.turn < 0.0);
    // One controller that is off does not silence the other.
    let mut m = InputMap::default();
    m.step(&pads(asleep, default()), &o, DT);
    assert!(m.step(&pads(asleep, Pad { trigger: 1.0, ..default() }), &o, DT).main_trigger);
}

/// The game with a tracked head and hands, but no renderer.
struct Stage {
    world: World,
    head: Entity,
}

impl Stage {
    /// Playing in area 1, with the first tracked frame done.
    fn new(first: Pads) -> Stage {
        let mut world = World::new();
        let gd = crate::load_game_data();
        let gs = GameState::new(&gd);
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        world.insert_resource(time);
        world.insert_resource(crate::Play::new(&gd));
        world.insert_resource(gd);
        world.insert_resource(gs);
        world.insert_resource(Player { pos: Vec3::new(14.0, 1.5, -125.0), yaw: 1.0, pitch: 0.0 });
        world.insert_resource(XrLive(true));
        world.init_resource::<Vr>();
        world.init_resource::<ControlIntent>();
        world.init_resource::<crate::portals::Look>();
        world.init_resource::<Messages<AppExit>>();
        let root = world.spawn(XrTrackingRoot).id();
        let flags = XrSpaceLocationFlags { position_tracked: true, rotation_tracked: true };
        let mut part = |p: Tracked, at: Vec3| {
            world.spawn((p, Transform::from_translation(at), flags, ChildOf(root))).id()
        };
        let head = part(Tracked::Head, Vec3::new(0.3, 1.7, 0.2));
        part(Tracked::Aim(0), Vec3::new(0.0, 1.3, 0.0));
        part(Tracked::Aim(1), Vec3::new(0.6, 1.3, 0.0));
        let mut stage = Stage { world, head };
        stage.frame(first);
        stage
    }

    fn frame(&mut self, pads: Pads) -> ControlIntent {
        self.world.insert_resource(pads);
        self.world.run_system_once(look_with_both_eyes).unwrap();
        self.world.run_system_once(drive).unwrap();
        self.world.run_system_once(sync_root).unwrap();
        self.world.resource::<ControlIntent>().clone()
    }

    fn vr(&mut self) -> Mut<'_, Vr> {
        self.world.resource_mut::<Vr>()
    }

    /// Turns a hand towards a row of the open menu.
    fn point(&mut self, hand: usize, row: usize) {
        let menu = self.vr().menu.expect("menu open");
        let v = (112.0 + 72.0 * row as f32 + 32.0) / 640.0;
        let at = menu.transform_point(Vec3::new(0.1, (0.5 - v) * panels::BIG_SIZE.y, 0.0));
        let mut q = self.world.query::<(&Tracked, &mut Transform)>();
        for (part, mut t) in q.iter_mut(&mut self.world) {
            if *part == Tracked::Aim(hand) {
                t.look_at(at, Vec3::Y);
            }
        }
    }
}

const PULL: Pad =
    Pad { stick: Vec2::ZERO, trigger: 1.0, squeeze: 0.0, primary: false, secondary: false, menu: false, asleep: false };

#[test]
fn a_trigger_held_while_the_headset_goes_on_does_not_shoot() {
    let mut s = Stage::new(pads(default(), PULL));
    assert!(!s.world.resource::<ControlIntent>().shoot);
    assert!(!s.frame(pads(default(), PULL)).shoot);
    s.frame(default());
    assert!(s.frame(pads(default(), PULL)).shoot);
    // The same after the headset was off for a while.
    s.world.run_system_once(release).unwrap();
    assert!(!s.frame(pads(default(), PULL)).shoot);
}

#[test]
fn run_ends_when_the_grip_opens_in_the_menu() {
    let grip = Pad { squeeze: 1.0, ..default() };
    let mut s = Stage::new(default());
    let intent = s.frame(pads(grip, default()));
    assert_eq!(intent.gait, None, "the game starts running");
    s.frame(pads(Pad { secondary: true, ..grip }, default()));
    assert!(s.vr().menu.is_some());
    s.frame(default());
    s.frame(pads(Pad { secondary: true, ..default() }, default()));
    assert!(s.vr().menu.is_none());
    assert_eq!(s.frame(default()).gait, Some(Gait::Walk));
    assert_eq!(s.frame(default()).gait, None, "asked once");
}

#[test]
fn switching_hands_clicks_only_once() {
    let mut s = Stage::new(default());
    s.frame(pads(Pad { secondary: true, ..default() }, default()));
    let row = MENU.iter().position(|m| *m == MenuItem::Hand).unwrap();
    s.point(0, row);
    s.point(1, row);
    for _ in 0..5 {
        s.frame(pads(default(), PULL));
        assert!(s.vr().opts.left_handed, "the held trigger clicked again");
    }
    s.frame(default());
    s.frame(pads(PULL, default()));
    assert!(!s.vr().opts.left_handed, "a new pull of the new hand clicks");
}

/// Also while the game waits: the menu is open and the main camera rests.
#[test]
fn doorways_follow_the_real_head() {
    let mut s = Stage::new(default());
    s.frame(pads(Pad { secondary: true, ..default() }, default()));
    let before = s.world.resource::<crate::portals::Look>().head.expect("head known");
    let moved = Transform::from_xyz(0.3, 1.2, -0.2).with_rotation(Quat::from_rotation_y(2.0));
    let head = s.head;
    *s.world.get_mut::<Transform>(head).unwrap() = moved;
    s.frame(default());
    let after = s.world.resource::<crate::portals::Look>().head.expect("head known");
    let mut roots = s.world.query_filtered::<&Transform, With<XrTrackingRoot>>();
    let root = *roots.single(&s.world).unwrap();
    close(after.translation, root.transform_point(moved.translation));
    assert!(after.rotation.angle_between(root.rotation * moved.rotation) < 1e-3);
    assert!(before.rotation.angle_between(after.rotation) > 1.9);
    assert!(before.translation.distance(after.translation) > 0.3);

    s.world.insert_resource(XrLive(false));
    s.world.run_system_once(look_with_both_eyes).unwrap();
    assert!(s.world.resource::<crate::portals::Look>().head.is_none(), "desktop again");
}
