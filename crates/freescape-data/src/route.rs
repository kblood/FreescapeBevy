//! Where a player can go, and what to do next, by running the rules.
//!
//! [`explore`] searches one area from a [`Game`] with the inputs a player has: frames of smooth
//! movement, posture, looking, activating and throwing. Everything it reports comes with the
//! [`Input`]s that did it, so a positive answer is exact. A negative answer is bounded by the
//! [`Grid`]: of all places in one bin only the first one found is searched on.
//!
//! [`Planner`] joins areas and keeps the result of each area by its state. The clock stands still
//! while it searches, except where it waits on purpose; [`Input::apply`] with `timed` moves it.

use crate::fcl::Condition;
use crate::rules::{Ending, Gait, Game, GameEvent, Reach, World};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock};

/// Length of a frame of movement; one tick of the game's clock.
pub const FRAME: f32 = 0.02;
/// The parts of ghosts, which come and go while the player walks (global conditions 1-3).
pub const GHOST_PARTS: [u8; 11] = [141, 170, 183, 184, 186, 188, 189, 190, 192, 193, 194];
/// Flips on every move beside a ghost (global condition 3).
const BIT_GHOST: u8 = 21;
/// Strength the optimistic search always has.
const FULL_STRENGTH: i32 = 24;
/// How far outside the box of an area the search goes, in world units.
const MARGIN: f32 = 40.0;
/// Within this distance on x and z an object is looked for from every bin.
const NEAR: f32 = 48.0;
/// Variables whose tests guard only strength, score, messages and pictures.
const IDLE_VARS: [u8; 11] = [1, 4, 5, 6, 7, 8, 9, 11, 12, 14, 17];
/// Spirits killed. The master of the castle can only be hurt when it is 25 or more.
const SPIRITS: u8 = 28;
/// (object, what stands in the way): the exit of the master's chamber is behind walls 17 cells
/// high, the player climbs 16, and the throne fills the gap between them. The throne goes when the
/// master dies. Found by [`explore`], also with bins of one unit; not read from the scripts.
pub const WALLED: [((u8, u8), (u8, u8)); 1] = [((73, 3), (73, 9))];
const STRENGTH: usize = 29;
const SCORE: usize = 61;
const CRAWLING: usize = 30;

/// One thing a player does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    Gait(Gait),
    /// Hold a direction on x and z, in thousandths, for some frames, then let go.
    Move { x: i16, z: i16, frames: u16 },
    /// Yaw and pitch in hundredths of a degree.
    Look { yaw: i32, pitch: i32 },
    /// Use what the middle of the view is on.
    Activate,
    /// Throw a rock at the middle of the view and wait until it arrives.
    Shoot,
    Wait { ticks: u16 },
}

impl Input {
    /// Ticks the input takes.
    pub fn ticks(&self) -> u32 {
        match *self {
            Input::Move { frames, .. } => frames as u32 + 1,
            Input::Gait(_) | Input::Activate => 1,
            Input::Shoot => crate::rules::SHOT_TICKS,
            Input::Wait { ticks } => ticks as u32,
            _ => 0,
        }
    }

    /// Do it. With `timed` the clock runs while the player moves. The events go to `log`.
    pub fn apply(&self, w: &World, game: &mut Game, timed: bool, log: &mut Vec<GameEvent>) {
        let from = game.area(w);
        // A key goes down or up in a frame, and a frame takes a tick
        let rest = |game: &mut Game, log: &mut Vec<GameEvent>| {
            if timed {
                log.extend(game.pass_ticks(w, 1));
            }
        };
        match *self {
            Input::Gait(gait) => {
                log.extend(game.set_gait(w, gait));
                rest(game, log);
            }
            Input::Move { x, z, frames } => {
                let direction = [x as f32 / 1000.0, z as f32 / 1000.0];
                for _ in 0..frames {
                    log.extend(game.smooth_move(w, direction, FRAME));
                    if timed {
                        log.extend(game.pass_ticks(w, 1));
                    }
                    if game.area(w) != from || game.ending().is_some() {
                        break;
                    }
                }
                log.extend(game.smooth_move(w, [0.0; 2], FRAME));
                rest(game, log);
            }
            Input::Look { yaw, pitch } => game.look(yaw as f32 / 100.0, pitch as f32 / 100.0),
            Input::Activate => {
                log.extend(game.activate(w, [0.0; 2]));
                rest(game, log);
            }
            Input::Shoot => {
                log.extend(game.shoot(w, [0.0; 2]));
                log.extend(game.pass_ticks(w, crate::rules::SHOT_TICKS));
            }
            Input::Wait { ticks } => log.extend(game.pass_ticks(w, ticks as u32)),
        }
    }
}

/// A look that puts the middle of the view on the object, as it is stored in an input.
pub fn aim(w: &World, game: &Game, id: u8) -> Option<Input> {
    let [yaw, pitch] = game.aim_at(w, id)?;
    let look = Input::Look { yaw: (yaw * 100.0).round() as i32, pitch: (pitch * 100.0).round() as i32 };
    let mut there = game.clone();
    look.apply(w, &mut there, false, &mut Vec::new());
    (there.pick(w, [0.0; 2]) == crate::rules::Pick::Object(id)).then_some(look)
}

/// The discretisation of [`explore`], in world units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    /// Side of a bin on x and z. On y a bin is one cell.
    pub bin: f32,
    /// Gait while standing, and the frames of one edge.
    pub gait: Gait,
    pub frames: u16,
    /// Frames of an edge while crawling; 0 leaves crawling out.
    pub crawl_frames: u16,
    /// Frames of an extra edge at a run, so that small steps do not make a path slow; 0 for none.
    pub run_frames: u16,
    pub headings: u16,
}

impl Grid {
    /// The normal search: bins of 8 units, or a cell where cells are larger.
    pub fn normal(scale: i32) -> Grid {
        let cell = 32.0 / scale as f32;
        let bin = cell.max(8.0);
        let frames = (bin * 1.2 / 12.0).ceil() as u16;
        Grid { bin, gait: Gait::Run, frames, crawl_frames: frames * 8, run_frames: 0, headings: 8 }
    }

    /// Bins of 3 units, or half a cell where cells are larger than 6, in 16 directions: for places
    /// a single cell wide, and for checking a negative answer.
    pub fn fine(scale: i32) -> Grid {
        let cell = 32.0 / scale as f32;
        let bin = (cell / 2.0).max(3.0);
        let frames = (bin * 1.1 / 3.0).ceil() as u16;
        let run_frames = (bin * 2.0 / 12.0).ceil() as u16;
        Grid { bin, gait: Gait::Walk, frames, crawl_frames: frames * 2, run_frames, headings: 16 }
    }
}

/// A change of the game that lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Atom {
    /// An object is there (neither invisible nor destroyed), or not.
    Object { area: u8, id: u8, there: bool },
    Bit { bit: u8, set: bool },
    /// A variable some script tests.
    Var { var: u8, value: i32 },
    /// The first member of a group that a script starts, where it is now.
    Moved { area: u8, id: u8, at: [u8; 3] },
}

/// What a player does to an object, or with an area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Deed {
    /// Walk until something happens.
    Walk,
    Activate(u8),
    Shoot(u8),
    Wait,
}

/// Something that can be done from where a search began.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub deed: Deed,
    /// Where the search began.
    pub from: u8,
    pub inputs: Vec<Input>,
    /// The area, eyes and posture afterwards.
    pub area: u8,
    pub position: [f32; 3],
    pub crawling: bool,
    pub ending: Option<Ending>,
    /// Objects whose code ran, in order.
    pub ran: Vec<(u8, u8, Condition)>,
    /// What is different from the state the search began in.
    pub changed: Vec<Atom>,
    /// Strength lost.
    pub hurt: i32,
    pub ticks: u32,
}

/// Running the code of an object by a trigger: (area, object, trigger).
pub type Act = (u8, u8, Condition2);

/// A way through an area, see [`Planner::ways`].
pub type Way = (u8, Option<Act>, u8);

impl Outcome {
    /// The object it is for: the one used, or the last one whose code ran. Object 0 stands for the
    /// area itself, when only the clock and its machines did something.
    pub fn target(&self) -> Option<(u8, u8, Condition)> {
        match self.deed {
            Deed::Activate(id) => Some((self.from, id, Condition::Activated)),
            Deed::Shoot(id) => Some((self.from, id, Condition::Shot)),
            Deed::Wait => Some((self.from, 0, Condition::Timeout)),
            _ => self.ran.last().copied(),
        }
    }

    pub fn act(&self) -> Option<Act> {
        self.target().map(|(a, id, c)| (a, id, c.into()))
    }
}

/// What [`explore`] found.
#[derive(Clone, Debug, Default)]
pub struct AreaMap {
    pub outcomes: Vec<Outcome>,
    /// A place of every bin the player can stand in.
    pub places: Vec<[f32; 3]>,
    pub states: usize,
    /// The search stopped at its limit.
    pub cut: bool,
}

/// Facts about the scripts of an area that a search needs.
struct AreaFacts {
    /// Objects whose presence belongs to the state.
    objects: Vec<u8>,
    bits: Vec<u8>,
    vars: Vec<u8>,
    remote: Vec<(u8, u8)>,
    usable: Vec<(u8, bool, bool)>,
    /// Members of groups.
    moving: Vec<u8>,
    timeout: bool,
}

/// Whether an instruction can change more than messages, sounds and the score.
fn lasting(w: &World, area: u8, i: &crate::FclInstruction, depth: u8) -> bool {
    match i.opcode {
        3..=10 | 12 | 13 | 16..=20 | 29 | 37 => true,
        2 => false,
        48 if depth < 4 => w.code(area, i.source as u8).iter().any(|i| lasting(w, area, i, depth + 1)),
        _ => false,
    }
}

impl AreaFacts {
    fn new(w: &World, area: u8) -> AreaFacts {
        let mut f = AreaFacts {
            objects: Vec::new(),
            bits: Vec::new(),
            vars: Vec::new(),
            remote: Vec::new(),
            usable: Vec::new(),
            moving: Vec::new(),
            timeout: false,
        };
        let mut codes: Vec<_> = w.conditions(area).collect();
        for id in w.object_ids(area) {
            let object = w.object(area, id).unwrap();
            if !GHOST_PARTS.contains(&id) && object.obj_type != 2 {
                f.objects.push(id);
            }
            f.moving.extend(object.child_ids.iter().filter(|c| !GHOST_PARTS.contains(c)));
            let code = w.code(area, id);
            codes.push(code);
            let has = |c| code.iter().any(|i| i.condition == c && lasting(w, area, i, 0));
            let (activated, shot) = (has(Condition::Activated), has(Condition::Shot));
            if activated || shot {
                f.usable.push((id, activated, shot));
            }
        }
        f.moving.retain(|m| w.object(area, *m).is_some());
        for i in codes.iter().flat_map(|c| c.iter()) {
            match i.opcode {
                14 if ![BIT_GHOST as u16].contains(&i.source) => f.bits.push(i.source as u8),
                11 | 46 | 47 if ![STRENGTH as u16, CRAWLING as u16].contains(&i.source) => {
                    f.vars.push(i.source as u8)
                }
                32 | 33 => f.remote.push((i.source as u8, i.destination as u8)),
                _ => {}
            }
        }
        for list in [&mut f.bits, &mut f.vars] {
            list.sort();
            list.dedup();
        }
        f.timeout = w.conditions(area).flatten().any(|i| i.condition == Condition::Timeout);
        f
    }

    /// The part of the state the movement and the scripts of the area read.
    fn key(&self, w: &World, game: &Game, area: u8) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for id in &self.objects {
            game.is_present(w, area, *id).hash(&mut h);
        }
        for id in &self.moving {
            game.origin(w, area, *id).hash(&mut h);
        }
        self.bits.iter().for_each(|b| game.bit(*b).hash(&mut h));
        self.vars.iter().for_each(|v| game.var(*v).hash(&mut h));
        self.remote.iter().for_each(|(a, id)| game.is_present(w, *a, *id).hash(&mut h));
        h.finish()
    }
}

/// The facts of every area and of the scripts as a whole.
pub struct Facts {
    areas: BTreeMap<u8, AreaFacts>,
    /// Variables that a test reads somewhere, without strength, score and posture, with the first
    /// value no test tells from the ones above it.
    vars: BTreeMap<u8, i32>,
    /// First members of the groups that scripts start.
    machines: BTreeSet<(u8, u8)>,
}

impl Facts {
    pub fn new(w: &World) -> Facts {
        let areas: BTreeMap<u8, AreaFacts> = w.area_ids().map(|a| (a, AreaFacts::new(w, a))).collect();
        let mut vars = BTreeMap::new();
        let mut machines = BTreeSet::new();
        for (area, facts) in &areas {
            let objects = w.object_ids(*area).map(|id| w.code(*area, id));
            for i in objects.chain(w.conditions(*area)).flatten() {
                if i.opcode == 37 {
                    let kids = w.object_ids(*area).filter_map(|g| w.object(*area, g)).map(|g| &g.child_ids);
                    for kids in kids.filter(|k| k.contains(&(i.source as u8))) {
                        machines.insert((*area, kids[0]));
                    }
                }
                if matches!(i.opcode, 11 | 46 | 47) && facts.vars.contains(&(i.source as u8)) {
                    // Variable 6 only counts the seconds of a flicker
                    if i.source as usize != SCORE && i.source != 6 {
                        let end = vars.entry(i.source as u8).or_insert(0);
                        *end = i32::max(*end, i.destination + 1);
                    }
                }
            }
        }
        Facts { areas, vars, machines }
    }

    /// The areas where a change can matter: its own, and those whose scripts read it.
    pub fn readers(&self, atom: &Atom) -> Vec<u8> {
        let reads = |area: u8, f: &AreaFacts| match *atom {
            Atom::Object { area: a, id, .. } => a == area || f.remote.contains(&(a, id)),
            Atom::Moved { area: a, .. } => a == area,
            Atom::Bit { bit, .. } => f.bits.contains(&bit),
            Atom::Var { var, .. } => f.vars.contains(&var),
        };
        self.areas.iter().filter(|(a, f)| reads(**a, f)).map(|(a, _)| *a).collect()
    }

    /// What differs between two games, ghosts left out.
    pub fn changes(&self, w: &World, from: &Game, to: &Game) -> Vec<Atom> {
        let mut list = Vec::new();
        for (area, facts) in &self.areas {
            for id in &facts.objects {
                let there = to.is_present(w, *area, *id);
                if there != from.is_present(w, *area, *id) {
                    list.push(Atom::Object { area: *area, id: *id, there });
                }
            }
        }
        for &(area, id) in &self.machines {
            if let Some(at) = to.origin(w, area, id).filter(|at| from.origin(w, area, id) != Some(*at)) {
                list.push(Atom::Moved { area, id, at });
            }
        }
        for bit in (1..=32).filter(|b| *b != BIT_GHOST) {
            if from.bit(bit) != to.bit(bit) {
                list.push(Atom::Bit { bit, set: to.bit(bit) });
            }
        }
        for (&var, &end) in &self.vars {
            if from.var(var).min(end) != to.var(var).min(end) {
                list.push(Atom::Var { var, value: to.var(var).min(end) });
            }
        }
        list
    }
}

/// The objects whose code had something to do for the trigger.
fn code_in(w: &World, log: &[GameEvent]) -> Vec<(u8, u8, Condition)> {
    let code = |e: &GameEvent| match e {
        GameEvent::Code { area, id, trigger } => {
            let runs = w.code(*area, *id).iter().any(|i| i.condition == *trigger);
            runs.then_some((*area, *id, *trigger))
        }
        _ => None,
    };
    log.iter().filter_map(code).collect()
}

struct Node {
    game: Game,
    parent: u32,
    inputs: Vec<Input>,
    ran: Vec<(u8, u8, Condition)>,
    config: u64,
    hurt: i32,
    ticks: u32,
}

/// How [`explore`] searches.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub grid: Grid,
    /// Give the player full strength before every move, so only what kills outright stops them.
    pub optimistic: bool,
    /// Also use and shoot objects, and wait.
    pub deeds: bool,
    /// Look for objects from every bin, not from a sample.
    pub all_aims: bool,
    /// States at most.
    pub limit: usize,
}

const DIRECTIONS: usize = 16;

fn direction(i: usize) -> [i16; 2] {
    const QUARTER: [i16; 5] = [1000, 924, 707, 383, 0];
    let at = |i: usize| match i % DIRECTIONS {
        i @ 0..=4 => QUARTER[i],
        i @ 5..=8 => -QUARTER[8 - i],
        i @ 9..=12 => -QUARTER[i - 8],
        i => QUARTER[16 - i],
    };
    [at(i), at(i + 12)]
}

/// Search the current area from the state of `start`.
pub fn explore(w: &World, facts: &Facts, start: &Game, options: &Options) -> AreaMap {
    let area = start.area(w);
    let info = &facts.areas[&area];
    let grid = options.grid;
    let cell = 32.0 / start.player().scale as f32;
    let mut map = AreaMap::default();
    let mut nodes = vec![Node {
        game: start.clone(),
        parent: u32::MAX,
        inputs: Vec::new(),
        ran: Vec::new(),
        config: info.key(w, start, area),
        hurt: 0,
        ticks: 0,
    }];
    let place = |g: &Game| {
        let p = g.position();
        let feet = p[1] - if g.crawling() { 32.0 } else { 64.0 };
        ((p[0] / grid.bin) as i32, (feet / cell).round() as i32, (p[2] / grid.bin) as i32, g.crawling())
    };
    if !start.crawling() && start.gait() != grid.gait {
        let gait = Input::Gait(grid.gait);
        gait.apply(w, &mut nodes[0].game, false, &mut Vec::new());
        nodes[0].inputs.push(gait);
    }
    let mut best: HashMap<_, u32> = HashMap::new();
    best.insert((place(start), nodes[0].config), 0);
    let mut open = BinaryHeap::from([Reverse((0u32, 0u32))]);
    let mut closed: HashSet<u32> = HashSet::new();
    // (deed, config, where it led) -> done; and how often a deed was tried in vain
    let mut done: HashSet<(Deed, u64)> = HashSet::new();
    let mut tries: HashMap<(Deed, u64), u32> = HashMap::new();
    let mut unseen = HashMap::new();
    let mut configs = HashSet::from([nodes[0].config]);
    let mut exits: HashSet<(u8, [i32; 3], bool, u64)> = HashSet::new();
    let mut places: HashSet<(i32, i32, i32, bool)> = HashSet::new();
    let mut log = Vec::new();

    let path = |nodes: &Vec<Node>, mut at: u32, last: &[Input]| {
        let mut parts = vec![last.to_vec()];
        while at != u32::MAX {
            parts.push(nodes[at as usize].inputs.clone());
            at = nodes[at as usize].parent;
        }
        parts.into_iter().rev().flatten().collect::<Vec<Input>>()
    };
    let outcome = |nodes: &Vec<Node>, at: u32, last: &[Input], deed, game: &Game, log: &[GameEvent], hurt| {
        let mut ran = Vec::new();
        let mut back = at;
        while back != u32::MAX {
            ran.extend(nodes[back as usize].ran.iter().rev());
            back = nodes[back as usize].parent;
        }
        ran.reverse();
        ran.extend(code_in(w, log));
        Outcome {
            deed,
            from: area,
            inputs: path(nodes, at, last),
            area: game.area(w),
            position: game.position(),
            crawling: game.crawling(),
            ending: game.ending(),
            ran,
            changed: facts.changes(w, start, game),
            hurt: nodes[at as usize].hurt + hurt,
            ticks: nodes[at as usize].ticks + last.iter().map(|i| i.ticks()).sum::<u32>(),
        }
    };
    let hurt_in = |log: &[GameEvent]| {
        log.iter().map(|e| if let GameEvent::Hurt { strength, .. } = e { *strength } else { 0 }).sum::<i32>()
    };

    while let Some(Reverse((_, at))) = open.pop() {
        if !closed.insert(at) {
            continue;
        }
        let mut game = nodes[at as usize].game.clone();
        if best.get(&(place(&game), nodes[at as usize].config)) != Some(&at) {
            continue;
        }
        if nodes.len() > options.limit {
            map.cut = true;
            break;
        }
        if options.optimistic {
            game.state.shield = FULL_STRENGTH;
        }
        if places.insert(place(&game)) {
            map.places.push(game.position());
        }
        let config = nodes[at as usize].config;

        // The moves
        let mut moves: Vec<Vec<Input>> = Vec::new();
        let step = DIRECTIONS / grid.headings as usize;
        let frames = if game.crawling() { grid.crawl_frames } else { grid.frames };
        let gaits = if game.crawling() {
            [(Gait::Crawl, frames), (Gait::Crawl, 0)]
        } else {
            [(grid.gait, frames), (Gait::Run, grid.run_frames)]
        };
        for (gait, frames) in gaits.into_iter().filter(|g| g.1 > 0) {
            for d in (0..DIRECTIONS).step_by(step) {
                let [x, z] = direction(d);
                let go = Input::Move { x, z, frames };
                moves.push(if game.gait() == gait { vec![go] } else { vec![Input::Gait(gait), go] });
            }
        }
        if grid.crawl_frames > 0 && !game.crawling() {
            moves.push(vec![Input::Gait(Gait::Crawl)]);
        } else if game.crawling() {
            moves.push(vec![Input::Gait(grid.gait)]);
        }
        for inputs in moves {
            let mut next = game.clone();
            log.clear();
            inputs.iter().for_each(|i| i.apply(w, &mut next, false, &mut log));
            let hurt = hurt_in(&log);
            if next.area(w) != area || next.ending() == Some(Ending::Won) {
                let key = (next.area(w), next.position().map(|p| p as i32 / 16), next.crawling(), config);
                if exits.insert(key) {
                    map.outcomes.push(outcome(&nodes, at, &inputs, Deed::Walk, &next, &log, hurt));
                }
                continue;
            }
            if next.ending().is_some() {
                continue;
            }
            // Outside the box of the area nothing stops the player: a margin is enough to go around
            let margin = |axis: usize| (-MARGIN..127.0 * cell + MARGIN).contains(&next.position()[axis]);
            if !margin(0) || !margin(2) {
                continue;
            }
            let quiet = |e: &GameEvent| {
                use GameEvent::*;
                matches!(e, Fell { .. } | Climbed | Bump | Message(_) | Hurt { .. })
            };
            let changed = !log.iter().all(quiet);
            let key = if changed { info.key(w, &next, area) } else { config };
            let ticks = inputs.iter().map(|i| i.ticks()).sum::<u32>().max(1);
            let node = Node {
                parent: at,
                hurt: nodes[at as usize].hurt + hurt,
                ticks: nodes[at as usize].ticks + ticks,
                config: key,
                ran: code_in(w, &log),
                inputs,
                game: next,
            };
            let cost = |n: &Node| n.ticks + 100 * n.hurt as u32;
            let spot = (place(&node.game), key);
            if best.get(&spot).is_some_and(|b| cost(&nodes[*b as usize]) <= cost(&node)) {
                continue;
            }
            let index = nodes.len() as u32;
            if key != config && configs.insert(key) {
                // Walking changed something the area reads
                let o = outcome(&nodes, at, &node.inputs, Deed::Walk, &node.game, &log, hurt);
                map.outcomes.push(o);
            }
            best.insert(spot, index);
            open.push(Reverse((cost(&node), index)));
            nodes.push(node);
        }

        if !options.deeds {
            continue;
        }
        // The deeds
        let mut deeds: Vec<(Deed, Vec<Input>)> = Vec::new();
        // Scripts read the posture too
        let config = config ^ game.crawling() as u64;
        let fits = |deed: Deed, most: u32, tries: &HashMap<(Deed, u64), u32>| {
            !done.contains(&(deed, config)) && tries.get(&(deed, config)).copied().unwrap_or(0) < most
        };
        for &(id, activated, shot) in &info.usable {
            if !game.is_present(w, area, id) {
                continue;
            }
            // Looking for a line of sight is slow: the more failures, the fewer bins it is done from
            let failed = unseen.get(&(id, config)).copied().unwrap_or(0);
            // From beside it, it is always looked for
            let near = || {
                let at = game.position();
                game.origin(w, area, id).zip(w.object(area, id)).is_some_and(|(from, o)| {
                    [0, 2].iter().all(|&a| {
                        let from = from[a] as f32 * cell;
                        let to = from + o.size_units[a] as f32 * cell;
                        (from - NEAR..to + NEAR).contains(&at[a])
                    })
                })
            };
            let sampled = options.all_aims || failed * failed / 12 <= places.len() || near();
            let use_it = activated && fits(Deed::Activate(id), 6, &tries) && game.reach(w, id) == Some(Reach::Ok);
            let shoot_it = shot && fits(Deed::Shoot(id), 6, &tries);
            if sampled && (use_it || shoot_it) {
                let look = aim(w, &game, id);
                if look.is_none() {
                    *unseen.entry((id, config)).or_insert(0usize) += 1;
                }
                if let Some(look) = look {
                    if use_it {
                        deeds.push((Deed::Activate(id), vec![look, Input::Activate]));
                    }
                    if shoot_it {
                        deeds.push((Deed::Shoot(id), vec![look, Input::Shoot]));
                    }
                }
            }
        }
        if (info.timeout || !info.moving.is_empty()) && fits(Deed::Wait, 3, &tries) {
            deeds.push((Deed::Wait, vec![Input::Wait { ticks: 510 }]));
            // Something to use or shoot that is there only a part of the time
            let absent: Vec<u8> =
                info.usable.iter().map(|u| u.0).filter(|id| !game.is_present(w, area, *id)).collect();
            let mut later = game.clone();
            for n in 1..=if absent.is_empty() { 0 } else { 17 } {
                Input::Wait { ticks: 30 }.apply(w, &mut later, false, &mut Vec::new());
                if later.ending().is_some() || later.area(w) != area {
                    break;
                }
                if absent.iter().any(|id| later.is_present(w, area, *id)) {
                    deeds.push((Deed::Wait, vec![Input::Wait { ticks: 30 * n }]));
                    break;
                }
            }
        }
        for (deed, mut inputs) in deeds {
            *tries.entry((deed, config)).or_default() += 1;
            let mut next = game.clone();
            log.clear();
            for input in &inputs {
                input.apply(w, &mut next, false, &mut log);
            }
            let started = log.iter().any(|e| matches!(e, GameEvent::StartAnim { .. }));
            if started && deed != Deed::Wait {
                // Wait for the machinery
                for _ in 0..12 {
                    let before = info.key(w, &next, next.area(w));
                    let wait = Input::Wait { ticks: 60 };
                    if options.optimistic && next.ending().is_none() {
                        next.state.shield = FULL_STRENGTH;
                    }
                    wait.apply(w, &mut next, false, &mut log);
                    inputs.push(wait);
                    if next.ending().is_some() || next.area(w) != area || before == info.key(w, &next, area) {
                        break;
                    }
                }
            }
            if next.ending().is_some_and(|e| e != Ending::Won) {
                continue;
            }
            let left = next.area(w) != area;
            if left || next.ending().is_some() || info.key(w, &next, area) != nodes[at as usize].config {
                done.insert((deed, config));
            }
            let o = outcome(&nodes, at, &inputs, deed, &next, &log, hurt_in(&log));
            if info.timeout && !left && deed != Deed::Wait && next.ending().is_none() {
                // What the clock makes of it, when that is a way out
                let mut later = next.clone();
                let mut events = log.clone();
                let wait = Input::Wait { ticks: 510 };
                wait.apply(w, &mut later, false, &mut events);
                if later.area(w) != area && later.ending().is_none_or(|e| e == Ending::Won) {
                    let inputs: Vec<Input> = inputs.iter().copied().chain([wait]).collect();
                    let o = outcome(&nodes, at, &inputs, deed, &later, &events, hurt_in(&events));
                    let known = |x: &Outcome| x.deed == deed && x.area == o.area && x.changed == o.changed;
                    if !map.outcomes.iter().any(known) {
                        map.outcomes.push(o);
                    }
                }
            }
            // Also remote effects count
            if left || o.ending.is_some() || !facts.changes(w, &game, &next).is_empty() {
                let known = |x: &Outcome| x.deed == deed && x.area == o.area && x.changed == o.changed;
                if !map.outcomes.iter().any(known) {
                    done.insert((deed, config));
                    map.outcomes.push(o);
                }
            }
        }
    }
    map.states = nodes.len();
    map
}

/// What a search may not use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ban {
    /// Being in an area.
    Area(u8),
    /// Running the code of an object, by any trigger.
    Object(u8, u8),
    /// Running the code of an object by one trigger.
    Deed(u8, u8, Condition2),
    /// A lasting change.
    Atom(Atom),
}

/// Bans that keep a deed's code from running at all. Many objects are parts of one thing: their code
/// is EXECUTE of the one that does the work, so to forbid that one alone forbids nothing.
pub fn ban_code(w: &World, act: Act) -> impl Iterator<Item = Ban> + '_ {
    let (area, id, on) = act;
    let runs = move |id: u8| {
        let first = w.code(area, id).iter().find(|i| Condition2::from(i.condition) == on);
        first.filter(|i| i.opcode == 48).map(|i| i.source as u8)
    };
    let root = runs(id).unwrap_or(id);
    let same = w.object_ids(area).filter(move |k| *k == root || runs(*k) == Some(root));
    same.map(move |k| Ban::Deed(area, k, on)).chain([Ban::Deed(area, id, on)])
}

/// [`Condition`] with an order, for sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Condition2 {
    Collided,
    Timeout,
    Shot,
    Activated,
}

impl From<Condition> for Condition2 {
    fn from(c: Condition) -> Self {
        match c {
            Condition::Collided => Condition2::Collided,
            Condition::Timeout => Condition2::Timeout,
            Condition::Shot => Condition2::Shot,
            Condition::Activated => Condition2::Activated,
        }
    }
}

/// A leg: walk through some areas, then do something that lasts (or win).
#[derive(Clone, Debug)]
pub struct Leg {
    /// The areas on the way with the inputs in each, the last one with the deed.
    pub parts: Vec<(u8, Vec<Input>)>,
    pub deed: Deed,
    /// Objects whose code ran in the last area.
    pub ran: Vec<(u8, u8, Condition)>,
    pub changed: Vec<Atom>,
    pub ticks: u32,
    pub hurt: i32,
    /// The game after it, as far as the clock stood still.
    pub after: Game,
}

impl Leg {
    pub fn area(&self) -> u8 {
        self.parts.last().map_or(0, |p| p.0)
    }

    /// The object the leg is for: the last one whose code ran.
    pub fn target(&self) -> Option<(u8, u8, Condition)> {
        match self.deed {
            Deed::Activate(id) => Some((self.area(), id, Condition::Activated)),
            Deed::Shoot(id) => Some((self.area(), id, Condition::Shot)),
            Deed::Wait => Some((self.area(), 0, Condition::Timeout)),
            _ => self.ran.last().copied(),
        }
    }
}

/// The result of [`Planner::saturate`].
#[derive(Clone, Debug)]
pub struct Run {
    pub legs: Vec<Leg>,
    pub won: bool,
    /// Every area a search could enter.
    pub areas: BTreeSet<u8>,
    pub game: Game,
    /// Legs taken back because nothing could be done after them.
    pub undone: Vec<Leg>,
}

/// Areas where a place that matters is narrower than a normal bin. In the junk room the player
/// crawls under the shelf and stands up in the gap of one cell behind it.
pub const FINE: [u8; 1] = [61];

/// Areas with something that only a crawling player gets to: here crawling is searched from the
/// start, elsewhere only when nothing is left without. In the granary the lid of the bin shuts
/// over a crawling player only; the pentacle 17:11 and the ways 27:23 and 83:14 to the caverns are only
/// found crawling.
pub const CRAWL: [u8; 6] = [17, 19, 27, 45, 61, 83];

/// Joins areas. Shared by threads.
pub struct Planner<'w> {
    pub w: &'w World,
    pub facts: Facts,
    pub optimistic: bool,
    /// Print every leg and slow area search to stderr.
    pub trace: bool,
    /// Areas searched at once.
    pub threads: usize,
    /// Areas searched with [`Grid::fine`], because the normal grid misses something there.
    pub fine: BTreeSet<u8>,
    /// See [`Options::all_aims`].
    pub all_aims: bool,
    memo: Mutex<HashMap<u64, Arc<AreaMap>>>,
}

impl<'w> Planner<'w> {
    pub fn new(w: &'w World, optimistic: bool) -> Planner<'w> {
        Planner { w, facts: Facts::new(w), optimistic, trace: false, threads: 1, fine: FINE.into(), all_aims: false, memo: Mutex::default() }
    }

    /// Areas searched so far, by their states.
    pub fn searched(&self) -> usize {
        self.memo.lock().unwrap().len()
    }

    /// The state an area search depends on.
    fn key(&self, game: &Game) -> u64 {
        let area = game.area(self.w);
        let info = &self.facts.areas[&area];
        let mut h = std::collections::hash_map::DefaultHasher::new();
        info.key(self.w, game, area).hash(&mut h);
        (area, game.position().map(f32::to_bits), game.crawling(), game.gait()).hash(&mut h);
        for id in &[125, 126, 127] {
            (game.is_present(self.w, area, *id), game.origin(self.w, area, *id)).hash(&mut h);
        }
        if !self.optimistic {
            game.strength().hash(&mut h);
        }
        h.finish()
    }

    /// What can be done in the current area.
    pub fn area_map(&self, game: &Game, crawl: bool) -> Arc<AreaMap> {
        let key = self.key(game) ^ crawl as u64;
        if let Some(map) = self.memo.lock().unwrap().get(&key) {
            return map.clone();
        }
        let scale = self.w.scale(game.area(self.w)).unwrap_or(1);
        let mut grid =
            if self.fine.contains(&game.area(self.w)) { Grid::fine(scale) } else { Grid::normal(scale) };
        if !crawl && !CRAWL.contains(&game.area(self.w)) {
            grid.crawl_frames = 0;
        }
        let options =
            Options { grid, optimistic: self.optimistic, deeds: true, all_aims: self.all_aims, limit: 400_000 };
        let time = std::time::Instant::now();
        let map = Arc::new(explore(self.w, &self.facts, game, &options));
        if self.trace && time.elapsed().as_millis() > 1500 {
            let (area, at) = (game.area(self.w), game.position());
            let (states, places, cut) = (map.states, map.places.len(), map.cut);
            eprintln!("  area {area} from {at:?}: {:?}, {states} states, {places} places, cut {cut}", time.elapsed());
        }
        self.memo.lock().unwrap().insert(key, map.clone());
        map
    }

    fn banned(&self, o: &Outcome, bans: &HashSet<Ban>) -> bool {
        !bans.is_empty()
            && (bans.contains(&Ban::Area(o.area))
                || o.changed.iter().any(|a| bans.contains(&Ban::Atom(*a)))
                || o.ran.iter().any(|(a, id, c)| {
                    bans.contains(&Ban::Object(*a, *id)) || bans.contains(&Ban::Deed(*a, *id, (*c).into()))
                }))
    }

    /// Changes worth a leg on their own: all but food and treasure that is taken.
    fn matters(&self, atom: &Atom) -> bool {
        match *atom {
            Atom::Bit { set, .. } => set,
            Atom::Var { var, value } => !IDLE_VARS.contains(&var) && value > 0,
            Atom::Moved { .. } => true,
            Atom::Object { there: true, .. } => true,
            // Food and treasure give strength or score and are gone
            Atom::Object { area, id, .. } => {
                let code = self.w.code(area, id);
                let prize = |i: &crate::FclInstruction| {
                    i.opcode == 48 || matches!(i.opcode, 1 | 2 | 9 | 19) && [SCORE, STRENGTH].contains(&(i.source as usize))
                };
                !code.is_empty() && !code.iter().any(prize)
            }
        }
    }

    /// The nearest leg from `game` that ends with a win or a change that `wanted` accepts.
    pub fn next_leg(
        &self,
        game: &Game,
        bans: &HashSet<Ban>,
        wanted: &dyn Fn(&Outcome, &[Atom]) -> bool,
        areas: &mut BTreeSet<u8>,
        crawl: bool,
    ) -> Option<Leg> {
        /// A place in an area; its game is made when it is first needed.
        struct Stop {
            game: OnceLock<Option<Game>>,
            parent: usize,
            /// The outcome of the parent that leads here.
            way: Option<(Arc<AreaMap>, usize)>,
            ticks: u32,
            hurt: i32,
        }
        let w = self.w;
        let spot = |area: u8, p: [f32; 3], crawl: bool| (area, p.map(|c| (c / 16.0) as i32), crawl);
        // None when a ghost was in another place than in the search of the area
        let play = |from: &Game, o: &Outcome| {
            let mut next = from.clone();
            let mut log = Vec::new();
            for input in &o.inputs {
                if self.optimistic && next.ending().is_none() {
                    next.state.shield = FULL_STRENGTH;
                }
                input.apply(w, &mut next, false, &mut log);
                log.clear();
            }
            let same = next.ending().is_none_or(|e| e == Ending::Won) && next.area(w) == o.area;
            same.then_some(next)
        };
        fn game_of<'a>(
            stops: &'a [Stop],
            at: usize,
            play: &(dyn Fn(&Game, &Outcome) -> Option<Game> + Sync),
        ) -> Option<&'a Game> {
            let stop = &stops[at];
            let make = || {
                let (map, i) = stop.way.as_ref()?;
                play(stops[stop.parent].game.get()?.as_ref()?, &map.outcomes[*i])
            };
            stop.game.get_or_init(make).as_ref()
        }
        let first =
            Stop { game: OnceLock::from(Some(game.clone())), parent: usize::MAX, way: None, ticks: 0, hurt: 0 };
        let mut stops = vec![first];
        let mut open = BinaryHeap::from([Reverse((0u32, 0usize))]);
        let mut seen = HashSet::from([spot(game.area(w), game.position(), game.crawling())]);
        let mut found: Option<(u32, Leg)> = None;
        while let Some(Reverse((cost, at))) = open.pop() {
            if found.as_ref().is_some_and(|f| f.0 <= cost) {
                break;
            }
            if self.threads > 1 {
                // Search the next areas ahead of time
                let mut near: Vec<_> = open.iter().map(|o| o.0).collect();
                near.sort();
                let (stops, play) = (&stops, &play);
                std::thread::scope(|scope| {
                    for &(_, i) in near.iter().take(self.threads - 1) {
                        scope.spawn(move || game_of(stops, i, play).map(|g| self.area_map(g, crawl)));
                    }
                    game_of(stops, at, play).map(|g| self.area_map(g, crawl));
                });
            }
            let Some(here) = game_of(&stops, at, &play).cloned() else { continue };
            areas.insert(here.area(w));
            let map = self.area_map(&here, crawl);
            for (index, o) in map.outcomes.iter().enumerate() {
                if self.banned(o, bans) {
                    continue;
                }
                let price = cost + o.ticks + 100 * o.hurt as u32;
                let goal = o.ending == Some(Ending::Won) || wanted(o, &o.changed);
                if !goal {
                    if o.area != here.area(w) && seen.insert(spot(o.area, o.position, o.crawling)) {
                        open.push(Reverse((price, stops.len())));
                        stops.push(Stop {
                            game: OnceLock::new(),
                            parent: at,
                            way: Some((map.clone(), index)),
                            ticks: stops[at].ticks + o.ticks,
                            hurt: stops[at].hurt + o.hurt,
                        });
                    }
                    continue;
                }
                if found.as_ref().is_some_and(|f| f.0 <= price) {
                    continue;
                }
                let good = |next: &Game| {
                    let changed = self.facts.changes(w, &here, next);
                    let banned = changed.iter().any(|a| bans.contains(&Ban::Atom(*a)));
                    let won = next.ending() == Some(Ending::Won);
                    (!banned && (won || next.ending().is_none() && wanted(o, &changed))).then_some(changed)
                };
                let direct = play(&here, o).and_then(|next| good(&next).map(|c| (next, c, o.inputs.clone())));
                // The clock was elsewhere when the area was searched: aim again at a spirit that has
                // moved, and wait again
                let aimed = || {
                    if o.deed == Deed::Wait {
                        let (mut next, mut inputs) = (here.clone(), o.inputs.clone());
                        inputs.pop();
                        for input in &inputs {
                            input.apply(w, &mut next, false, &mut Vec::new());
                        }
                        for _ in 0..51 {
                            let wait = Input::Wait { ticks: 10 };
                            wait.apply(w, &mut next, false, &mut Vec::new());
                            inputs.push(wait);
                            if next.ending().is_some() || next.area(w) != o.from {
                                return None;
                            }
                            if let Some(changed) = good(&next) {
                                return Some((next, changed, inputs));
                            }
                        }
                        return None;
                    }
                    let (Deed::Activate(id) | Deed::Shoot(id)) = o.deed else { return None };
                    let at = o.inputs.iter().rposition(|i| matches!(i, Input::Activate | Input::Shoot))?;
                    let mut inputs = o.inputs[..at.checked_sub(1)?].to_vec();
                    let mut there = here.clone();
                    for input in &inputs {
                        input.apply(w, &mut there, false, &mut Vec::new());
                    }
                    for _ in 0..40 {
                        if self.optimistic && there.ending().is_none() {
                            there.state.shield = FULL_STRENGTH;
                        }
                        if there.ending().is_some() || there.area(w) != o.from {
                            return None;
                        }
                        if let Some(look) = aim(w, &there, id) {
                            let mut next = there.clone();
                            for input in [look, o.inputs[at]] {
                                input.apply(w, &mut next, false, &mut Vec::new());
                            }
                            if let Some(changed) = good(&next) {
                                inputs.extend([look, o.inputs[at]]);
                                return Some((next, changed, inputs));
                            }
                        }
                        let wait = Input::Wait { ticks: 10 };
                        wait.apply(w, &mut there, false, &mut Vec::new());
                        inputs.push(wait);
                    }
                    None
                };
                let Some((next, changed, inputs)) = direct.or_else(aimed) else { continue };
                let won = next.ending().is_some();
                let mut parts = vec![(here.area(w), inputs)];
                let mut back = at;
                while let Some((map, i)) = &stops[back].way {
                    parts.push((map.outcomes[*i].from, map.outcomes[*i].inputs.clone()));
                    back = stops[back].parent;
                }
                parts.reverse();
                if won {
                    areas.insert(next.area(w));
                }
                let leg = Leg {
                    parts,
                    deed: o.deed,
                    ran: o.ran.clone(),
                    changed,
                    ticks: stops[at].ticks + o.ticks,
                    hurt: stops[at].hurt + o.hurt,
                    after: next,
                };
                found = Some((price, leg));
            }
        }
        found.map(|f| f.1)
    }

    /// Whether area 2, the yard, can be reached.
    pub fn returns(&self, game: &Game) -> bool {
        let home = |o: &Outcome, _: &[Atom]| o.area == 2;
        let none = HashSet::new();
        game.area(self.w) == 2
            || self.next_leg(game, &none, &home, &mut BTreeSet::new(), false).is_some()
            || self.next_leg(game, &none, &home, &mut BTreeSet::new(), true).is_some()
    }

    /// What the player can do in an area from its entrances: (entrance, the deed or None for
    /// walking, the area it leads to). Walks that only change something are left out.
    pub fn ways(&self, game: &Game, area: u8, entrances: &[u8]) -> BTreeSet<Way> {
        let w = self.w;
        let mut ways = BTreeSet::new();
        for &entrance in entrances {
            let mut there = game.clone();
            there.state.shield = FULL_STRENGTH;
            there.goto(w, area, entrance);
            if there.ending().is_some() || there.area(w) != area {
                continue;
            }
            for o in &self.area_map(&there, true).outcomes {
                let act = if o.deed == Deed::Walk { None } else { o.act() };
                if o.area != area || o.ending.is_some() || act.is_some() && !o.changed.is_empty() {
                    ways.insert((entrance, act, o.area));
                }
            }
        }
        ways
    }

    /// Do everything new that can be done, nearest first, until the game is won or nothing is left.
    /// Closing what was opened is never new. A leg after which area 2 is out of reach and nothing
    /// new can be done is taken back. With `only`, legs are made for these deeds alone.
    pub fn saturate(&self, start: &Game, bans: &HashSet<Ban>, only: Option<&HashSet<Act>>) -> Run {
        let w = self.w;
        // What led to a dead end, by the progress it was done at
        let mut refused: HashMap<u64, HashSet<Ban>> = HashMap::new();
        let mut run =
            Run { legs: Vec::new(), won: false, areas: BTreeSet::new(), game: start.clone(), undone: Vec::new() };
        let mut known: HashSet<Atom> = HashSet::new();
        let mut before: Vec<(Game, HashSet<Atom>)> = Vec::new();
        let mut shy: BTreeSet<u8> = BTreeSet::new();
        let opposite = |a: &Atom| match *a {
            Atom::Object { area, id, there } => Atom::Object { area, id, there: !there },
            Atom::Bit { bit, set } => Atom::Bit { bit, set: !set },
            Atom::Var { var, .. } => Atom::Var { var, value: 0 },
            Atom::Moved { .. } => *a,
        };
        // That a machine runs is news once, not every place it comes to
        let plain = |a: &Atom| match *a {
            Atom::Moved { area, id, .. } => Atom::Moved { area, id, at: [0; 3] },
            a => a,
        };
        loop {
            let mut here = BTreeSet::new();
            let mut bans = bans.clone();
            bans.extend(refused.get(&run.game.progress_key()).into_iter().flatten().copied());
            let fresh = |a: &Atom| !known.contains(&plain(a)) && !matches!(a, Atom::Var { var, .. } if IDLE_VARS.contains(var));
            let allowed = |o: &Outcome| only.is_none_or(|only| o.act().is_none_or(|act| act.1 == 0 || only.contains(&act)));
            let new = |o: &Outcome, l: &[Atom]| allowed(o) && l.iter().any(|a| self.matters(a) && fresh(a));
            let any = |o: &Outcome, l: &[Atom]| allowed(o) && l.iter().any(fresh);
            // Crawling is slow to search, so it comes last, and not at all in a search for given
            // deeds: the areas of CRAWL have it anyway
            let all = only.is_none();
            let mut find = |bans: &HashSet<Ban>| {
                (all.then(|| self.next_leg(&run.game, bans, &new, &mut here, false)).flatten())
                    .or_else(|| all.then(|| self.next_leg(&run.game, bans, &new, &mut here, true)).flatten())
                    .or_else(|| self.next_leg(&run.game, bans, &any, &mut here, false))
                    .or_else(|| all.then(|| self.next_leg(&run.game, bans, &any, &mut here, true)).flatten())
            };
            // Legs into places with no way back come last. `shy` are those found so far; they are
            // looked at again when nothing else is left.
            let home = self.returns(&run.game);
            if !home {
                shy.clear();
            }
            let mut leg = None;
            let mut one_way = None;
            let mut again = shy.is_empty();
            loop {
                let mut wary = bans.clone();
                wary.extend(shy.iter().map(|a| Ban::Area(*a)));
                match find(&wary) {
                    Some(next) if home && next.after.ending().is_none() && !self.returns(&next.after) => {
                        shy.insert(next.after.area(w));
                        one_way.get_or_insert(next);
                    }
                    Some(next) => leg = Some(next),
                    None if again => break,
                    None => {
                        again = true;
                        shy.clear();
                    }
                }
                if leg.is_some() {
                    break;
                }
            }
            if leg.is_none() && one_way.is_some() {
                if self.trace {
                    eprintln!("no way back from here on");
                }
                shy.clear();
                leg = one_way;
            }
            run.areas.extend(here.iter().copied());
            let Some(leg) = leg else {
                if here.contains(&2) || run.undone.len() > 60 {
                    break;
                }
                let (Some(last), Some((game, atoms))) = (run.legs.pop(), before.pop()) else { break };
                (run.game, known) = (game, atoms);
                let refused = refused.entry(run.game.progress_key()).or_default();
                match last.target() {
                    Some((a, id, c)) => drop(refused.insert(Ban::Deed(a, id, c.into()))),
                    None => refused.extend(last.changed.iter().map(|a| Ban::Atom(*a))),
                }
                if self.trace {
                    eprintln!("dead end after {:?}, from {:?}", last.target(), here);
                }
                run.undone.push(last);
                continue;
            };
            if self.trace {
                let way: Vec<u8> = leg.parts.iter().map(|p| p.0).collect();
                let changed: Vec<_> = leg.changed.iter().take(6).collect();
                eprintln!("{} {:?} hurt {} via {way:?} {changed:?}", run.legs.len(), leg.target(), leg.hurt);
            }
            before.push((run.game.clone(), known.clone()));
            for atom in &leg.changed {
                known.insert(opposite(atom));
                known.insert(plain(atom));
            }
            run.game = leg.after.clone();
            run.won = run.game.ending() == Some(Ending::Won);
            debug_assert!(run.won || run.game.ending().is_none());
            run.legs.push(leg);
            if run.won {
                run.areas.insert(run.game.area(w));
                break;
            }
        }
        run
    }
}

/// One sub-goal of a [`Drive`], as it was played.
#[derive(Clone, Debug)]
pub struct Stage {
    /// What it is for. Food on the way has the act of the food.
    pub goal: Act,
    /// The areas walked through, the last one with the goal.
    pub areas: Vec<u8>,
    /// Its part of the inputs.
    pub from: usize,
    pub to: usize,
    /// Clock and strength afterwards.
    pub ticks: u32,
    pub strength: i32,
    pub changed: Vec<Atom>,
}

/// A route played with the clock running.
#[derive(Clone, Debug)]
pub struct Drive {
    pub game: Game,
    pub inputs: Vec<Input>,
    pub stages: Vec<Stage>,
}

impl Planner<'_> {
    /// Do the goals in order; one with no way to it is tried again after the rest. Gives the legs
    /// and what was left. It crawls only in the areas of [`CRAWL`], and time and strength are free.
    pub fn chain(&self, start: &Game, goals: &[Act], bans: &HashSet<Ban>) -> (Vec<Leg>, Vec<Act>) {
        let mut game = start.clone();
        let (mut legs, mut goals) = (Vec::new(), goals.to_vec());
        loop {
            let mut left: Vec<Act> = Vec::new();
            for &goal in &goals {
                if game.ending().is_some() {
                    break;
                }
                let wanted = |o: &Outcome, l: &[Atom]| {
                    o.act() == Some(goal) && (!l.is_empty() || o.ending == Some(Ending::Won))
                };
                // The same deed failed a moment ago, and nothing has happened since
                let again = left.last() == Some(&goal);
                let leg = (!again).then(|| self.next_leg(&game, bans, &wanted, &mut BTreeSet::new(), false)).flatten();
                if self.trace {
                    eprintln!("  {goal:?} {}", leg.is_some());
                }
                match leg {
                    Some(leg) => {
                        game = leg.after.clone();
                        legs.push(leg);
                    }
                    None => left.push(goal),
                }
            }
            if game.ending().is_some() || left.len() == goals.len() {
                return (legs, left);
            }
            goals = left;
        }
    }

    /// The nearest leg that runs this code and changes something by it.
    pub fn leg_to(&self, game: &Game, goal: Act, bans: &HashSet<Ban>) -> Option<Leg> {
        let wanted = |o: &Outcome, l: &[Atom]| {
            o.act() == Some(goal) && (!l.is_empty() || o.ending == Some(Ending::Won))
        };
        let areas = &mut BTreeSet::new();
        self.next_leg(game, bans, &wanted, areas, false).or_else(|| self.next_leg(game, bans, &wanted, areas, true))
    }

    /// Strength the code of an object asks for.
    pub fn strength_needed(&self, area: u8, id: u8) -> i32 {
        let mut code = self.w.code(area, id);
        if let Some(call) = code.iter().find(|i| i.opcode == 48) {
            code = self.w.code(area, call.source as u8);
        }
        let asks = code.iter().filter(|i| i.opcode == 46 && i.source == STRENGTH as u16);
        asks.map(|i| i.destination).max().unwrap_or(0)
    }

    /// Do the goals in order and stop at the first with no way to it; gives the legs and how many
    /// goals were done. With the same limits as [`Planner::chain`].
    pub fn chain_strict(&self, start: &Game, goals: &[Act], bans: &HashSet<Ban>) -> (Vec<Leg>, usize) {
        let mut game = start.clone();
        let mut legs = Vec::new();
        for (done, &goal) in goals.iter().enumerate() {
            if game.ending().is_some() {
                break;
            }
            let wanted = |o: &Outcome, l: &[Atom]| {
                o.act() == Some(goal) && (!l.is_empty() || o.ending == Some(Ending::Won))
            };
            let Some(leg) = self.next_leg(&game, bans, &wanted, &mut BTreeSet::new(), false) else {
                return (legs, done);
            };
            game = leg.after.clone();
            legs.push(leg);
        }
        (legs, goals.len())
    }

    /// Every deed that can be done from here without another one before it.
    pub fn available(&self, game: &Game, bans: &HashSet<Ban>) -> BTreeSet<Act> {
        let seen = std::cell::RefCell::new(BTreeSet::new());
        let wanted = |o: &Outcome, l: &[Atom]| {
            if !l.is_empty() {
                seen.borrow_mut().extend(o.act());
            }
            false
        };
        self.next_leg(game, bans, &wanted, &mut BTreeSet::new(), false);
        seen.into_inner()
    }

    /// Whether the deed is eating or drinking something that gives strength.
    pub fn is_food(&self, (area, id, on): Act) -> bool {
        let gives = |i: &crate::FclInstruction| {
            i.condition == Condition::Activated
                && matches!(i.opcode, 1 | 2 | 9 | 19)
                && i.source == STRENGTH as u16
                && i.destination > 0
        };
        on == Condition2::Activated && self.w.code(area, id).iter().any(gives)
    }

    /// The nearest food.
    fn food(&self, game: &Game, bans: &HashSet<Ban>) -> Option<Leg> {
        let wanted = |o: &Outcome, _: &[Atom]| o.act().is_some_and(|a| self.is_food(a));
        self.next_leg(game, bans, &wanted, &mut BTreeSet::new(), false)
    }

    /// Play the goals in this order from `start` with the clock running, and eat when strength gets
    /// below `hungry`. Plans again whenever something was not as it was when the clock stood still.
    pub fn drive(&self, start: &Game, goals: &[Act], bans: &HashSet<Ban>, hungry: i32) -> Result<Drive, String> {
        let w = self.w;
        let mut d = Drive { game: start.clone(), inputs: Vec::new(), stages: Vec::new() };
        // Food that gave nothing
        let mut empty = bans.clone();
        for &goal in goals {
            let mut tries = 0;
            let need = self.strength_needed(goal.0, goal.1);
            loop {
                tries += 1;
                if tries > 12 {
                    return Err(format!("{goal:?} failed after {} stages, in area {}", d.stages.len(), d.game.area(w)));
                }
                let weak = d.game.strength() < need || d.game.strength() < hungry && tries < 6;
                let food = if weak { self.food(&d.game, &empty) } else { None };
                let eating = food.is_some();
                let act = food.as_ref().and_then(|l| l.target()).map_or(goal, |(a, id, c)| (a, id, c.into()));
                let Some(leg) = food.or_else(|| self.leg_to(&d.game, goal, bans)) else {
                    return Err(format!("no way to {goal:?} after {} stages, in area {}", d.stages.len(), d.game.area(w)));
                };
                // Try it on a copy, a little later each time
                let mut game = d.game.clone();
                let mut inputs = Vec::new();
                let mut ran = false;
                if tries > 1 && !eating {
                    inputs.push(Input::Wait { ticks: 37 * (tries as u16 - 1) });
                    inputs[0].apply(w, &mut game, true, &mut Vec::new());
                }
                let mut areas = Vec::new();
                for (i, (area, part)) in leg.parts.iter().enumerate() {
                    areas.push(*area);
                    if game.area(w) != *area || game.ending().is_some() {
                        break;
                    }
                    // Machines and spirits move while the clock runs: aim when the time comes
                    let last = i + 1 == leg.parts.len();
                    let target = match leg.deed {
                        Deed::Activate(id) | Deed::Shoot(id) if last => Some(id),
                        _ => None,
                    };
                    let deed = target.and_then(|_| {
                        part.iter().rposition(|i| matches!(i, Input::Activate | Input::Shoot))
                    });
                    for (n, input) in part.iter().enumerate() {
                        let mut log = Vec::new();
                        if deed == Some(n + 1) && matches!(input, Input::Look { .. }) {
                            let mut look = aim(w, &game, target.unwrap());
                            for _ in 0..60 {
                                if look.is_some() || game.ending().is_some() || game.area(w) != *area {
                                    break;
                                }
                                let wait = Input::Wait { ticks: 10 };
                                wait.apply(w, &mut game, true, &mut log);
                                inputs.push(wait);
                                look = aim(w, &game, target.unwrap());
                            }
                            let look = look.unwrap_or(*input);
                            look.apply(w, &mut game, true, &mut log);
                            inputs.push(look);
                            continue;
                        }
                        input.apply(w, &mut game, true, &mut log);
                        inputs.push(*input);
                        ran |= last && act.1 == 0;
                        ran |= i + 1 == leg.parts.len()
                            && code_in(w, &log).iter().any(|(a, id, c)| (*a, *id, (*c).into()) == act);
                        if game.ending().is_some() {
                            break;
                        }
                    }
                }
                let changed = self.facts.changes(w, &d.game, &game);
                let won = game.ending() == Some(Ending::Won);
                if game.ending().is_some() && !won {
                    if eating {
                        empty.insert(Ban::Deed(act.0, act.1, act.2));
                    }
                    if self.trace {
                        eprintln!("  {act:?}: {:?} in {} at try {tries}", game.ending(), game.area(w));
                    }
                    continue;
                }
                if eating {
                    tries -= 1;
                    // Full, or nothing left of it
                    if !ran || d.game.strength() >= game.strength() {
                        empty.insert(Ban::Deed(act.0, act.1, act.2));
                        continue;
                    }
                }
                let done = ran && leg.changed.iter().any(|a| changed.contains(a)) || won;
                let from = d.inputs.len();
                d.inputs.extend(inputs);
                d.game = game;
                let to = d.inputs.len();
                let (ticks, strength) = (d.game.ticks(), d.game.strength());
                if self.trace {
                    eprintln!("  {act:?} {done} t{} strength {strength} via {areas:?}", ticks / 50);
                }
                d.stages.push(Stage { goal: act, areas, from, to, ticks, strength, changed });
                if won {
                    return Ok(d);
                }
                if done && act == goal {
                    break;
                }
            }
        }
        Ok(d)
    }
}

/// A route as a file: sub-goals and inputs, no game data. A player that gets off it asks
/// [`Planner::leg_to`] for the way to the goal of the current stage from where they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Route {
    pub princess: bool,
    pub stages: Vec<(Act, Vec<Input>)>,
}

const HOW: [(char, Condition2); 4] = [
    ('c', Condition2::Collided),
    ('t', Condition2::Timeout),
    ('s', Condition2::Shot),
    ('a', Condition2::Activated),
];

impl Route {
    pub fn of(princess: bool, drive: &Drive) -> Route {
        let stage = |s: &Stage| (s.goal, drive.inputs[s.from..s.to].to_vec());
        Route { princess, stages: drive.stages.iter().map(stage).collect() }
    }

    /// One line per sub-goal, `goal <area> <object> <trigger>`, followed by its inputs.
    pub fn to_text(&self) -> String {
        let mut text = format!("hero {}\n", if self.princess { "princess" } else { "prince" });
        for ((area, id, on), inputs) in &self.stages {
            let how = HOW.iter().find(|h| h.1 == *on).unwrap().0;
            text += &format!("goal {area} {id} {how}\n");
            for input in inputs {
                text += &match *input {
                    Input::Gait(Gait::Crawl) => "crawl".to_string(),
                    Input::Gait(Gait::Walk) => "walk".to_string(),
                    Input::Gait(Gait::Run) => "run".to_string(),
                    Input::Move { x, z, frames } => format!("m {x} {z} {frames}"),
                    Input::Look { yaw, pitch } => format!("l {yaw} {pitch}"),
                    Input::Activate => "a".to_string(),
                    Input::Shoot => "s".to_string(),
                    Input::Wait { ticks } => format!("w {ticks}"),
                };
                text.push('\n');
            }
        }
        text
    }

    pub fn parse(text: &str) -> Result<Route, String> {
        let mut route = Route::default();
        for line in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let wrong = || format!("bad line: {line}");
            let mut words = line.split_whitespace();
            let word = words.next().ok_or_else(wrong)?;
            let rest: Vec<&str> = words.collect();
            let number = |i: usize| rest.get(i).and_then(|n| n.parse::<i32>().ok()).ok_or_else(wrong);
            let input = match word {
                "hero" => {
                    route.princess = rest == ["princess"];
                    continue;
                }
                "goal" => {
                    let how = rest.get(2).and_then(|h| HOW.iter().find(|x| h.starts_with(x.0))).ok_or_else(wrong)?;
                    route.stages.push(((number(0)? as u8, number(1)? as u8, how.1), Vec::new()));
                    continue;
                }
                "crawl" => Input::Gait(Gait::Crawl),
                "walk" => Input::Gait(Gait::Walk),
                "run" => Input::Gait(Gait::Run),
                "m" => Input::Move { x: number(0)? as i16, z: number(1)? as i16, frames: number(2)? as u16 },
                "l" => Input::Look { yaw: number(0)?, pitch: number(1)? },
                "a" => Input::Activate,
                "s" => Input::Shoot,
                "w" => Input::Wait { ticks: number(0)? as u16 },
                _ => return Err(wrong()),
            };
            route.stages.last_mut().ok_or_else(wrong)?.1.push(input);
        }
        Ok(route)
    }

    /// Play it from a new game with the clock running.
    pub fn play(&self, w: &World) -> Game {
        let mut game = Game::new(w, self.princess);
        let inputs = self.stages.iter().flat_map(|s| &s.1);
        inputs.for_each(|i| i.apply(w, &mut game, true, &mut Vec::new()));
        game
    }
}

impl Leg {
    /// The places to stand on, one after the other, in each area from `game` on.
    pub fn points(&self, w: &World, game: &Game) -> Vec<(u8, Vec<[f32; 3]>)> {
        let mut game = game.clone();
        let mut points = Vec::new();
        for (area, inputs) in &self.parts {
            let mut here = vec![game.position()];
            for input in inputs {
                input.apply(w, &mut game, false, &mut Vec::new());
                if game.area(w) == *area && matches!(input, Input::Move { .. }) {
                    here.push(game.position());
                }
            }
            points.push((*area, here));
        }
        points
    }
}

/// What the scripts allow at most: every object the player ever could see can be walked into, used
/// and hit, every test that ever could pass passes, and nothing gained is lost again. Geometry,
/// strength and time are left out, but for one thing: an object that solid cubes enclose on every
/// side cannot be used while they are there ([`Limit::enclosed`]), and [`WALLED`], which is a
/// result of the search. So what is impossible here is impossible in the game: a proof from the
/// data, but for that one. What is possible here need not be possible in the game.
#[derive(Clone, Debug, Default)]
pub struct Limit {
    pub areas: BTreeSet<u8>,
    /// Objects that can be there, and objects that can be away.
    pub present: BTreeSet<(u8, u8)>,
    pub absent: BTreeSet<(u8, u8)>,
    /// Bits that can be set, and that can be clear. A key is the bit of its number.
    pub set: BTreeSet<u8>,
    pub clear: BTreeSet<u8>,
    /// Variables some script can have written.
    pub written: BTreeSet<u8>,
    /// Objects whose code counts a killed spirit. Each does so once, as it goes away for good.
    pub kills: BTreeSet<(u8, u8)>,
    /// Object code that can run, and the area each GOTO leads to: (area, object, to).
    pub ran: BTreeSet<(u8, u8, Condition2)>,
    pub ways: BTreeSet<(u8, u8, u8)>,
}

impl Limit {
    pub fn won(&self) -> bool {
        self.areas.contains(&crate::rules::WIN_AREA)
    }

    /// Whether the scripts allow a win without what is banned.
    pub fn allows_win(w: &World, start: &Game, bans: &HashSet<Ban>) -> bool {
        Limit::new(w, start, bans).won()
    }

    fn size(&self) -> usize {
        let objects =
            self.present.len() + self.absent.len() + self.ran.len() + self.ways.len() + self.kills.len();
        objects + self.areas.len() + self.set.len() + self.clear.len() + self.written.len()
    }

    /// The most a player can reach from `start` without what is banned.
    pub fn new(w: &World, start: &Game, bans: &HashSet<Ban>) -> Limit {
        let mut b = Limit { areas: BTreeSet::from([start.area(w)]), ..Limit::default() };
        for area in w.area_ids() {
            for id in w.object_ids(area) {
                if start.is_present(w, area, id) { &mut b.present } else { &mut b.absent }.insert((area, id));
            }
        }
        for bit in 1..=32 {
            if start.bit(bit) { &mut b.set } else { &mut b.clear }.insert(bit);
        }
        loop {
            let before = b.size();
            for area in b.areas.clone() {
                for code in w.conditions(area).chain(w.conditions(255)) {
                    b.run(w, start, bans, (area, 0), code, None, 0);
                }
                for id in w.object_ids(area).chain(w.object_ids(255)) {
                    let global = w.object(area, id).is_none();
                    if !global && !b.present.contains(&(area, id)) || bans.contains(&Ban::Object(area, id)) {
                        continue;
                    }
                    if WALLED.iter().any(|(o, by)| *o == (area, id) && !b.absent.contains(by)) {
                        continue;
                    }
                    let code = w.code(if global { 255 } else { area }, id);
                    if !global && !code.is_empty() && b.enclosed(w, area, id) {
                        continue;
                    }
                    for on in [Condition::Collided, Condition::Shot, Condition::Activated] {
                        if code.iter().any(|i| i.condition == on) && !bans.contains(&Ban::Deed(area, id, on.into())) {
                            b.ran.insert((area, id, on.into()));
                            b.run(w, start, bans, (area, id), code, Some(on), 0);
                        }
                    }
                    for op in w.object(area, id).iter().flat_map(|o| &o.group_ops) {
                        b.run(w, start, bans, (area, id), &crate::parse_fcl(&op.condition), None, 0);
                    }
                }
            }
            if b.size() == before {
                return b;
            }
        }
    }

    /// Whether cubes that cannot go away hold every cell around the object, those at its edges and
    /// corners too: no player can touch it or have a free line to it. The edges count: the player
    /// is swept with a radius, so the edge of a door beside the cube that hides it opens it.
    pub fn enclosed(&self, w: &World, area: u8, id: u8) -> bool {
        let Some(o) = w.object(area, id) else { return false };
        let shut: Vec<_> = w
            .object_ids(area)
            .filter(|k| *k != id && !self.absent.contains(&(area, *k)))
            .filter_map(|k| w.object(area, k))
            .filter(|k| k.obj_type == 1)
            .collect();
        let span = |axis: usize| {
            let (from, size) = (o.pos_units[axis] as i32, o.size_units[axis] as i32);
            from - 1..from + size + 1
        };
        let held = |cell: [i32; 3]| {
            let inside = |k: &&crate::FObject| {
                (0..3).all(|a| {
                    let from = k.pos_units[a] as i32;
                    (from..from + k.size_units[a] as i32).contains(&cell[a])
                })
            };
            !(0..127).contains(&cell[0]) || cell[1] < 0 || !(0..127).contains(&cell[2]) || shut.iter().any(|k| inside(k))
        };
        if o.size_units.iter().filter(|s| **s == 0).count() > 1 || o.obj_type == 15 {
            return false;
        }
        span(0).all(|x| span(1).all(|y| span(2).all(|z| held([x, y, z]))))
    }

    /// Run a script every way it could go. `on` None is for scripts no player triggers.
    fn run(
        &mut self,
        w: &World,
        start: &Game,
        bans: &HashSet<Ban>,
        owner: (u8, u8),
        code: &[crate::FclInstruction],
        on: Option<Condition>,
        calls: u8,
    ) {
        // (instruction, skipping since depth, depth, area)
        let mut open = vec![(0usize, None::<i32>, 0i32, owner.0)];
        let mut seen = Vec::new();
        while let Some(at) = open.pop() {
            let (ip, skip, depth, area) = at;
            if ip >= code.len() {
                // Only where the script ends does the player get to do something
                if area != owner.0 {
                    self.areas.insert(area);
                    self.ways.insert((owner.0, owner.1, area));
                }
                continue;
            }
            if seen.contains(&at) {
                continue;
            }
            seen.push(at);
            let i = &code[ip];
            if on.is_some_and(|on| i.condition != on) {
                open.push((ip + 1, skip, depth, area));
                continue;
            }
            let test = matches!(i.opcode, 11 | 14 | 30..=33 | 46 | 47);
            let depth = depth + test as i32 - (i.opcode == 45) as i32;
            if let Some(at) = skip {
                let resumes = i.opcode == 44 && at == depth - 1 || i.opcode == 45 && at == depth;
                open.push((ip + 1, if resumes { None } else { skip }, depth, area));
                continue;
            }
            let (a, b) = (i.source as u8, i.destination as u8);
            let target = if i.destination > 0 { (a, b) } else { (area, a) };
            let mut next = (ip + 1, None, depth, area);
            match i.opcode {
                11 | 14 | 30..=33 | 46 | 47 => {
                    let bit = |set: bool| if set { &self.set } else { &self.clear }.contains(&a);
                    let sees = |o: (u8, u8), there: bool| {
                        w.object(o.0, o.1).is_none() || if there { &self.present } else { &self.absent }.contains(&o)
                    };
                    let (pass, fail) = match i.opcode {
                        11 => (self.written.contains(&a) || start.var(a) == i.destination & 0xFF, true),
                        14 => (bit(b != 0), bit(b == 0)),
                        30 => (sees((area, a), true), sees((area, a), false)),
                        31 => (sees((area, a), false), sees((area, a), true)),
                        32 => (sees((a, b), true), sees((a, b), false)),
                        33 => (sees((a, b), false), sees((a, b), true)),
                        46 if a == SPIRITS => (self.kills.len() as i32 + start.var(a) >= i.destination, true),
                        _ => (true, true),
                    };
                    if fail {
                        open.push((ip + 1, Some(depth - 1), depth, area));
                    }
                    if !pass {
                        continue;
                    }
                }
                44 => next.1 = Some(depth - 1),
                18 => {
                    if bans.contains(&Ban::Area(a)) || !w.area_ids().any(|x| x == a) {
                        continue;
                    }
                    if calls < 6 {
                        for code in w.conditions(a).chain(w.conditions(255)) {
                            self.run(w, start, bans, (a, 0), code, Some(Condition::Collided), calls + 1);
                        }
                    }
                    next.3 = a;
                }
                48 => {
                    if calls < 6 && !bans.contains(&Ban::Object(area, a)) {
                        let home = if w.object(area, a).is_some() { area } else { 255 };
                        for on in [Condition::Collided, Condition::Shot, Condition::Activated] {
                            self.run(w, start, bans, (area, a), w.code(home, a), Some(on), calls + 1);
                        }
                    }
                    let block = code[ip..].iter().position(|n| n.condition != i.condition);
                    next.0 = block.map_or(code.len(), |n| ip + n);
                }
                3..=8 | 16 | 17 | 37 => {
                    let target = if i.opcode == 37 { (area, a) } else { target };
                    let (show, hide) = match i.opcode {
                        4 | 7 | 37 => (true, false),
                        3 | 6 => (true, true),
                        _ => (false, true),
                    };
                    // Showing a group shows its members
                    let kids = w.object(target.0, target.1).map_or(Vec::new(), |o| o.child_ids.clone());
                    for id in kids.into_iter().chain([target.1]) {
                        let atom = |there| Ban::Atom(Atom::Object { area: target.0, id, there });
                        if show && !bans.contains(&atom(true)) {
                            self.present.insert((target.0, id));
                        }
                        if hide && !bans.contains(&atom(false)) {
                            self.absent.insert((target.0, id));
                        }
                    }
                }
                12 | 13 | 29 => {
                    if i.opcode != 13 && !bans.contains(&Ban::Atom(Atom::Bit { bit: a, set: true })) {
                        self.set.insert(a);
                    }
                    if i.opcode != 12 {
                        self.clear.insert(a);
                    }
                }
                1 | 2 | 9 | 10 | 19 | 20 => {
                    self.written.insert(a);
                    // The shared parts of spirits in area 255 only show where a sensor stands
                    if i.opcode != 20 && i.opcode != 10 && a == SPIRITS && w.object(owner.0, owner.1).is_some() {
                        self.kills.insert(owner);
                    }
                    // The next redraw makes variable 32 a key
                    if i.opcode == 20 && a == 32 && !bans.contains(&Ban::Atom(Atom::Bit { bit: b, set: true })) {
                        self.set.insert(b);
                    }
                }
                _ => {}
            }
            open.push(next);
        }
    }
}

/// A smallest set of `items` that is enough: without any one of them `enough` fails. `enough` is
/// told what is left. Items are tried from the front, so the first ones go first.
pub fn minimal<T: Copy + Eq + Hash>(items: &[T], enough: &dyn Fn(&[T]) -> bool) -> Vec<T> {
    let mut kept = items.to_vec();
    let mut chunk = (kept.len() / 4).max(1);
    loop {
        let mut at = 0;
        while at < kept.len() {
            let mut less = kept.clone();
            less.drain(at..(at + chunk).min(kept.len()));
            if enough(&less) {
                kept = less;
            } else {
                at += chunk;
            }
        }
        if chunk == 1 {
            return kept;
        }
        chunk = (chunk / 2).max(1);
    }
}
