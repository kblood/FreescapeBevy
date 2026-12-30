//! Checks without a window and without a GPU (`--smoke*`), and `--render-view`, which draws an
//! area on the CPU.

use super::*;
use freescape_data::parse_area_conditions;
use freescape_data::rules::{Game, Reach, StepDir, TICKS_PER_SECOND, WIN_AREA, World};

/// STARTANIM (op37) target coverage — INFORMATIONAL audit (exit 0): every
/// anim target is checked against its area's type-15 groups (id match or
/// child_ids membership, the engine's ScummVM-style resolution). Known dead
/// references (target 4 in a76/o7 and a78/o4 — absent from the area AND the
/// 255 pool) are data noise in the ORIGINAL: ScummVM and the JS port both
/// silently skip unresolvable targets, and so do we. The audit surfaces them
/// instead of failing, so future real gaps stay visible.
fn smoke_anims() -> i32 {
    let gd = load_game_data();
    let mut total = 0usize;
    let mut bad: Vec<String> = Vec::new();

    // Per-area group sets.
    let mut area_groups: Vec<(u8, Vec<u8>, Vec<u8>)> = Vec::new(); // (id, group ids, child union)
    let mut all_groups: Vec<u8> = Vec::new();
    let mut all_children: Vec<u8> = Vec::new();
    let mut parsed: Vec<(u8, Vec<freescape_data::FObject>)> = Vec::new();

    for area in &gd.db.areas {
        if let Ok(objs) =
            parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale)
        {
            let gids: Vec<u8> = objs
                .iter()
                .filter(|o| o.obj_type == 15)
                .map(|o| o.id)
                .collect();
            let mut children: Vec<u8> = Vec::new();
            for o in objs.iter().filter(|o| o.obj_type == 15) {
                children.extend(o.child_ids.iter().copied());
            }
            all_groups.extend(gids.iter().copied());
            all_children.extend(children.iter().copied());
            area_groups.push((area.area_id, gids, children));
            parsed.push((area.area_id, objs));
        }
    }

    let resolves = |aid: u8, target: u8| -> bool {
        area_groups
            .iter()
            .find(|(id, ..)| *id == aid)
            .map(|(_, gids, kids)| gids.contains(&target) || kids.contains(&target))
            .unwrap_or(false)
    };

    // Global-room pool (area 255) type-15 sets, for context on misses.
    let mut pool_gids: Vec<u8> = Vec::new();
    let mut pool_children: Vec<u8> = Vec::new();
    if let Some(ga) = gd.db.areas.iter().find(|a| a.area_id == 255) {
        if let Ok(pool) =
            parse_area_objects(&gd.dec, ga.offset, ga.object_count, ga.scale)
        {
            for o in pool.iter().filter(|o| o.obj_type == 15) {
                pool_gids.push(o.id);
                pool_children.extend(o.child_ids.iter().copied());
            }
        }
    }

    let mut scan = |bytes: &Vec<u8>, ok: bool, aid: u8, where_: &str| {
        for i in parse_fcl(bytes) {
            if i.opcode != 37 {
                continue;
            }
            total += 1;
            let t = i.source as u8;
            let fine = if ok {
                resolves(aid, t)
            } else {
                // global block: must resolve in at least one area
                all_groups.contains(&t) || all_children.contains(&t)
            };
            if !fine {
                let n_groups = area_groups
                    .iter()
                    .find(|(id, ..)| *id == aid)
                    .map(|(_, g, _)| g.len())
                    .unwrap_or(0);
                bad.push(format!(
                    "target {} @ {} (area has {} groups; in 255-pool: {})",
                    t,
                    where_,
                    n_groups,
                    if pool_gids.contains(&t) || pool_children.contains(&t) { "yes" } else { "no" }
                ));
            }
        }
    };

    for (aid, objs) in parsed.iter() {
        for o in objs.iter() {
            scan(&o.fcl_bytes, true, *aid, &format!("a{}/o{}", aid, o.id));
        }
    }
    for area in &gd.db.areas {
        for blk in parse_area_conditions(&gd.dec, area.offset, area.c_ptr) {
            scan(&blk, true, area.area_id, &format!("area {}", area.area_id));
        }
    }
    for (gi, blk) in gd.global_conditions.iter().enumerate() {
        scan(blk, false, 0, &format!("global {}", gi));
    }

    println!(
        "anims: {} STARTANIM targets, {} groups, {} child slots",
        total,
        all_groups.len(),
        all_children.len()
    );
    if bad.is_empty() {
        println!("anim coverage: all targets resolve");
    } else {
        println!("unresolvable targets ({}) — silent no-ops, parity with both references:", bad.len());
        for b in bad.iter().take(20) {
            println!("  {}", b);
        }
    }
    0
}

/// Message-text coverage audit ("beskedtekster"): every PRINT (op34) operand
/// in the data must resolve — msg < 129 indexes the CMLE string table,
/// msg >= 129 indexes the riddle bank (msg - 129, max 126 with a u8 operand).
/// Hard-fails on unresolvable ids.
fn smoke_messages() -> i32 {
    let gd = load_game_data();
    let mut hist: Vec<u32> = vec![0; 256];
    let mut bad: Vec<String> = Vec::new();

    let mut scan = |bytes: &Vec<u8>, where_: &str| {
        for i in parse_fcl(bytes) {
            if i.opcode != 34 {
                continue;
            }
            let msg = i.source as u8;
            hist[msg as usize] += 1;
            let ok = if msg < 129 {
                gd.strings.get(msg as usize).is_some()
            } else {
                gd.riddles.get(msg as usize - 129).map(|r| !r.lines.is_empty()).unwrap_or(false)
            };
            if !ok {
                bad.push(format!("msg {} @ {}", msg, where_));
            }
        }
    };

    for area in &gd.db.areas {
        if let Ok(objs) =
            parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale)
        {
            for o in objs.iter() {
                scan(&o.fcl_bytes, &format!("a{}/o{}", area.area_id, o.id));
            }
        }
        for blk in parse_area_conditions(&gd.dec, area.offset, area.c_ptr) {
            scan(&blk, &format!("area {}", area.area_id));
        }
    }
    for (gi, blk) in gd.global_conditions.iter().enumerate() {
        scan(blk, &format!("global {}", gi));
    }

    let used: Vec<String> = hist
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .map(|(id, n)| format!("{}x{}", id, n))
        .collect();
    println!(
        "messages: {} distinct PRINT ids used (strings {}, riddles {})",
        hist.iter().filter(|n| **n > 0).count(),
        gd.strings.len(),
        gd.riddles.len()
    );
    println!("  ids: {}", used.join(" "));
    if bad.is_empty() {
        println!("message coverage: OK");
        0
    } else {
        println!("UNRESOLVABLE ({}):", bad.len());
        for b in bad.iter().take(20) {
            println!("  {}", b);
        }
        1
    }
}

/// FCL opcode coverage audit: every opcode byte present in the game data
/// (object programs, area condition blocks, global blocks) must be either
/// handled by the VM dispatch (fcl_vm.rs) or an explicitly documented
/// inert/handled-elsewhere opcode. Hard-fails on unknown opcodes.
fn smoke_fcl_coverage() -> i32 {
    // Explicit arms in fcl_vm.rs (single + grouped match arms).
    const VM_HANDLED: &[u8] = &[
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 25, 28, 29, 30, 31,
        26, 27, 32, 33, 34, 37, 41, 42, 44, 45, 46, 47, 48,
    ];
    // What ScummVM does nothing with either (instruction.cpp): 0 NOP, 21 SWAPJET (not in Castle
    // Master), 22 unused, 35 SCREEN, and 39, 40, 43, which no decoder knows.
    // Anything else would be a gap.
    const ELSEWHERE: &[u8] = &[0, 21, 22, 35, 39, 40, 43];

    let gd = load_game_data();
    let mut hist: Vec<u32> = vec![0; 64];
    let mut programs = 0usize;
    let mut instrs = 0usize;

    let mut tally = |bytes: &Vec<u8>| {
        if bytes.is_empty() {
            return;
        }
        for i in parse_fcl(bytes) {
            instrs += 1;
            hist[i.opcode as usize % 64] += 1;
        }
    };

    for area in &gd.db.areas {
        if let Ok(objs) =
            parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale)
        {
            for o in objs.iter() {
                if !o.fcl_bytes.is_empty() {
                    programs += 1;
                }
                tally(&o.fcl_bytes);
            }
        }
        for blk in parse_area_conditions(&gd.dec, area.offset, area.c_ptr) {
            tally(&blk);
        }
    }
    for blk in gd.global_conditions.iter() {
        tally(blk);
    }

    let mut unknown: Vec<String> = Vec::new();
    for (op, n) in hist.iter().enumerate() {
        if *n == 0 {
            continue;
        }
        let op = op as u8;
        let kind = if VM_HANDLED.contains(&op) {
            "vm"
        } else if ELSEWHERE.contains(&op) {
            "elsewhere"
        } else {
            unknown.push(format!("op{} x{}", op, n));
            "UNHANDLED"
        };
        println!("  op {:2} x{:5}  {}", op, n, kind);
    }
    println!(
        "fcl-coverage: {} programs, {} instructions, {} unknown opcodes",
        programs,
        instrs,
        unknown.len()
    );
    if unknown.is_empty() {
        println!("fcl coverage: OK");
        0
    } else {
        println!("UNHANDLED: {}", unknown.join(", "));
        1
    }
}

/// Per-room count audit (the "rigtige antal rum og elementer pr. rum" pin):
/// prints one line per area and hard-fails on the global totals that the
/// JS golden reference fixes (104 areas, 2533 raw objects = 2125 golden +
/// 408 type-0 entrances). Same numbers the golden_objects test enforces —
/// this mode makes them visible in one run.
fn smoke_counts() -> i32 {
    let gd = load_game_data();
    let mut raw_total = 0usize;
    let mut entrance_total = 0usize;
    let mut golden_total = 0usize;
    let mut bad = 0usize;
    println!("id   name              raw  entr  tris conn");
    for area in &gd.db.areas {
        let name = freescape_data::resolve_area_name(&gd.strings, area.area_id, area.name_index)
            .unwrap_or_default();
        let name = name.trim().to_string();
        let objs = match parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale) {
            Ok(o) => o,
            Err(e) => {
                println!("{:<4} {:<17} PARSE FAIL: {}", area.area_id, name, e);
                bad += 1;
                continue;
            }
        };
        let entrances = objs.iter().filter(|o| o.obj_type == 0).count();
        let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
        for o in &objs {
            geom::build_area(&mut groups, o, area.scale, &gd.db.color_map, [0.0; 3], None, &[]);
        }
        let tris: usize = groups.iter().map(|g| g.len()).sum();
        let conns = freescape_data::object_connections(&objs).len();
        println!(
            "{:<4} {:<17} {:>4} {:>4} {:>5} {:>4}",
            area.area_id, name, objs.len(), entrances, tris, conns
        );
        raw_total += objs.len();
        entrance_total += entrances;
        golden_total += objs.len() - entrances;
    }
    println!(
        "counts: {} areas, raw {} = golden {} + entrances {}{}",
        gd.db.areas.len(), raw_total, golden_total, entrance_total,
        if bad > 0 { format!(", {} parse failures", bad) } else { String::new() }
    );
    let ok = bad == 0
        && gd.db.areas.len() == 104
        && raw_total == 2533
        && entrance_total == 408
        && golden_total == 2125;
    println!("counts audit: {}", if ok { "OK" } else { "FAILED" });
    if ok { 0 } else { 1 }
}

/// ACTIVATED coverage: every object with a program for "use" must be something the player can
/// point at. Entrances and groups cannot be; the original never lets the player use them either.
fn smoke_activate() -> i32 {
    let gd = load_game_data();
    let play = Play::new(&gd);
    let w = &play.world;
    let (mut total, mut bad) = (0, Vec::new());
    let mut far = Vec::new();
    for area in w.area_ids().filter(|a| *a != 255) {
        for id in w.object_ids(area) {
            if !w.code(area, id).iter().any(|i| i.condition == Condition::Activated) {
                continue;
            }
            total += 1;
            let kind = w.object(area, id).map_or(0, |o| o.obj_type);
            if !(1..=14).contains(&kind) {
                bad.push(format!("a{area}/o{id} type {kind}"));
                continue;
            }
            let mut game = arrive(&play, area);
            let reachable = stands(w, area, id).into_iter().any(|p| {
                game.place(p);
                game.aim_at(w, id).is_some() && game.reach(w, id) == Some(Reach::Ok)
            });
            if !reachable {
                far.push(format!("a{area}/o{id}"));
            }
        }
    }
    println!("activate: {total} objects with ACTIVATED programs, {} that cannot be pointed at", bad.len());
    for b in &bad {
        println!("  {b}");
    }
    println!("  not in reach from beside them at the first visit (hidden, or behind others): {}", far.join(" "));
    if bad.is_empty() { 0 } else { 1 }
}

/// The state of a new game whose player has just come to an area.
fn arrive(play: &Play, area: u8) -> Game {
    let mut game = Game::new(&play.world, false);
    let entrance = play.world.entrance_ids(area).next().unwrap_or(0);
    game.goto(&play.world, area, entrance);
    game
}

/// Places for the eyes beside an object: on each side of its box, near and a little further off,
/// at the height of a player on its floor and level with its middle.
fn stands(w: &World, area: u8, id: u8) -> Vec<[f32; 3]> {
    let (Some(o), Some(scale)) = (w.object(area, id), w.scale(area)) else { return Vec::new() };
    let unit = 32.0 / scale as f32;
    let lo = o.pos_units.map(|p| p as f32 * unit);
    let hi: [f32; 3] = std::array::from_fn(|i| lo[i] + o.size_units[i] as f32 * unit);
    let mid: [f32; 3] = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.0);
    let mut out = Vec::new();
    for off in [24.0, 64.0] {
        for y in [lo[1] + 48.0, mid[1]] {
            out.push([lo[0] - off, y, mid[2]]);
            out.push([hi[0] + off, y, mid[2]]);
            out.push([mid[0], y, lo[2] - off]);
            out.push([mid[0], y, hi[2] + off]);
        }
    }
    out
}

/// Runs the programs of the whole castle the way a player sets them off: beside every object that
/// has one the player uses it, shoots it and walks into it, and then waits 12 seconds. Fails when
/// the rules panic, lose the player or print a text that is not there.
fn smoke_exec_all() -> i32 {
    let gd = load_game_data();
    let play = Play::new(&gd);
    let w = &play.world;
    let areas: HashSet<u8> = w.area_ids().collect();
    let (mut programs, mut ran, mut games) = (0, 0, 0);
    let mut failures = Vec::new();
    for area in w.area_ids().filter(|a| *a != 255) {
        for id in w.object_ids(area).filter(|id| !w.code(area, *id).is_empty()) {
            programs += 1;
            let mut seen = false;
            for place in stands(w, area, id) {
                for way in 0..3 {
                    games += 1;
                    let mut run = || {
                        let mut game = arrive(&play, area);
                        game.place(place);
                        let mut events = Vec::new();
                        match way {
                            0 => {
                                game.activate_object(w, id);
                                events.extend_from_slice(game.events());
                            }
                            1 => {
                                game.shoot_object(w, id);
                                events.extend_from_slice(game.events());
                            }
                            _ => {
                                let yaw = middle_from(w, area, id, place);
                                for _ in 0..4 {
                                    events.extend_from_slice(game.step(w, yaw, StepDir::Forward));
                                }
                            }
                        }
                        events.extend_from_slice(game.pass_ticks(w, 12 * TICKS_PER_SECOND));
                        (game.area(w), events)
                    };
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(&mut run)) {
                        Err(_) => failures.push(format!("a{area}/o{id}: panic")),
                        Ok((end, events)) => {
                            if !areas.contains(&end) {
                                failures.push(format!("a{area}/o{id}: led to area {end}"));
                            }
                            for e in &events {
                                match *e {
                                    GameEvent::Code { area: a, id: i, .. } => seen |= (a, i) == (area, id),
                                    GameEvent::Message(m) if gd.strings.get(m as usize).is_none() => {
                                        failures.push(format!("a{area}/o{id}: no message {m}"));
                                    }
                                    GameEvent::Riddle(r) if gd.riddles.get(r as usize).is_none() => {
                                        failures.push(format!("a{area}/o{id}: no riddle {r}"));
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            }
            ran += seen as i32;
        }
    }
    println!("exec-all: {programs} objects with a program, {ran} of them set off, {games} games");
    failures.sort();
    failures.dedup();
    for f in &failures {
        println!("  FAIL {f}");
    }
    failures.len() as i32
}

/// Heading from a place to the middle of an object, degrees.
fn middle_from(w: &World, area: u8, id: u8, place: [f32; 3]) -> f32 {
    let (Some(o), Some(scale)) = (w.object(area, id), w.scale(area)) else { return 0.0 };
    let middle = |i: usize| (o.pos_units[i] as f32 + o.size_units[i] as f32 / 2.0) * 32.0 / scale as f32;
    (middle(2) - place[2]).atan2(middle(0) - place[0]).to_degrees()
}

/// Where the entrances of the castle put the player. Fails when a new game does not begin safe and
/// free to move; the rest is a list, since the original has entrances inside walls and over pits.
fn smoke_spawn_audit() -> i32 {
    let gd = load_game_data();
    let play = Play::new(&gd);
    let w = &play.world;
    let mut start = Game::new(w, false);
    let stuck = start.embedded_in(w);
    let (area, strength) = (start.area(w), start.strength());
    start.pass_ticks(w, 10 * TICKS_PER_SECOND);
    let safe = stuck.is_empty() && start.ending().is_none() && start.strength() == strength && start.area(w) == area;
    println!("spawn-audit: start in area {area}, inside {stuck:?}, safe for 10 s: {safe}");
    let gotos = |code: &[freescape_data::FclInstruction]| {
        let gotos = code.iter().filter(|i| i.opcode == 18);
        gotos.map(|i| (i.source as u8, i.destination as u8)).collect::<Vec<_>>()
    };
    let mut ways = std::collections::BTreeSet::new();
    for area in w.area_ids() {
        ways.extend(w.object_ids(area).flat_map(|id| gotos(w.code(area, id))));
        ways.extend(w.conditions(area).flat_map(gotos));
    }
    ways.extend(w.conditions(255).flat_map(gotos));
    let (mut inside, mut hurt) = (Vec::new(), Vec::new());
    for &(area, entrance) in &ways {
        let mut game = Game::new(w, false);
        game.goto(w, area, entrance);
        if game.area(w) == area && !game.embedded_in(w).is_empty() {
            inside.push(format!("{area}:{entrance}"));
        }
        let before = game.strength();
        game.pass_ticks(w, TICKS_PER_SECOND);
        if game.ending().is_some_and(|e| e != Ending::Won) || game.strength() < before {
            hurt.push(format!("{area}:{entrance}"));
        }
    }
    println!("  {} entrances that a GOTO leads to; inside a solid object: {}", ways.len(), inside.join(" "));
    println!("  hurt within a second of arriving: {}", hurt.join(" "));
    if safe { 0 } else { 1 }
}

/// The checks that need neither window nor GPU, by their flag.
pub fn by_flag(flag: &str) -> Option<fn() -> i32> {
    Some(match flag {
        "--smoke" => smoke,
        "--smoke-activate" => smoke_activate,
        "--smoke-anims" => smoke_anims,
        "--smoke-counts" => smoke_counts,
        "--smoke-exec-all" => smoke_exec_all,
        "--smoke-fcl-coverage" => smoke_fcl_coverage,
        "--smoke-messages" => smoke_messages,
        "--smoke-spawn-audit" => smoke_spawn_audit,
        _ => return None,
    })
}

/// The data as a whole: every area parses and has a mesh, the rules know the same areas, every
/// connection leads somewhere, and the views through doorways hold. Exit code 0 = all well.
fn smoke() -> i32 {
    let gd = load_game_data();
    let play = Play::new(&gd);
    let area_ids: HashSet<u8> = gd.db.areas.iter().map(|a| a.area_id).collect();
    let mut failures = 0;
    let mut check = |ok: bool, what: String| {
        if !ok {
            println!("smoke: FAIL {what}");
            failures += 1;
        }
    };
    let known = play.world.area_ids().chain([255]).collect::<HashSet<_>>();
    check(known == area_ids, "the rules have the same areas".into());

    let (mut total_objs, mut total_tris) = (0, 0);
    let (mut edges, mut dead) = (0, 0);
    let (mut n_groups, mut n_ops) = (0, 0);
    for area in &gd.db.areas {
        let id = area.area_id;
        let name = freescape_data::resolve_area_name(&gd.strings, id, area.name_index).unwrap_or_default();
        let objects = match parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale) {
            Ok(objects) => objects,
            Err(e) => {
                check(false, format!("area {id} ({name}): {e}"));
                continue;
            }
        };
        let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
        for o in &objects {
            geom::build_area(&mut groups, o, area.scale, &gd.db.color_map, [0.0; 3], None, &[]);
        }
        let tris: usize = groups.iter().map(|g| g.len()).sum();
        let conns = freescape_data::object_connections(&objects);
        for c in &conns {
            let kind = objects.iter().find(|o| o.id == c.object_id).map_or(0, |o| o.obj_type);
            check((1..=14).contains(&kind), format!("a{id}/o{}: a connection of type {kind}", c.object_id));
            let there = area_ids.contains(&c.target_area);
            check(there, format!("a{id}/o{}: leads to area {}, which is not there", c.object_id, c.target_area));
            // The player then keeps the old coordinates
            dead += (there && c.target_entrance != 0 && entrance_of(&gd, c.target_area, c.target_entrance).is_none()) as i32;
        }
        for o in objects.iter().filter(|o| o.obj_type == 15) {
            n_groups += 1;
            n_ops += o.group_ops.len();
        }
        println!("area {id:3} {name:20} objs {:3} tris {tris:6} conns {:2}", objects.len(), conns.len());
        total_objs += objects.len();
        total_tris += tris;
        edges += conns.len();
    }
    println!("smoke: {} areas, {total_objs} objects, {total_tris} triangles", gd.db.areas.len());
    println!("smoke-nav: {edges} connections, {dead} to entrances that are not there");
    println!("smoke-groups: {n_groups} groups, {n_ops} operations");

    // What the graph of all GOTOs connects, whatever condition they have. Whether a player can get
    // there is another question, which only playing by the rules answers.
    let mut reach: HashSet<u8> = HashSet::from([gd.db.start_area]);
    let mut queue: Vec<u8> = vec![gd.db.start_area];
    let mut key_areas: HashSet<u8> = HashSet::new();
    while let Some(a) = queue.pop() {
        let Some(area) = gd.db.areas.iter().find(|h| h.area_id == a) else { continue };
        for i in with_shared(&gd, area).iter().filter(|o| !matches!(o.obj_type, 0 | 15)).flat_map(|o| parse_fcl(&o.fcl_bytes)) {
            if i.opcode == 18 && reach.insert(i.source as u8) {
                queue.push(i.source as u8);
            }
        }
    }
    for area in &gd.db.areas {
        // A key is picked up with SETVAR 32
        let objects = with_shared(&gd, area);
        let mut code = objects.iter().flat_map(|o| parse_fcl(&o.fcl_bytes));
        if code.any(|i| i.opcode == 20 && i.source == 32 && (1..=10).contains(&(i.destination as i32))) {
            key_areas.insert(area.area_id);
        }
    }
    let mut apart: Vec<u8> = area_ids.difference(&reach).copied().collect();
    apart.sort_unstable();
    println!("smoke-graph: {} of {} areas connected to the start; not: {apart:?}", reach.len(), area_ids.len());
    check(reach.contains(&WIN_AREA), format!("area {WIN_AREA}, where the game is won, is connected"));
    check(key_areas.is_subset(&reach), "all areas with keys are connected".into());

    failures += portals::harness::smoke(&gd);
    println!("smoke: {failures} failures");
    if failures > 0 { 1 } else { 0 }
}

/// Score a raster for auto-viewpoint selection: (distinct colours, geometry
/// pixels that differ from the sky). More is better on both; colours first.
fn score_raster(r: &raster::Raster, sky: [u8; 3]) -> (usize, usize) {
    use std::collections::HashSet;
    let mut colors = HashSet::with_capacity(16);
    let mut coverage = 0usize;
    for px in r.rgb.chunks(3) {
        colors.insert([px[0], px[1], px[2]]);
        if px[0] != sky[0] || px[1] != sky[1] || px[2] != sky[2] {
            coverage += 1;
        }
    }
    (colors.len(), coverage)
}

/// Headless first-person render of an area to a BMP for **self visual
/// verification** — no window, no GPU, no Bevy init (runs like `--smoke`).
/// Usage:
///   freescape-engine --render-view [area_id] [--yaw deg] [--pitch deg]
///                    [--out path.bmp] [--w px] [--h px] [--auto]
///                    [--group-steps N]  step type-15 groups N times (5 Hz DIAG)
/// Defaults: the DB's start area, yaw=0 pitch=0, render.bmp, 640x480.
/// `--auto` sweeps 40 viewpoints (8 yaw x 5 pitch) and keeps the most
/// informative, so thin/sparse areas are not rendered edge-on into black.
pub fn render_view() -> i32 {
    let args: Vec<String> = std::env::args().collect();
    let mut area_id: Option<u8> = None;
    let mut yaw = 0.0f32;
    let mut pitch = 0.0f32;
    let mut out = String::from("render.bmp");
    let mut w = 640usize;
    let mut h = 480usize;
    let mut auto = false;
    let mut spawn = false;
    let mut pos_xy: Option<(f32, f32)> = None;
    let mut shot_id: Option<u8> = None;
    let mut group_steps: usize = 0;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--render-view" {
            if i + 1 < args.len() {
                if let Ok(id) = args[i + 1].parse::<u8>() {
                    area_id = Some(id);
                    i += 1;
                }
            }
        } else if a == "--yaw" && i + 1 < args.len() {
            yaw = args[i + 1].parse().unwrap_or(yaw);
            i += 1;
        } else if a == "--pitch" && i + 1 < args.len() {
            pitch = args[i + 1].parse().unwrap_or(pitch);
            i += 1;
        } else if a == "--out" && i + 1 < args.len() {
            out = args[i + 1].clone();
            i += 1;
        } else if a == "--w" && i + 1 < args.len() {
            w = args[i + 1].parse().unwrap_or(w);
            i += 1;
        } else if a == "--h" && i + 1 < args.len() {
            h = args[i + 1].parse().unwrap_or(h);
            i += 1;
        } else if a == "--auto" {
            auto = true;
        } else if a == "--spawn" {
            spawn = true;
        } else if a == "--pos" && i + 2 < args.len() {
            if let (Ok(x), Ok(z)) = (args[i + 1].parse(), args[i + 2].parse()) {
                pos_xy = Some((x, z));
                i += 2;
            }
        } else if a == "--shot" && i + 1 < args.len() {
            shot_id = args[i + 1].parse().ok();
            i += 1;
        } else if a == "--group-steps" && i + 1 < args.len() {
            // DIAG: step type-15 groups N times by frame count (5 Hz
            // cadence, _ticks/10) and render with their deltas. No GUI.
            group_steps = args[i + 1].parse().unwrap_or(0);
            i += 1;
        }
        i += 1;
    }

    let gd = load_game_data();
    let want = area_id.unwrap_or(gd.db.start_area);
    let Some(area) = gd.db.areas.iter().find(|a| a.area_id == want) else {
        eprintln!("render-view: area {} not found", want);
        return 1;
    };
    let scale = area.scale;
    let objects = match parse_area_objects(&gd.dec, area.offset, area.object_count, scale) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("render-view: parse area {}: {}", want, e);
            return 1;
        }
    };
    let wc = |r: u8| freescape_data::world_coord(r, scale) as f32 / 32.0;

    // Bounds (skip entrance/group) for camera placement + floor height.
    let mut min_p = [f32::MAX; 3];
    let mut max_ps = [f32::MIN; 3];
    for o in &objects {
        if o.obj_type == 0 || o.obj_type == 15 {
            continue;
        }
        for k in 0..3 {
            let p = wc(o.pos_units[k]);
            let s = wc(o.size_units[k]);
            min_p[k] = min_p[k].min(p);
            max_ps[k] = max_ps[k].max(p + s);
        }
    }
    let floor_y = if min_p[0] == f32::MAX { 0.0 } else { min_p[1] };

    // The area as a new game has it, after a rock at the object of --shot or --group-steps
    // steps of its machines.
    let mut play = Play::new(&gd);
    let mut gs = GameState::new(&gd);
    let mut player = Player { pos: Vec3::ZERO, yaw: 0.0, pitch: 0.0 };
    if want != gd.db.start_area {
        let entrance = play.world.entrance_ids(want).next().unwrap_or(0);
        play.put(want, entrance, None);
    }
    if let Some(id) = shot_id {
        let Play { world, game, .. } = &mut play;
        let hit = std::iter::once(game.position()).chain(stands(world, want, id)).any(|p| {
            game.place(p);
            game.shoot_object(world, id)
        });
        println!("render-view: object {id} {}: {:?}", if hit { "shot" } else { "cannot be hit" }, game.events());
    }
    let Play { world, game, .. } = &mut play;
    game.pass_ticks(world, 10 * group_steps as u32);
    if game.area(world) != want {
        println!("render-view: the player has left for area {}", game.area(world));
    }
    play.show(&mut gs, &mut player, true, true);
    let ad = &gs.areas[&want];
    let deltas = group_delta_map(&gs, ad);
    let mut groups: Vec<Vec<geom::Tri>> = vec![Vec::new(); 16];
    for o in &ad.render_objects {
        if gs.obj_states.get(&(want, o.id)).is_none_or(|s| !s.invisible && !s.destroyed) {
            let d = deltas.get(&o.id).copied().unwrap_or_default();
            geom::build_area(&mut groups, o, scale, &gd.db.color_map, d, None, &ad.color_remaps);
        }
    }
    let tris: Vec<geom::Tri> = groups.into_iter().flatten().collect();

    // Camera at the bounding-box centre, eye height — or, with --spawn, at
    // the place where a new game starts, so window
    // captures and this rasterizer can be compared at the SAME view.
    let mut cx = (min_p[0] + max_ps[0]) * 0.5;
    // World-Z flip (parity with JS flipZAxisCM): the camera z matches the
    // flipped geometry that build_area now emits.
    let mut cz = -(min_p[2] + max_ps[2]) * 0.5;
    if spawn && want == gd.db.start_area {
        if let Some(e) = objects.iter().find(|o| o.obj_type == 0 && o.id == gd.db.start_entrance) {
            cx = wc(e.pos_units[0]);
            cz = -wc(e.pos_units[2]); // World-Z flip: entrance origins are bare-negated.
            println!("render-view: --spawn pose: entrance {} at ({:.1}, {:.1})", gd.db.start_entrance, cx, cz);
        }
    }
    if let Some((px, pz)) = pos_xy {
        cx = px;
        cz = pz;
    }
    let pos = [cx, floor_y + 1.5, cz];
    let sky_f = palette::sky_colour(&gd.db.color_map, area.flags);
    let sky = [
        (sky_f[0] * 255.0) as u8,
        (sky_f[1] * 255.0) as u8,
        (sky_f[2] * 255.0) as u8,
    ];
    // --auto: sweep viewpoints and keep the most informative (most distinct
    // EGA colours, then most geometry pixels). Fixes the bbox-centre/pitch-0
    // default that renders thin/sparse areas edge-on into a black frame.
    if auto {
        let mut best = (0usize, 0usize, 0.0f32, 0.0f32);
        for &py in &[-40.0f32, -20.0, 0.0, 20.0, 40.0] {
            for &yy in &[0.0f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
                let mv = raster::camera_mvp(pos, yy, py, 70.0, w as f32 / h as f32, 0.1, 2000.0);
                let rr = raster::render(&tris, &mv, sky, w, h);
                let (d, c) = score_raster(&rr, sky);
                if (d, c) > (best.0, best.1) {
                    best = (d, c, yy, py);
                }
            }
        }
        yaw = best.2;
        pitch = best.3;
        println!(
            "render-view: auto-sweep picked yaw={} pitch={} ({} colours, {} geometry px of {})",
            yaw, pitch, best.0, best.1, w * h
        );
    }
    let mvp = raster::camera_mvp(pos, yaw, pitch, 70.0, w as f32 / h as f32, 0.1, 2000.0);
    let r = raster::render(&tris, &mvp, sky, w, h);
    if let Err(e) = r.save_bmp(&out) {
        eprintln!("render-view: write {}: {}", out, e);
        return 1;
    }
    let name = freescape_data::resolve_area_name(&gd.strings, area.area_id, area.name_index)
        .unwrap_or_else(|| format!("area {}", area.area_id));
    println!(
        "render-view: area {} '{}' -> {} ({} tris, {}x{}, yaw={} pitch={}, pos=[{:.1},{:.1},{:.1}], floor_y={:.1}, sky=[{},{},{}], bounds=[{:.0},{:.0}]..[{:.0},{:.0}])",
        want, name, out, tris.len(), w, h, yaw, pitch, pos[0], pos[1], pos[2], floor_y,
        sky[0], sky[1], sky[2], min_p[0], min_p[2], max_ps[0], max_ps[2]
    );
    0
}

/// Merge global-room geometry into a local object set. Bounds, colliders
/// and camera placement must stay on LOCAL objects (a huge global backdrop
/// cube would otherwise dominate everything).
fn merge_globals(gd: &GameData, objects: &[freescape_data::FObject]) -> Vec<freescape_data::FObject> {
    let struct_ids = freescape_data::global_structure_ids(objects);
    match gd.db.areas.iter().find(|a| a.area_id == 255) {
        Some(g) => match parse_area_objects(&gd.dec, g.offset, g.object_count, g.scale) {
            Ok(pool) => freescape_data::merge_global_objects(objects, &pool, &struct_ids),
            Err(_) => objects.to_vec(),
        },
        None => objects.to_vec(),
    }
}

/// An area's objects with the shared ones it refers to: connections and
/// entrances may live on those.
fn with_shared(gd: &GameData, area: &freescape_data::AreaHeader) -> Vec<FObject> {
    let objects = parse_area_objects(&gd.dec, area.offset, area.object_count, area.scale).unwrap_or_default();
    merge_globals(gd, &objects)
}
