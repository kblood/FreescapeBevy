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
