use super::harness::{Castle, before, desktop_viewer};
use super::*;
use doorway::UNIT;
use freescape_data::{AreaView, ObjState};

/// Turn and position of every doorway in the ThreeJS version, computed with
/// its own parser and floor search: area, object, far area, entrance, kind, heading of the player
/// going through, turn (degrees), position (original units). Kind "shut" is
/// closed at the start of the game, "gap" is an open doorway without a panel.
const POSES: &str = include_str!("poses.txt");

struct Row {
    area: u8,
    object: u8,
    to: u8,
    shut: bool,
    heading: f32,
    turn: f32,
    at: Vec3,
}

fn rows() -> Vec<Row> {
    POSES
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            let n = |i: usize| f[i].parse::<f32>().expect("number");
            Row {
                area: n(0) as u8,
                object: n(1) as u8,
                to: n(2) as u8,
                shut: f[4] == "shut",
                heading: n(5),
                turn: n(6),
                at: Vec3::new(n(7), n(8), n(9)),
            }
        })
        .collect()
}

fn castle() -> (GameData, Castle) {
    let gd = crate::load_game_data();
    let castle = Castle::new(&gd);
    (gd, castle)
}

fn openings(gd: &GameData, gs: &GameState, area: u8) -> Vec<Opening> {
    let ad = &gs.areas[&area];
    doorway::openings(gd, gs, ad, &crate::group_delta_map(gs, ad))
}

/// Which side a player going through in this heading comes from.
fn side_of(heading: f32) -> usize {
    // 0 = -z, 90 = -x, 180 = +z, 270 = +x
    (heading < 135.0) as usize
}

#[test]
fn poses_match_the_threejs_version() {
    let (gd, castle) = castle();
    let mut buckets = std::collections::BTreeMap::new();
    let mut wrong = Vec::new();
    let rows = rows();
    assert_eq!(rows.len(), 257);
    for r in &rows {
        let (turn, at) = doorway::pose_through(&gd, &castle.gs, r.area, r.object, r.heading)
            .unwrap_or_else(|| panic!("a{}/o{} has a pose", r.area, r.object));
        let name = format!("a{}/o{} -> {}", r.area, r.object, r.to);
        if crate::norm180(turn - r.turn).abs() > 0.1 || (at / UNIT).distance(r.at) > 0.2 {
            wrong.push(format!("{name}: {turn} {}, want {} {}", at / UNIT, r.turn, r.at));
        }
        *buckets.entry(crate::norm180(turn).round() as i32).or_insert(0) += 1;
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(
        buckets.into_iter().collect::<Vec<_>>(),
        [(-90, 79), (0, 59), (50, 3), (90, 59), (180, 57)]
    );
}

#[test]
fn the_same_doorways_are_open_as_in_the_threejs_version() {
    let (_, castle) = castle();
    let open: Vec<(u8, u8, u8)> =
        castle.all().iter().map(|(a, o)| (*a, o.object, o.to_area)).collect();
    let mut want: Vec<(u8, u8, u8)> =
        rows().iter().filter(|r| !r.shut).map(|r| (r.area, r.object, r.to)).collect();
    want.sort();
    assert_eq!(open, want);
    assert_eq!(rows().iter().filter(|r| r.shut).count(), 28);
    // The final room must not be on show before its door is unlocked.
    assert!(!open.contains(&(73, 3, 74)));
    // Neither a way down a well nor plates on the floor are doorways.
    for (a, o) in [(2, 11), (44, 41), (45, 9), (89, 6), (99, 3)] {
        assert!(!open.iter().any(|d| (d.0, d.1) == (a, o)), "a{a}/o{o}");
    }
}

#[test]
fn every_open_doorway_shows_its_room_where_it_belongs() {
    let (_, castle) = castle();
    for r in rows().iter().filter(|r| !r.shut) {
        let hole = castle.openings[&r.area].iter().find(|o| o.object == r.object).unwrap();
        let at = before(hole, side_of(r.heading), 2.0);
        let nodes = castle.rooms_in_view(&desktop_viewer(&at), r.area);
        let node = nodes
            .iter()
            .find(|n| n.parent == 0 && n.object == r.object)
            .unwrap_or_else(|| panic!("a{}/o{} is in view", r.area, r.object));
        assert_eq!(node.area, r.to);
        assert!((node.place.translation / UNIT).distance(r.at) < 0.2);
        assert!(node.place.rotation.angle_between(Quat::from_rotation_y(r.turn.to_radians())) < 0.01);
    }
}

/// Doors of all kinds that are shut at the start: hiding the objects that
/// stand in them opens them without entering the room anew.
#[test]
fn shut_doors_open_and_close_at_runtime() {
    let (gd, mut castle) = castle();
    for r in rows().iter().filter(|r| r.shut) {
        let gs = &mut castle.gs;
        let name = format!("a{}/o{}", r.area, r.object);
        let is_open = |gs: &GameState| {
            openings(&gd, gs, r.area).iter().any(|o| o.object == r.object)
        };
        assert!(!is_open(gs), "{name} is shut");
        let mut leaves = Vec::new();
        for _ in 0..8 {
            let ad = &gs.areas[&r.area];
            let door = ad.render_objects.iter().find(|o| o.id == r.object).unwrap();
            let deltas = crate::group_delta_map(gs, ad);
            let scale = crate::area_scale(&gd, r.area);
            let Some(leaf) = doorway::closed_leaf(gs, ad, scale, &deltas, door) else { break };
            leaves.push(leaf);
            gs.set_object(r.area, leaf, ObjState { invisible: true, destroyed: false });
        }
        assert!(!leaves.is_empty() && is_open(gs), "{name} opens without {leaves:?}");
        gs.set_object(r.area, leaves[0], ObjState::default());
        assert!(!is_open(gs), "{name} shuts again");
    }
}

#[test]
fn a_destroyed_doorway_is_none() {
    let (gd, mut castle) = castle();
    assert!(openings(&gd, &castle.gs, 20).iter().any(|o| o.object == 15));
    castle.gs.set_object(20, 15, ObjState { invisible: false, destroyed: true });
    assert!(!openings(&gd, &castle.gs, 20).iter().any(|o| o.object == 15));
}

/// Coloured frame pieces borrow the black panel beside them.
#[test]
fn frames_borrow_their_panel() {
    let (_, castle) = castle();
    for (area, object, panel) in [(30, 6, 8), (8, 11, 17), (29, 20, 24)] {
        let hole = castle.openings[&area].iter().find(|o| o.object == object).unwrap();
        assert_eq!(hole.panel, Some(panel), "a{area}/o{object}");
    }
}

/// The turn of a room decides what is seen; the place of the head does not
/// change the pose, only the list of rooms.
#[test]
fn stepping_aside_keeps_the_room_in_place() {
    let (_, castle) = castle();
    let hole = castle.openings[&20].iter().find(|o| o.object == 15).unwrap();
    let mut at = before(hole, 0, 4.0);
    let here = castle.rooms_in_view(&desktop_viewer(&at), 20);
    at.translation += at.right() * 0.064;
    let aside = castle.rooms_in_view(&desktop_viewer(&at), 20);
    let place = |nodes: &[Node]| nodes.iter().find(|n| n.object == 15).map(|n| n.place);
    assert!(place(&here).is_some());
    assert_eq!(place(&here), place(&aside));
}

/// Doorways behind the player or behind a wall of the room in between are not
/// followed, and no room is shown inside itself.
#[test]
fn rooms_are_found_in_order_and_within_limits() {
    let (_, castle) = castle();
    for (area, hole) in castle.all() {
        for side in 0..2 {
            let at = before(hole, side, 2.0);
            let nodes = castle.rooms_in_view(&viewer(&at, &Projection::default(), true), area);
            assert!(nodes.len() <= MAX_NODES);
            for room in 0..=nodes.len() {
                let (first, end) = doorways_of(&nodes, room);
                assert!((first..end).all(|i| nodes[i as usize].parent == room));
            }
            for (i, n) in nodes.iter().enumerate() {
                assert!(n.parent <= i);
                assert!((3..=MAX_EDGES).contains(&n.shape.len()));
                let mut up = i + 1;
                let mut depth = 0;
                while up > 0 {
                    up = nodes[up - 1].parent;
                    depth += 1;
                    let above = if up == 0 { area } else { nodes[up - 1].area };
                    assert_ne!(above, n.area, "a room inside itself");
                }
                assert!(depth <= MAX_DEPTH);
            }
            let away = at.looking_to(-at.forward(), Vec3::Y);
            let behind = castle.rooms_in_view(&desktop_viewer(&away), area);
            assert!(!behind.iter().any(|n| n.parent == 0 && n.object == hole.object));
        }
    }
}

/// A room without a state change is not built again.
#[test]
fn only_changes_change_the_signature() {
    let (_, mut castle) = castle();
    let sign = |gs: &GameState| signature(gs, 25, &HashMap::new());
    let old = sign(&castle.gs);
    assert_eq!(old, sign(&castle.gs));
    let id = castle.gs.areas[&25].render_objects[0].id;
    castle.gs.obj_states.insert((25, id), ObjState { invisible: false, destroyed: true });
    assert_ne!(old, sign(&castle.gs));
}

/// The shader drops the inner faces of solids by their normals.
#[test]
fn normals_of_solids_point_outwards() {
    let (gd, castle) = castle();
    for ad in castle.gs.areas.values() {
        for o in ad.render_objects.iter().filter(|o| matches!(o.obj_type, 1 | 4..=9)) {
            if o.size_units.contains(&0) {
                continue;
            }
            let (lo, hi) = doorway::raw_box(o, crate::area_scale(&gd, ad.area_id), [0.0; 3]);
            let middle = (lo + hi) / 2.0;
            for t in surface::object_tris(&gd, ad, o, [0.0; 3]) {
                let [a, b, c] = t.v.map(Vec3::from);
                let n = (c - a).cross(b - a);
                assert!(
                    n.length() < 1e-6 || n.dot(a - middle) > -1e-4,
                    "a{}/o{} type {}",
                    ad.area_id,
                    o.id,
                    o.obj_type
                );
            }
        }
    }
}
