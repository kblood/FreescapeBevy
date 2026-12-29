//! The headless game (`rules`) on the real database.

use freescape_data::rules::*;
use freescape_data::Condition;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

fn world() -> &'static World {
    static WORLD: OnceLock<World> = OnceLock::new();
    WORLD.get_or_init(|| {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/CMEDF");
        World::parse(&std::fs::read(path).expect("CMEDF")).expect("world")
    })
}

/// A game with the player at an entrance.
fn at(area: u8, entrance: u8) -> Game {
    let mut game = Game::new(world(), false);
    game.goto(world(), area, entrance);
    game
}

/// The middle of a cell on x and z of the current area, at the height the player is now.
fn stand(game: &mut Game, x: f32, z: f32) {
    let cell = 32.0 / game.player().scale as f32;
    let y = game.position()[1];
    game.place([(x + 0.5) * cell, y, (z + 0.5) * cell]);
}

fn cell_of(game: &Game) -> [i16; 3] {
    game.player().position.map(|p| p >> 6)
}

fn has(game: &Game, event: GameEvent) -> bool {
    game.events().contains(&event)
}

const PENTACLES: [usize; 10] = [12, 13, 14, 15, 16, 22, 23, 24, 25, 26];

#[test]
fn a_new_game() {
    let game = Game::new(world(), false);
    assert_eq!((game.area(world()), game.strength(), game.score()), (1, 16, 0));
    assert_eq!((game.gait(), game.crawling(), game.ending()), (Gait::Run, false, None));
    assert_eq!(game.spirits_position(), 33);
    assert!(!game.bit(32) && Game::new(world(), true).bit(32));
}

/// 73:16 is the open leaf of the last door. While it is invisible the player walks through its
/// place, 73:3 cannot be picked, and the closed leaf 73:15 stops them.
#[test]
fn invisible_objects_of_73_are_not_there() {
    let w = world();
    let mut game = at(73, 1);
    for id in [3, 16, 18] {
        assert!(!game.is_present(w, 73, id), "{id}");
    }
    stand(&mut game, 115.0, 64.0);
    for _ in 0..8 {
        game.step(w, 0.0, StepDir::Forward);
        assert!(!game.events().iter().any(|e| matches!(e, GameEvent::Code { id: 3, .. })));
    }
    assert_eq!(game.area(w), 73);
    assert!(has(&game, GameEvent::Bump));
    assert_eq!(cell_of(&game)[0], 123);
    assert_eq!(game.aim_at(w, 3), None);

    stand(&mut game, 115.0, 66.0);
    for _ in 0..6 {
        game.step(w, 90.0, StepDir::Forward);
    }
    assert!(cell_of(&game)[2] > 73, "through the place of 73:16, at {:?}", cell_of(&game));
}

/// Key 3 from 29:2 opens the last door at its keyhole 73:17, and behind it is the end.
#[test]
fn key_3_opens_73_and_wins() {
    let w = world();
    let mut game = at(73, 1);
    stand(&mut game, 110.0, 60.0);
    assert!(game.activate_object(w, 17));
    assert!(has(&game, GameEvent::Message(18)), "no key: {:?}", game.events());
    assert!(!game.is_present(w, 73, 3));

    game.goto(w, 29, 14);
    game.step(w, 90.0, StepDir::Forward);
    assert!(game.activate_object(w, 2));
    assert!(has(&game, GameEvent::Key(3)) && has(&game, GameEvent::Bit { bit: 3, set: true }));
    assert_eq!((game.keys(), game.bit(3), game.var(31), game.var(32)), (&[3u8][..], true, 1, 0));

    game.goto(w, 73, 1);
    stand(&mut game, 110.0, 60.0);
    assert!(game.activate_object(w, 17));
    assert!(game.is_present(w, 73, 3) && !game.is_present(w, 73, 15), "{:?}", game.events());

    // The door is still open after a visit to another area
    game.goto(w, 65, 10);
    game.goto(w, 73, 1);
    assert!(game.is_present(w, 73, 3) && !game.is_present(w, 73, 15));

    // The open leaf 16 is solid now
    stand(&mut game, 115.0, 66.0);
    for _ in 0..6 {
        game.step(w, 90.0, StepDir::Forward);
    }
    assert!(cell_of(&game)[2] < 72);

    stand(&mut game, 110.0, 60.0);
    for _ in 0..10 {
        game.step(w, 0.0, StepDir::Forward);
        if game.ending().is_some() {
            break;
        }
    }
    assert_eq!((game.area(w), game.ending()), (74, Some(Ending::Won)));
    assert!(has(&game, GameEvent::Goto { area: 74, entrance: 1 }));
    assert_eq!(game.events().last(), Some(&GameEvent::Ended(Ending::Won)));
    assert!(game.step(w, 0.0, StepDir::Forward).is_empty(), "nothing moves after the end");
}

/// The handle 28:10 takes the place of 28:30 when all ten pentacles are there.
#[test]
fn ten_pentacles_show_28_10() {
    let w = world();
    for missing in PENTACLES.map(Some).into_iter().chain([None]) {
        let mut game = Game::new(w, false);
        for bit in PENTACLES {
            game.state.bits[bit] = (Some(bit) != missing) as u8;
        }
        game.goto(w, 28, 1);
        for _ in 0..4 {
            game.step(w, 180.0, StepDir::Forward);
        }
        assert_eq!(game.is_present(w, 28, 10), missing.is_none(), "missing {missing:?}");
        assert_eq!(game.is_present(w, 28, 30), missing.is_some(), "missing {missing:?}");
    }
}

/// The wall 28:20 hides the way out 28:3 until the handle moves it.
#[test]
fn an_object_behind_another_is_not_picked() {
    let w = world();
    let mut game = Game::new(w, false);
    PENTACLES.iter().for_each(|b| game.state.bits[*b] = 1);
    game.goto(w, 28, 1);
    assert!(game.is_present(w, 28, 3) && game.is_present(w, 28, 20));
    assert_eq!(game.aim_at(w, 3), None);
    assert!(!game.shoot_object(w, 3) && game.events().is_empty());
    assert!(game.aim_at(w, 20).is_some());

    assert_eq!(game.reach(w, 10), Some(Reach::TooFar));
    assert!(game.activate_object(w, 10));
    assert!(has(&game, GameEvent::Message(message::OUT_OF_REACH)));
    assert!(game.is_present(w, 28, 20));

    stand(&mut game, 50.0, 64.0);
    assert!(game.activate_object(w, 10));
    assert!(has(&game, GameEvent::Message(26)), "{:?}", game.events());
    assert!(!game.is_present(w, 28, 20) && game.is_present(w, 28, 21));
    assert!(game.aim_at(w, 3).is_some());
}

/// Every place a script or the area itself names can be entered.
#[test]
fn entrances_are_safe() {
    let w = world();
    let mut targets: BTreeSet<(u8, u8)> = BTreeSet::new();
    for area in w.area_ids() {
        let codes = w.object_ids(area).map(|id| w.code(area, id));
        for i in codes.chain(w.conditions(area)).flatten().filter(|i| i.opcode == 18) {
            targets.insert((i.source as u8, i.destination as u8));
        }
    }
    assert!(targets.len() > 200, "{}", targets.len());
    let mut hurt = BTreeMap::new();
    let mut embedded = BTreeMap::new();
    for &(area, entrance) in &targets {
        assert!(w.entrance_ids(area).any(|e| e == entrance), "{area} lacks entrance {entrance}");
        if (area, entrance) == (65, 5) {
            continue; // see `the_moving_wall_of_65`
        }
        let game = at(area, entrance);
        assert_eq!(game.ending().is_some(), area == WIN_AREA, "{area} e{entrance}: {:?}", game.ending());
        assert_eq!(game.area(w), area, "{area} e{entrance}");
        for e in game.events() {
            if let GameEvent::Hurt { strength, by } = e {
                assert_eq!(*by, HurtBy::Fall, "{area} e{entrance}");
                hurt.insert((area, entrance), *strength);
            }
        }
        let inside = game.embedded_in(w);
        if !inside.is_empty() {
            embedded.insert((area, entrance), inside);
        }
    }
    // Falls on arrival. 11, 23 and 24 keep the x of the area before (position byte 255), here the
    // one of the start; 1, 2 and 60 are hops of cut scenes that go on at once; entrance 139 is
    // above the floor in the data.
    let falls = BTreeMap::from([
        ((1, 32), 8),
        ((1, 33), 8),
        ((1, 34), 8),
        ((2, 23), 8),
        ((2, 54), 8),
        ((11, 3), 1),
        ((11, 24), 7),
        ((23, 5), 7),
        ((23, 6), 1),
        ((24, 5), 1),
        ((60, 7), 1),
        ((84, 139), 2),
        ((93, 139), 2),
        ((94, 139), 2),
        ((95, 139), 2),
        ((96, 139), 2),
    ]);
    assert_eq!(hurt, falls);
    // Arrivals inside a box: closed leaves of doors that are opened from the other side, the
    // bounding box of the pyramid 19:38, and the lift and ghost cut scenes of 37, 45 and 53.
    let mut inside = BTreeMap::from([
        ((1, 18), vec![19]),
        ((10, 4), vec![24]),
        ((13, 6), vec![28]),
        ((19, 50), vec![38]),
        ((33, 8), vec![11]),
        ((37, 6), vec![24]),
        ((37, 22), vec![26]),
        ((37, 23), vec![26, 128]),
        ((53, 11), vec![22]),
        ((53, 12), vec![22, 128]),
        ((73, 4), vec![15]),
    ]);
    inside.extend((3..=8).map(|e| ((45, e), vec![9])));
    assert_eq!(embedded, inside);
}

/// The lever 65:24 makes group 25 push the wall 65:19 and 22 aside. Before that entrance 5 is
/// inside the wall, and its door 71:2 stays shut.
#[test]
fn the_moving_wall_of_65() {
    let w = world();
    let mut game = at(65, 5);
    assert_eq!(game.ending(), Some(Ending::Crushed));

    game = at(71, 1);
    let door = w.object(71, 2).unwrap().pos_units;
    stand(&mut game, door[0] as f32 + 4.0, door[2] as f32 + 1.0);
    assert!(game.is_present(w, 65, 24));

    game.goto(w, 65, 1);
    stand(&mut game, 38.0, 112.0);
    assert!(game.activate_object(w, 24));
    assert!(has(&game, GameEvent::StartAnim { area: 65, id: 19 }), "{:?}", game.events());
    game.pass_ticks(w, 60);
    let half = game.origin(w, 65, 19).unwrap();
    assert!(half[0] > 1 && half[0] < 16, "{half:?}");
    assert_eq!(game.origin(w, 65, 22), Some([half[0], 2, 124]));
    game.pass_ticks(w, 400);
    assert_eq!(game.origin(w, 65, 19), Some([14, 2, 120]));
    assert!(game.object_state(w, 65, 19).unwrap().destroyed && game.is_present(w, 65, 42));
    assert!(!game.is_present(w, 65, 24));

    game.goto(w, 71, 1);
    game.goto(w, 65, 5);
    assert_eq!((game.ending(), game.embedded_in(w)), (None, vec![]));
}

/// The spirits win 31 rises after the first one, one every two minutes.
#[test]
fn time_runs_out() {
    let w = world();
    let mut game = Game::new(w, false);
    let last = 31 * 120 * TICKS_PER_SECOND;
    game.pass_ticks(w, last - 1);
    assert_eq!((game.ending(), game.spirits_position()), (None, 63));
    game.pass_ticks(w, 1);
    assert_eq!((game.ending(), game.ticks()), (Some(Ending::Timeout), last));

    // Killed spirits set the marker back
    let mut game = Game::new(w, false);
    game.state.vars[28] = 13;
    game.pass_ticks(w, last);
    assert_eq!((game.ending(), game.spirits_position()), (None, 32));
}

/// The ghost of area 28 takes a strength every two seconds, wherever the player stands.
#[test]
fn a_ghost_takes_strength() {
    let w = world();
    let mut game = at(28, 1);
    assert!(game.ghost_in_area(w));
    game.pass_ticks(w, 99);
    assert_eq!(game.strength(), 16);
    game.pass_ticks(w, 1);
    assert_eq!(game.strength(), 15);
    // 14 more seconds: 7 for the ghost
    game.pass_ticks(w, 700);
    assert!(game.strength() <= 9, "{}", game.strength());
    game.pass_ticks(w, 10_000);
    assert_eq!(game.ending(), Some(Ending::NoStrength));
}

/// Crawling lowers the eyes by one body cell; a weak player cannot stand up.
#[test]
fn posture() {
    let w = world();
    let mut game = at(73, 1);
    let eyes = game.position();
    game.set_gait(w, Gait::Crawl);
    assert!(game.crawling() && game.position()[1] == eyes[1] - 32.0 && game.var(30) == 128);
    game.state.shield = 3;
    game.set_gait(w, Gait::Walk);
    assert!(game.crawling() && has(&game, GameEvent::Message(message::TOO_WEAK)));
    game.state.shield = 4;
    game.set_gait(w, Gait::Walk);
    assert_eq!((game.position(), game.gait(), game.var(30)), (eyes, Gait::Walk, 0));
}

/// A rock runs the SHOT code when it arrives, and in the area it was thrown in only.
#[test]
fn a_shot_arrives_later() {
    let w = world();
    let throw = || {
        let mut game = at(73, 1);
        let [yaw, pitch] = game.aim_at(w, 2).unwrap_or([180.0, 0.0]);
        game.state.bits[30] = 1; // rock travel
        game.look(yaw, pitch);
        game.shoot(w, [0.0; 2]);
        game
    };
    let mut game = throw();
    game.pass_ticks(w, SHOT_TICKS - 1);
    assert_eq!(game.area(w), 73);
    game.pass_ticks(w, 1);
    assert_eq!(game.area(w), 65, "{:?}", game.events());

    let mut game = throw();
    game.goto(w, 29, 14);
    game.pass_ticks(w, 50);
    assert_eq!(game.area(w), 29);
}

/// Smooth movement covers a step in the same places and runs the same door.
#[test]
fn smooth_walk_through_a_door() {
    let w = world();
    let mut game = at(73, 1);
    for _ in 0..400 {
        game.smooth_move(w, [-1.0, 0.0], 1.0 / 60.0);
        if game.area(w) != 73 {
            break;
        }
    }
    assert_eq!(game.area(w), 65);
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % n
    }
}

/// Random play from every area. Nothing panics, and code only runs for objects that are there.
#[test]
fn random_play() {
    let w = world();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut visited = BTreeSet::new();
    let mut endings = BTreeMap::new();
    let mut actions = 0u32;
    for area in w.area_ids() {
        let entrances: Vec<u8> = w.entrance_ids(area).filter(|e| *e < 134).collect();
        for entrance in entrances {
            let mut game = Game::new(w, rng.below(2) == 0);
            game.goto(w, area, entrance);
            for _ in 0..150 {
                if let Some(end) = game.ending() {
                    *endings.entry(format!("{end:?}")).or_insert(0) += 1;
                    break;
                }
                let before = game.clone();
                let here = game.area(w);
                visited.insert(here);
                let ids: Vec<u8> = w.object_ids(here).collect();
                let action = rng.below(16);
                let heading = rng.below(36) as f32 * 10.0;
                match action {
                    0..=7 => drop(game.step(w, heading, [StepDir::Forward, StepDir::Back, StepDir::Left,
                        StepDir::Right][rng.below(4) as usize])),
                    8 => drop(game.set_gait(w, [Gait::Crawl, Gait::Walk, Gait::Run][rng.below(3) as usize])),
                    9 | 10 if !ids.is_empty() => {
                        let id = ids[rng.below(ids.len() as u64) as usize];
                        let done =
                            if action == 9 { game.activate_object(w, id) } else { game.shoot_object(w, id) };
                        assert!(!done || before.is_present(w, here, id), "{here}:{id}");
                    }
                    11 => {
                        game.look(heading, rng.below(120) as f32 - 60.0);
                        game.activate(w, [0.0; 2]);
                    }
                    12 => {
                        let (z, x) = heading.to_radians().sin_cos();
                        for _ in 0..10 {
                            game.smooth_move(w, [x, z], 0.03);
                        }
                    }
                    _ => drop(game.pass_ticks(w, rng.below(200) as u32)),
                }
                actions += 1;
                if action <= 7 {
                    let first = game.events().iter().find(|e| matches!(e, GameEvent::Code { .. }));
                    let settled = game.events().iter().any(|e| {
                        matches!(e, GameEvent::Hurt { by: HurtBy::Object, .. })
                    });
                    if let Some(GameEvent::Code { area, id, trigger }) = first {
                        assert!(*trigger == Condition::Collided);
                        assert!(settled || before.is_present(w, *area, *id), "{area}:{id}");
                    }
                }
                assert!((0..=24).contains(&game.strength()) || game.ending().is_some());
            }
        }
    }
    println!("{actions} actions, {} areas, endings {endings:?}", visited.len());
    assert!(visited.len() > 95 && actions > 20_000);
}

/// Steps and clones a second; `cargo test --release -- --ignored --nocapture speed`.
#[test]
#[ignore]
fn speed() {
    const BATCH: usize = 1000;
    // The best batch is the least disturbed by other work on the machine
    let best = |run: &mut dyn FnMut()| {
        let batches = (0..100).map(|_| {
            let time = std::time::Instant::now();
            run();
            time.elapsed().as_secs_f64()
        });
        BATCH as f64 / batches.fold(f64::MAX, f64::min)
    };
    let w = world();
    for area in [1, 28, 73, 45, 62] {
        let start = at(area, w.entrance_ids(area).next().unwrap());
        let mut rng = Rng(7);
        let mut game = start.clone();
        let steps = best(&mut || {
            for _ in 0..BATCH {
                if game.ending().is_some() || game.area(w) != area {
                    game = start.clone();
                }
                game.step(w, rng.below(36) as f32 * 10.0, StepDir::Forward);
            }
        });
        let clones = best(&mut || {
            for _ in 0..BATCH {
                std::hint::black_box(std::hint::black_box(&start).clone());
            }
        });
        let keys = best(&mut || {
            for _ in 0..BATCH {
                std::hint::black_box(std::hint::black_box(&start).state_key());
            }
        });
        let all = best(&mut || {
            for _ in 0..BATCH {
                let mut game = std::hint::black_box(&start).clone();
                game.step(w, rng.below(36) as f32 * 10.0, StepDir::Forward);
                std::hint::black_box(game.state_key());
            }
        });
        println!("area {area}: {steps:.0} steps/s, {clones:.0} clones/s, {keys:.0} keys/s, {all:.0} clone+step+key/s");
    }
}
