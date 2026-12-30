//! The route search on the real database: saved routes won with a player's inputs, what the
//! scripts rule out, and the planner a bot uses.

use freescape_data::route::*;
use freescape_data::rules::*;
use std::collections::{BTreeSet, HashSet};
use std::sync::OnceLock;

/// The clock with no spirits killed runs out here, in seconds.
const TIME: u32 = 3720;
const PENTACLES: [u8; 10] = [12, 13, 14, 15, 16, 22, 23, 24, 25, 26];
const HATCH: Act = (1, 59, Condition2::Activated);

fn world() -> &'static World {
    static WORLD: OnceLock<World> = OnceLock::new();
    WORLD.get_or_init(|| {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/CMEDF");
        World::parse(&std::fs::read(path).expect("CMEDF")).expect("world")
    })
}

fn deed(a: Act) -> Ban {
    Ban::Deed(a.0, a.1, a.2)
}

/// Play a saved route from a new game with nothing but its inputs, and check it all the way.
fn wins(file: &str, princess: bool) -> Game {
    let w = world();
    let path = format!("{}/tests/{file}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    let route = Route::parse(&text).unwrap();
    assert_eq!(route.princess, princess);
    assert_eq!(route.to_text(), text);
    let mut game = Game::new(w, princess);
    let mut least = game.strength();
    let mut last = (0, 0);
    for (goal, inputs) in &route.stages {
        for input in inputs {
            assert_eq!(game.ending(), None, "{file} ended before {goal:?}");
            last = (game.ticks() / 50, game.spirits_position());
            input.apply(w, &mut game, true, &mut Vec::new());
            least = least.min(game.strength());
        }
    }
    assert_eq!(game.ending(), Some(Ending::Won), "{file}");
    assert!(least >= 3, "{file}: strength was down to {least}");
    // The meter of the spirits ends the game at 64
    assert!(last.0 < TIME / 2 && last.1 < 56, "{file}: {last:?}");
    assert_eq!(route.play(w).ticks(), game.ticks());
    println!("{file}: {} s of {TIME}, least strength {least}, meter {}", last.0, last.1);
    game
}

#[test]
fn the_prince_wins_with_inputs_alone() {
    let game = wins("route_prince.txt", false);
    let w = world();
    assert!(PENTACLES.iter().all(|b| game.bit(*b)));
    assert!(game.var(28) >= 26);
    assert!(!game.is_present(w, 73, 9));
}

#[test]
fn the_princess_wins_with_inputs_alone() {
    let game = wins("route_princess.txt", true);
    assert!(PENTACLES.iter().all(|b| game.bit(*b)));
}

/// The box under the start gives every key; the rest of the game is still to be done.
#[test]
fn the_hatch_wins_with_inputs_alone() {
    let game = wins("route_hatch.txt", false);
    assert!((1..=10).all(|b| game.bit(b)));
    assert!(game.var(28) >= 26);
}

/// The cube 53:18 hides the door 53:7 to JUNK ROOM, but the edge of the door beside it can be
/// touched. The prince wins with the cube there to the end.
#[test]
fn the_edge_of_a_hidden_door_wins_too() {
    let w = world();
    let game = wins("route_edge.txt", false);
    assert!(game.is_present(w, 53, 18) && game.bit(23));
    let start = Game::new(w, false);
    let limit = Limit { absent: BTreeSet::new(), ..Limit::new(w, &start, &HashSet::new()) };
    assert!(!limit.enclosed(w, 53, 7));
    // The door to the vault behind its walls is
    assert!(limit.enclosed(w, 28, 3));
}

/// Whether the scripts allow a win without these.
fn allows(princess: bool, bans: &[Ban]) -> bool {
    let bans: HashSet<Ban> = bans.iter().copied().collect();
    Limit::allows_win(world(), &Game::new(world(), princess), &bans)
}

#[test]
fn the_scripts_demand_the_vault_and_every_pentacle() {
    for princess in [false, true] {
        assert!(allows(princess, &[deed(HATCH)]));
        for bit in PENTACLES.into_iter().chain([3]) {
            let ban = Ban::Atom(Atom::Bit { bit, set: true });
            assert!(!allows(princess, &[deed(HATCH), ban]), "bit {bit}");
        }
        for area in [28, 29, 73, 74] {
            assert!(!allows(princess, &[deed(HATCH), Ban::Area(area)]), "area {area}");
        }
        let door = (73, 17, Condition2::Activated);
        assert!(!allows(princess, &[deed(door)]));
    }
}

#[test]
fn one_spirit_can_be_left_but_not_two() {
    let w = world();
    let all = Limit::new(w, &Game::new(w, false), &HashSet::new());
    let spirits: Vec<(u8, u8)> = all.kills.iter().copied().filter(|k| k.0 != 73).collect();
    assert_eq!(spirits.len(), 26);
    let gone = |k: (u8, u8)| Ban::Object(k.0, k.1);
    assert!(allows(false, &[gone(spirits[0])]));
    for pair in spirits.windows(2) {
        assert!(!allows(false, &[gone(pair[0]), gone(pair[1])]), "{pair:?}");
    }
}

/// With the door to CAPTIVE open but the Magister on his throne, no place the search finds is past
/// the wall at x = 96 cells, where the way out is.
#[test]
fn the_throne_shuts_the_way_out() {
    let w = world();
    let planner = Planner::new(w, true);
    let facts = &planner.facts;
    // Key 3 and the door, put there: this is about the room alone
    let mut game = Game::new(w, false);
    let none = HashSet::new();
    for (area, deed) in [(29, (29, 18)), (73, (73, 17))] {
        game.goto(w, area, 1);
        game = planner.leg_to(&game, (deed.0, deed.1, Condition2::Activated), &none).unwrap().after;
    }
    assert!(game.bit(3) && game.is_present(w, 73, 3) && game.is_present(w, 73, 9));
    let options = Options { grid: Grid::normal(16), optimistic: true, deeds: false, all_aims: false, limit: 1_000_000 };
    let map = explore(w, facts, &game, &options);
    let far = map.places.iter().map(|p| p[0] / 2.0).fold(0.0, f32::max);
    assert!(!map.cut && map.places.len() > 500 && far < 96.0, "{} places, x {far}", map.places.len());
    assert!(map.outcomes.iter().all(|o| o.ending != Some(Ending::Won)));
}

/// Walking almost along a wall a frame at a time must not take the player through it. It did, as in
/// ScummVM, and then neither the throne nor the pentacles were needed.
#[test]
fn a_wall_holds_at_a_narrow_angle() {
    let w = world();
    let mut turn = 7u32;
    let mut next = |n: u32| {
        turn = turn.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (turn >> 16) % n
    };
    let mut nearest = 0.0f32;
    for gait in [Gait::Crawl, Gait::Walk, Gait::Run] {
        for _ in 0..1500 {
            let mut game = Game::new(w, false);
            game.goto(w, 73, 1);
            game.set_gait(w, gait);
            let y = game.position()[1];
            game.place([170.0, y, 100.0]);
            for _ in 0..16 {
                let along = if next(2) == 0 { 90.0 } else { -90.0 };
                let yaw = if next(3) == 0 { next(181) as f32 - 90.0 } else { along + next(121) as f32 / 10.0 - 6.0 };
                let (z, x) = yaw.to_radians().sin_cos();
                for _ in 0..1 + next(25) {
                    game.smooth_move(w, [x, z], FRAME);
                }
                if game.area(w) != 73 || game.ending().is_some() {
                    break;
                }
                nearest = nearest.max(game.position()[0] / 2.0);
            }
        }
    }
    assert!((95.0..96.1).contains(&nearest), "past the wall at 96: {nearest}");
}

/// In the corner between the shut door 15:13 and the wall the player touches the way out behind the
/// door: 15:14 is not needed to get to the great hall. The original's steps do it too.
#[test]
fn the_corner_of_a_shut_door_lets_the_player_out() {
    let w = world();
    let mut start = Game::new(w, false);
    start.goto(w, 15, 1);
    let y = start.position()[1];
    start.place([486.0, y, 165.0]);
    let mut game = start.clone();
    for (yaw, frames) in [(90.0f32, 40), (95.0, 80)] {
        let (z, x) = yaw.to_radians().sin_cos();
        for _ in 0..frames {
            if game.area(w) == 15 {
                assert!(game.is_present(w, 15, 13));
                game.smooth_move(w, [x, z], FRAME);
            }
        }
    }
    assert_eq!(game.area(w), 6);

    let out = (0..200).any(|from| {
        let mut game = start.clone();
        game.place([486.0, y, 140.0 + from as f32 * 0.1]);
        (0..10).any(|_| {
            game.step(w, 95.0, StepDir::Forward);
            game.area(w) == 6
        })
    });
    assert!(out);
}

/// Parts of one thing run each other's code: the princess has key 4 from 28:11 or its three
/// neighbours, and all have key 6 from 45:35 or its. One can be left out, all cannot.
#[test]
fn a_ban_covers_the_parts_that_run_the_same_code() {
    let w = world();
    let use_ = |area, id| (area, id, Condition2::Activated);
    let all = |act: Act| [deed(HATCH)].into_iter().chain(ban_code(w, act)).collect::<Vec<_>>();
    assert_eq!(all(use_(28, 11)).len(), 6);
    for (princess, act) in [(true, use_(28, 11)), (false, use_(45, 35)), (true, use_(45, 35)), (false, use_(29, 18))] {
        assert!(allows(princess, &[deed(HATCH), deed(act)]), "{act:?}");
        assert!(!allows(princess, &all(act)), "{act:?}");
    }
    assert!(allows(false, &all(use_(28, 11))));
}

/// What a bot does: ask for the way to a goal, walk it, and ask again from where it is.
#[test]
fn a_bot_can_plan_again_from_anywhere() {
    let w = world();
    let planner = Planner::new(w, true);
    let bans = HashSet::from([deed(HATCH)]);
    let key = (2, 56, Condition2::Activated);
    let mut game = Game::new(w, false);
    let drawbridge = planner.leg_to(&game, (1, 28, Condition2::Shot), &bans).expect("the drawbridge");
    assert_eq!((drawbridge.area(), drawbridge.target().unwrap().1), (1, 28));
    // Off course: a step aside, before the first leg
    Input::Move { x: 40, z: 0, frames: 10 }.apply(w, &mut game, true, &mut Vec::new());
    let done = planner.drive(&game, &[(1, 28, Condition2::Shot), key], &bans, 0).expect("the first key");
    let leg = planner.leg_to(&game, (1, 28, Condition2::Shot), &bans).unwrap();
    let points = leg.points(w, &game);
    assert_eq!((points[0].0, points[0].1[0]), (1, game.position()));
    assert!(done.game.bit(1), "the first key of the prince");
    assert_eq!(done.stages.last().unwrap().goal, key);
    let areas: BTreeSet<u8> = done.stages.iter().flat_map(|s| s.areas.clone()).collect();
    assert_eq!(areas, BTreeSet::from([1, 2]));
}

#[test]
fn a_route_is_read_back_as_written() {
    let text = "hero princess\ngoal 1 28 shot\nrun\nm 0 -64 12\nl 120 -5\ns\nw 40\ncrawl\nwalk\na\n";
    let route = Route::parse(text).unwrap();
    assert!(route.princess);
    let again = Route::parse(&route.to_text()).unwrap();
    assert_eq!(again.stages, route.stages);
    assert!(Route::parse("hero prince\nm 1 2 3\n").is_err());
    assert!(Route::parse("hero prince\ngoal 1 2 shot\njump\n").is_err());
}
