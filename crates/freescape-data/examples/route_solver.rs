//! Finds blockades, sub-goals and routes of Castle Master by running the rules, and writes
//! docs/blockades.json, .md and .html.
//!
//!   route_solver data [out]            what the scripts say: ways, locks, bounds
//!   route_solver search <hero> [out]   play until nothing new can be done, then the shortest set
//!   route_solver docs                  join the parts into the documents
//!
//! hero: 0 the prince, 1 the princess. The parts are kept in docs/blockades.json.

use freescape_data::route::*;
use freescape_data::rules::*;
use freescape_data::{parse_dos_db, read_lang_strings, rolling_xor_decrypt, Condition, FclInstruction};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;

const PENTACLES: [u8; 10] = [12, 13, 14, 15, 16, 22, 23, 24, 25, 26];
/// The rectangle under the start whose twelfth use shows the shortcuts of the makers.
const HATCH: Act = (1, 59, Condition2::Activated);

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Game0 {
    w: World,
    names: BTreeMap<u8, String>,
}

fn load() -> Game0 {
    let file = |name: &str| std::fs::read(root().join("tests/data").join(name)).expect("game data");
    let raw = file("CMEDF");
    let lines = read_lang_strings(&rolling_xor_decrypt(&file("CMLE"), 24), 0x11, 400);
    let db = parse_dos_db(&rolling_xor_decrypt(&raw, 24)).unwrap();
    let names = db.areas.iter().map(|a| (a.area_id, lines[a.name_index as usize + 41].trim().to_string())).collect();
    Game0 { w: World::parse(&raw).unwrap(), names }
}

fn trigger(on: Condition2) -> &'static str {
    match on {
        Condition2::Collided => "gå",
        Condition2::Activated => "brug",
        Condition2::Shot => "skyd",
        Condition2::Timeout => "tid",
    }
}

fn act_json(a: &Act) -> Value {
    json!({"area": a.0, "object": a.1, "how": trigger(a.2)})
}

/// Read an instruction as a condition for what follows it.
fn guard(i: &FclInstruction, holds: bool) -> String {
    let (a, b) = (i.source as u8, i.destination);
    let not = |yes: bool| if yes { "" } else { "ikke " };
    match i.opcode {
        11 if a == 31 => format!("spilleren har {}{b} nøgler", not(holds)),
        11 => format!("var {a} er {}{b}", not(holds)),
        14 => {
            let set = (b != 0) == holds;
            match a {
                1..=11 => format!("nøgle {a} er {}fundet", not(set)),
                a if PENTACLES.contains(&a) => format!("pentacle-bit {a} er {}sat", not(set)),
                30 => format!("stenrejse (bit 30) er {}aktiv", not(set)),
                32 => if set { "helten er prinsessen" } else { "helten er prinsen" }.into(),
                _ => format!("bit {a} er {}sat", not(set)),
            }
        }
        30 | 31 => format!("objekt {a} er {}synligt", not((i.opcode == 30) == holds)),
        32 | 33 => format!("{a}:{b} er {}synligt", not((i.opcode == 32) == holds)),
        46 | 47 => {
            let name = match a {
                29 => "styrken".into(),
                30 => "kravletilstanden".into(),
                28 => "antal dræbte ånder".into(),
                _ => format!("var {a}"),
            };
            let sign = match (i.opcode, holds) {
                (46, true) => "≥",
                (46, false) => "<",
                (_, true) => "≤",
                _ => ">",
            };
            format!("{name} {sign} {b}")
        }
        _ => String::new(),
    }
}

/// Walk a script with the conditions each instruction stands under. A test that no ENDIF closes
/// holds to the end of the code of its trigger.
fn guarded<'a>(code: &'a [FclInstruction], on: Condition) -> Vec<(&'a FclInstruction, Vec<String>)> {
    let mut stack: Vec<(&FclInstruction, bool)> = Vec::new();
    let mut out = Vec::new();
    for i in code.iter().filter(|i| i.condition == on) {
        match i.opcode {
            11 | 14 | 30..=33 | 46 | 47 => stack.push((i, true)),
            44 => {
                if let Some(top) = stack.last_mut() {
                    top.1 = false;
                }
            }
            45 => drop(stack.pop()),
            _ => out.push((i, stack.iter().map(|(i, holds)| guard(i, *holds)).collect())),
        }
    }
    out
}

const TRIGGERS: [Condition; 4] = [Condition::Collided, Condition::Activated, Condition::Shot, Condition::Timeout];

/// Everything a script can do to a way: GOTOs, and changes of objects, bits and machines.
fn data(g: &Game0) -> Value {
    let w = &g.w;
    let start = Game::new(w, false);
    let mut ways = Vec::new();
    let mut changes = Vec::new();
    let mut scripts: Vec<(u8, String, u8, Vec<FclInstruction>)> = Vec::new();
    for area in w.area_ids() {
        for (n, code) in w.conditions(area).enumerate() {
            scripts.push((area, format!("betingelse {n}"), 0, code.to_vec()));
        }
        for id in w.object_ids(area) {
            scripts.push((area, format!("{id}"), id, w.code(area, id).to_vec()));
            for op in &w.object(area, id).unwrap().group_ops {
                scripts.push((area, format!("gruppe {id}"), id, freescape_data::parse_fcl(&op.condition)));
            }
        }
    }
    for (area, by, id, code) in &scripts {
        for on in TRIGGERS {
            let list = guarded(code, on);
            // Only the last GOTO of a script leads the player anywhere
            let last = list.iter().rposition(|(i, _)| i.opcode == 18);
            for (n, (i, guards)) in list.iter().enumerate() {
                let (a, b) = (i.source as u8, i.destination as u8);
                let how = trigger(on.into());
                if i.opcode == 18 {
                    let film = list[n + 1..].iter().any(|(j, g)| j.opcode == 18 && g == guards) && Some(n) != last;
                    if !film {
                        ways.push(json!({"area": area, "object": id, "by": by, "how": how, "to": a, "entrance": b,
                            "guards": guards, "hidden": *id > 0 && !start.is_present(w, *area, *id)}));
                    }
                    continue;
                }
                let op = match i.opcode {
                    3 | 6 => "skifter",
                    4 | 7 => "viser",
                    5 | 8 => "skjuler",
                    16 | 17 => "ødelægger",
                    37 => "starter",
                    12 => "sætter bit",
                    13 => "rydder bit",
                    29 => "vender bit",
                    20 if a == 32 => "giver nøgle",
                    _ => continue,
                };
                let target = match i.opcode {
                    12 | 13 | 29 => json!({"bit": a}),
                    20 => json!({"key": b}),
                    _ if b > 0 && i.opcode != 37 => json!({"area": a, "object": b}),
                    _ => json!({"area": area, "object": a}),
                };
                changes.push(json!({"area": area, "object": id, "by": by, "how": how, "guards": guards, "op": op, "target": target}));
            }
        }
    }
    let areas: Vec<Value> = w
        .area_ids()
        .map(|a| {
            json!({"id": a, "name": g.names.get(&a), "scale": w.scale(a), "hidden": w.object_ids(a)
                .filter(|id| !start.is_present(w, a, *id) && !GHOST_PARTS.contains(id)).collect::<Vec<_>>()})
        })
        .collect();
    json!({"areas": areas, "ways": ways, "changes": changes, "bounds": [bounds(w, false), bounds(w, true)]})
}

fn hatch_shut() -> HashSet<Ban> {
    [Ban::Deed(HATCH.0, HATCH.1, HATCH.2)].into()
}

/// What the data alone proves for a hero, with the hatch shut and open.
fn bounds(w: &World, princess: bool) -> Value {
    let start = Game::new(w, princess);
    let part = |base: HashSet<Ban>| {
        let without = |bans: &mut dyn Iterator<Item = Ban>| Limit::new(w, &start, &base.iter().copied().chain(bans).collect());
        let with = |ban: Ban| without(&mut [ban].into_iter());
        let all = Limit::new(w, &start, &base);
        let acts: Vec<Act> = all.ran.iter().copied().collect();
        let enough = |kept: &[Act]| {
            let kept: HashSet<_> = kept.iter().collect();
            let mut bans = base.clone();
            bans.extend(acts.iter().filter(|a| !kept.contains(a)).map(|a| Ban::Deed(a.0, a.1, a.2)));
            Limit::allows_win(w, &start, &bans)
        };
        let least = minimal(&acts, &enough);
        let needed: Vec<Act> =
            least.iter().copied().filter(|a| !without(&mut ban_code(w, *a)).won()).collect();
        let areas: Vec<u8> = all.areas.iter().copied().filter(|a| !with(Ban::Area(*a)).won()).collect();
        let bits: Vec<u8> = (all.set.iter().copied())
            .filter(|b| !with(Ban::Atom(Atom::Bit { bit: *b, set: true })).won())
            .collect();
        // a comes before b when b cannot be done without a
        let mut before = Vec::new();
        for a in &needed {
            let left = without(&mut ban_code(w, *a));
            for b in needed.iter().filter(|b| *b != a && !left.ran.contains(b)) {
                before.push(json!([act_json(a), act_json(b)]));
            }
        }
        // Of the spirits one can be left out, but no two
        let spirits: Vec<(u8, u8)> = all.kills.iter().copied().filter(|k| k.0 != 73).collect();
        let pairs: Vec<(usize, usize)> =
            (0..spirits.len()).flat_map(|a| (a..spirits.len()).map(move |b| (a, b))).collect();
        let wins = std::sync::Mutex::new((0, 0));
        spread(&pairs, &|&(a, b)| {
            let mut bans = base.clone();
            bans.extend([a, b].map(|i| Ban::Object(spirits[i].0, spirits[i].1)));
            let won = Limit::allows_win(w, &start, &bans) as i32;
            let mut wins = wins.lock().unwrap();
            if a == b { wins.0 += won } else { wins.1 += won }
        });
        let wins = wins.into_inner().unwrap();
        json!({"won": all.won(), "spirits": spirits, "wins_without_one": wins.0, "wins_without_two": wins.1, "never": w.area_ids().filter(|a| !all.areas.contains(a)).collect::<Vec<_>>(),
            "areas": areas, "bits": bits, "acts": needed.iter().map(act_json).collect::<Vec<_>>(), "before": before})
    };
    json!({"princess": princess, "shut": part(hatch_shut()), "open": part(HashSet::new())})
}

fn atom_json(a: &Atom) -> Value {
    match *a {
        Atom::Object { area, id, there } => json!({"area": area, "object": id, "there": there}),
        Atom::Bit { bit, set } => json!({"bit": bit, "set": set}),
        Atom::Var { var, value } => json!({"var": var, "value": value}),
        Atom::Moved { area, id, .. } => json!({"area": area, "object": id, "moved": true}),
    }
}

fn act_of(l: &Leg) -> Option<Act> {
    l.target().map(|(a, id, c)| (a, id, c.into()))
}

fn acts_json(acts: &[Act]) -> Value {
    acts.iter().map(act_json).collect()
}

fn leg_json(l: &Leg) -> Value {
    json!({"act": act_of(l).as_ref().map(act_json), "areas": l.parts.iter().map(|p| p.0).collect::<Vec<_>>(),
        "seconds": l.ticks / 50, "hurt": l.hurt, "changed": l.changed.iter().map(atom_json).collect::<Vec<_>>()})
}

fn threads() -> usize {
    std::env::var("ROUTE_THREADS").ok().and_then(|n| n.parse().ok()).unwrap_or(8)
}

fn planner(w: &World) -> Planner<'_> {
    let mut p = Planner::new(w, true);
    p.threads = threads();
    p.trace = true;
    // Areas to search with the fine grid too, as `ROUTE_FINE=15,53`
    let fine = std::env::var("ROUTE_FINE").unwrap_or_default();
    p.fine.extend(fine.split(',').filter_map(|a| a.trim().parse::<u8>().ok()));
    p
}

/// The entrances of every area that some script leads to.
fn entrances(w: &World) -> BTreeMap<u8, BTreeSet<u8>> {
    let mut entrances: BTreeMap<u8, BTreeSet<u8>> = BTreeMap::new();
    for area in w.area_ids() {
        let codes = w.object_ids(area).map(|id| w.code(area, id));
        for i in codes.chain(w.conditions(area)).flatten().filter(|i| i.opcode == 18) {
            let (to, entrance) = (i.source as u8, i.destination as u8);
            if w.entrance_ids(to).any(|e| e == entrance) {
                entrances.entry(to).or_default().insert(entrance);
            }
        }
    }
    entrances
}

/// Run a job for every item on eight threads.
fn spread<T: Sync>(items: &[T], job: &(dyn Fn(&T) + Sync)) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads() {
            scope.spawn(|| {
                while let Some(item) = items.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    job(item);
                }
            });
        }
    });
}

/// Search every area from every entrance with the normal and the fine grid, the fine one looking
/// for every object from every bin: what the normal one misses. In the state of a new game, and
/// with the ways of the saved route open.
fn check(g: &Game0) -> Value {
    let w = &g.w;
    let normal = Planner::new(w, true);
    let mut fine = Planner::new(w, true);
    fine.fine = w.area_ids().collect();
    fine.all_aims = true;
    let mut states = vec![("nyt spil", Game::new(w, false))];
    let path = root().join("crates/freescape-data/tests/route_prince.txt");
    if let Some(route) = std::fs::read_to_string(path).ok().and_then(|t| Route::parse(&t).ok()) {
        let mut game = Game::new(w, route.princess);
        for input in route.stages.iter().rev().skip(1).rev().flat_map(|s| &s.1) {
            input.apply(w, &mut game, true, &mut Vec::new());
        }
        if game.ending().is_none() {
            states.push(("før sidste trin af ruten", game));
        }
    }
    let jobs: Vec<(usize, u8, u8)> = (0..states.len())
        .flat_map(|s| entrances(w).into_iter().flat_map(move |(a, e)| e.into_iter().map(move |e| (s, a, e))))
        .collect();
    let list = std::sync::Mutex::new(Vec::new());
    let cut = std::sync::Mutex::new(BTreeSet::new());
    spread(&jobs, &|&(s, area, entrance)| {
        let [a, b] = [&normal, &fine].map(|p| p.ways(&states[s].1, area, &[entrance]));
        for (more, less, name) in [(&b, &a, "fin"), (&a, &b, "normal")] {
            for (_, act, to) in more.difference(less) {
                eprintln!("{} {area} from {entrance}: only {name}: {act:?} -> {to}", states[s].0);
                list.lock().unwrap().push(json!({"state": states[s].0, "area": area, "entrance": entrance,
                    "only": name, "act": act.as_ref().map(act_json), "to": to}));
            }
        }
        let mut there = states[s].1.clone();
        there.goto(w, area, entrance);
        if there.ending().is_none() && fine.area_map(&there, true).cut {
            cut.lock().unwrap().insert(area);
        }
    });
    // A way that cubes cover: can the pointer still pick it through them? The original picks what
    // is drawn last, not what is nearest.
    let start = Game::new(w, false);
    let mut shut = Limit::default();
    for area in w.area_ids() {
        shut.absent.extend(w.object_ids(area).filter(|id| !start.is_present(w, area, *id)).map(|id| (area, id)));
    }
    let covered: Vec<(u8, u8)> = w
        .area_ids()
        .flat_map(|a| w.object_ids(a).map(move |id| (a, id)))
        .filter(|(a, id)| start.is_present(w, *a, *id) && w.code(*a, *id).iter().any(|i| i.opcode == 18))
        .filter(|(a, id)| shut.enclosed(w, *a, *id))
        .collect();
    let seen = std::sync::Mutex::new(Vec::new());
    spread(&covered, &|&(area, id)| {
        let (mut places, mut picks) = (0, 0);
        for entrance in entrances(w).remove(&area).unwrap_or_default() {
            let mut there = start.clone();
            there.goto(w, area, entrance);
            if there.ending().is_some() || there.area(w) != area {
                continue;
            }
            for place in &fine.area_map(&there, true).places {
                there.place(*place);
                places += 1;
                picks += there.aim_at(w, id).is_some() as usize;
            }
        }
        seen.lock().unwrap().push(json!({"area": area, "object": id, "places": places, "picks": picks}));
    });
    json!({"covered": *seen.lock().unwrap(), "searched": jobs.len(), "differences": *list.lock().unwrap(), "cut": *cut.lock().unwrap()})
}

/// Do all that can be done without winning, and compare what the areas allow before and after
/// each deed.
/// Every deed of the saved route and of `others`, one after the other: the ways that come and go
/// with it.
fn gates(g: &Game0, princess: bool, goals: &[Act], others: &[Act]) -> Value {
    let w = &g.w;
    let p = planner(w);
    let start = Game::new(w, princess);
    let mut bans = hatch_shut();
    bans.insert(Ban::Area(74));
    let mut goals: Vec<Act> = goals.iter().copied().filter(|a| !p.is_food(*a)).collect();
    let more: Vec<Act> = others.iter().copied().filter(|a| !goals.contains(a)).collect();
    // The others first where they can be done, as some shut ways
    let at = goals.iter().position(|a| a.0 == 73).unwrap_or(goals.len());
    goals.splice(at..at, more);
    let (legs, left) = p.chain(&start, &goals, &bans);
    eprintln!("{} legs, left {left:?}", legs.len());
    let reached: BTreeSet<u8> = legs.iter().flat_map(|l| l.parts.iter().map(|p| p.0)).collect();
    let entrances = entrances(w);
    let all = Limit::new(w, &start, &hatch_shut());
    let mut list = Vec::new();
    let mut before = start.clone();
    for leg in &legs {
        let areas: BTreeSet<u8> = leg.changed.iter().flat_map(|a| p.facts.readers(a)).collect();
        let jobs: Vec<(u8, u8)> =
            areas.iter().flat_map(|a| entrances.get(a).into_iter().flatten().map(|e| (*a, *e))).collect();
        let diffs = std::sync::Mutex::new((BTreeSet::new(), BTreeSet::new()));
        spread(&jobs, &|&(area, entrance)| {
            let [old, new] = [&before, &leg.after].map(|g| p.ways(g, area, &[entrance]));
            let mut diffs = diffs.lock().unwrap();
            diffs.0.extend(new.difference(&old).map(|x| (area, *x)));
            diffs.1.extend(old.difference(&new).map(|x| (area, *x)));
        });
        let ways = |set: &BTreeSet<(u8, Way)>| -> Vec<Value> {
            set.iter()
                .map(|(area, (entrance, act, to))| {
                    json!({"area": area, "entrance": entrance, "act": act.as_ref().map(act_json), "to": to})
                })
                .collect()
        };
        // Without this deed the data alone rules these areas out
        let lost: Vec<u8> = act_of(leg).map_or(Vec::new(), |(a, id, c)| {
            let mut bans = hatch_shut();
            bans.insert(Ban::Deed(a, id, c));
            let left = Limit::new(w, &start, &bans);
            all.areas.difference(&left.areas).copied().collect()
        });
        let diffs = diffs.into_inner().unwrap();
        eprintln!("{:?} opens {} closes {}", leg.target(), diffs.0.len(), diffs.1.len());
        let mut entry = leg_json(leg);
        entry["opens"] = ways(&diffs.0).into();
        entry["closes"] = ways(&diffs.1).into();
        entry["lost"] = json!(lost);
        list.push(entry);
        before = leg.after.clone();
    }
    json!({"princess": princess, "reached": reached, "legs": list, "left": acts_json(&left)})
}

/// From the deeds of a saved route: leave out every deed the rest can do without. When a deed is
/// missed, forbid it and look for another way among all `others`. Spirits, and what the data proves
/// necessary, are not tried.
fn ways_to_win(g: &Game0, princess: bool, goals: &[Act], others: &[Act], base: &HashSet<Ban>) -> Value {
    let w = &g.w;
    let mut p = planner(w);
    let start = Game::new(w, princess);
    let clock = std::time::Instant::now();
    let limit = std::env::var("ROUTE_MINUTES").ok().and_then(|m| m.parse().ok()).unwrap_or(110);
    let won = |l: &[Leg]| l.last().is_some_and(|l| l.after.ending() == Some(Ending::Won));
    let goals: Vec<Act> = goals.iter().copied().filter(|a| !p.is_food(*a)).collect();
    let (mut legs, left) = p.chain(&start, &goals, base);
    p.trace = false;
    eprintln!("the route: won {}, left {left:?}, {:?}", won(&legs), clock.elapsed());
    if !won(&legs) {
        return json!({"princess": princess, "won": false});
    }
    let forced = |a: &Act| {
        let mut bans = base.clone();
        bans.extend(ban_code(w, *a));
        !Limit::allows_win(w, &start, &bans)
    };
    let kill = |l: &Leg| l.changed.iter().any(|a| matches!(a, Atom::Var { var: 28, .. }));
    let kills: Vec<Act> = legs.iter().filter(|l| kill(l)).filter_map(act_of).collect();
    let acts = |legs: &[Leg]| legs.iter().filter_map(act_of).collect::<Vec<Act>>();
    let mut dropped: Vec<Act> = Vec::new();
    let mut results: Vec<Value> = Vec::new();
    let mut queue: Vec<Act> = Vec::new();
    // From the end, so that most of a run is not done again
    for act in acts(&legs).into_iter().rev() {
        if !queue.contains(&act) {
            queue.push(act);
        }
    }
    let mut untried = Vec::new();
    for act in queue {
        let mut entry = json!({"act": act_json(&act)});
        if kills.contains(&act) {
            entry["kind"] = "spirit".into();
        } else if forced(&act) {
            entry["kind"] = "data".into();
        } else if clock.elapsed().as_secs() > limit * 60 {
            entry["kind"] = "untried".into();
            untried.push(act);
        } else {
            let at = legs.iter().position(|l| act_of(l) == Some(act)).unwrap();
            let from = if at == 0 { start.clone() } else { legs[at - 1].after.clone() };
            let rest: Vec<Act> = acts(&legs[at..]).into_iter().filter(|b| *b != act).collect();
            let (tail, done) = p.chain_strict(&from, &rest, base);
            if won(&tail) {
                eprintln!("{act:?} is not needed, {:?}", clock.elapsed());
                legs.truncate(at);
                legs.extend(tail);
                dropped.push(act);
                continue;
            }
            let stops = rest[done];
            entry["stops"] = act_json(&stops);
            // Is it only for one spirit?
            let state = tail.last().map_or(&from, |l| &l.after).clone();
            let less: Vec<Act> = rest[done..].iter().copied().filter(|a| *a != stops).collect();
            let spare = kills.contains(&stops) && won(&p.chain_strict(&state, &less, base).0);
            // Another way, with the deed forbidden
            let mut bans = base.clone();
            bans.extend(ban_code(w, act));
            let (mut game, mut instead, mut at) = (state, Vec::new(), done);
            let mut ok = false;
            for _ in 0..6 {
                let can = p.available(&game, &bans);
                let more: Vec<Act> = (dropped.iter().chain(others)).copied()
                    .filter(|a| can.contains(a) && *a != act && !instead.contains(a))
                    .collect();
                let before = (at, instead.len());
                for extra in more {
                    let (one, done) = p.chain_strict(&game, &[extra], &bans);
                    if done == 1 {
                        game = one[0].after.clone();
                        instead.push(extra);
                    }
                }
                let (tail, done) = p.chain_strict(&game, &rest[at..], &bans);
                ok = won(&tail);
                game = tail.last().map_or(game, |l| l.after.clone());
                at += done;
                if ok || (at, instead.len()) == before {
                    break;
                }
            }
            entry["kind"] = if spare { "one spirit" } else if ok { "other way" } else { "search" }.into();
            if ok {
                entry["instead"] = acts_json(&instead);
            } else {
                entry["stuck"] = act_json(&rest[at.min(rest.len() - 1)]);
            }
            eprintln!("without {act:?}: stops {stops:?}, one spirit {spare}, other way {ok} {instead:?}, {:?}", clock.elapsed());
        }
        results.push(entry);
    }
    results.reverse();
    json!({"princess": princess, "won": true, "set": results, "dropped": acts_json(&dropped), "untried": acts_json(&untried),
        "order": acts_json(&acts(&legs)), "legs": legs.iter().map(leg_json).collect::<Vec<_>>()})
}

/// `ways` gives up a deed at the first goal that fails without it. Here every "no" of it is tried
/// again with the goals in any order, where a goal that fails is left behind, and with `others` too.
fn recheck(g: &Game0, princess: bool, ways: &mut Value, others: &[Act], base: &HashSet<Ban>) {
    let w = &g.w;
    let p = planner(w);
    let order: Vec<Act> = list(&ways["order"]).iter().map(act_from).collect();
    let start = Game::new(w, princess);
    let clock = std::time::Instant::now();
    let limit = std::env::var("ROUTE_MINUTES").ok().and_then(|m| m.parse().ok()).unwrap_or(110);
    let (legs, done) = p.chain_strict(&start, &order, base);
    eprintln!("the set: {done} of {}, {:?}", order.len(), clock.elapsed());
    assert_eq!(legs.last().unwrap().after.ending(), Some(Ending::Won));
    for entry in ways["set"].as_array_mut().unwrap().iter_mut().rev() {
        // What an older run took for proven
        if entry["kind"] == "data" {
            let act = act_from(&entry["act"]);
            let mut bans = base.clone();
            bans.extend(ban_code(w, act));
            if Limit::allows_win(w, &start, &bans) {
                entry["kind"] = "search".into();
            }
        }
        if entry["kind"] != "search" || entry["rechecked"] == true || clock.elapsed().as_secs() > limit * 60 {
            continue;
        }
        let act = act_from(&entry["act"]);
        let at = legs.iter().position(|l| act_of(l) == Some(act)).unwrap();
        let from = if at == 0 { start.clone() } else { legs[at - 1].after.clone() };
        let mut bans = base.clone();
        bans.extend(ban_code(w, act));
        let rest: Vec<Act> = order[at..].iter().copied().filter(|a| *a != act).collect();
        let end = rest.iter().position(|a| a.0 == 73).unwrap_or(rest.len());
        let mut goals = rest.clone();
        goals.splice(end..end, others.iter().copied().filter(|a| *a != act && !rest.contains(a)));
        let (tail, left) = p.chain(&from, &goals, &bans);
        let won = tail.last().is_some_and(|l| l.after.ending() == Some(Ending::Won));
        let missed: Vec<Act> = left.into_iter().filter(|a| rest.contains(a)).collect();
        eprintln!("without {act:?}: won {won}, missed {missed:?}, {:?}", clock.elapsed());
        entry["rechecked"] = true.into();
        entry["missed"] = acts_json(&missed);
        if won {
            entry["kind"] = "other way".into();
            let used = tail.iter().filter_map(act_of).filter(|a| !rest.contains(a)).collect::<Vec<_>>();
            entry["instead"] = acts_json(&used);
        }
    }
}

/// The deed with what it is good for, in words.
fn title(g: &Game0, act: Option<&Act>, changed: &[Atom]) -> String {
    let w = &g.w;
    let name = |a: u8| format!("{} ({a})", g.names.get(&a).map_or("?", |n| n.as_str()));
    let mut words: Vec<String> = Vec::new();
    for atom in changed {
        match *atom {
            Atom::Bit { bit, set: true } if PENTACLES.contains(&bit) => words.push(format!("pentacle (bit {bit})")),
            Atom::Bit { bit: bit @ 1..=10, set: true } => words.push(format!("nøgle {bit}")),
            Atom::Bit { bit: 30, set: true } => words.push("stenrejse slået til".into()),
            Atom::Var { var: 28, value } => words.push(format!("ånd nr. {value}")),
            Atom::Var { var: 10, value } => words.push(format!("Magister ramt {value} gange")),
            Atom::Var { var: 3, value } => words.push(format!("tæller i 53: {value}")),
            Atom::Var { var: 2, value } => words.push(format!("Igor ramt {value} gange")),
            Atom::Object { area, id, there: true } => {
                for to in w.code(area, id).iter().filter(|i| i.opcode == 18).map(|i| i.source as u8) {
                    let way = format!("vej {} → {}", name(area), name(to));
                    if !words.contains(&way) {
                        words.push(way);
                    }
                }
            }
            _ => {}
        }
    }
    if changed.iter().any(|a| matches!(a, Atom::Object { area: 73, id: 9, there: false })) {
        words.insert(0, "Magister død, tronen væk".into());
    }
    match act {
        Some((1, 59, _)) => return "tæller til 12; så kommer felterne 1:36, 1:37, 1:55 og 1:56 frem".into(),
        Some((74, ..)) | Some((73, 3, _)) => return "ud til CAPTIVE (74): vundet".into(),
        Some((28, 10, _)) => return "åbner døren til PENTACLE VAULT (28:3 → 29)".into(),
        _ => {}
    }
    if words.is_empty() {
        let mut areas: Vec<u8> = changed.iter().filter_map(|a| if let Atom::Object { area, .. } = a { Some(*area) } else { None }).collect();
        areas.dedup();
        words.push(match (areas.as_slice(), changed.iter().any(|a| matches!(a, Atom::Moved { .. }))) {
            ([], true) => "sætter noget i bevægelse".into(),
            ([], false) => "mad eller tæller".into(),
            (areas, _) => format!("flytter ting i {}", areas.iter().map(|a| name(*a)).collect::<Vec<_>>().join(", ")),
        });
    }
    words.truncate(4);
    words.join("; ")
}

/// A saved route, played again: what each stage does, and when.
fn replay(g: &Game0, file: &str) -> Option<Value> {
    let w = &g.w;
    let text = std::fs::read_to_string(root().join("crates/freescape-data/tests").join(file)).ok()?;
    let route = Route::parse(&text).expect("route");
    let facts = Facts::new(w);
    let mut game = Game::new(w, route.princess);
    let mut stages: Vec<Value> = Vec::new();
    let mut least = game.strength();
    for (act, inputs) in &route.stages {
        let before = game.clone();
        let mut areas = vec![game.area(w)];
        for input in inputs {
            input.apply(w, &mut game, true, &mut Vec::new());
            least = least.min(game.strength());
            if areas.last() != Some(&game.area(w)) {
                areas.push(game.area(w));
            }
        }
        let changed = facts.changes(w, &before, &game);
        let mut stage = json!({"act": act_json(act), "title": title(g, Some(act), &changed), "areas": areas,
            "seconds": game.ticks() / 50, "strength": game.strength(), "inputs": inputs.len(),
            "spirits": game.var(28), "times": 1});
        // The same deed again is one line
        let same = |l: &&mut Value| l["act"] == stage["act"] && areas.len() == 1;
        if let Some(last) = stages.last_mut().filter(same) {
            stage["times"] = (last["times"].as_u64().unwrap() + 1).into();
            stage["inputs"] = (last["inputs"].as_u64().unwrap() + inputs.len() as u64).into();
            stage["areas"] = last["areas"].clone();
            *last = stage;
        } else {
            stages.push(stage);
        }
    }
    Some(json!({"file": format!("crates/freescape-data/tests/{file}"), "princess": route.princess,
        "won": game.ending() == Some(Ending::Won), "seconds": game.ticks() / 50, "strength": game.strength(),
        "least_strength": least, "spirits": game.var(28), "stages": stages}))
}

/// Which goals of a route cannot be done without which others, by the scripts alone.
fn needs(w: &World, princess: bool, base: &HashSet<Ban>, goals: &[Act]) -> Vec<Vec<usize>> {
    let start = Game::new(w, princess);
    let needs = std::sync::Mutex::new(vec![BTreeSet::new(); goals.len()]);
    let all = Limit::new(w, &start, base);
    let jobs: Vec<usize> = (0..goals.len()).collect();
    spread(&jobs, &|&i| {
        let mut bans = base.clone();
        bans.extend(ban_code(w, goals[i]));
        let left = Limit::new(w, &start, &bans);
        let mut needs = needs.lock().unwrap();
        for (j, goal) in goals.iter().enumerate().filter(|(j, g)| *j != i && all.ran.contains(g)) {
            if !left.ran.contains(goal) {
                needs[j].insert(i);
            }
        }
    });
    let needs = needs.into_inner().unwrap();
    // Leave out what follows from the rest
    needs.iter().map(|n| n.iter().copied().filter(|i| !n.iter().any(|k| k != i && needs[*k].contains(i))).collect()).collect()
}

/// A route with the goals that matter, each once, and what they need.
fn goals_json(g: &Game0, route: &Value, princess: bool, base: &HashSet<Ban>) -> Value {
    let mut goals: Vec<Act> = Vec::new();
    let mut nodes: Vec<Value> = Vec::new();
    for stage in route["stages"].as_array().unwrap() {
        let act = act_from(&stage["act"]);
        let title = stage["title"].as_str().unwrap();
        if act.1 == 0 || title.starts_with("mad eller") {
            continue;
        }
        match goals.iter().position(|a| *a == act) {
            Some(i) => nodes[i] = stage.clone(),
            None => {
                goals.push(act);
                nodes.push(stage.clone());
            }
        }
    }
    let needs = needs(&g.w, princess, base, &goals);
    let start = Game::new(&g.w, princess);
    let must = std::sync::Mutex::new(vec![false; goals.len()]);
    spread(&(0..goals.len()).collect::<Vec<_>>(), &|&i| {
        let mut bans = base.clone();
        bans.extend(ban_code(&g.w, goals[i]));
        let needed = !Limit::allows_win(&g.w, &start, &bans);
        must.lock().unwrap()[i] = needed;
    });
    let must = must.into_inner().unwrap();
    nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            json!({"act": n["act"], "title": n["title"], "seconds": n["seconds"], "needs": needs[i], "must": must[i]})
        })
        .collect()
}

fn act_from(v: &Value) -> Act {
    let on = match v["how"].as_str().unwrap() {
        "gå" => Condition2::Collided,
        "skyd" => Condition2::Shot,
        "tid" => Condition2::Timeout,
        _ => Condition2::Activated,
    };
    (v["area"].as_u64().unwrap() as u8, v["object"].as_u64().unwrap() as u8, on)
}

/// A way in words: from an entrance, by a deed, to an area.
fn way_text(g: &Game0, v: &Value) -> String {
    let name = |v: &Value| {
        let a = v.as_u64().unwrap() as u8;
        format!("{} ({a})", g.names.get(&a).map_or("?", |n| n.as_str()))
    };
    let act = &v["act"];
    if act.is_null() {
        format!("{} → {}", name(&v["area"]), name(&v["to"]))
    } else if v["to"] == v["area"] {
        format!("{}: {} {} kan bruges", name(&v["area"]), act["how"].as_str().unwrap(), act["object"])
    } else {
        format!("{} → {} ved {} {}", name(&v["area"]), name(&v["to"]), act["how"].as_str().unwrap(), act["object"])
    }
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], |v| v.as_slice())
}

/// Join the parts of docs/blockades.json with the replayed routes, and write the documents.
fn docs(g: &Game0) {
    let path = root().join("docs/blockades.json");
    let read = || -> Value { serde_json::from_slice(&std::fs::read(&path).expect("run the other parts first")).unwrap() };
    let name = |a: u64| format!("{} ({a})", g.names.get(&(a as u8)).map_or("?", |n| n.as_str()));
    let names = |v: &Value| list(v).iter().map(|a| name(a.as_u64().unwrap())).collect::<Vec<_>>().join(", ");
    let act_text = |v: &Value| {
        format!("{} {}:{} {}", g.names[&(v["area"].as_u64().unwrap() as u8)], v["area"], v["object"], v["how"].as_str().unwrap())
    };
    let clock = |v: &Value| format!("{}:{:02}", v.as_u64().unwrap() / 60, v.as_u64().unwrap() % 60);

    let mut routes = Map::new();
    for (key, file, label, about) in [
        ("prince", "route_prince.txt", "Prinsen", "Prinsens rute uden genvejen under start."),
        ("princess", "route_princess.txt", "Prinsessen", "Prinsessens rute uden genvejen under start."),
        ("hatch", "route_hatch.txt", "Skaberens genvej", "Prinsen bruger 1:59 tolv gange og får alle nøgler ved 1:55."),
        ("edge", "route_edge.txt", "Dørkanten", "Prinsens rute uden at skyde 53:20 væk: han går ind til 61 ved kanten af døren 53:7."),
    ] {
        let Some(mut route) = replay(g, file) else { continue };
        let princess = route["princess"] == true;
        let base = if key == "hatch" { HashSet::new() } else { hatch_shut() };
        route["goals"] = goals_json(g, &route, princess, &base);
        route["label"] = label.into();
        route["about"] = about.into();
        println!("{key}: won {} in {}, strength {}", route["won"], clock(&route["seconds"]), route["strength"]);
        routes.insert(key.into(), route);
    }
    save("routes", Value::Object(routes));
    let mut all = read();
    // What a search found no way around may be proven, and a part of the same thing is no other way
    for hero in ["prince", "princess", "hatch"] {
        let start = Game::new(&g.w, hero == "princess");
        let base = if hero == "hatch" { HashSet::new() } else { hatch_shut() };
        for x in all[format!("ways_{hero}")]["set"].as_array_mut().into_iter().flatten() {
            let act = act_from(&x["act"]);
            let mut bans = base.clone();
            bans.extend(ban_code(&g.w, act));
            if x["kind"] != "spirit" && !Limit::allows_win(&g.w, &start, &bans) {
                x["kind"] = "data".into();
            }
        }
        let ways = all[format!("ways_{hero}")].clone();
        save(&format!("ways_{hero}"), ways);
    }
    // In the order they are to be read
    let routes: BTreeMap<String, &Value> = (["prince", "princess", "hatch", "edge"].iter().enumerate())
        .filter_map(|(i, k)| all["routes"].get(*k).map(|r| (format!("{i}_{k}"), r)))
        .collect();
    let bounds = &all["data"]["bounds"];
    let shut = &bounds[0]["shut"];

    // Every deed that changed a way, with the conditions of its script
    let mut gates: Vec<Value> = Vec::new();
    for hero in ["prince", "princess"] {
        for leg in list(&all[format!("gates_{hero}")]["legs"]) {
            let act = &leg["act"];
            if act.is_null() || gates.iter().any(|x| x["act"] == *act && x["changed"] == leg["changed"]) {
                continue;
            }
            let texts = |v: &Value| {
                let mut texts: Vec<String> = list(v).iter().map(|v| way_text(g, v)).collect();
                texts.sort();
                texts.dedup();
                texts
            };
            let changed: Vec<Atom> = list(&leg["changed"]).iter().filter_map(atom_from).collect();
            let mut guards: Vec<String> = Vec::new();
            for c in list(&all["data"]["changes"]) {
                let same = c["area"] == act["area"] && c["object"] == act["object"] && c["how"] == act["how"];
                for text in list(&c["guards"]).iter().filter(|_| same).map(|t| t.as_str().unwrap().to_string()) {
                    if !guards.contains(&text) {
                        guards.push(text);
                    }
                }
            }
            // Counted again: the areas may be from a run with an older idea of what is shut
            let mut lost = list(&leg["lost"]).to_vec();
            if !lost.is_empty() {
                let mut bans = hatch_shut();
                let act = act_from(act);
                bans.extend(ban_code(&g.w, act));
                let left = Limit::new(&g.w, &Game::new(&g.w, hero == "princess"), &bans);
                lost.retain(|a| !left.areas.contains(&(a.as_u64().unwrap() as u8)));
            }
            // A deed that has to be done many times is shown as it is the last time
            let again = |x: &mut Value| x["act"] == *act && list(&x["opens"]).is_empty() && list(&x["closes"]).is_empty();
            let _ = gates.pop_if(again);
            gates.push(json!({"act": act, "title": title(g, Some(&act_from(act)), &changed), "opens": texts(&leg["opens"]),
                "closes": texts(&leg["closes"]), "guards": guards, "lost": lost, "changed": leg["changed"], "hero": hero}));
        }
    }
    let real = |x: &&Value| {
        let way = |v: &Value| list(v).iter().any(|t| t.as_str().unwrap().contains('→'));
        way(&x["opens"]) || way(&x["closes"]) || !list(&x["lost"]).is_empty()
    };
    let tried: BTreeSet<(u64, u64)> = (gates.iter().flat_map(|x| list(&x["changed"])))
        .filter_map(|c| Some((c["area"].as_u64()?, c["object"].as_u64()?)))
        .collect();

    // Markdown
    let mut md = String::new();
    let answer = ANSWER;
    md += &format!("# Castle Master: blokader, delmål og ruter\n\n*Lavet af `examples/route_solver.rs`. Ret ikke i hånden.*\n\n{answer}\n");
    md += "\n## Ruterne, som de er afspillet\n\n| Rute | Vundet | Tid | Styrke mindst / til sidst | Ånder med Magister | Fil |\n|---|---|---|---|---|---|\n";
    for r in routes.values() {
        md += &format!("| {} | {} | {} | {} / {} | {} | `{}` |\n", r["label"].as_str().unwrap(),
            if r["won"] == true { "ja" } else { "nej" }, clock(&r["seconds"]), r["least_strength"], r["strength"], r["spirits"], r["file"].as_str().unwrap());
    }
    md += "\n## Hvad der ikke kan undværes\n\nBevist af scripts alene (uden geometri, bortset fra de to forbehold under Metode): forbyd punktet, og areal 74 kan ikke nås. En handling står for alle objekter i arealet, der kører samme script: 45:38 er 45:35 til 45:38, 29:2 er også 29:16 til 29:18, og 28:11 er 28:11 til 28:14. Én af dem er nok.\n";
    for b in list(bounds) {
        let hero = if b["princess"] == true { "Prinsessen" } else { "Prinsen" };
        for (part, text) in [("shut", "uden genvejen 1:59"), ("open", "med genvejen 1:59")] {
            let p = &b[part];
            md += &format!("\n### {hero}, {text}\n\n- Arealer: {}\n- Bits (1–10 nøgler, 12–16 og 22–26 pentacles): {}\n- Handlinger: {}\n- Ånder: {} findes ud over Magister. Uden én af dem kan spillet vindes i {} af {} tilfælde; uden to i {}.\n",
                names(&p["areas"]), list(&p["bits"]).iter().map(|b| b.to_string()).collect::<Vec<_>>().join(", "),
                list(&p["acts"]).iter().map(act_text).collect::<Vec<_>>().join("; "),
                list(&p["spirits"]).len(), p["wins_without_one"], list(&p["spirits"]).len(), p["wins_without_two"]);
        }
    }
    md += "\n### Tvungne rækkefølger (prinsen, uden genvejen)\n\nDen første skal ske før den anden; det følger af scripts.\n\n";
    // Without the pairs that follow from two others
    let pairs = list(&shut["before"]);
    let follows = |p: &Value| pairs.iter().any(|q| q[0] == p[0] && q[1] != p[1] && pairs.iter().any(|r| r[0] == q[1] && r[1] == p[1]));
    for p in pairs.iter().filter(|p| !follows(p)) {
        md += &format!("- {} før {}\n", act_text(&p[0]), act_text(&p[1]));
    }
    for hero in ["prince", "princess", "hatch"] {
        let v = &all[format!("ways_{hero}")];
        if v["won"] != true {
            continue;
        }
        let who = match hero { "prince" => "prinsen", "princess" => "prinsessen", _ => "med genvejen 1:59" };
        md += &format!("\n## Delmål og andre måder: {who}\n\nRuten er skåret ned: enhver handling, resten kan klare sig uden, er taget ud. For hver af de andre er det prøvet at forbyde den og søge efter en anden vej blandt alle kendte handlinger.\n\n| Handling | Første ting, der ikke kan gøres uden | Kan den undværes? |\n|---|---|---|\n");
        for x in list(&v["set"]) {
            let stops = if x["stops"].is_null() { String::new() } else { act_text(&x["stops"]) };
            let instead = list(&x["instead"]).iter().map(act_text).collect::<Vec<_>>().join("; ");
            let answer = match x["kind"].as_str().unwrap() {
                "data" => "nej (bevist af data)".into(),
                "spirit" => "ånd eller Magister: højst én af de 26 kan springes over".into(),
                "one spirit" if instead.is_empty() => "ja, hvis den ånd springes over".into(),
                "one spirit" => format!("ja, hvis den ånd springes over, eller med noget af: {instead}"),
                "other way" if instead.is_empty() && !list(&x["missed"]).is_empty() => {
                    let missed: Vec<String> = list(&x["missed"]).iter().map(act_text).collect();
                    format!("ja; så falder også væk: {}", missed.join("; "))
                }
                "other way" if instead.is_empty() => "ja, resten kan gøres uden, evt. i en anden rækkefølge".into(),
                "other way" => format!("ja, med noget af: {instead}"),
                "untried" => "ikke prøvet (tidsgrænsen)".into(),
                _ if WON_WITHOUT.contains(&(hero, act_from(&x["act"]))) => {
                    "ja: den uafhængige søgning vandt uden (se Metode; ikke gemt som rute)".into()
                }
                _ if x["rechecked"] == true => {
                    let mut missed: Vec<String> = Vec::new();
                    for text in list(&x["missed"]).iter().filter(|a| a["area"] != 73).map(act_text) {
                        if !missed.contains(&text) {
                            missed.push(text);
                        }
                    }
                    if missed.len() > 6 {
                        let more = format!("og {} til", missed.len() - 5);
                        missed.truncate(5);
                        missed.push(more);
                    }
                    format!("ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke {})", missed.join("; "))
                }
                _ => format!("ikke afgjort: søgningen fandt ingen vej (fast rækkefølge; stopper ved {})", act_text(&x["stuck"])),
            };
            md += &format!("| {} | {stops} | {answer} |\n", act_text(&x["act"]));
        }
        let dropped: Vec<String> = list(&v["dropped"]).iter().map(act_text).collect();
        md += &format!("\nTaget ud, fordi resten klarer sig uden: {}.\n", dropped.join("; "));
    }
    md += "\n## Blokader, der ændrer hvor man kan gå\n\nHver handling er prøvet i reglerne: arealerne, den rører, er gennemsøgt fra alle indgange før og efter.\n\n| Hvor | Hvad | Åbner | Lukker | Betingelser | Uden den er disse umulige |\n|---|---|---|---|---|---|\n";
    for x in gates.iter().filter(real) {
        let text = |k: &str| {
            let all: Vec<&str> = list(&x[k]).iter().map(|t| t.as_str().unwrap()).collect();
            let more = if all.len() > 6 { format!(" og {} til", all.len() - 6) } else { String::new() };
            format!("{}{more}", all.iter().take(6).copied().collect::<Vec<_>>().join("<br>"))
        };
        md += &format!("| {} | {} | {} | {} | {} | {} |\n", act_text(&x["act"]), x["title"].as_str().unwrap(), text("opens"), text("closes"), text("guards"), names(&x["lost"]));
    }
    md += "\n## Handlinger uden betydning for vejen\n\nPrøvet på samme måde; ingen udgang kom til eller forsvandt.\n\n";
    for x in gates.iter().filter(|x| !real(x)) {
        md += &format!("- {}: {}\n", act_text(&x["act"]), x["title"].as_str().unwrap());
    }
    md += "\n## Skjulte objekter\n\nAlt, der er skjult eller ødelagt i et nyt spil, og hvem der kan vise det. *Afprøvet* betyder, at en søgning har ændret det.\n\n| Objekt | Vises af | Afprøvet |\n|---|---|---|\n";
    for a in list(&all["data"]["areas"]) {
        for id in list(&a["hidden"]) {
            let by: Vec<String> = list(&all["data"]["changes"]).iter()
                .filter(|c| c["target"]["area"] == a["id"] && c["target"]["object"] == *id && matches!(c["op"].as_str(), Some("viser" | "skifter" | "starter")))
                .map(|c| {
                    let guards: Vec<&str> = list(&c["guards"]).iter().map(|t| t.as_str().unwrap()).collect();
                    format!("{}:{} {}{}", c["area"], c["by"].as_str().unwrap(), c["how"].as_str().unwrap(), if guards.is_empty() { String::new() } else { format!(" (hvis {})", guards.join(", ")) })
                }).collect();
            let mut by = by;
            by.dedup();
            let key = (a["id"].as_u64().unwrap(), id.as_u64().unwrap());
            md += &format!("| {} {}:{} | {} | {} |\n", a["name"].as_str().unwrap(), a["id"], id, if by.is_empty() { "ingen".into() } else { by.join("; ") }, if tried.contains(&key) { "ja" } else { "nej" });
        }
    }
    md += "\n## Blindgyder\n\n";
    md += DEAD_ENDS;
    md += "\n## Metode og forbehold\n\n";
    for text in LIMITS {
        md += &format!("- {text}\n");
    }
    let c = &all["check"];
    if !c.is_null() {
        md += &format!("- Kontrol med fint net: {} søgninger (areal × indgang × tilstand). Arealer, hvor det fine net ramte loftet: {}. Forskelle:\n", c["searched"], names(&c["cut"]));
        let mut seen = BTreeSet::new();
        for d in list(&c["differences"]) {
            let text = format!("  - {}: kun {} net: {}\n", d["state"].as_str().unwrap(), if d["only"] == "fin" { "fint" } else { "normalt" }, way_text(g, d));
            if seen.insert(text.clone()) {
                md += &text;
            }
        }
        let through: Vec<String> = list(&c["covered"]).iter().filter(|x| x["picks"] != 0).map(|x| format!("{}:{}", x["area"], x["object"])).collect();
        md += &format!("- Dækkede veje: {} rektangler er helt dækket af terninger ved start. Fra {} pladser kunne markøren ramme disse gennem dækket: {}.\n", list(&c["covered"]).len(),
            list(&c["covered"]).iter().map(|x| x["places"].as_u64().unwrap()).sum::<u64>(), if through.is_empty() { "ingen".into() } else { through.join(", ") });
    }
    md += "\n## Trin for trin\n";
    for r in routes.values() {
        md += &format!("\n### {}\n\n| Tid | Delmål | Vej | Styrke | Ånder |\n|---|---|---|---|---|\n", r["label"].as_str().unwrap());
        for s in list(&r["stages"]) {
            let way: Vec<String> = list(&s["areas"]).iter().map(|a| a.to_string()).collect();
            let times = if s["times"] == 1 { String::new() } else { format!(" ×{}", s["times"]) };
            md += &format!("| {} | {}{times} ({}:{} {}) | {} | {} | {} |\n", clock(&s["seconds"]), s["title"].as_str().unwrap(), s["act"]["area"], s["act"]["object"], s["act"]["how"].as_str().unwrap(), way.join(" → "), s["strength"], s["spirits"]);
        }
    }
    std::fs::write(root().join("docs/blockades.md"), md).unwrap();

    // The page
    let mut edges: BTreeMap<(u64, u64), bool> = BTreeMap::new();
    for way in list(&all["data"]["ways"]) {
        let guards = list(&way["guards"]);
        if way["how"] == "skyd" && (guards.iter().any(|t| t.as_str().unwrap().contains("stenrejse")) || way["area"] == 1) {
            continue;
        }
        let shut = way["hidden"] == true || !guards.is_empty();
        let edge = edges.entry((way["area"].as_u64().unwrap(), way["to"].as_u64().unwrap())).or_insert(true);
        *edge &= shut;
    }
    let edges: Vec<Value> = edges.into_iter().filter(|((a, b), _)| a != b).map(|((a, b), s)| json!([a, b, s])).collect();
    let first = routes.values().next();
    let tiles = json!([
        [first.map_or("?".into(), |r| clock(&r["seconds"])), "spilletid på prinsens rute"],
        ["10 af 10", "pentacles er nødvendige uden genvejen"], ["25 af 26", "ånder skal dø før Magister"],
        [list(&shut["areas"]).len().to_string(), "arealer kan ikke undværes"],
        [gates.iter().filter(real).count().to_string(), "handlinger ændrer vejen"]]);
    let data = json!({"names": g.names, "answer": answer.lines().next().unwrap_or(""), "tiles": tiles, "limits": LIMITS, "edges": edges,
        "must_areas": shut["areas"], "routes": routes, "gates": gates.iter().filter(real).collect::<Vec<_>>()});
    let page = PAGE.replace("/*DATA*/", &data.to_string().replace("</", "<\\/"));
    std::fs::write(root().join("docs/blockades.html"), page).unwrap();
    println!("docs/blockades.md, docs/blockades.html");
}

fn atom_from(v: &Value) -> Option<Atom> {
    let n = |k: &str| v[k].as_u64().map(|n| n as u8);
    if let Some(bit) = n("bit") {
        return Some(Atom::Bit { bit, set: v["set"] == true });
    }
    if let Some(var) = n("var") {
        return Some(Atom::Var { var, value: v["value"].as_i64()? as i32 });
    }
    let (area, id) = (n("area")?, n("object")?);
    if v["moved"] == true {
        return Some(Atom::Moved { area, id, at: [0; 3] });
    }
    Some(Atom::Object { area, id, there: v["there"] == true })
}

const ANSWER: &str = "\
Spillet kan vindes med begge helte, men ikke ad den korte kæde i planen. Efter de ti pentacles, 28:10, 28:3, nøgle 3 i 29 og døren 73:17 er udgangen 73:3 synlig, men man kan ikke nå den: Magisters trone (73:9) fylder hullet mellem to mure, der er 17 celler høje, og man klatrer højst 16.

Tronen forsvinder kun, når Magister dør. Hans script er `73:14 S: IFGTEQ(28,25) ADDVAR(10,1) IFLTEQ(10,42) … ELSE ADDVAR(28,1) DESTROY(7) DESTROY(8) DESTROY(9) …`: mindst 25 ånder skal være dræbt, og så skal han rammes 43 gange. Der er præcis 26 andre ånder i spillet, så højst én kan springes over. Det var den logik, der manglede.

Der er én anden vej: brug 1:59 under start tolv gange (`1:59 A: ADDVAR(16,1) VARNOTEQ(16,12) VIS(36) VIS(37) VIS(55) VIS(56)`). Et skud på 1:55 giver alle nøgler, et skud på 1:37 fører til 65, og 1:56 giver alle ti pentacles. En spiller kan nå dem fra start. Så falder pentacles, vault og de fleste låse væk, men ikke ånderne og Magister.

Den ene af de ti pentacles (bit 14) ligger forskellige steder: prinsen skal have 94:5 i CAVERN, prinsessen 17:11 i KITCHEN. Det bestemmer scripts ved indgangen: `94: BITNOTEQ(32,0) VIS(5) … ELSE … INVIS(5)` og `17: BITNOTEQ(32,1) VIS(11) … ELSE … INVIS(11)`. Bit 32 er helten.

En af låsene er ikke tæt: terningen 53:18 dækker døren 53:7 til JUNK ROOM (61), men kanten af døren kan røres ved siden af terningen (`53:7 C: GOTO(61,1)`). Stenene 53:20 behøver derfor ikke at blive skudt væk. Døren 15:13 til GREAT HALL (6) er heller ikke tæt: inde i hjørnet mellem døren og muren kan fladen bag den (`15:6 C: GOTO(6,2)`) røres, uden at 15:14 bruges.
";

/// Deeds [`recheck`] found no way around, but an independent search did: the same planner from the
/// saved route's state before the deed, with random moves where it stops, and full strength.
const WON_WITHOUT: &[(&str, Act)] = &[("prince", (15, 14, Condition2::Activated))];

const DEAD_ENDS: &str = "\
- OUBLIETTE (97), via 8:21, 11:11 og 89:6: ingen udgang i data.
- Fængselsarealerne 84, 93, 94, 95 og 96 nås ved fald, der koster 2 i styrke. Vejen op igen går gennem 31, og 31:7 åbner den faste vej 31 → 10.
- Klokken: måleren når 64 efter 62 minutter uden dræbte ånder. Hver dræbt ånd sænker den, så ruterne har god tid.
- Tre pentacles kan kun nås ved at falde ned fra et bestemt sted: 96:3 fra 1:54, 95:3 fra 83:14 og prinsens 94:5 fra 27:23, når badet 27:20 er tømt. Fra gangene er de spærret (normalt og fint net). 1:54 åbnes af stenen 1:51–1:53, som kræver styrke 23. Er styrken lavere, skal der spises først.
- Areal 74 er slutningen. Der er ingen vej tilbage, og ingen er nødvendig.
";

const LIMITS: &[&str] = &[
    "Et ja er sikkert: ruterne er afspillet fra et nyt spil med ruteprogrammets input (løb, kig, brug, kast), med uret i gang og uden at flytte spilleren på anden måde.",
    "Tiden er regnet med løb uden pauser og med drejninger, der ikke tager tid. Et menneske bruger mere.",
    "Et nej fra data (afsnittet \"Hvad der ikke kan undværes\") regner med, at alt, der kan ske, sker. Det bruger to ting, der ikke står i scripts: at 73:3 er spærret, mens tronen 73:9 står, og at et objekt, hvor faste terninger fylder alle celler rundt om det, hjørnerne med, ikke kan røres eller rammes.",
    "En dør med en terning foran er ikke altid lukket: spilleren har en radius på 10/64 celle, og kanten af døren ved siden af terningen tæller som berøring. Sådan kommer man fra 53 til 61 (dør 53:7) uden at sprænge 53:18. Det følger af bevægelseskoden og er afspillet med input, men ikke prøvet i det originale DOS-spil. Døren 15:13 giver efter på samme måde i hjørnet, også med de oprindelige skridt og drejninger på 5 grader. Med drejninger på 10 grader blev det ikke set i en kort søgning.",
    "Beviset fra data regner ikke med scripts, der kører ved indgangen til et areal, og kan derfor ikke se, at pentacle 14 er bundet til helten. Det er vist af søgningen.",
    "At 73:3 er spærret, er et søgeresultat: normalt net, fint net og net på én enhed nåede alle højst x = 95,9, og muren står ved 96. Alle tre søgninger blev færdige. Det gælder kun, fordi reglerne er rettet: en uafhængig søgning med tilfældige bevægelser gik først gennem muren ved tronen og gennem muren foran 28:3 og vandt uden at dræbe Magister. Går man næsten parallelt med en mur, kan man ende én enhed for dybt, og så regner bevægelseskoden muren for at ligge bag spilleren. ScummVM's kode gør det samme. `CellMovement::keep_out` stopper det nu; det er altså en bevidst afvigelse fra ScummVM. Efter rettelsen kom samme søgning ikke igennem de to steder.",
    "Rettelsen dækker bevægelser på ét gulv. Med lange dele på 0,1 s (kun mulige ved virkelige hovedbevægelser i VR) eller med de oprindelige skridt i løb næsten langs en akse kan spilleren stadig blive kastet ud af rummet i et fald. Med spillets faste trin på 0,02 s er det ikke set.",
    "Et forbud mod en handling gælder også de objekter i samme areal, der kører samme script med EXECUTE, fx 45:35 til 45:38. Ellers ville en anden del af samme genstand se ud som en anden vej.",
    "'Ikke afgjort' er ikke et nej. En uafhængig søgning med tilfældige bevægelser og fri retning nåede flere af de handlinger, der står som ikke nået. Fra prinsens rute lige før 15:14 vandt den uden 15:14, med alle 27 ånder. Den brugte fuld styrke, og 1:59 var forbudt. Uden 13:23, 13:30, 13:32, 17:29 og 33:11 stoppede den efter 8 til 20 minutter uden at vinde. De øvrige blev ikke prøvet på den måde. Kun 'nej (bevist af data)' er et nej.",
    "'Ja, med noget af' nævner de ekstra handlinger, søgningen gjorde. De er ikke alle nødvendige.",
    "Søgningen er begrænset af nettet: ét sted beholdes pr. rum på 8 verdensenheder, eller en celle, hvor den er større (en celle er 32/skala enheder), med 8 retninger. Fint net: 3 enheder eller en halv celle, med 16 retninger. Smalle åbninger kan være overset. JUNK ROOM (61) krævede fint net. Den sidste kontrol af hvert nej brugte også fint net i 15, 20, 24 og 53, hvor de to net gav forskellige svar. For de handlinger på prinsens og prinsessens ruter, som 19, 23 og 103 har betydning for, blev det gjort en gang til med fint net også dér.",
    "Kravling er kun søgt overalt i de frie søgninger. I søgninger efter bestemte handlinger er den kun med i arealerne 17, 19, 27, 45, 61 og 83.",
    "En handling kan være taget ud, fordi en anden på vejen gør det samme: 1:52 er taget ud, fordi det at gå ind i stenen 1:51 kører samme script.",
    "Tabellerne over andre måder er regnet uden ur og med fuld styrke. De siger, hvad låsene tillader, ikke at hver variant er afspillet i tide.",
    "Et eksempel på forskellen: tabellen siger, at skuddet på vindebroen (1:28) kan undværes, fordi stenen 1:51 åbner et fald til fangehullet og vejen 31 → 10. Stenen kræver styrke 23 (`1:51 C: IFGTEQ(29,23)`). Uden for borgen er 4:3 den eneste mad, søgningen kan nå, og den giver kun 19. I praksis skal vindebroen altså ned, når 1:59 ikke bruges. Begge helte er prøvet.",
    "Styrke er sat til fuld (24) i søgningen. Ruterne selv er afspillet med rigtig styrke.",
    "Åbner og lukker er målt fra de indgange, som scripts fører til, i den tilstand, søgningen var nået til. En anden rækkefølge kan give andre linjer.",
    "Tabellen over blokader er målt for prinsen. Prinsessen er kun undersøgt i ruten, i beviset fra data og i tabellen over delmål.",
    "Bit 21 og spøgelsernes dele skifter hele tiden og er ikke en del af tilstanden. Spøgelser kan stå et andet sted end i søgningen; ruteprogrammet sigter igen, når det er fremme.",
    "REDRAW og DELAY tager ingen tid i regelmodellen.",
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let g = load();
    let princess = args.get(1).is_some_and(|h| h == "1");
    let hero = match args.get(1).map(String::as_str) {
        Some("1") => "princess",
        Some("2") => "hatch",
        _ => "prince",
    };
    match args.first().map(String::as_str) {
        Some("data") => save("data", data(&g)),
        Some("docs") => docs(&g),
        Some("check") => save("check", check(&g)),
        Some(part @ ("gates" | "ways" | "recheck")) => {
            let path = root().join(format!("crates/freescape-data/tests/route_{hero}.txt"));
            let text = std::fs::read_to_string(path).expect("a saved route");
            let mut goals: Vec<Act> = Route::parse(&text).unwrap().stages.iter().map(|s| s.0).collect();
            let how = |h: &str| match h {
                "a" => Condition2::Activated,
                "s" => Condition2::Shot,
                "c" => Condition2::Collided,
                _ => Condition2::Timeout,
            };
            // More deeds to look among, as area:object:a|s|c|t
            // A deed tried twice on the way; only what is shot, and 1:59 that counts to 12, is done again
            let mut seen = HashSet::new();
            goals.retain(|a| seen.insert(*a) || a.2 == Condition2::Shot || (a.0, a.1) == (1, 59));
            // The drive crosses this room while the clock runs; the search has to wait for the platform
            if let Some(at) = goals.iter().rposition(|a| [(67, 12, Condition2::Activated), (65, 24, Condition2::Activated)].contains(a)) {
                goals.insert(at + 1, (67, 0, Condition2::Timeout));
            }
            let mut others: Vec<Act> = Vec::new();
            for arg in args.iter().skip(2) {
                let a: Vec<&str> = arg.trim_start_matches('-').split(':').collect();
                let act = (a[0].parse().unwrap(), a[1].parse().unwrap(), how(a[2]));
                if arg.starts_with('-') {
                    goals.retain(|a| *a != act);
                } else {
                    others.push(act);
                }
            }
            let base = if hero == "hatch" { HashSet::new() } else { hatch_shut() };
            let value = match part {
                "recheck" => {
                    let path = json_path();
                    let all: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
                    let mut ways = all[format!("ways_{hero}")].clone();
                    recheck(&g, princess, &mut ways, &others, &base);
                    return save(&format!("ways_{hero}"), ways);
                }
                "gates" => gates(&g, princess, &goals, &others),
                _ => ways_to_win(&g, princess, &goals, &others, &base),
            };
            save(&format!("{part}_{hero}"), value);
        }
        _ => eprintln!("route_solver data | check | gates <hero> | ways <hero> | recheck <hero> | docs; a hero is 0 or 1, or 2 for ways with the hatch, and gates and ways take more deeds as area:object:a|s|c|t, or with - in front to leave one out"),
    }
}

fn json_path() -> PathBuf {
    std::env::var("ROUTE_JSON").map_or(root().join("docs/blockades.json"), PathBuf::from)
}

/// Put a part into docs/blockades.json, or into the file named by ROUTE_JSON.
fn save(part: &str, value: Value) {
    let path = json_path();
    let mut all: Map<String, Value> =
        std::fs::read(&path).ok().and_then(|f| serde_json::from_slice(&f).ok()).unwrap_or_default();
    all.insert(part.into(), value);
    std::fs::write(&path, serde_json::to_string(&all).unwrap()).unwrap();
    println!("{part} -> {}", path.display());
}

const PAGE: &str = r##"<!doctype html>
<html lang="da"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Castle Master: blokader og ruter</title>
<style>
:root{--bg:#f6f4ef;--card:#fff;--ink:#23211c;--dim:#6b665b;--line:#d9d4c7;--must:#8a2f1d;--mustbg:#fbe9e4;--way:#1f5f7a;--waybg:#e3f0f5;--ok:#2f6b3a;--pick:#c98a00}
@media(prefers-color-scheme:dark){:root{--bg:#171613;--card:#211f1b;--ink:#ece7db;--dim:#a39c8c;--line:#3a372f;--must:#ff9d86;--mustbg:#3b211b;--way:#8fcbe4;--waybg:#1b2f38;--ok:#8fd19c;--pick:#ffc64a}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.5 system-ui,sans-serif}
main{max-width:1080px;margin:0 auto;padding:16px}h1{font-size:1.6rem;line-height:1.2;margin:.4em 0}h2{font-size:1.2rem;margin:2em 0 .4em}
p{max-width:70ch}.dim{color:var(--dim)}small{color:var(--dim)}
nav{display:flex;gap:12px;flex-wrap:wrap;font-size:.9rem}a{color:var(--way)}
.tiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:10px;margin:14px 0}
.tile{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:10px 12px}.tile b{display:block;font-size:1.45rem;font-variant-numeric:tabular-nums}
.graph{position:relative;margin:8px 0}.graph svg{position:absolute;inset:0;width:100%;height:100%;pointer-events:none}
.row{display:flex;flex-wrap:wrap;gap:8px;justify-content:center;margin:0 0 26px;position:relative}
.chip{font:inherit;font-size:.8rem;line-height:1.25;text-align:left;color:inherit;background:var(--card);border:1px solid var(--line);border-radius:8px;padding:6px 9px;max-width:210px;cursor:pointer}
.chip b{display:block;font-size:.72rem;color:var(--dim);font-weight:600}.chip.must{border-color:var(--must);background:var(--mustbg)}
.chip.way{border-color:var(--way);background:var(--waybg)}.chip.off{opacity:.28}.chip.sel{outline:3px solid var(--pick)}
.map .chip{padding:4px 7px;font-size:.72rem}.map .row{gap:5px;margin-bottom:18px}
.key span{display:inline-block;margin-right:14px;font-size:.85rem}.key i{display:inline-block;width:12px;height:12px;border-radius:3px;border:1px solid var(--line);vertical-align:-1px;margin-right:5px}
.tabs button,input{font:inherit;padding:7px 12px;border:1px solid var(--line);border-radius:8px;background:var(--card);color:inherit;margin:0 6px 8px 0}
.tabs button[aria-pressed=true]{border-color:var(--way);background:var(--waybg)}
ol.route{list-style:none;padding:0;margin:0}ol.route li{display:grid;grid-template-columns:64px 1fr;gap:10px;border-top:1px solid var(--line);padding:7px 0}
ol.route time{font-variant-numeric:tabular-nums;color:var(--dim)}details{background:var(--card);border:1px solid var(--line);border-radius:8px;margin:6px 0;padding:8px 12px}summary{cursor:pointer}
details ul{margin:.4em 0;padding-left:1.2em}.info{min-height:3em}
</style></head><body><main>
<h1>Castle Master: blokader, delmål og ruter</h1>
<p id="answer"></p>
<nav><a href="#chain">Kæden</a><a href="#route">Ruten</a><a href="#map">Kortet</a><a href="#gates">Blokaderne</a><a href="#limits">Forbehold</a></nav>
<div class="tiles" id="tiles"></div>
<section id="chain"><h2>Kæden til målet</h2>
<p class="dim">Hvert felt er et delmål på ruten. En streg nedad betyder, at det nederste ikke kan lade sig gøre uden det øverste ifølge spillets scripts alene. Tryk på et felt for at se, hvad det kræver, og hvad det giver adgang til.</p>
<div class="tabs" id="heroes"></div>
<p class="key"><span><i style="background:var(--mustbg);border-color:var(--must)"></i>kan ikke undværes</span><span><i style="background:var(--card)"></i>har alternativer eller kræves af geometrien</span></p>
<p class="info" id="chaininfo"></p><div class="graph" id="goals"></div></section>
<section id="route"><h2>Ruten, som den er afspillet</h2><p class="dim" id="routeinfo"></p><ol class="route" id="stages"></ol></section>
<section id="map"><h2>Kortet</h2><p class="dim">Alle arealer, lagt i lag efter hvor mange døre de ligger fra start. Farvede arealer besøges på ruten. Tryk på et areal for at se udgangene.</p>
<p class="info" id="mapinfo"></p><div class="graph map" id="areas"></div></section>
<section id="gates"><h2>Blokaderne</h2><p class="dim">Hver handling er prøvet i reglerne: hvad kan spilleren nå fra arealets indgange før og efter?</p>
<input id="filter" placeholder="Søg areal eller nummer" aria-label="Søg"><div id="gatelist"></div></section>
<section id="limits"><h2>Forbehold</h2><ul id="limitlist"></ul></section>
</main><script>
const D=/*DATA*/;
const $=i=>document.getElementById(i),el=(t,c,x)=>{const e=document.createElement(t);if(c)e.className=c;if(x!=null)e.textContent=x;return e};
const name=a=>(D.names[a]||'?')+' ('+a+')',clock=s=>Math.floor(s/60)+':'+String(s%60).padStart(2,'0');
$('answer').textContent=D.answer;for(const [v,t] of D.tiles){const e=el('div','tile');e.append(el('b','',v),t);$('tiles').append(e)}
for(const t of D.limits)$('limitlist').append(el('li','',t));
// Chips in layers with lines between them; tapping one shows what it hangs together with
function graph(box,nodes,info){box.textContent='';const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');box.append(svg);
 const rows=[];nodes.forEach((n,i)=>{(rows[n.layer]=rows[n.layer]||el('div','row')).append(n.e=el('button','chip '+(n.cls||'')));n.e.append(el('b','',n.head),n.text);n.e.onclick=()=>pick(sel===i?-1:i)});
 rows.forEach(r=>box.append(r));let sel=-1;
 const near=i=>{const s=new Set([i]);const walk=(k,f)=>f(k).forEach(j=>{if(!s.has(j)){s.add(j);if(box.id==='goals')walk(j,f)}});walk(i,k=>nodes[k].from);walk(i,k=>nodes.map((n,j)=>n.from.includes(k)?j:-1).filter(j=>j>=0));return s};
 function pick(i){sel=i;const s=i<0?null:near(i);nodes.forEach((n,j)=>{n.e.classList.toggle('off',!!s&&!s.has(j));n.e.classList.toggle('sel',j===i)});info(i);draw(s)}
 function draw(s){const o=box.getBoundingClientRect();svg.textContent='';nodes.forEach((n,j)=>n.from.forEach(k=>{if(box.id!=='goals'&&!(s&&(j===sel||k===sel)))return;if(s&&!(s.has(j)&&s.has(k)))return;
  const a=nodes[k].e.getBoundingClientRect(),b=n.e.getBoundingClientRect(),x1=a.left+a.width/2-o.left,y1=a.bottom-o.top,x2=b.left+b.width/2-o.left,y2=b.top-o.top,m=(y1+y2)/2;
  const p=document.createElementNS('http://www.w3.org/2000/svg','path');p.setAttribute('d',`M${x1} ${y1}C${x1} ${m} ${x2} ${m} ${x2} ${y2}`);p.setAttribute('fill','none');p.setAttribute('stroke',s?'var(--pick)':'var(--line)');p.setAttribute('stroke-width',s?2.5:1.5);svg.append(p)}))}
 new ResizeObserver(()=>draw(sel<0?null:near(sel))).observe(box);info(-1);draw(null)}
function show(h){const r=D.routes[h];[...$('heroes').children].forEach(b=>b.setAttribute('aria-pressed',b.dataset.h===h));
 const nodes=r.goals.map(g=>({head:g.act.area+':'+g.act.object+' '+g.act.how+' · '+D.names[g.act.area],text:g.title,cls:g.must?'must':'',from:g.needs,layer:0}));
 const depth=i=>nodes[i].from.reduce((m,k)=>Math.max(m,depth(k)+1),0);nodes.forEach((n,i)=>n.layer=depth(i));
 graph($('goals'),nodes,i=>$('chaininfo').textContent=i<0?r.about:nodes[i].text+'. Sker efter '+clock(r.goals[i].seconds)+' på ruten.'+(nodes[i].from.length?' Kræver: '+nodes[i].from.map(k=>nodes[k].text).join(' + ')+'.':' Kræver intet andet ifølge scripts.'));
 $('routeinfo').textContent=r.stages.length+' trin, '+clock(r.seconds)+' på uret, styrke mindst '+r.least_strength+' og til sidst '+r.strength+'. Fil: '+r.file;
 const l=$('stages');l.textContent='';for(const s of r.stages){const li=el('li'),d=el('div');d.append(el('div','',s.title+(s.times>1?' ×'+s.times:'')),el('small','',s.areas.map(name).join(' → ')+' · '+s.act.object+' '+s.act.how+' · styrke '+s.strength+' · ånder '+s.spirits));li.append(el('time','',clock(s.seconds)),d);l.append(li)}
 const seen=new Set(r.stages.flatMap(s=>s.areas));const ids=Object.keys(D.names).map(Number),lay={1:0};let q=[1];while(q.length){const a=q.shift();for(const[x,y]of D.edges)if(x===a&&!(y in lay)){lay[y]=lay[a]+1;q.push(y)}}
 const last=Math.max(...Object.values(lay))+1;const at=ids.map(a=>a);
 graph($('areas'),ids.map(a=>({head:String(a),text:D.names[a],cls:D.must_areas.includes(a)?'must':seen.has(a)?'way':'',from:D.edges.filter(e=>e[1]===a).map(e=>at.indexOf(e[0])).filter(i=>i>=0),layer:lay[a]??last})),
  i=>$('mapinfo').textContent=i<0?'Røde arealer kan ikke undværes; blå er med på ruten.':name(at[i])+': udgange til '+[...new Set(D.edges.filter(e=>e[0]===at[i]).map(e=>name(e[1])+(e[2]?' (skal åbnes)':'')))].join(', '))}
for(const h in D.routes){const b=el('button','',D.routes[h].label);b.dataset.h=h;b.onclick=()=>show(h);$('heroes').append(b)}
const first=Object.keys(D.routes)[0];if(first)show(first);
function gates(){const q=$('filter').value.toLowerCase();const l=$('gatelist');l.textContent='';for(const g of D.gates){const all=(g.title+' '+name(g.act.area)+' '+g.opens.join(' ')).toLowerCase();if(q&&!all.includes(q))continue;
 const d=el('details');d.append(el('summary','',name(g.act.area)+', '+g.act.object+' '+g.act.how+': '+g.title));const u=el('ul');for(const x of g.opens)u.append(el('li','','Åbner: '+x));for(const x of g.closes)u.append(el('li','','Lukker: '+x));if(g.guards.length)u.append(el('li','','Betingelser: '+g.guards.join('; ')));if(g.lost.length)u.append(el('li','','Uden den er disse arealer umulige: '+g.lost.map(name).join(', ')));d.append(u);l.append(d)}}
$('filter').oninput=gates;gates();
</script></body></html>
"##;
