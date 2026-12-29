//! The FCL VM run over the real Castle Master scripts (`tests/data/CMEDF`).
//!
//! `World` is a minimal `AreaView` over every area with the hooks implemented:
//! local objects, the global structure and the ghost groups, as
//! `CastleEngine::loadAssets` builds them (castle.cpp:1735-1775).

use freescape_data::fcl_vm::{collect_key, FclEvent};
use freescape_data::*;
use std::collections::HashMap;

struct World {
    current: u8,
    objects: HashMap<(u8, u8), (FObject, ObjState)>,
    /// Area ids and their condition blocks.
    conditions: HashMap<u8, Vec<Vec<u8>>>,
    global: Vec<Vec<u8>>,
    /// Areas entered, in order.
    entered: Vec<u8>,
}

impl World {
    fn load(current: u8) -> Self {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/CMEDF");
        let dec = rolling_xor_decrypt(&std::fs::read(path).expect("CMEDF"), 24);
        let db = parse_dos_db(&dec).expect("db");
        let parse = |a: &AreaHeader| {
            parse_area_objects(&dec, a.offset, a.object_count, a.scale).expect("objects")
        };
        let pool = parse(db.areas.iter().find(|a| a.area_id == 255).expect("area 255"));
        let mut objects = HashMap::new();
        let mut conditions = HashMap::new();
        for area in &db.areas {
            let mut list = parse(area);
            if area.area_id != 255 {
                let ids = global_structure_ids(&list);
                list = merge_global_objects(&list, &pool, &ids);
                import_ghost_groups(&mut list, &pool);
            }
            for o in list.into_iter().filter(|o| o.obj_type != 0) {
                // geometricobject.cpp:130: nothing starts out destroyed.
                let state = ObjState { invisible: o.initially_invisible(), destroyed: false };
                objects.insert((area.area_id, o.id), (o, state));
            }
            conditions.insert(area.area_id, parse_area_conditions(&dec, area.offset, area.c_ptr));
        }
        let global = parse_global_conditions(&dec);
        World { current, objects, conditions, global, entered: Vec::new() }
    }

    fn invisible(&self, area: u8, id: u8) -> bool {
        self.object(area, id).expect("object").invisible
    }

    /// Run the code of an object in the current area.
    fn trigger(&mut self, id: u8, trigger: Condition, state: &mut FclState) -> FclEffects {
        let code = self.object_code(self.current, id).expect("object");
        execute_stream(&code, trigger, self, state)
    }
}

impl AreaView for World {
    fn current_area(&self) -> u8 {
        self.current
    }
    fn object(&self, area: u8, id: u8) -> Option<ObjState> {
        self.objects.get(&(area, id)).map(|o| o.1)
    }
    fn set_object(&mut self, area: u8, id: u8, state: ObjState) {
        self.objects.get_mut(&(area, id)).expect("object").1 = state;
    }
    fn has_area(&self, area: u8) -> bool {
        self.conditions.contains_key(&area)
    }
    fn import_global(&mut self, area: u8, id: u8) -> bool {
        panic!("no script shows an object its area lacks, yet {area} asked for {id}");
    }
    fn object_code(&self, area: u8, id: u8) -> Option<Vec<FclInstruction>> {
        self.objects.get(&(area, id)).map(|o| parse_fcl(&o.0.fcl_bytes))
    }
    fn enter_area(&mut self, area: u8, _: u8, _: &mut FclState, _: &mut FclEffects) -> bool {
        self.current = area;
        self.entered.push(area);
        true
    }
}

/// 45:9 makes 14 GOTOs separated by SCREEN and REDRAW. Its last four instructions name both areas explicitly.
#[test]
fn passage_from_45_ends_in_44() {
    let mut world = World::load(45);
    let mut st = FclState::default();
    world.trigger(9, Condition::Collided, &mut st);
    assert_eq!((st.gotos.len(), st.gotos[0], *st.gotos.last().unwrap()), (14, (45, 8), (44, 47)));
    assert_eq!(world.current, 44);
    assert!(world.invisible(45, 2) && !world.invisible(45, 10));
    assert!(world.invisible(44, 3) && !world.invisible(44, 46));
}

/// 99:3 drains 4 x 1 and 12 x 2 strength in two loops: always fatal.
#[test]
fn loops_of_99_3_kill() {
    let mut world = World::load(99);
    let mut st = FclState::default();
    st.shield = st.max_shield;
    let fx = world.trigger(3, Condition::Collided, &mut st);
    assert_eq!(st.shield, 0);
    assert_eq!(fx.events.iter().filter(|e| **e == FclEvent::Redraw).count(), 16);
}

/// 1:55 hands over all ten keys, one per REDRAW, the last with the frame.
#[test]
fn hidden_object_1_55_gives_every_key() {
    let mut world = World::load(1);
    let mut st = FclState::default();
    world.trigger(55, Condition::Shot, &mut st);
    assert_eq!(st.keys_collected, (1..=9).collect::<Vec<u8>>());
    assert_eq!(collect_key(&mut st), Some(10));
    assert_eq!(st.vars[31], 10);
    assert!(st.bits[1..=10].iter().all(|b| *b == 1));
}

/// Touching a ghost part (183 or 184) executes 170, whose code is SHOT code,
/// and that destroys the ghost's sensor.
#[test]
fn touching_a_ghost_in_27_destroys_it() {
    let mut world = World::load(27);
    let mut st = FclState::default();
    world.trigger(183, Condition::Collided, &mut st);
    assert!(world.object(27, 127).unwrap().destroyed);
    assert_eq!((st.vars[28], st.score), (1, 15000));
    assert!([170, 183, 184].iter().all(|id| world.invisible(27, *id)));
}

/// Global conditions 1-3 test the ghost sensors 125-127, which most areas
/// lack. There the ELSE branch runs; the VIS branch would name absent objects.
#[test]
fn global_conditions_in_every_area() {
    let mut world = World::load(1);
    let global: Vec<_> = world.global.iter().map(|b| parse_fcl(b)).collect();
    let areas: Vec<u8> = world.conditions.keys().copied().filter(|a| *a != 255).collect();
    assert_eq!(areas.len(), 103);
    for area in areas {
        world.current = area;
        let ghost = world.object(area, 125).is_some_and(|o| !o.invisible);
        let mut st = FclState::default();
        for code in &global {
            execute_stream(code, Condition::Collided, &mut world, &mut st);
        }
        // Condition 3 toggles bit 21 only past its sensor test.
        assert_eq!(st.bits[21], ghost as u8, "area {area}");
        for (sensor, parts) in [(127, [170, 183, 184]), (126, [188, 189, 190])] {
            if let Some(sensor) = world.object(area, sensor) {
                for id in parts {
                    assert_eq!(world.invisible(area, id), sensor.invisible, "{area}:{id}");
                }
            }
        }
    }
}

/// 76:7 starts the animation of object 4 after its GOTO: that is 4 in area 19.
#[test]
fn animation_after_goto_of_76_7_is_in_19() {
    let mut world = World::load(76);
    let fx = world.trigger(7, Condition::Collided, &mut FclState::default());
    assert!(fx.events.contains(&FclEvent::StartAnim { area: 19, id: 4 }));
}

/// 48:2 as SHOT: IF b30 { IF b32 { GOTO 47,41 } ELSE { GOTO 47,42 } }.
#[test]
fn nested_tests_of_48_2() {
    for (b30, b32, gotos) in
        [(0, 0, vec![]), (0, 1, vec![]), (1, 0, vec![(47, 42)]), (1, 1, vec![(47, 41)])]
    {
        let mut st = FclState::default();
        st.bits[30] = b30;
        st.bits[32] = b32;
        World::load(48).trigger(2, Condition::Shot, &mut st);
        assert_eq!(st.gotos, gotos, "b30={b30} b32={b32}");
    }
}

/// 28:12 has ACTIVATED code that only EXECUTEs 28:11.
#[test]
fn activation_reaches_the_executed_object() {
    let mut world = World::load(28);
    let direct = {
        let mut st = FclState::default();
        let fx = World::load(28).trigger(11, Condition::Activated, &mut st);
        (fx.executed, st.printed)
    };
    let mut st = FclState::default();
    let fx = world.trigger(12, Condition::Activated, &mut st);
    assert!(direct.0 && fx.executed);
    assert_eq!(st.printed, direct.1);
    assert_eq!(fx.events[0], FclEvent::ClearMessages);
}

/// Every object, area and global script runs under every trigger without
/// needing an object its area lacks, in the area it belongs to.
#[test]
fn every_script_runs() {
    let world = World::load(1);
    let mut executes = 0;
    let mut missing_execute = Vec::new();
    let keys: Vec<(u8, u8)> = world.objects.keys().copied().filter(|k| k.0 != 255).collect();
    let mut scratch = World::load(1);
    for (area, id) in keys {
        let code = world.object_code(area, id).unwrap();
        for i in code.iter().filter(|i| i.opcode == 48) {
            executes += 1;
            if world.object(area, i.source as u8).is_none() {
                missing_execute.push((area, id));
            }
        }
        for trigger in
            [Condition::Collided, Condition::Shot, Condition::Timeout, Condition::Activated]
        {
            scratch.current = area;
            execute_stream(&code, trigger, &mut scratch, &mut FclState::default());
        }
    }
    assert!(executes > 150, "{executes}");
    assert_eq!(missing_execute, vec![], "EXECUTE never falls back to area 255");
}
