//! The engine plays by the rules of [`freescape_data::rules`]. What the rules themselves do is
//! tested there; here it is that the engine asks them, and adds and leaves out nothing.

use super::*;
use freescape_data::rules::{self, Game, SHOT_TICKS, TICKS_PER_SECOND};

/// The game as the app holds it, without the app.
struct Table {
    gd: GameData,
    play: Play,
    gs: GameState,
    player: Player,
    sfx: Sfx,
}

const FPS: f32 = 60.0;

impl Table {
    fn new() -> Table {
        let gd = load_game_data();
        let mut t = Table {
            play: Play::new(&gd),
            gs: GameState::new(&gd),
            gd,
            player: Player { pos: Vec3::ZERO, yaw: 0.0, pitch: 0.0 },
            sfx: Sfx(None),
        };
        t.follow();
        t
    }

    fn at(area: u8, entrance: u8) -> Table {
        let mut t = Table::new();
        t.play.put(area, entrance, None);
        t.follow();
        t
    }

    fn follow(&mut self) {
        follow(&mut self.play, &self.gd, &mut self.gs, &mut self.player, &mut self.sfx, true);
    }

    /// One frame, looking where the player looks.
    fn frame(&mut self, mut input: PlayerInput, seconds: f32) -> PlayerInput {
        input.view = Some([self.player.yaw, self.player.pitch]);
        let Table { play, gd, gs, player, sfx } = self;
        play_frame(play, gd, gs, player, sfx, &mut input, seconds);
        input
    }

    fn walk(&mut self, x: f32, y: f32, seconds: f32) {
        for _ in 0..(seconds * FPS).round() as i32 {
            self.frame(PlayerInput { walk: Vec2::new(x, y), ..default() }, 1.0 / FPS);
        }
    }

    fn wait(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.frame(default(), 1.0 / TICKS_PER_SECOND as f32);
        }
    }

    /// Eyes over a cell of the area, looking along a heading of the rules.
    fn stand(&mut self, x: f32, z: f32, heading: f32) {
        let scale = self.play.game.player().scale as f32;
        let y = self.play.game.position()[1];
        self.play.game.place([(x + 0.5) * 32.0 / scale, y, (z + 0.5) * 32.0 / scale]);
        self.play.game.look(heading, 0.0);
        self.follow();
    }

    fn look_at(&mut self, object: u8) {
        let [yaw, pitch] = self.play.game.aim_at(&self.play.world, object).expect("in sight");
        self.play.game.look(yaw, pitch);
        self.follow();
    }

    fn act(&mut self, input: PlayerInput) {
        self.frame(input, 0.0);
    }

    fn use_it(&mut self) {
        self.act(PlayerInput { activate: true, ..default() });
    }

    fn shown(&self, area: u8, id: u8) -> bool {
        self.gs.obj_states.get(&(area, id)).is_none_or(|s| !s.invisible && !s.destroyed)
    }

    /// Where the shut leaf of the last door faces the room, in mesh units.
    fn last_door(&self) -> f32 {
        let leaf = self.gs.areas[&73].render_objects.iter().find(|o| o.id == 15).unwrap();
        leaf.pos_units[0] as f32 / self.play.game.player().scale as f32
    }

    /// With the key of room 29 at the last door, which is unlocked with it.
    fn unlock_the_last_door(&mut self) {
        self.play.put(29, 14, None);
        let heading = self.play.game.view_angles()[0];
        for _ in 0..40 {
            if self.play.game.reach(&self.play.world, 2) == Some(rules::Reach::Ok)
                && self.play.game.aim_at(&self.play.world, 2).is_some()
            {
                break;
            }
            self.play.game.step(&self.play.world, heading, rules::StepDir::Forward);
        }
        self.look_at(2);
        self.use_it();
        assert_eq!(self.gs.keys, 1, "the key of room 29");
        self.play.put(73, 1, None);
        self.stand(110.0, 60.0, 0.0);
        self.look_at(17);
        self.use_it();
    }
}

#[test]
fn a_new_game_begins_where_the_original_does() {
    let t = Table::new();
    assert_eq!(t.gs.current_area, t.gd.db.start_area);
    assert_eq!((t.gs.keys, t.gs.score, t.gs.spirits, t.gs.ending), (0, 0, 0, None));
    assert_eq!(t.gs.strength, (16, 24));
    assert!(t.play.game.embedded_in(&t.play.world).is_empty());
    assert!((t.player.pos - play::to_mesh(t.play.game.position())).length() < 1e-4);
}

#[test]
fn walking_through_an_open_door_changes_the_area() {
    let mut t = Table::at(73, 1);
    let yaw = play::to_view([180.0, 0.0])[0];
    t.player.yaw = yaw;
    t.walk(0.0, 1.0, 8.0);
    assert_eq!(t.gs.current_area, 65);
    // The new room sees the player at its entrance, with its own objects
    assert_eq!(t.play.game.area(&t.play.world), 65);
}

#[test]
fn a_closed_door_stays_closed() {
    let mut t = Table::at(73, 1);
    assert!(!t.shown(73, 3) && t.shown(73, 15), "the last door is shut at the start");
    t.stand(115.0, 64.0, 0.0);
    t.walk(0.0, 1.0, 8.0);
    assert_eq!((t.gs.current_area, t.gs.ending), (73, None));
    let gap = t.last_door() - t.player.pos.x;
    assert!((0.0..2.0).contains(&gap), "stopped {gap} units from the door");
}

#[test]
fn what_was_opened_is_still_open_after_a_visit_elsewhere() {
    let mut t = Table::new();
    t.unlock_the_last_door();
    assert!(t.shown(73, 3) && !t.shown(73, 15), "opened by the key");
    t.play.put(65, 10, None);
    t.follow();
    assert_eq!(t.gs.current_area, 65);
    t.play.put(73, 1, None);
    t.follow();
    assert!(t.shown(73, 3) && !t.shown(73, 15), "still open");
    // Going through is how the game is won
    t.stand(110.0, 64.0, 0.0);
    t.walk(0.0, 1.0, 8.0);
    assert_eq!((t.gs.current_area, t.gs.ending), (rules::WIN_AREA, Some(Ending::Won)));
    assert!(!t.gs.messages.text().is_empty(), "and the end is told");
}

#[test]
fn bit_31_alone_wins_nothing() {
    let mut t = Table::new();
    t.play.game.state.bits[31] = 1;
    t.wait(200);
    assert_eq!(t.gs.ending, None);
    t.play.put(rules::WIN_AREA, 1, None);
    t.follow();
    assert_eq!(t.gs.ending, Some(Ending::Won));
}

/// A rock at the far wall's switch in room 73 takes seven ticks to arrive.
#[test]
fn a_shot_lands_after_seven_ticks() {
    let mut t = Table::at(73, 1);
    t.look_at(2);
    // The object leads to area 65 when it is hit while bit 30 is set
    t.play.game.state.bits[30] = 1;
    let input = t.frame(PlayerInput { shoot: true, ..default() }, 0.0);
    assert!(input.shoot, "thrown");
    t.wait(SHOT_TICKS - 1);
    assert_eq!(t.gs.current_area, 73);
    let input = t.frame(PlayerInput { shoot: true, ..default() }, 0.0);
    assert!(!input.shoot, "one rock at a time");
    t.wait(1);
    assert_eq!(t.gs.current_area, 65);
    assert_eq!(SHOT_TICKS, 7);
}

#[test]
fn the_spirits_take_the_castle_in_the_end() {
    let mut t = Table::new();
    let minutes = |t: &Table| t.play.game.ticks() as f32 / 3000.0;
    for _ in 0..70 * 60 * 5 {
        t.frame(default(), 0.2);
        if t.gs.ending.is_some() {
            break;
        }
    }
    assert_eq!(t.gs.ending, Some(Ending::Timeout));
    assert!((minutes(&t) - 62.0).abs() < 0.1, "after {} minutes", minutes(&t));
    // Nothing goes on after the end
    let end = t.play.game.state_key();
    t.walk(0.0, 1.0, 1.0);
    t.act(PlayerInput { shoot: true, activate: true, gait: Some(Gait::Crawl), ..default() });
    assert_eq!(t.play.game.state_key(), end);
}

/// A part of a player's session: seconds, walking, gait, use, shoot.
type Part = (f32, [f32; 2], Option<Gait>, bool, bool);

const SESSION: &[Part] = &[
    (0.4, [0.0, 0.0], None, false, true),
    (1.2, [0.0, 1.0], Some(Gait::Walk), false, false),
    (0.6, [1.0, 0.0], None, true, false),
    (0.5, [0.0, 0.0], Some(Gait::Crawl), false, false),
    (0.8, [-0.6, 0.6], None, false, true),
    (0.3, [0.0, -1.0], Some(Gait::Run), false, false),
    (4.0, [0.0, 1.0], None, false, false),
    (1.5, [0.0, 1.0], None, true, true),
    (12.0, [0.0, 0.0], None, false, false),
];

fn play_session(t: &mut Table, fps: f32) {
    for &(seconds, walk, gait, activate, shoot) in SESSION {
        for i in 0..(seconds * fps).round() as i32 {
            let first = i == 0;
            let input = PlayerInput {
                walk: walk.into(),
                gait: gait.filter(|_| first),
                activate: activate && first,
                shoot: shoot && first,
                ..default()
            };
            t.frame(input, 1.0 / fps);
        }
    }
}

const SCENES: [(u8, u8, f32); 4] = [(73, 1, 180.0), (1, 6, 90.0), (13, 12, 0.0), (29, 14, 90.0)];

#[test]
fn the_frame_rate_changes_nothing() {
    for (area, entrance, heading) in SCENES {
        let ends = [30.0, 60.0, 120.0].map(|fps| {
            let mut t = Table::at(area, entrance);
            t.play.game.look(heading, 0.0);
            t.follow();
            play_session(&mut t, fps);
            let g = &t.play.game;
            (t.gs.current_area, t.gs.keys, g.ticks(), g.progress_key(), g.position().map(|c| c.round() as i32))
        });
        assert_eq!(ends[0], ends[1], "30 and 60 fps in area {area}");
        assert_eq!(ends[1], ends[2], "60 and 120 fps in area {area}");
    }
}

/// The same session through the engine and by the rules alone.
#[test]
fn the_engine_adds_nothing_to_the_rules() {
    const TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;
    for (area, entrance, heading) in SCENES {
        let mut t = Table::at(area, entrance);
        let w = rules::World::from_decrypted(&t.gd.dec).unwrap();
        let mut game = Game::new(&w, false);
        game.goto(&w, area, entrance);
        game.look(heading, 0.0);
        t.play.game.look(heading, 0.0);
        t.follow();
        assert_eq!(t.play.game.state_key(), game.state_key());

        play_session(&mut t, TICKS_PER_SECOND as f32);
        let mut walking = false;
        for &(seconds, [x, y], gait, activate, shoot) in SESSION {
            if let Some(gait) = gait {
                game.set_gait(&w, gait);
            }
            if activate {
                game.activate(&w, [0.0; 2]);
            }
            if shoot {
                game.shoot(&w, [0.0; 2]);
            }
            let size = x.hypot(y);
            for _ in 0..(seconds / TICK).round() as i32 {
                if size > 0.0 {
                    let (sin, cos) = game.view_angles()[0].to_radians().sin_cos();
                    let (x, y) = (x / size, y / size);
                    game.smooth_move(&w, [cos * y + sin * x, sin * y - cos * x], TICK * size.min(1.0));
                } else if walking {
                    game.smooth_move(&w, [0.0; 2], TICK);
                }
                walking = size > 0.0;
                game.pass_ticks(&w, 1);
            }
        }
        assert_eq!(t.play.game.ticks(), game.ticks());
        // Looking there and back through the engine's radians leaves a rounding error
        let off: f32 = (0..3).map(|i| (t.play.game.position()[i] - game.position()[i]).abs()).sum();
        assert!(off < 0.5, "area {area}: {off} world units apart");
        assert_eq!(t.gs.current_area, game.area(&w));
        assert_eq!(t.play.game.progress_key(), game.progress_key());
        assert_eq!(t.gs.strength.0, game.strength());
        assert_eq!(t.gs.score, game.score());
    }
}

/// The real keys and the mouse, through the systems of the app.
#[test]
fn the_keyboard_plays_the_same_game() {
    let steps = script::parse("wait 0.1; crawl; wait 0.2; crawl; face 0; walk w 1; turn 90; walk wd 0.5; use; shoot; wait 1");
    let mut app = script::app(steps.expect("inputs"), 60.0);
    let start = app.world().resource::<Player>().pos;
    let mut crawled = false;
    let mut frames = 0;
    while !app.world().resource::<script::Script>().is_done() {
        script::frame(&mut app);
        crawled |= app.world().resource::<GameState>().crawling;
        frames += 1;
        assert!(frames < 1000);
    }
    let gs = app.world().resource::<GameState>();
    assert!(crawled && !gs.crawling, "C crawls and stands up again");
    let player = app.world().resource::<Player>();
    assert!((norm180(player.yaw.to_degrees()) - 90.0).abs() < 0.5, "{}", player.yaw.to_degrees());
    assert!(player.pos.distance(start) > 3.0, "walked");
    let play = app.world().resource::<Play>();
    let seconds = play.game.ticks() as f32 / TICKS_PER_SECOND as f32;
    assert!((seconds - frames as f32 / 60.0).abs() < 0.05, "{seconds} s in {frames} frames");
    assert!(script::parse("fly 3").is_err() && script::parse("walk x 1").is_err());
}

/// The whole game from the title to CAPTIVE, through the systems of the app, by input alone. The
/// rules alone must come to the same end: then the engine has added and left out nothing.
fn the_app_wins(file: &str) {
    use freescape_data::route::Route;
    let path = format!("{}/../freescape-data/tests/{file}", env!("CARGO_MANIFEST_DIR"));
    let route = Route::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut app = script::app(script::steps_of(&route), TICKS_PER_SECOND as f64);
    for _ in 0..200_000 {
        script::frame(&mut app);
        if app.world().resource::<GameState>().ending.is_some() {
            break;
        }
    }
    let (play, gs) = (app.world().resource::<Play>(), app.world().resource::<GameState>());
    assert_eq!((gs.ending, gs.current_area), (Some(Ending::Won), 74), "{file}");
    let alone = route.play(&play.world);
    assert_eq!(play.game.progress_key(), alone.progress_key());
    assert_eq!(play.game.ticks(), alone.ticks());
}

#[test]
fn the_app_wins_as_the_prince() {
    the_app_wins("route_prince.txt");
}

#[test]
fn the_app_wins_by_the_hatch() {
    the_app_wins("route_hatch.txt");
}

/// A headset: the real player's step goes as far as the walls let it.
#[test]
fn a_real_step_stops_at_a_wall() {
    let mut t = Table::at(73, 1);
    t.stand(115.0, 64.0, 0.0);
    // Towards the closed door, 20 cm at a time
    let mut left = None;
    for _ in 0..60 {
        let input = PlayerInput { step: Some(Vec3::X * 0.2), ..default() };
        left = t.frame(input, 1.0 / FPS).step;
    }
    assert!(left.is_some_and(|l| l.x > 0.1), "refused: {left:?}");
    let gap = t.last_door() - t.player.pos.x;
    assert!((0.0..2.0).contains(&gap), "stopped {gap} units from the door");
    let back = t.frame(PlayerInput { step: Some(Vec3::X * -0.2), ..default() }, 1.0 / FPS).step;
    t.wait(1);
    assert_eq!(back, None, "free to step back");
}

#[test]
fn a_hand_aims_at_its_own_target() {
    let mut t = Table::at(73, 1);
    t.look_at(2);
    let forward = Quat::from_euler(EulerRot::YXZ, t.player.yaw, t.player.pitch, 0.0) * Vec3::NEG_Z;
    t.play.game.state.bits[30] = 1;
    // From the side, along the arm: what counts is the hand's line, not a point seen by the eyes
    let hand = t.player.pos + forward.cross(Vec3::Y) * 0.3 - Vec3::Y * 0.2;
    // The head looks away; the hand still hits, and the head is left alone
    t.player.yaw += 2.0;
    let yaw = t.player.yaw;
    t.frame(PlayerInput { shoot: true, hand: Some((hand, forward)), ..default() }, 0.0);
    assert!((t.player.yaw - yaw).abs() < 1e-5);
    t.wait(SHOT_TICKS);
    assert_eq!(t.gs.current_area, 65);
}

/// The laser, a use and a rock agree, also where the hand sees something the eyes do not. A hand
/// put through a wall gets the wall, not what is behind it.
#[test]
fn a_hand_reaches_around_but_not_through() {
    let mut t = Table::new();
    let object = |p| match p {
        rules::Pick::Object(id) => Some(id),
        _ => None,
    };
    // Plaque 28 stands at z -94, wall 12 behind it
    t.play.game.place(play::to_world(Vec3::new(55.0, 7.5, -97.0)));
    let from_eyes = t.play.game.ray(&t.play.world, t.play.game.position(), play::to_world(Vec3::Z)).0;
    assert_ne!(object(from_eyes), Some(28));
    let beside = Vec3::new(68.5, 7.5, -97.0);
    let ray = |t: &Table, from: Vec3, way: Vec3| {
        let (pick, far) = t.play.game.ray(&t.play.world, play::to_world(from), play::to_world(way));
        (object(pick), far)
    };
    let (hit, far) = ray(&t, beside, Vec3::Z);
    assert!(hit == Some(28) && far > 0.0);
    // Through it: whatever way the hand points, it touches what it went into
    let (hit, far) = ray(&t, Vec3::new(55.0, 7.5, -60.0), Vec3::Y);
    assert_eq!((hit, far), (Some(12), 0.0));
    let stop = |to: Vec3| {
        let eyes = t.play.game.position();
        t.play.game.arm_stop(&t.play.world, eyes, play::to_world(to))
    };
    assert_eq!(stop(Vec3::new(55.0, 7.5, -96.5)), None, "short of the wall");
    assert!(stop(Vec3::new(55.0, 7.5, -60.0)).is_some_and(|(id, far)| id == 12 && far > 0.0));
    // The rock goes where the laser goes
    t.play.game.state.bits[17] = 1;
    t.act(PlayerInput { shoot: true, hand: Some((beside, Vec3::Z)), ..default() });
    t.wait(SHOT_TICKS);
    assert!(t.play.in_cut() || t.gs.current_area != 1, "28 was hit");
}

/// Real steps almost along the wall behind the throne do not lead through it, whatever their length.
#[test]
fn real_steps_do_not_slip_through_a_wall() {
    let mut turn = 7u32;
    let mut next = |n: u32| {
        turn = turn.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (turn >> 16) % n
    };
    let mut nearest = 0.0f32;
    for round in 0..300 {
        let mut t = Table::at(73, 1);
        let gait = [Gait::Crawl, Gait::Walk, Gait::Run][round % 3];
        t.play.advance(&mut PlayerInput { gait: Some(gait), ..default() }, 0.0);
        let y = t.play.game.position()[1];
        t.play.game.place([170.0, y, 100.0]);
        for _ in 0..16 {
            let along = if next(2) == 0 { 90.0 } else { -90.0 };
            let yaw = if next(3) == 0 { next(181) as f32 - 90.0 } else { along + next(121) as f32 / 10.0 - 6.0 };
            let (z, x) = yaw.to_radians().sin_cos();
            let long = 0.02 + next(100) as f32 / 100.0;
            for _ in 0..1 + next(6) {
                t.play.advance(&mut PlayerInput { step: Some(Vec3::new(x, 0.0, -z) * long), ..default() }, 0.0);
            }
            assert!(t.play.game.position()[1] > -64.0, "fell out of the room at {:?}", t.play.game.position());
            if t.play.game.area(&t.play.world) != 73 || t.play.game.ending().is_some() {
                break;
            }
            nearest = nearest.max(t.play.game.position()[0] / 2.0);
        }
    }
    assert!((95.0..96.1).contains(&nearest), "past the wall at 96: {nearest}");
}

#[test]
fn restarting_forgets_everything() {
    let mut t = Table::new();
    let fresh = t.play.game.state_key();
    t.unlock_the_last_door();
    t.gs.areas.get_mut(&62).unwrap().color_remaps.push((1, 2));
    let Table { play, gd, gs, player, sfx } = &mut t;
    restart_game(play, gd, gs, player, sfx, false);
    assert_eq!(t.play.game.state_key(), fresh);
    assert_eq!((t.gs.current_area, t.gs.keys), (t.gd.db.start_area, 0));
    assert!(!t.shown(73, 3) && t.shown(73, 15));
    assert!(t.gs.areas[&62].color_remaps.is_empty());
}

#[test]
fn the_hero_is_chosen_as_in_the_original() {
    let hero = |key: Option<KeyCode>, click, hand| {
        let mut keys = ButtonInput::default();
        key.into_iter().for_each(|k| keys.press(k));
        control::chosen_hero(&keys, click, &control::ControlIntent { hero: hand, ..default() })
    };
    assert_eq!(hero(None, None, None), None);
    assert_eq!(hero(Some(KeyCode::KeyW), None, None), None);
    assert_eq!(hero(Some(KeyCode::Digit1), None, None), Some(false));
    assert_eq!(hero(Some(KeyCode::Numpad2), None, None), Some(true));
    assert_eq!((hero(None, Some(0.2), None), hero(None, Some(0.8), None)), (Some(false), Some(true)));
    assert_eq!(hero(None, None, Some(true)), Some(true));

    let mut t = Table::new();
    assert!(!t.play.game.is_princess());
    let Table { play, gd, gs, player, sfx } = &mut t;
    restart_game(play, gd, gs, player, sfx, true);
    assert!(t.play.game.is_princess());
}

#[test]
fn messages_of_the_rules_are_all_shown() {
    let mut t = Table::new();
    // Trying to reach something far away gives a hint; a real message replaces it at once
    t.act(PlayerInput { activate: true, ..default() });
    let hint = resolve_message(&t.gd.strings, &t.gd.riddles, rules::message::OUT_OF_REACH);
    t.gs.messages.clear();
    let events = [
        GameEvent::Message(rules::message::OUT_OF_REACH),
        GameEvent::ClearMessages,
        GameEvent::Riddle(0),
        GameEvent::Message(rules::message::NO_EFFECT),
        GameEvent::Message(14),
    ];
    report(&t.gd, &mut t.gs, &mut t.sfx, &events, 0);
    let riddle = resolve_message(&t.gd.strings, &t.gd.riddles, 129);
    assert_eq!(t.gs.messages.text(), riddle.trim());
    let mut seen = vec![t.gs.messages.text().to_string()];
    for _ in 0..60 * 60 {
        t.gs.messages.tick(1.0 / 60.0);
        if seen.last().unwrap() != t.gs.messages.text() {
            seen.push(t.gs.messages.text().to_string());
        }
    }
    assert!(!seen.contains(&hint.trim().to_string()));
    assert_eq!(seen.len(), 3, "riddle, gait, nothing: {seen:?}");
}

/// The view through an entrance is the one the rules turn the player to.
#[test]
fn entrances_turn_the_picture_as_the_rules_do() {
    let t = Table::new();
    let w = &t.play.world;
    let mut n = 0;
    for area in w.area_ids().filter(|a| *a != 255) {
        for entrance in w.entrance_ids(area) {
            let mut game = Game::new(w, false);
            game.look(123.0, 0.0);
            game.goto(w, area, entrance);
            if game.area(w) != area {
                continue;
            }
            let now = play::to_view([123.0, 0.0])[0].to_degrees();
            let want = play::to_view(game.view_angles())[0].to_degrees();
            let got = entrance_yaw(&t.gd, &t.gs.areas[&area], entrance, now);
            assert!(norm180(got - want).abs() < 0.01, "{area}:{entrance}: {got}, rules {want}");
            n += 1;
        }
    }
    assert!(n > 350, "{n} entrances");
}

/// The feet are on the floor of the entrance, whether the player stands or crawls.
#[test]
fn eyes_are_above_the_feet() {
    let mut t = Table::at(73, 1);
    let feet = t.player.pos.y - eye_offset(&t.gd, &t.gs);
    t.act(PlayerInput { gait: Some(Gait::Crawl), ..default() });
    assert!(t.gs.crawling);
    assert!((t.player.pos.y - eye_offset(&t.gd, &t.gs) - feet).abs() < 0.02);
}

/// The plaque by the gate (area 1, object 28) opens it. With bit 17 set it shows the castle from
/// above first, and the player ends up inside.
#[test]
fn the_plaque_opens_the_gate_or_flies_over_the_castle() {
    for bridge in [false, true] {
        let mut t = Table::new();
        let place = [68.5 * 32.0, 7.5 * 32.0, 110.0 * 32.0];
        t.play.game.place(place);
        t.play.game.state.bits[17] = bridge as u8;
        t.look_at(28);
        t.act(PlayerInput { shoot: true, ..default() });
        let mut rooms = Vec::new();
        for _ in 0..200 {
            t.wait(1);
            if rooms.last() != Some(&(t.gs.current_area, t.play.in_cut())) {
                rooms.push((t.gs.current_area, t.play.in_cut()));
            }
        }
        if bridge {
            assert_eq!(rooms, [(1, false), (1, true), (2, true), (2, false)]);
        } else {
            assert_eq!(rooms, [(1, false)]);
            assert!(!t.shown(1, 19) && t.shown(1, 16), "gate open, bridge down");
        }
    }
}

#[test]
fn a_missing_headless_mode_never_opens_the_window() {
    let find = |args: &[&str]| unknown_headless_mode(args.iter().map(|a| a.to_string()));
    assert_eq!(find(&["--smoke-reach"]).as_deref(), Some("--smoke-reach"));
    assert_eq!(find(&["--xr", "--render-vr", "0"]).as_deref(), Some("--render-vr"));
    assert_eq!(find(&["--bot-complete"]).as_deref(), Some("--bot-complete"));
    assert_eq!(find(&["--xr", "28"]), None);
}

#[test]
fn spots_round_trip() {
    let path = std::env::temp_dir().join(format!("freescape_spots_{}.txt", std::process::id()));
    let spots =
        vec![Spot { name: "gate".into(), area: 1, x: 64.0, y: 1.75, z: -94.0, yaw_deg: 180.0 }];
    save_spots_to(&path, &spots);
    let back = load_spots_from(&path);
    let _ = std::fs::remove_file(&path);
    assert_eq!(back, spots);
}

/// The second stage of the drawbridge has a slab and frame bars of two points each. They must have
/// a mesh although the file hides them: whether they are shown is up to the game.
#[test]
fn revealed_drawbridge_parts_render() {
    let gd = load_game_data();
    let gs = GameState::new(&gd);
    for id in [16u8, 21, 22] {
        let o = gs.areas[&1].objects.iter().find(|o| o.id == id).unwrap();
        let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
        geom::build_area(&mut groups, o, area_scale(&gd, 1), &gd.db.color_map, [0.0; 3], None, &[]);
        assert!(groups.iter().any(|g| !g.is_empty()), "object {id}");
    }
}

/// The laser and the tracers stop at flat plates. Area 1:
/// arch 2 and plaque 28 at z -94, wall 12 behind them with key-colour faces. They end at what the
/// rules would hit, not at an answer of the engine's own.
#[test]
fn rays_stop_at_flat_objects() {
    let mut t = Table::new();
    let mut hit = |x: f32, y: f32, z: f32, dir: Vec3| {
        let from = Vec3::new(x, y, z);
        t.play.game.place(play::to_world(from));
        let g = &t.play.game;
        let (pick, d) = g.ray(&t.play.world, play::to_world(from), play::to_world(dir));
        let shown = aim_distance(&t.play, from, dir).unwrap_or(f32::INFINITY);
        assert!(shown == d / 32.0 || (shown - d / 32.0).abs() < 1e-3, "{shown} {d}");
        match pick {
            rules::Pick::Object(id) if d < 24.0 * 32.0 => Some(id),
            _ => None,
        }
    };
    assert_eq!(hit(64.0, 10.0, -110.0, Vec3::Z), Some(2));
    assert_eq!(hit(68.5, 7.5, -110.0, Vec3::Z), Some(28));
    // The original picks by bounding boxes, so the hole of the wall is no hole for a rock
    assert_eq!(hit(64.0, 10.0, -80.0, Vec3::NEG_Z), Some(12));
    assert_eq!(hit(55.0, 10.0, -110.0, Vec3::Z), Some(12));
}

#[test]
fn riddle_messages_join_multiline() {
    let line = |text: &str| freescape_data::RiddleLine { dx: 0, dy: 0, text: text.into() };
    let riddles =
        vec![freescape_data::Riddle { origin: (0, 0), lines: vec![line("FIRST"), line("SECOND")] }];
    let strings: Vec<String> = vec!["MSG".into()];
    assert_eq!(resolve_message(&strings, &riddles, 129), "FIRST\nSECOND");
    assert_eq!(resolve_message(&strings, &riddles, 0), "MSG");
}

#[test]
fn status_line_formats_cm_strings() {
    let gd = load_game_data();
    assert_eq!(status_line(&gd.strings, 0, 0, 16, 0), "0 KEYS COLLECTED | 0000000 | STRONG | 0 DESTROYED");
    assert!(status_line(&gd.strings, 3, 12345, -5, 7).starts_with("3 KEYS COLLECTED | 0012345 |"));
    assert!(status_line(&gd.strings, 3, 12345, 99, 7).contains("HERCULEAN"));
    // Without strings there is still a line
    assert_eq!(status_line(&[], 2, 500, 16, 1), "2 KEYS COLLECTED | 0000500 | ? | 1 DESTROYED");
}

/// A whole game from the start to the way out of area 74, played with a player's inputs. The
/// inputs were found with the rules alone; here every one of them goes through the engine.
#[test]
fn a_whole_game_is_won_through_the_engine() {
    use freescape_data::route::{Input, Route};
    const TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;
    for file in ["route_prince.txt", "route_hatch.txt"] {
        let path = format!("{}/../freescape-data/tests/{file}", env!("CARGO_MANIFEST_DIR"));
        let route = Route::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut t = Table::new();
        let mut flights = 0;
        // The same inputs given to the rules directly
        let w = rules::World::from_decrypted(&t.gd.dec).unwrap();
        let mut alone = Game::new(&w, false);
        for (n, input) in route.stages.iter().flat_map(|s| &s.1).enumerate() {
            assert_eq!(t.gs.ending, None, "{file}: over before input {n}");
            match *input {
                Input::Gait(gait) => t.act(PlayerInput { gait: Some(gait), ..default() }),
                Input::Look { yaw, pitch } => {
                    [t.player.yaw, t.player.pitch] =
                        play::to_view([yaw as f32 / 100.0, pitch as f32 / 100.0]);
                    t.act(default());
                }
                Input::Activate => t.use_it(),
                Input::Shoot => {
                    let thrown = t.frame(PlayerInput { shoot: true, ..default() }, 0.0).shoot;
                    assert!(thrown, "{file}: input {n}");
                    t.wait(SHOT_TICKS);
                }
                Input::Wait { ticks } => t.wait(ticks as u32),
                Input::Move { x, z, frames } => {
                    let area = t.play.game.area(&t.play.world);
                    for _ in 0..frames {
                        let (sin, cos) = t.play.game.view_angles()[0].to_radians().sin_cos();
                        let (x, z) = (x as f32 / 1000.0, z as f32 / 1000.0);
                        let walk = Vec2::new(x * sin - z * cos, x * cos + z * sin).normalize_or_zero();
                        t.frame(PlayerInput { walk, ..default() }, TICK);
                        if t.play.game.area(&t.play.world) != area || t.gs.ending.is_some() {
                            break;
                        }
                    }
                    t.play.let_go();
                    t.follow();
                }
            }
            flights += t.play.in_cut() as i32;
            // A flight stops the clock, so no part of a wait is lost in it
            input.apply(&w, &mut alone, true, &mut Vec::new());
            while t.play.in_cut() || (t.play.game.ticks() < alone.ticks() && t.gs.ending.is_none()) {
                t.wait(1);
            }
            assert_eq!(t.play.game.ticks(), alone.ticks(), "{file}: input {n} {input:?}");
            assert_eq!(t.play.game.state_key(), alone.state_key(), "{file}: input {n} {input:?}");
        }
        println!("{file}: {:?} area {} {} ticks, {flights} flights, spirits {}, keys {}, strength {:?}",
            t.gs.ending, t.gs.current_area, t.play.game.ticks(), t.gs.spirits, t.gs.keys, t.gs.strength);
        assert_eq!((t.gs.current_area, t.gs.ending), (rules::WIN_AREA, Some(Ending::Won)), "{file}");
    }
}

/// Falling off the wall of area 20 costs what castle.cpp:866 says for the height fallen.
#[test]
fn a_fall_hurts_by_its_height() {
    let mut t = Table::at(20, 23);
    t.play.game.look(0.0, 0.0);
    t.follow();
    let (top, before) = (t.play.game.position()[1], t.gs.strength.0);
    t.walk(0.0, 1.0, 1.0);
    let scale = t.play.world.scale(20).unwrap();
    let cells = ((top - t.play.game.position()[1]) * scale as f32 / 32.0).round() as i32;
    // Two mesh units are free (movement.cpp:857)
    let cost = ((cells - 2 * scale) * 2 / scale + 1).min(8);
    assert!(cells > 2 * scale && cost < 8, "{cells} cells");
    assert_eq!((t.gs.current_area, t.gs.strength.0), (20, before - cost));
}

/// Under the low passage of area 57 only a crawling player gets, and cannot stand up there.
#[test]
fn crawling_goes_under_what_stops_a_walk() {
    let far = |crawl: bool| {
        let mut t = Table::at(57, 1);
        t.play.game.look(0.0, 0.0);
        t.follow();
        t.act(PlayerInput { gait: Some(if crawl { Gait::Crawl } else { Gait::Run }), ..default() });
        t.walk(0.0, 1.0, 12.0);
        t
    };
    let up = far(false);
    let mut low = far(true);
    assert_eq!((up.gs.current_area, low.gs.current_area), (57, 57));
    assert!(low.player.pos.x > up.player.pos.x + 1.0, "{} and {}", low.player.pos.x, up.player.pos.x);
    low.gs.messages.clear();
    low.act(PlayerInput { gait: Some(Gait::Walk), ..default() });
    assert!(low.gs.crawling);
    let no_room = resolve_message(&low.gd.strings, &low.gd.riddles, rules::message::NO_ROOM);
    assert_eq!(low.gs.messages.text(), no_room.trim());
}

/// The ghost of area 28 takes one strength every two seconds (castle.cpp:2184), at any frame rate.
#[test]
fn a_ghost_hurts_every_two_seconds() {
    for fps in [20, 50, 144] {
        let mut t = Table::at(28, 1);
        let mut lost = Vec::new();
        for i in 1..=fps * 5 {
            let before = t.gs.strength.0;
            t.frame(default(), 1.0 / fps as f32);
            if t.gs.strength.0 != before {
                lost.push((before - t.gs.strength.0, (i as f32 / fps as f32 * 10.0).round() / 10.0));
            }
        }
        assert_eq!(lost, [(1, 2.0), (1, 4.0)], "{fps} fps");
    }
}

/// The handle 28:10 is seen from the door but too far to use; from near it the wall moves away.
#[test]
fn what_is_out_of_reach_does_nothing() {
    let mut t = Table::new();
    for bit in [12, 13, 14, 15, 16, 22, 23, 24, 25, 26] {
        t.play.game.state.bits[bit] = 1;
    }
    t.play.put(28, 1, None);
    t.follow();
    t.look_at(10);
    let before = t.play.game.progress_key();
    t.use_it();
    let far = resolve_message(&t.gd.strings, &t.gd.riddles, rules::message::OUT_OF_REACH);
    assert_eq!(t.gs.messages.text(), far.trim());
    assert_eq!(t.play.game.progress_key(), before);
    assert!(t.shown(28, 20) && !t.shown(28, 21));
    t.stand(50.0, 64.0, 0.0);
    t.look_at(10);
    t.use_it();
    assert!(!t.shown(28, 20) && t.shown(28, 21));
}

/// The lever 65:24 pushes the walls 65:19 and 22. They are drawn and hit where they are now, and
/// a player inside of them is crushed.
#[test]
fn a_moving_wall_is_drawn_and_hit_where_it_is() {
    let mut t = Table::at(65, 5);
    assert_eq!(t.gs.ending, Some(Ending::Crushed));
    let Table { play, gd, gs, player, sfx } = &mut t;
    restart_game(play, gd, gs, player, sfx, false);
    t.play.put(65, 1, None);
    t.stand(38.0, 112.0, 0.0);
    t.look_at(24);
    t.use_it();
    t.wait(60);
    let now = t.play.game.origin(&t.play.world, 65, 22).unwrap();
    let still = t.play.world.object(65, 22).unwrap().pos_units;
    assert_ne!(now, still);
    let shift = t.gs.moved[&(65, 22)];
    let scale = t.play.world.scale(65).unwrap() as f32;
    assert!((shift[0] - (now[0] as f32 - still[0] as f32) / scale).abs() < 1e-4, "{shift:?}");
    // A ray through the place it has left hits something behind that
    let size = t.play.world.object(65, 22).unwrap().size_units;
    let at = |origin: [u8; 3]| {
        let c: [f32; 3] = std::array::from_fn(|i| (origin[i] as f32 + size[i] as f32 / 2.0) * 32.0 / scale);
        play::to_mesh(c)
    };
    let from = at(now) + Vec3::new(0.0, 0.0, 6.0);
    t.play.game.place(play::to_world(from));
    let hits = |to: Vec3| {
        let far = aim_distance(&t.play, from, (to - from).normalize());
        far.map(|d| d - (to - from).length())
    };
    let new = hits(at(now));
    assert!(new.is_some_and(|d| d.abs() < 1.0), "{new:?} {now:?} {still:?} {size:?}");
}

/// A rock at the way out of 73 hits the shut leaf in front of it; the way out is not there yet.
#[test]
fn a_hidden_object_is_not_hit() {
    let mut t = Table::at(73, 1);
    t.stand(115.0, 64.0, 0.0);
    t.play.game.state.bits[30] = 1;
    assert_eq!(t.play.game.aim_at(&t.play.world, 3), None);
    assert_ne!(t.play.game.pick(&t.play.world, [0.0; 2]), rules::Pick::Object(3));
    t.act(PlayerInput { shoot: true, ..default() });
    t.wait(SHOT_TICKS + 1);
    assert_eq!((t.gs.current_area, t.gs.ending), (73, None));
}

/// A flight stops the clock, and what the player presses during it is not kept for later.
#[test]
fn a_flight_stops_the_clock_at_any_frame_rate() {
    // At 10 and 30 a frame has ticks left when the rock lands
    let ends = [10, 30, 50, 144].map(|fps| {
        let mut t = Table::new();
        t.play.game.place([68.5 * 32.0, 7.5 * 32.0, 110.0 * 32.0]);
        t.play.game.state.bits[17] = 1;
        t.look_at(28);
        t.act(PlayerInput { shoot: true, ..default() });
        let dt = 1.0 / fps as f32;
        while !t.play.in_cut() {
            t.frame(default(), dt);
        }
        let begun = t.play.game.ticks();
        while t.play.in_cut() {
            let all = PlayerInput { walk: Vec2::Y, activate: true, shoot: true, ..default() };
            assert!(!t.frame(all, dt).shoot);
            assert_eq!(t.play.game.ticks(), begun);
        }
        (begun, t.gs.current_area, t.play.game.state_key())
    });
    assert_eq!(ends[0].0, SHOT_TICKS);
    assert!(ends.iter().all(|e| *e == ends[0]), "{ends:?}");
}

/// Taps on the key: letting go ends the step, and the door at the end of it opens.
#[test]
fn letting_go_ends_the_step() {
    const TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;
    let mut t = Table::at(73, 1);
    t.play.game.look(180.0, 0.0);
    t.follow();
    let w = rules::World::from_decrypted(&t.gd.dec).unwrap();
    let mut alone = t.play.game.clone();
    let mut taps = 0;
    while t.gs.current_area == 73 {
        t.frame(PlayerInput { walk: Vec2::Y, ..default() }, TICK);
        t.wait(1);
        alone.smooth_move(&w, [-1.0, 0.0], TICK);
        alone.pass_ticks(&w, 1);
        alone.smooth_move(&w, [0.0; 2], TICK);
        alone.pass_ticks(&w, 1);
        taps += 1;
        assert_eq!(t.play.game.area(&w), alone.area(&w), "tap {taps}");
        assert!(taps < 200);
    }
    assert_eq!(t.gs.current_area, 65);
}
