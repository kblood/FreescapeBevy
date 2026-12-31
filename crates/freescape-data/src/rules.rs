//! The headless game: Castle Master 1 DOS without a screen.
//!
//! [`World`] holds what the database says and never changes. [`Game`] is one
//! state of play: cheap to clone, driven by actions. Each action records what
//! happened in [`Game::events`]. File names refer to ScummVM's
//! `engines/freescape`; where it branches, this follows `isCastle() && isDOS()`.
//!
//! - An action takes no game time; [`Game::pass_ticks`] does. After each action
//!   the frame work that does not depend on the clock runs until nothing is
//!   left: objects that appeared, drops, keys, endings.
//! - REDRAW and DELAY take no time here either; they are in the event log.
//! - An object that is invisible or destroyed is not collided with, not hit and
//!   not picked, and its state lasts when the player leaves the area
//!   (`Area::resetArea` is only called by `initGameState`).

use crate::cell_movement::{
    self, CellMovement, CellObject, CellPlayer, MAX_HEIGHT_NUMBER, SMOOTH_STEPS, STEPS,
};
use crate::fcl::{parse_fcl, Condition, FclInstruction};
use crate::fcl_vm::{
    collect_key, execute_code, var_get, var_set, AreaView, FclEffects, FclEvent, FclState,
    ObjState, Triggers, MAX_BITS, VAR_ENERGY, VAR_SCORE, VAR_SHIELD,
};
use crate::objects::{global_structure_ids, parse_area_objects, FObject};
use crate::{parse_area_conditions, parse_dos_db, parse_global_conditions, rolling_xor_decrypt};
use std::hash::{Hash, Hasher};

/// Ticks per second (freescape.cpp, `_ticks`).
pub const TICKS_PER_SECOND: u32 = 50;
/// A shot arrives after 8 frames of 1/60 s (movement.cpp:299, freescape.cpp:1426).
pub const SHOT_TICKS: u32 = 7;
/// Entering this area wins the DOS game (castle.cpp, `hasEscaped`).
pub const WIN_AREA: u8 = 74;
/// The way out of area 1, entered looking down (castle.cpp:693, dos.cpp).
const END_AREA: (u8, u8) = (1, 42);
/// Variables with a meaning of their own (castle.cpp:44-50, 2255).
const VAR_SPIRITS_KILLED: usize = 28;
const VAR_CRAWLING: usize = 30;
/// Bit of the princess, the other playable character (castle.cpp:840).
const BIT_PRINCESS: usize = 32;
/// castle.cpp:95-97
const SPIRITS_TO_KILL: i32 = 26;
const SPIRITS_METER_MAX: i32 = 64;
const SPIRITS_METER_START: i32 = 32;

/// Indexes of the engine's own messages in the DOS message table (dos.cpp).
pub mod message {
    pub const TIMEOUT: u8 = 1;
    pub const NO_STRENGTH: u8 = 2;
    pub const CRUSHED: u8 = 3;
    pub const FALLEN: u8 = 4;
    pub const OUT_OF_REACH: u8 = 7;
    pub const NO_EFFECT: u8 = 8;
    pub const NO_ROOM: u8 = 11;
    pub const TOO_WEAK: u8 = 12;
    pub const CRAWL: u8 = 13;
    pub const WALK: u8 = 14;
    pub const RUN: u8 = 15;
}

const CUBE: u8 = 1;
const SENSOR: u8 = 2;
const RECTANGLE: u8 = 3;
const LINE: u8 = 10;
const GROUP: u8 = 15;
const NONE: u16 = u16::MAX;
/// GOTO inside the conditions a GOTO runs. ScummVM has no limit; the data nests none.
const MAX_GOTO_DEPTH: u8 = 8;
/// Frames an action may keep busy. Conditions that show an object on every pass need two.
const MAX_FRAMES: u32 = 16;

/// Half the horizontal field of view of 75 degrees, and the 1.6 view aspect (freescape.cpp, `_fieldOfView`).
const FOV_DEGREES: f32 = 75.0;
const ASPECT: f32 = 1.6;
/// The view is 240 pixels wide (castle.cpp, `_viewArea`).
const HALF_VIEW_WIDTH: f32 = 120.0;
const RAY: f32 = 8192.0;

type V3 = [f32; 3];

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mad(a: V3, b: V3, k: f32) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn normalized(a: V3) -> V3 {
    let length = dot(a, a).sqrt();
    if length > 0.0 { a.map(|v| v / length) } else { a }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Aabb {
    min: V3,
    max: V3,
}

impl Aabb {
    fn of(points: impl IntoIterator<Item = V3>) -> Aabb {
        let mut b = Aabb { min: [f32::INFINITY; 3], max: [f32::NEG_INFINITY; 3] };
        for p in points {
            for a in 0..3 {
                b.min[a] = b.min[a].min(p[a]);
                b.max[a] = b.max[a].max(p[a]);
            }
        }
        b
    }

    fn moved(&self, by: V3) -> Aabb {
        Aabb { min: mad(self.min, by, 1.0), max: mad(self.max, by, 1.0) }
    }

    /// Touching boxes do not collide (math/aabb.cpp:80).
    fn collides(&self, other: &Aabb) -> bool {
        (0..3).all(|a| self.max[a] > other.min[a] && self.min[a] < other.max[a])
    }

    /// The largest projection on `axis` (area.cpp:237).
    fn reach(&self, axis: V3) -> f32 {
        (0..3).map(|a| axis[a] * if axis[a] >= 0.0 { self.max[a] } else { self.min[a] }).sum()
    }
}

/// A script, with the triggers that occur in it.
#[derive(Clone, Debug, Default)]
struct Code {
    instructions: Vec<FclInstruction>,
    has: Triggers,
}

impl Code {
    fn parse(bytes: &[u8]) -> Code {
        let instructions = parse_fcl(bytes);
        let has = |c| instructions.iter().any(|i| i.condition == c);
        Code {
            has: Triggers {
                collided: has(Condition::Collided),
                timeout: has(Condition::Timeout),
                shot: has(Condition::Shot),
                activated: has(Condition::Activated),
            },
            instructions,
        }
    }
}

#[derive(Clone, Debug)]
struct WorldObject {
    source: FObject,
    code: Code,
    /// As the movement sees it, at its first place. None for groups.
    cell: Option<CellObject>,
    /// Actual bounds, None for sensors and groups.
    bounds: Option<Aabb>,
    /// Header bounds, which the painter sorts by (geometricobject.cpp:191).
    sort_bounds: Aabb,
    /// Ends of a line; `slanted` when it is along no axis.
    line: Option<[V3; 2]>,
    slanted: bool,
    transparent: bool,
    /// Index into the moved origins of a `Game`, for members of a group.
    member: u16,
    /// Index of the group STARTANIM on this object starts.
    group: u16,
}

#[derive(Clone, Debug)]
struct GroupData {
    object: u16,
    /// Object indices in link order; the first one goes where the operation says.
    members: Vec<u16>,
    origins: Vec<[u8; 3]>,
    ops: Vec<(u8, [u8; 3], Code)>,
}

#[derive(Clone, Debug)]
struct AreaData {
    id: u8,
    scale: i32,
    /// Object index by id, `NONE` when absent.
    slots: Box<[u16; 256]>,
    /// Movement order: area objects, then global ones (movement.cpp:848).
    moving: Vec<u16>,
    /// Order of `_drawableObjects` (area.cpp:84-88, 905).
    drawable: Vec<u16>,
    sensors: Vec<u16>,
    groups: Vec<u16>,
    entrances: Vec<(u8, [u8; 3], [u8; 3])>,
    conditions: Vec<Code>,
    /// Areas 1 and 2: open, with a floor that is not in the database (castle.cpp:1773).
    outside: bool,
}

/// Everything the database defines, parsed once.
#[derive(Clone, Debug)]
pub struct World {
    areas: Vec<AreaData>,
    area_index: Box<[u16; 256]>,
    objects: Vec<WorldObject>,
    groups: Vec<GroupData>,
    member_origins: Vec<[u8; 3]>,
    global_conditions: Vec<Code>,
    global_entrance_code: Vec<(u8, Code)>,
    pub start_area: u8,
    pub start_entrance: u8,
}

/// Iteration order of a `Common::HashMap<uint16, ...>` filled in this order
/// (common/hashmap.h:455-585). The order of links in a group follows it.
fn hash_map_order(ids: &[u8]) -> Vec<u8> {
    fn place(table: &mut [Option<u8>], id: u8) {
        let mask = table.len() - 1;
        let (mut slot, mut perturb) = (id as usize & mask, id as usize);
        while table[slot].is_some() {
            slot = (5 * slot + perturb + 1) & mask;
            perturb >>= 5;
        }
        table[slot] = Some(id);
    }
    let mut table = vec![None; 16];
    for (i, &id) in ids.iter().enumerate() {
        place(&mut table, id);
        if (i + 1) * 3 > table.len() * 2 {
            let old: Vec<u8> = table.iter().flatten().copied().collect();
            table = vec![None; table.len() * if table.len() < 500 { 4 } else { 2 }];
            old.into_iter().for_each(|id| place(&mut table, id));
        }
    }
    table.into_iter().flatten().collect()
}

impl WorldObject {
    fn new(source: FObject, scale: i32, global: bool) -> WorldObject {
        let world = |raw: u8| 32.0 * raw as f32 / scale as f32;
        let origin = source.pos_units.map(world);
        let size = source.size_units.map(world);
        let end = mad(origin, size, 1.0);
        let cell = CellObject::from_object(&source, global);
        let kind = cell.map_or(GROUP, |c| c.obj_type);
        let ord: Vec<f32> = source.ordinates.iter().map(|o| world(*o)).collect();
        let points: Vec<V3> = ord.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();

        // A rectangle with two flat axes is a line (geometricobject.cpp:157-172)
        let flat = source.size_units.iter().filter(|s| **s == 0).count();
        let line = match kind {
            RECTANGLE if flat >= 2 => Some([origin, end]),
            LINE if points.len() == 2 => Some([points[0], points[1]]),
            _ => None,
        };
        let bounds = Self::bounds(kind, &source, origin, size, &ord, &points, line);
        let slanted = line.is_some_and(|[a, b]| (0..3).filter(|i| a[*i] == b[*i]).count() < 2);
        WorldObject {
            code: if cell.is_some() { Code::parse(&source.fcl_bytes) } else { Code::default() },
            cell,
            bounds,
            sort_bounds: Aabb::of([origin, end]),
            line,
            slanted,
            transparent: !source.colors.is_empty() && source.colors.iter().all(|c| *c == 0),
            member: NONE,
            group: NONE,
            source,
        }
    }

    /// `GeometricObject::computeBoundingBox` (geometricobject.cpp:291-428).
    fn bounds(
        kind: u8,
        source: &FObject,
        origin: V3,
        size: V3,
        ord: &[f32],
        points: &[V3],
        line: Option<[V3; 2]>,
    ) -> Option<Aabb> {
        if let Some(ends) = line {
            // Two units thick on the axes the header says are flat
            let zero = source.size_units.map(|s| s == 0);
            let mut pad = [0.0; 3];
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                if zero[a] && zero[b] {
                    (pad[a], pad[b]) = (2.0, 2.0);
                    break;
                }
            }
            return Some(Aabb::of(ends.into_iter().flat_map(|e| [e, mad(e, pad, 1.0)])));
        }
        match kind {
            CUBE | RECTANGLE => Some(Aabb::of([origin, mad(origin, size, 1.0)])),
            11..=14 if !points.is_empty() => Some(Aabb::of(points.iter().copied())),
            4..=9 if ord.len() == 4 => {
                // The axis from the base to the top, whether the base is at the far side, and
                // the axes of the first and second ordinate of each corner of the top
                let (axis, base_far, u, v) = match kind {
                    4 => (0, false, 1, 2),
                    5 => (0, true, 1, 2),
                    6 => (1, false, 0, 2),
                    7 => (1, true, 0, 2),
                    8 => (2, false, 0, 1),
                    _ => (2, true, 0, 1),
                };
                let base = if base_far { size[axis] } else { 0.0 };
                let mut corners = Vec::with_capacity(8);
                for (cu, cv) in [(0.0, 0.0), (size[u], size[v])] {
                    let mut p = [0.0; 3];
                    (p[axis], p[u], p[v]) = (base, cu, cv);
                    corners.push(mad(origin, p, 1.0));
                }
                for (cu, cv) in [(ord[0], ord[1]), (ord[2], ord[3])] {
                    let mut p = [0.0; 3];
                    (p[axis], p[u], p[v]) = (size[axis] - base, cu, cv);
                    corners.push(mad(origin, p, 1.0));
                }
                Some(Aabb::of(corners))
            }
            _ => None,
        }
    }
}

impl World {
    /// Parse the encrypted database file (`CMEDF`).
    pub fn parse(file: &[u8]) -> Result<World, String> {
        Self::from_decrypted(&rolling_xor_decrypt(file, 24))
    }

    /// Parse the decrypted database.
    pub fn from_decrypted(data: &[u8]) -> Result<World, String> {
        let db = parse_dos_db(data)?;
        let parse = |a: &crate::AreaHeader| parse_area_objects(data, a.offset, a.object_count, a.scale);
        let global = db.areas.iter().find(|a| a.area_id == 255).ok_or("no global area 255")?;
        let pool = parse(global)?;
        let mut world = World {
            areas: Vec::new(),
            area_index: Box::new([NONE; 256]),
            objects: Vec::new(),
            groups: Vec::new(),
            member_origins: Vec::new(),
            global_conditions: parse_global_conditions(data).iter().map(|c| Code::parse(c)).collect(),
            global_entrance_code: pool
                .iter()
                .filter(|o| o.obj_type == 0)
                .map(|o| (o.id, Code::parse(&o.fcl_bytes)))
                .collect(),
            start_area: db.start_area,
            start_entrance: db.start_entrance,
        };
        for header in &db.areas {
            let conditions = parse_area_conditions(data, header.offset, header.c_ptr);
            world.add_area(header, parse(header)?, &pool, &conditions);
        }
        for area in [world.start_area, WIN_AREA] {
            world.area(area).ok_or_else(|| format!("no area {area}"))?;
        }
        Ok(world)
    }

    /// An area with its share of area 255 (castle.cpp:1735-1775).
    fn add_area(
        &mut self,
        header: &crate::AreaHeader,
        local: Vec<FObject>,
        pool: &[FObject],
        conditions: &[Vec<u8>],
    ) {
        let id = header.area_id;
        let scale = header.scale.max(1) as i32;
        let is_entrance = |o: &&FObject| o.obj_type == 0;
        let structure = global_structure_ids(&local);
        let place = |o: &FObject| (o.id, o.pos_units, o.size_units);
        let mut entrances: Vec<_> = local.iter().filter(is_entrance).map(place).collect();
        for e in pool.iter().filter(is_entrance) {
            // castle.cpp:1760-1770: every global entrance the area lacks
            if !entrances.iter().any(|l| l.0 == e.id) {
                entrances.push(place(e));
            }
        }

        let first = self.objects.len() as u16;
        let mut area = AreaData {
            id,
            scale,
            slots: Box::new([NONE; 256]),
            moving: Vec::new(),
            drawable: Vec::new(),
            sensors: Vec::new(),
            groups: Vec::new(),
            entrances,
            conditions: conditions.iter().map(|c| Code::parse(c)).collect(),
            outside: id == 1 || id == 2,
        };
        for o in local.into_iter().filter(|o| o.obj_type != 0) {
            area.slots[o.id as usize] = self.objects.len() as u16;
            self.objects.push(WorldObject::new(o, scale, id == 255));
        }
        let ids: Vec<u8> = self.objects[first as usize..].iter().map(|o| o.source.id).collect();
        area.drawable = hash_map_order(&ids).iter().map(|i| area.slots[*i as usize]).collect();

        // Link the area's own groups in map order (8bitBinaryLoader.cpp:811-820)
        let mut links: Vec<(u16, Vec<u16>)> = Vec::new();
        if id != 255 {
            for &g in &area.drawable {
                let group = &self.objects[g as usize].source;
                if group.obj_type == GROUP {
                    let linked = |o: &&u16| {
                        group.child_ids.contains(&self.objects[**o as usize].source.id)
                    };
                    links.push((g, area.drawable.iter().filter(linked).copied().collect()));
                }
            }
        }

        // addStructure, then the ghosts of sensors 125-127 (castle.cpp:1740-1758)
        let mut imported: Vec<u16> = Vec::new();
        let mut import = |world: &mut World, area: &mut AreaData, gid: u8| {
            let object = pool.iter().find(|o| o.id == gid && o.obj_type != 0);
            if let Some(o) = object.filter(|_| area.slots[gid as usize] == NONE) {
                let index = world.objects.len() as u16;
                area.slots[gid as usize] = index;
                world.objects.push(WorldObject::new(o.clone(), scale, true));
                area.drawable.insert(0, index); // area.cpp:905
                imported.push(index);
            }
        };
        if id != 255 {
            for gid in structure {
                import(self, &mut area, gid);
            }
            for (sensor, groups) in crate::SENSOR_GHOST_MAP {
                if area.slots[*sensor as usize] == NONE {
                    continue;
                }
                for gid in *groups {
                    let Some(group) = pool.iter().find(|o| o.id == *gid) else { continue };
                    import(self, &mut area, *gid);
                    for member in &group.child_ids {
                        import(self, &mut area, *member);
                    }
                    let members = group.child_ids.iter().map(|m| area.slots[*m as usize]);
                    let members = members.filter(|m| *m != NONE).collect();
                    links.push((area.slots[*gid as usize], members));
                }
            }
        }
        for (g, members) in links {
            self.add_group(g, members);
        }

        // Load order: the area's objects, then the global ones in the order of area 255
        area.moving = (first..first + ids.len() as u16).collect();
        let rank = |i: &u16| pool.iter().position(|o| o.id == self.objects[*i as usize].source.id);
        imported.sort_by_key(rank);
        area.moving.extend(imported);
        let kind = |i: &u16| self.objects[*i as usize].source.obj_type;
        area.sensors = area.moving.iter().copied().filter(|i| kind(i) == SENSOR).collect();
        let groups = area.drawable.iter().filter(|i| kind(i) == GROUP);
        area.groups = groups.map(|i| self.objects[*i as usize].group).filter(|g| *g != NONE).collect();
        self.area_index[id as usize] = self.areas.len() as u16;
        self.areas.push(area);
    }

    fn add_group(&mut self, object: u16, members: Vec<u16>) {
        let index = self.groups.len() as u16;
        for &m in &members {
            let o = &mut self.objects[m as usize];
            o.group = index; // group.cpp:92, the last link counts
            if o.member == NONE {
                o.member = self.member_origins.len() as u16;
                self.member_origins.push(o.source.pos_units);
            }
        }
        let origins = members.iter().map(|m| self.objects[*m as usize].source.pos_units).collect();
        let group = &mut self.objects[object as usize];
        group.group = index;
        let ops = group.source.group_ops.iter();
        let ops = ops.map(|op| (op.opcode, op.position, Code::parse(&op.condition))).collect();
        self.groups.push(GroupData { object, members, origins, ops });
    }

    fn area(&self, id: u8) -> Option<&AreaData> {
        self.areas.get(self.area_index[id as usize] as usize)
    }

    fn slot(&self, area: u8, id: u8) -> Option<usize> {
        let slot = self.area(area)?.slots[id as usize];
        (slot != NONE).then_some(slot as usize)
    }

    /// Ids of all areas but the global one, in file order.
    pub fn area_ids(&self) -> impl Iterator<Item = u8> + '_ {
        self.areas.iter().map(|a| a.id).filter(|id| *id != 255)
    }

    pub fn scale(&self, area: u8) -> Option<i32> {
        self.area(area).map(|a| a.scale)
    }

    /// Ids of the objects in an area, imported ones included, in movement order.
    pub fn object_ids(&self, area: u8) -> impl Iterator<Item = u8> + '_ {
        let slots = self.area(area).map_or(&[][..], |a| &a.moving);
        slots.iter().map(|s| self.objects[*s as usize].source.id)
    }

    pub fn object(&self, area: u8, id: u8) -> Option<&FObject> {
        self.slot(area, id).map(|s| &self.objects[s].source)
    }

    /// The code of an object; empty for objects that never run any.
    pub fn code(&self, area: u8, id: u8) -> &[FclInstruction] {
        self.slot(area, id).map_or(&[], |s| &self.objects[s].code.instructions)
    }

    /// The conditions of an area, or of all areas for 255.
    pub fn conditions(&self, area: u8) -> impl Iterator<Item = &[FclInstruction]> {
        let codes = match area {
            255 => &self.global_conditions[..],
            _ => self.area(area).map_or(&[][..], |a| &a.conditions),
        };
        codes.iter().map(|c| &c.instructions[..])
    }

    /// Entrances an area has of its own and from area 255.
    pub fn entrance_ids(&self, area: u8) -> impl Iterator<Item = u8> + '_ {
        let entrances = self.area(area).map_or(&[][..], |a| &a.entrances);
        entrances.iter().map(|e| e.0).filter(|id| *id != 254 && *id != 255)
    }
}

/// How the player moves; crawling also halves the height (castle.cpp:967-1010).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gait {
    Crawl,
    Walk,
    Run,
}

/// Direction of a step, relative to the heading (movement.cpp:529).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepDir {
    Forward,
    Back,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ending {
    /// Entered area 74 (castle.cpp:884).
    Won,
    NoStrength,
    Fallen,
    Crushed,
    /// The spirits took over the castle.
    Timeout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HurtBy {
    Fall,
    Ghost,
    /// A small object appeared on the player (movement.cpp:1105).
    Object,
}

/// What an action did, in order. Within one script, visibility changes come before the
/// messages, sounds and bits they stand between, up to the next GOTO.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameEvent {
    /// The player entered an area.
    Goto { area: u8, entrance: u8 },
    /// The code of an object was run with this trigger.
    Code { area: u8, id: u8, trigger: Condition },
    /// An object changed.
    Object { area: u8, id: u8, visible: bool, destroyed: bool },
    Bit { bit: u8, set: bool },
    Key(u8),
    /// Older messages vanish.
    ClearMessages,
    /// A message by index, from a script or one of [`message`].
    Message(u8),
    /// A riddle page (PRINT 129 and up, castle.cpp:1677).
    Riddle(u8),
    Sound { id: u8, sync: bool },
    /// The player walked into something solid (movement.cpp:1040).
    Bump,
    Climbed,
    /// A fall that does not hurt by itself.
    Fell { cells: u8 },
    Hurt { strength: i32, by: HurtBy },
    StartAnim { area: u8, id: u8 },
    Spfx { area: u8, src: u8, dst: u8 },
    Redraw,
    /// 1/50 s.
    Delay(u8),
    Ended(Ending),
}

/// What the pointer is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Nothing,
    /// The floor of areas 1 and 2.
    Floor,
    Object(u8),
}

/// What activating an object at the current position can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Ok,
    TooFar,
    /// More than 5 cells of 32 world units on some axis: nothing happens.
    TooLarge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct GroupState {
    step: i16,
    active: bool,
}

/// One state of play.
#[derive(Clone, Debug)]
pub struct Game {
    /// Bits, variables, strength and keys.
    pub state: FclState,
    sim: Sim,
}

#[derive(Clone, Debug)]
struct Sim {
    /// Index into `World::areas`.
    area: usize,
    player: CellPlayer,
    /// The eyes in world units, finer than `player` with smooth movement.
    position: V3,
    yaw: f32,
    pitch: f32,
    gait: Gait,
    movement: CellMovement,
    /// `movement.objects` is out of date.
    stale: bool,
    hidden: Vec<u64>,
    destroyed: Vec<u64>,
    explored: [u64; 4],
    groups: Vec<GroupState>,
    /// Current origins of group members.
    origins: Vec<[u8; 3]>,
    /// Objects shown and not yet checked against the player (cellmovement.cpp:84).
    appeared: Vec<(u8, u8)>,
    settle: bool,
    drop: bool,
    fallen: bool,
    crushed: bool,
    /// The groups of the area have not moved since the player came.
    animate: bool,
    shot: Option<Shot>,
    shot_until: u32,
    /// The area whose sensors are live: the last one entered by an entrance (movement.cpp:229).
    sensor_area: usize,
    ticks: u32,
    spirits_meter: i32,
    timed_out: bool,
    smooth: SmoothStep,
    goto_depth: u8,
    /// Whether the last scripts played a sound or changed the area.
    sounded: bool,
    moved_area: bool,
    logged_bits: [u8; MAX_BITS],
    ending: Option<Ending>,
    events: Vec<GameEvent>,
}

#[derive(Clone, Copy, Debug)]
struct Shot {
    area: usize,
    /// None for the floor.
    object: Option<u8>,
}

/// A step made by smooth movement (movement.cpp:1105-1202).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct SmoothStep {
    travel: f32,
    collided: u16,
    face: bool,
    blocked: bool,
}

fn bit_get(bits: &[u64], i: usize) -> bool {
    bits[i / 64] >> (i % 64) & 1 != 0
}

fn bit_set(bits: &mut [u64], i: usize, on: bool) {
    if on {
        bits[i / 64] |= 1 << (i % 64);
    } else {
        bits[i / 64] &= !(1 << (i % 64));
    }
}

impl Sim {
    /// Take back what a move from `from` (eyes, world and units) went into a solid object.
    fn keep_out(&mut self, (world, units): ([f32; 3], [i16; 3])) {
        if let Some([x, z]) = self.movement.keep_out(&self.player, units) {
            for (axis, _) in [(0, x), (2, z)].into_iter().filter(|(_, keep)| !keep) {
                self.position[axis] = world[axis];
                self.player.position[axis] = units[axis];
            }
        }
    }

    fn present(&self, slot: usize) -> bool {
        !bit_get(&self.hidden, slot) && !bit_get(&self.destroyed, slot)
    }

    fn origin(&self, o: &WorldObject) -> [u8; 3] {
        if o.member == NONE { o.source.pos_units } else { self.origins[o.member as usize] }
    }

    /// The object as the movement sees it, where it is now (movement.cpp:818).
    fn cell(&self, o: &WorldObject) -> Option<CellObject> {
        o.cell.map(|c| CellObject { origin: self.origin(o), ..c })
    }

    /// How far a group has moved the object, in world units.
    fn offset(&self, o: &WorldObject, scale: i32) -> V3 {
        if o.member == NONE {
            return [0.0; 3];
        }
        let now = self.origin(o);
        [0, 1, 2].map(|a| {
            32.0 * (now[a] as f32 - o.source.pos_units[a] as f32) / scale as f32
        })
    }

    fn set_visible(&mut self, w: &World, area: u8, slot: usize, visible: bool, destroyed: bool) {
        if (bit_get(&self.hidden, slot), bit_get(&self.destroyed, slot)) == (!visible, destroyed) {
            return;
        }
        bit_set(&mut self.hidden, slot, !visible);
        bit_set(&mut self.destroyed, slot, destroyed);
        self.stale = true;
        let id = w.objects[slot].source.id;
        self.events.push(GameEvent::Object { area, id, visible, destroyed });
    }

    /// Refresh the object list of `prepareCellMovement` (movement.cpp:832-858).
    fn refresh_objects(&mut self, w: &World) {
        if !self.stale {
            return;
        }
        let mut list = std::mem::take(&mut self.movement.objects);
        list.clear();
        let present = w.areas[self.area].moving.iter().filter(|s| self.present(**s as usize));
        list.extend(present.filter_map(|s| self.cell(&w.objects[*s as usize])));
        self.movement.objects = list;
        self.stale = false;
    }

    /// The bounds of a present object, where it is now.
    fn bounds(&self, w: &World, slot: usize, scale: i32) -> Option<Aabb> {
        let o = &w.objects[slot];
        let bounds = o.bounds.filter(|_| self.present(slot))?;
        Some(if o.member == NONE { bounds } else { bounds.moved(self.offset(o, scale)) })
    }

    /// castle.cpp:2230
    fn ghost_in_area(&self, w: &World) -> bool {
        w.areas[self.sensor_area].sensors.iter().any(|s| self.present(*s as usize))
    }

    /// `Area::hasActiveGroups` (area.cpp:590), `Group::isActive` (group.h)
    fn has_active_groups(&self, w: &World) -> bool {
        w.areas[self.area].groups.iter().any(|&g| {
            let state = self.groups[g as usize];
            state.active && state.step > 0 && self.present(w.groups[g as usize].object as usize)
        })
    }

    /// `Group::assemble` (group.cpp:97)
    fn assemble(&mut self, w: &World, group: &GroupData, to: [u8; 3]) {
        for (m, origin) in group.members.iter().zip(&group.origins) {
            let now = [0, 1, 2].map(|a| {
                to[a].wrapping_add(origin[a]).wrapping_sub(group.origins[0][a])
            });
            let place = &mut self.origins[w.objects[*m as usize].member as usize];
            if *place != now {
                *place = now;
                self.stale = true;
            }
        }
    }
}

/// The areas as the scripts see them.
struct View<'a> {
    w: &'a World,
    sim: &'a mut Sim,
}

impl AreaView for View<'_> {
    fn current_area(&self) -> u8 {
        self.w.areas[self.sim.area].id
    }

    fn object(&self, area: u8, id: u8) -> Option<ObjState> {
        self.w.slot(area, id).map(|s| ObjState {
            invisible: bit_get(&self.sim.hidden, s),
            destroyed: bit_get(&self.sim.destroyed, s),
        })
    }

    fn set_object(&mut self, area: u8, id: u8, state: ObjState) {
        let Some(slot) = self.w.slot(area, id) else { return };
        self.sim.set_visible(self.w, area, slot, !state.invisible, state.destroyed);
        if !state.invisible {
            // VIS counts as an appearance even if the object was visible (execution_freescape.cpp:753)
            self.sim.settle = true;
            if !self.sim.appeared.contains(&(area, id)) {
                self.sim.appeared.push((area, id));
            }
        } else {
            self.sim.drop = true; // execution_freescape.cpp:707, 808
        }
    }

    /// Castle's DESTROY makes nothing drop, and a dying ghost ends the shot (castle.cpp:1640-1667).
    fn destroy_object(&mut self, area: u8, id: u8) {
        let Some(slot) = self.w.slot(area, id) else { return };
        let ghost = self.w.objects[slot].source.obj_type == SENSOR;
        if ghost && !bit_get(&self.sim.destroyed, slot) {
            self.sim.shot_until = self.sim.ticks;
        }
        self.sim.set_visible(self.w, area, slot, false, true);
    }

    fn has_area(&self, area: u8) -> bool {
        self.w.area(area).is_some()
    }

    fn object_code(&self, area: u8, id: u8) -> Option<Vec<FclInstruction>> {
        self.w.slot(area, id).map(|s| self.w.objects[s].code.instructions.clone())
    }

    fn global_entrance_code(&self, id: u8) -> Option<Vec<FclInstruction>> {
        let code = self.w.global_entrance_code.iter().find(|c| c.0 == id);
        code.map(|c| c.1.instructions.clone())
    }

    fn enter_area(&mut self, area: u8, entrance: u8, st: &mut FclState, fx: &mut FclEffects) -> bool {
        if self.w.area(area).is_none() || self.sim.goto_depth >= MAX_GOTO_DEPTH {
            return false;
        }
        self.log(st, fx);
        self.goto_area(area, entrance, st);
        true
    }
}

impl View<'_> {
    /// Move what a script did to the event log, and start the animations it asked for.
    fn log(&mut self, st: &mut FclState, fx: &mut FclEffects) {
        let sim = &mut *self.sim;
        if st.bits != sim.logged_bits {
            for bit in 1..MAX_BITS {
                if st.bits[bit] != sim.logged_bits[bit] {
                    sim.events.push(GameEvent::Bit { bit: bit as u8, set: st.bits[bit] != 0 });
                }
            }
            sim.logged_bits = st.bits;
        }
        for event in fx.events.drain(..) {
            let event = match event {
                FclEvent::Goto { area, entrance } => {
                    sim.moved_area = true;
                    GameEvent::Goto { area, entrance }
                }
                // castle.cpp:1670-1689
                FclEvent::Print(index @ 129..) => GameEvent::Riddle(index - 129),
                FclEvent::Print(index) => GameEvent::Message(index),
                FclEvent::ClearMessages => GameEvent::ClearMessages,
                FclEvent::NoEffect => GameEvent::Message(message::NO_EFFECT),
                FclEvent::Sound { id, sync } => {
                    sim.sounded = true;
                    GameEvent::Sound { id, sync }
                }
                FclEvent::StartAnim { area, id } => {
                    sim.events.push(GameEvent::StartAnim { area, id });
                    // `executeStartAnim`, `Group::start` (group.cpp:178): the step stays
                    let Some(slot) = self.w.slot(area, id) else { continue };
                    let Some(group) = self.w.groups.get(self.w.objects[slot].group as usize) else {
                        continue;
                    };
                    if !bit_get(&sim.destroyed, group.object as usize) {
                        let index = self.w.objects[slot].group as usize;
                        sim.groups[index].active = true;
                        sim.set_visible(self.w, area, group.object as usize, true, false);
                    }
                    continue;
                }
                FclEvent::Spfx { area, src, dst } => GameEvent::Spfx { area, src, dst },
                FclEvent::Redraw => GameEvent::Redraw,
                FclEvent::Delay(ticks) => GameEvent::Delay(ticks),
                FclEvent::Key(key) => GameEvent::Key(key),
            };
            sim.events.push(event);
        }
        st.printed.clear();
        st.gotos.clear();
    }

    /// Run a script; true when it did something besides tests.
    fn run(&mut self, code: &Code, on: Triggers, st: &mut FclState) -> bool {
        let has = code.has;
        let runs = (on.collided && has.collided)
            || (on.timeout && has.timeout)
            || (on.shot && has.shot)
            || (on.activated && has.activated);
        if !runs {
            return false;
        }
        let mut fx = execute_code(&code.instructions, on, self, st);
        self.log(st, &mut fx);
        fx.executed
    }

    /// The conditions of the area, then the global ones (execution_freescape.cpp:80-100). An area
    /// left by a GOTO still runs the rest of its conditions.
    fn run_conditions(&mut self, on: Condition, st: &mut FclState) {
        let w = self.w;
        for code in w.areas[self.sim.area].conditions.iter().chain(&w.global_conditions) {
            self.run(code, Triggers::only(on), st);
        }
    }

    /// `executeObjectConditions` (execution_freescape.cpp:55-78) for an object of the current area.
    fn run_object(&mut self, area: usize, id: u8, on: Condition, st: &mut FclState) {
        let w = self.w;
        let area = &w.areas[area];
        let code = match area.slots[id as usize] {
            NONE => return,
            slot => &w.objects[slot as usize].code,
        };
        let mut executed = false;
        if !code.instructions.is_empty() {
            if on == Condition::Activated {
                self.sim.events.push(GameEvent::ClearMessages);
            }
            self.sim.events.push(GameEvent::Code { area: area.id, id, trigger: on });
            executed = self.run(code, Triggers::only(on), st);
        }
        if on == Condition::Activated && !executed {
            self.sim.events.push(GameEvent::Message(message::NO_EFFECT));
        }
    }

    /// `CastleEngine::gotoArea` (castle.cpp:634-776)
    fn goto_area(&mut self, id: u8, entrance: u8, st: &mut FclState) {
        let (w, sim) = (self.w, &mut *self.sim);
        if !bit_get(&sim.explored, id as usize) {
            bit_set(&mut sim.explored, id as usize, true);
            let score = var_get(st, VAR_SCORE).wrapping_add(17500);
            var_set(st, VAR_SCORE, score);
        }
        let index = w.area_index[id as usize] as usize;
        let area = &w.areas[index];
        if index != sim.area {
            // A half-made smooth step is forgotten (movement.cpp:1107-1114)
            sim.smooth = SmoothStep::default();
            sim.animate = true;
            sim.area = index;
        }
        sim.stale = true;

        // traverseEntrance (movement.cpp:145-232); entrance 0 leaves the player where they were
        let place = area.entrances.iter().find(|e| entrance > 0 && e.0 == entrance);
        let origin = place.map_or([255; 3], |e| e.1);
        let height = sim.player.height_number;
        sim.player = cell_movement::enter_area(origin, sim.position, height, area.scale, false);
        for axis in 0..3 {
            // An axis the entrance leaves open keeps its fraction
            if origin[axis] != 255 {
                sim.position[axis] = cell_movement::to_world(sim.player.position, area.scale)[axis];
            }
        }
        if let Some((_, _, rotation)) = place {
            sim.sensor_area = index;
            sim.drop = true; // castle.cpp:656
            if *rotation != [255; 3] {
                let turn = rotation.map(|r| 5.0 * r as f32);
                // `resetInput` ends every change of area with `rotate(0, 0, 0)`, which cuts the pitch: an
                // entrance above 90 degrees looks straight up (castle.cpp:771, freescape.cpp:1647-1657)
                sim.pitch = turn[0].min(90.0);
                sim.yaw = if turn[1] <= 90.0 { 90.0 - turn[1] } else { 450.0 - turn[1] };
            }
        }
        // castle.cpp:693: the way out is entered looking down
        if (id, entrance) == END_AREA && (id, entrance) != (w.start_area, w.start_entrance) {
            sim.pitch = -85.0;
        }
        sim.events.push(GameEvent::ClearMessages);
        if entrance > 0 {
            sim.goto_depth += 1;
            self.run_conditions(Condition::Collided, st);
            self.sim.goto_depth -= 1;
        }
    }

    /// The groups of the area make one move, once every 10 ticks while the area is drawn
    /// (area.cpp:415, `Area::drawGroup`, group.cpp:117-215).
    fn animate(&mut self, st: &mut FclState) {
        let w = self.w;
        let area = &w.areas[self.sim.area];
        for &g in &area.groups {
            let group = &w.groups[g as usize];
            let g = g as usize;
            if !self.sim.present(group.object as usize) || !self.sim.groups[g].active {
                continue;
            }
            // ScummVM leaves a finished group at step -1 and would read outside its operations if a
            // script started it again; here it starts over
            let step = self.sim.groups[g].step.max(0);
            self.sim.groups[g].step = step;
            if let Some((opcode, to, code)) = group.ops.get(step as usize) {
                let opcode = *opcode;
                let rewind = opcode == 0x80 || opcode == 0xFF;
                if rewind {
                    self.sim.groups[g].step = -1;
                }
                if opcode != 0xFF {
                    if opcode & 0x01 != 0 {
                        self.run(code, Triggers::only(Condition::Collided), st);
                    }
                    if opcode & 0x10 != 0 {
                        self.sim.assemble(w, group, *to);
                        self.sim.groups[g].active = false;
                        self.sim.groups[g].step += 1;
                    }
                    if opcode == 0 {
                        self.sim.assemble(w, group, *to);
                    }
                    if opcode & 0x08 != 0 {
                        for &m in &group.members {
                            let m = m as usize;
                            let destroyed = opcode & 0x20 != 0 || bit_get(&self.sim.destroyed, m);
                            self.sim.set_visible(w, area.id, m, opcode & 0x40 == 0, destroyed);
                        }
                    }
                }
            }
            let state = &mut self.sim.groups[g];
            if state.active {
                if (state.step as i32) < group.ops.len() as i32 - 1 {
                    state.step += 1;
                } else {
                    *state = GroupState { step: -1, active: false };
                }
            }
        }
    }
}

impl Game {
    /// The player is the princess and not the prince.
    pub fn is_princess(&self) -> bool {
        self.bit(BIT_PRINCESS as u8)
    }

    /// A new game at the start of the castle (castle.cpp:778-854).
    pub fn new(w: &World, princess: bool) -> Game {
        let mut state = FclState::default();
        // The scripts write variables up to 242; the table grows when they do
        state.vars.truncate(64);
        state.vars.shrink_to_fit();
        if princess {
            state.bits[BIT_PRINCESS] = 1;
        }
        let area = w.area_index[w.start_area as usize] as usize;
        let mut hidden = vec![0; w.objects.len().div_ceil(64)];
        let destroyed = hidden.clone();
        for (i, o) in w.objects.iter().enumerate() {
            // Groups always start visible (group.cpp:52)
            if o.source.initially_invisible() && o.source.obj_type != GROUP {
                bit_set(&mut hidden, i, true);
            }
        }
        let logged_bits = state.bits;
        let mut explored = [0; 4];
        // The start area scores nothing (castle.cpp:838)
        bit_set(&mut explored, w.start_area as usize, true);
        let sim = Sim {
            area,
            player: CellPlayer {
                position: [0; 3],
                height_number: MAX_HEIGHT_NUMBER,
                scale: w.areas[area].scale,
                flying: false,
            },
            position: [0.0; 3],
            yaw: 0.0,
            pitch: 0.0,
            gait: Gait::Run,
            movement: CellMovement::new(),
            stale: true,
            hidden,
            destroyed,
            explored,
            groups: vec![GroupState { step: 0, active: true }; w.groups.len()],
            origins: w.member_origins.clone(),
            appeared: Vec::new(),
            settle: false,
            drop: false,
            fallen: false,
            crushed: false,
            animate: true,
            shot: None,
            shot_until: 0,
            sensor_area: area,
            ticks: 0,
            spirits_meter: SPIRITS_METER_START,
            timed_out: false,
            smooth: SmoothStep::default(),
            goto_depth: 0,
            sounded: false,
            moved_area: false,
            logged_bits,
            ending: None,
            events: Vec::new(),
        };
        let mut game = Game { state, sim };
        game.view(w).0.sim.events.push(GameEvent::Goto { area: w.start_area, entrance: w.start_entrance });
        let (mut view, st) = game.view(w);
        view.goto_area(w.start_area, w.start_entrance, st);
        // `_lastMinute` starts as minutes and is compared to pairs of them (castle.cpp:845, 2294)
        game.raise_spirits();
        game.finish(w);
        game
    }

    fn view<'a>(&'a mut self, w: &'a World) -> (View<'a>, &'a mut FclState) {
        (View { w, sim: &mut self.sim }, &mut self.state)
    }

    fn strength_var(&self) -> i32 {
        var_get(&self.state, VAR_SHIELD)
    }

    fn hurt(&mut self, strength: i32, by: HurtBy) {
        let left = self.strength_var() - strength;
        var_set(&mut self.state, VAR_SHIELD, left);
        self.sim.events.push(GameEvent::Hurt { strength, by });
    }

    fn say(&mut self, message: u8) {
        self.sim.events.push(GameEvent::Message(message));
    }

    /// Start an action: false when the game is over.
    fn begin(&mut self) -> bool {
        self.sim.events.clear();
        // Take over what the caller wrote to the mirrors in `state`
        let st = &mut self.state;
        let mirrors = [(VAR_SCORE, st.score), (VAR_ENERGY, st.energy), (VAR_SHIELD, st.shield)];
        for (i, (var, value)) in mirrors.into_iter().enumerate() {
            if value != st.synced[i] {
                var_set(st, var, value);
                st.synced[i] = value;
            }
        }
        self.sim.ending.is_none()
    }

    /// The frames after an action (freescape.cpp:1380-1475), until the clock has to move on.
    fn finish(&mut self, w: &World) {
        for _ in 0..MAX_FRAMES {
            self.check_crushed_by_group(w);
            let has_groups = !w.areas[self.sim.area].groups.is_empty();
            if std::mem::take(&mut self.sim.animate) && has_groups && !self.sim.crushed {
                let (mut view, st) = self.view(w);
                view.animate(st);
            }
            self.deliver_shot(w);
            self.check_ended(w);
            if self.sim.ending.is_some() {
                break;
            }
            let sim = &self.sim;
            let busy = sim.settle || sim.drop || sim.animate || sim.fallen || sim.crushed;
            if !busy && var_get(&self.state, 32) <= 0 {
                break;
            }
            // updateTimeVariables (castle.cpp:2265-2275)
            self.settle_objects(w);
            self.drop_player(w);
            if let Some(key) = collect_key(&mut self.state) {
                self.sim.events.push(GameEvent::Key(key));
                let bits = self.state.bits;
                if bits != self.sim.logged_bits {
                    self.sim.events.push(GameEvent::Bit { bit: key, set: true });
                    self.sim.logged_bits = bits;
                }
            }
        }
        // Keep the mirrors of the variables current for readers
        let st = &mut self.state;
        st.score = var_get(st, VAR_SCORE);
        st.energy = var_get(st, VAR_ENERGY).clamp(0, st.max_energy);
        st.shield = var_get(st, VAR_SHIELD).clamp(0, st.max_shield);
        st.synced = [st.score, st.energy, st.shield];
    }

    /// Objects that appeared on the player (movement.cpp:1074-1130, DOS 0xD37A).
    fn settle_objects(&mut self, w: &World) {
        if !std::mem::take(&mut self.sim.settle) {
            return;
        }
        let area = &w.areas[self.sim.area];
        let player = self.sim.player;
        self.sim.movement.prepare(&player);
        let mut touched = None;
        let mut i = 0;
        while i < self.sim.appeared.len() {
            let (at, id) = self.sim.appeared[i];
            if at != area.id {
                i += 1;
                continue;
            }
            self.sim.appeared.remove(i);
            // Whether the object is still there is not asked
            let cell = match area.slots[id as usize] {
                NONE => None,
                // Only geometric objects crush, not ghosts (movement.cpp:1060)
                slot if w.objects[slot as usize].source.obj_type == SENSOR => None,
                slot => self.sim.cell(&w.objects[slot as usize]),
            };
            let Some(cell) = cell else { continue };
            if self.sim.crushed || !self.sim.movement.crushes(&cell, player.position) {
                continue;
            }
            if cell.size.iter().all(|s| *s as i32 <= 3 * area.scale) {
                if self.strength_var() > 0 {
                    self.hurt(1, HurtBy::Object);
                }
                touched = Some(id);
            } else {
                self.sim.crushed = true;
                self.sim.shot_until = self.sim.ticks;
            }
        }
        if let Some(id) = touched.filter(|_| !self.sim.crushed) {
            let at = self.sim.area;
            let (mut view, st) = self.view(w);
            view.run_object(at, id, Condition::Collided, st);
        }
    }

    /// movement.cpp:962-997
    fn drop_player(&mut self, w: &World) {
        if !std::mem::take(&mut self.sim.drop) {
            return;
        }
        self.sim.refresh_objects(w);
        let sim = &mut self.sim;
        let drop = sim.movement.drop_on_cells(&mut sim.player);
        sim.position = cell_movement::to_world(sim.player.position, sim.player.scale);
        if drop.too_far {
            sim.pitch = 0.0;
            sim.fallen = true;
        } else if drop.cells > 0 {
            sim.events.push(GameEvent::Fell { cells: drop.cells });
        }
    }

    /// The moving parts of a group crush the player they touch (freescape.cpp:1590, area.cpp:708).
    fn check_crushed_by_group(&mut self, w: &World) {
        let area = &w.areas[self.sim.area];
        if area.groups.is_empty() || self.sim.crushed {
            return;
        }
        // createPlayerAABB (movement.cpp:131), with `_playerHeight` cut to an integer
        let [x, y, z] = self.sim.position;
        let height = 32.0 * (self.sim.player.height_number + 1) as f32 - 16.0 / area.scale as f32;
        let height = height.trunc();
        let player = Aabb { min: [x - 1.0, y - height, z - 1.0], max: [x + 1.0, y - 1.0, z + 1.0] };
        self.sim.crushed = area.groups.iter().any(|g| {
            let group = &w.groups[*g as usize];
            self.sim.present(group.object as usize)
                && group.members.iter().any(|m| {
                    let part = self.sim.bounds(w, *m as usize, area.scale);
                    part.is_some_and(|b| b.collides(&player))
                })
        });
    }

    /// The object of a shot runs its code when the shot arrives (freescape.cpp:1426-1440).
    fn deliver_shot(&mut self, w: &World) {
        if self.sim.ticks < self.sim.shot_until {
            return;
        }
        let Some(shot) = self.sim.shot.take() else { return };
        if shot.area != self.sim.area {
            return;
        }
        let (mut view, st) = self.view(w);
        if let Some(id) = shot.object {
            view.run_object(shot.area, id, Condition::Shot, st);
        }
        view.run_conditions(Condition::Shot, st);
    }

    /// castle.cpp:856-886, freescape.cpp:1530-1585
    fn check_ended(&mut self, w: &World) {
        if self.sim.ending.is_some() {
            return;
        }
        if std::mem::take(&mut self.sim.fallen) {
            // The higher the fall the worse (DOS 0xD668)
            let m = &self.sim.movement;
            let over = (m.fall_cells as i32 - m.max_fall) * 2 / w.areas[self.sim.area].scale;
            let damage = (over + 1).min(8);
            if self.strength_var() >= damage {
                self.hurt(damage, HurtBy::Fall);
                self.sim.fallen = false;
            } else {
                self.say(message::FALLEN);
                // `hasEscaped` still counts after a fatal fall (castle.cpp:880, 909)
                let escaped = w.areas[self.sim.area].id == WIN_AREA;
                return self.end(if escaped { Ending::Won } else { Ending::Fallen });
            }
        }
        let ending = if w.areas[self.sim.area].id == WIN_AREA {
            Ending::Won
        } else if self.strength_var() == 0 {
            self.say(message::NO_STRENGTH);
            Ending::NoStrength
        } else if self.sim.timed_out {
            self.say(message::TIMEOUT);
            Ending::Timeout
        } else if self.sim.crushed {
            self.say(message::CRUSHED);
            Ending::Crushed
        } else {
            return;
        };
        self.end(ending);
    }

    fn end(&mut self, ending: Ending) {
        self.sim.ending = Some(ending);
        self.sim.events.push(GameEvent::Ended(ending));
    }

    /// castle.cpp:2286-2292
    fn raise_spirits(&mut self) {
        self.sim.spirits_meter += 1;
        if self.spirits_position() >= SPIRITS_METER_MAX {
            self.sim.timed_out = true;
        }
    }

    /// `runCellConditions` (movement.cpp:1028-1061)
    fn after_move(&mut self, w: &World) {
        let (hit, blocked) = (self.sim.movement.collided as u8, self.sim.movement.blocked);
        let area = self.sim.area;
        (self.sim.sounded, self.sim.moved_area) = (false, false);
        let (mut view, st) = self.view(w);
        // A ghost in the way has no code and makes no bump (movement.cpp:1030)
        let ghost = |slot: usize| w.objects[slot].source.obj_type == SENSOR;
        if hit != 0 && !w.slot(w.areas[area].id, hit).is_some_and(ghost) {
            view.run_object(area, hit, Condition::Collided, st);
            // Code that made no sound and went nowhere bumps as well (DOS 0xCFD8)
            if blocked && !view.sim.sounded && !view.sim.moved_area {
                view.sim.events.push(GameEvent::Bump);
            }
        }
        view.run_conditions(Condition::Collided, st);
    }

    /// `reportCellMove` (movement.cpp:1013-1025)
    fn report_move(&mut self) {
        let sim = &mut self.sim;
        if sim.movement.fell_too_far {
            sim.pitch = 0.0;
            sim.fallen = true;
        } else if sim.movement.fell {
            sim.events.push(GameEvent::Fell { cells: sim.movement.fall_cells });
        } else if sim.movement.climbed {
            sim.events.push(GameEvent::Climbed);
        }
    }

    fn set_yaw(&mut self, yaw: f32) {
        self.sim.yaw = yaw.rem_euclid(360.0);
    }

    // ---- Actions ----

    /// One step of the original's movement. `heading` in degrees becomes the player's heading:
    /// 0 is +x, 90 is +z. A step back is never faster than walking.
    pub fn step(&mut self, w: &World, heading: f32, dir: StepDir) -> &[GameEvent] {
        if self.begin() {
            self.set_yaw(heading);
            let (turn, sign) = match dir {
                StepDir::Forward => (0.0, 1),
                StepDir::Back => (0.0, -1),
                StepDir::Left => (90.0, 1),
                StepDir::Right => (-90.0, 1),
            };
            self.sim.refresh_objects(w);
            let sim = &mut self.sim;
            let (yaw, gait) = (sim.yaw + turn, sim.gait as usize);
            let from = (sim.position, sim.player.position);
            sim.movement.step_on_cells(&mut sim.player, yaw, sign, &STEPS, gait);
            sim.position = cell_movement::to_world(sim.player.position, sim.player.scale);
            sim.keep_out(from);
            self.report_move();
            self.after_move(w);
            self.finish(w);
        }
        &self.sim.events
    }

    /// One frame of smooth movement, `seconds` long, towards `direction` on x and z
    /// (movement.cpp:1105-1202). Call it with `[0.0; 2]` when the player stops: that runs the code of
    /// a step begun. The clock is not advanced.
    pub fn smooth_move(&mut self, w: &World, direction: [f32; 2], seconds: f32) -> &[GameEvent] {
        if self.begin() {
            self.sim.refresh_objects(w);
            let sim = &mut self.sim;
            let speed = SMOOTH_STEPS[sim.gait as usize];
            let distance = speed as f32 * 5.0 * seconds.clamp(0.0, 0.1);
            let from = (sim.position, sim.position.map(|c| cell_movement::to_units(c, sim.player.scale)));
            let slide =
                sim.movement.smooth_on_cells(&mut sim.player, &mut sim.position, direction, distance);
            sim.keep_out(from);
            let mut ends = false;
            if let Some(slide) = slide {
                self.report_move();
                let step = &mut self.sim.smooth;
                if slide.blocked {
                    step.collided = slide.collided;
                    step.face = true;
                    step.blocked = slide.chosen == 0;
                } else if !step.face && slide.collided != 0 {
                    step.collided = slide.collided;
                }
                let scale = self.sim.player.scale;
                step.travel += distance * 2.0 * scale as f32;
                let length = (speed * scale) as f32;
                if step.travel >= length {
                    step.travel -= length;
                    ends = true;
                }
            } else if self.sim.smooth.travel > 0.0 {
                self.sim.smooth.travel = 0.0;
                ends = true;
            }
            if ends {
                // endCellStep (movement.cpp:1216)
                let step = self.sim.smooth;
                self.sim.smooth = SmoothStep { travel: step.travel, ..Default::default() };
                self.sim.movement.collided = step.collided;
                self.sim.movement.blocked = step.blocked;
                self.after_move(w);
            }
            self.finish(w);
        }
        &self.sim.events
    }

    /// Turn the view, in degrees: `yaw` counter to the mouse (freescape.cpp:1647-1665). No code runs
    /// (castle.cpp:1035). The keys of the original turn by 10 degrees.
    pub fn turn(&mut self, yaw: f32, pitch: f32) {
        self.look(self.sim.yaw + yaw, self.sim.pitch + pitch);
    }

    /// Set the view.
    pub fn look(&mut self, yaw: f32, pitch: f32) {
        self.set_yaw(yaw);
        self.sim.pitch = pitch.clamp(-89.9, 90.0);
    }

    /// The keys for crawling, walking and running (castle.cpp:967-1010). Leaving the crawl needs
    /// room above and more than 3 strength; check [`Game::gait`] for the result.
    pub fn set_gait(&mut self, w: &World, gait: Gait) -> &[GameEvent] {
        if !self.begin() {
            return &self.sim.events;
        }
        if gait == Gait::Crawl {
            if self.sim.player.height_number == MAX_HEIGHT_NUMBER {
                self.sim.refresh_objects(w);
                let sim = &mut self.sim;
                sim.movement.lower_on_cells(&mut sim.player, 0);
                sim.position[1] -= 32.0;
                self.report_move();
                self.after_move(w);
                var_set(&mut self.state, VAR_CRAWLING, 128);
            }
            self.sim.gait = gait;
            self.say(message::CRAWL);
        } else if self.sim.player.height_number > 0 || self.stand_up(w) {
            self.sim.gait = gait;
            self.say(if gait == Gait::Run { message::RUN } else { message::WALK });
        }
        self.finish(w);
        &self.sim.events
    }

    fn stand_up(&mut self, w: &World) -> bool {
        if self.strength_var() <= 3 {
            self.say(message::TOO_WEAK);
            return false;
        }
        self.sim.refresh_objects(w);
        let sim = &mut self.sim;
        let raised = sim.movement.rise_on_cells(&mut sim.player, 0);
        sim.position = cell_movement::to_world(sim.player.position, sim.player.scale);
        // Also when there was no room (movement.cpp:938)
        self.report_move();
        self.after_move(w);
        if raised {
            var_set(&mut self.state, VAR_CRAWLING, 0);
        } else {
            self.sim.gait = Gait::Crawl;
            self.say(message::NO_ROOM);
        }
        raised
    }

    /// Use what is under the pointer at `ndc`, from -1 to 1 right and up (movement.cpp:236-290).
    pub fn activate(&mut self, w: &World, ndc: [f32; 2]) -> &[GameEvent] {
        let pick = self.pick(w, ndc);
        self.activate_pick(w, pick)
    }

    /// Use what a hand points at, see [`Game::ray`]. How far a player reaches is still measured
    /// from the eyes. Not in the original.
    pub fn activate_ray(&mut self, w: &World, from: [f32; 3], direction: [f32; 3]) -> &[GameEvent] {
        let pick = self.ray(w, from, direction).0;
        self.activate_pick(w, pick)
    }

    fn activate_pick(&mut self, w: &World, pick: Pick) -> &[GameEvent] {
        if self.begin() {
            let reach = match pick {
                Pick::Nothing => Reach::TooFar,
                Pick::Floor => Reach::TooLarge,
                Pick::Object(id) => {
                    let reach = self.reach(w, id).unwrap_or(Reach::TooFar);
                    if reach == Reach::Ok {
                        let area = self.sim.area;
                        let (mut view, st) = self.view(w);
                        view.run_object(area, id, Condition::Activated, st);
                    }
                    reach
                }
            };
            if reach == Reach::TooFar {
                self.sim.events.push(GameEvent::ClearMessages);
                self.say(message::OUT_OF_REACH);
            }
            self.finish(w);
        }
        &self.sim.events
    }

    /// Throw a rock at what is under the pointer (movement.cpp:293-317). It arrives [`SHOT_TICKS`]
    /// later, with [`Game::pass_ticks`]; until then nothing can be thrown.
    pub fn shoot(&mut self, w: &World, ndc: [f32; 2]) -> &[GameEvent] {
        let pick = self.pick(w, ndc);
        self.shoot_pick(w, pick)
    }

    /// Throw a rock at what a hand points at, see [`Game::ray`]. Not in the original.
    pub fn shoot_ray(&mut self, w: &World, from: [f32; 3], direction: [f32; 3]) -> &[GameEvent] {
        let pick = self.ray(w, from, direction).0;
        self.shoot_pick(w, pick)
    }

    fn shoot_pick(&mut self, w: &World, pick: Pick) -> &[GameEvent] {
        if self.begin() && self.sim.ticks >= self.sim.shot_until {
            self.sim.shot_until = self.sim.ticks + SHOT_TICKS;
            let area = self.sim.area;
            self.sim.shot = match pick {
                Pick::Nothing => None,
                Pick::Floor => Some(Shot { area, object: None }),
                Pick::Object(id) => Some(Shot { area, object: Some(id) }),
            };
            let (mut view, st) = self.view(w);
            view.run_conditions(Condition::Shot, st);
            self.finish(w);
        }
        &self.sim.events
    }

    /// Whether [`Game::shoot`] would throw: the last rock has landed.
    pub fn ready_to_shoot(&self) -> bool {
        self.sim.ticks >= self.sim.shot_until
    }

    /// Look at the object and use it. False, with nothing done, when it cannot be seen from here.
    pub fn activate_object(&mut self, w: &World, id: u8) -> bool {
        self.aim(w, id) && {
            self.activate(w, [0.0; 2]);
            true
        }
    }

    /// Look at the object, throw a rock and wait until it arrives. False, with nothing done, when
    /// the object cannot be seen from here or a rock is still flying.
    pub fn shoot_object(&mut self, w: &World, id: u8) -> bool {
        if self.sim.ticks < self.sim.shot_until || !self.aim(w, id) {
            return false;
        }
        self.shoot(w, [0.0; 2]);
        let events = std::mem::take(&mut self.sim.events);
        self.pass_ticks(w, SHOT_TICKS);
        self.sim.events.splice(0..0, events);
        true
    }

    fn aim(&mut self, w: &World, id: u8) -> bool {
        self.sim.events.clear();
        let aim = if self.sim.ending.is_none() { self.aim_at(w, id) } else { None };
        if let Some([yaw, pitch]) = aim {
            self.look(yaw, pitch);
        }
        aim.is_some()
    }

    /// Let the clock run, 50 ticks a second.
    pub fn pass_ticks(&mut self, w: &World, ticks: u32) -> &[GameEvent] {
        if !self.begin() {
            return &self.sim.events;
        }
        let end = self.sim.ticks.saturating_add(ticks);
        while self.sim.ticks < end && self.sim.ending.is_none() {
            // Nothing happens between multiples of 10 but the arrival of a shot
            let now = self.sim.ticks;
            let mut next = (now / 10 + 1).saturating_mul(10).min(end);
            if self.sim.shot_until > now {
                next = next.min(self.sim.shot_until);
            }
            self.sim.ticks = next;
            self.tick(w);
            self.finish(w);
        }
        &self.sim.events
    }

    /// The frame of a tick (freescape.cpp:1380-1440).
    fn tick(&mut self, w: &World) {
        let now = self.sim.ticks;
        if now % TICKS_PER_SECOND == 0 {
            // updateTimeVariables (castle.cpp:2286-2302), from 13:59 on the clock
            let second = now / TICKS_PER_SECOND;
            if second % 120 == 0 {
                self.raise_spirits();
            }
            if second % 10 == 0 {
                let (mut view, st) = self.view(w);
                view.run_conditions(Condition::Timeout, st);
            }
        }
        // checkSensors (castle.cpp:2184-2228)
        if now % 100 == 0 && self.sim.ghost_in_area(w) && self.strength_var() > 0 {
            self.hurt(1, HurtBy::Ghost);
        }
        self.check_crushed_by_group(w);
        if now % 10 == 0 && !w.areas[self.sim.area].groups.is_empty() && !self.sim.crushed {
            self.sim.animate = false;
            let (mut view, st) = self.view(w);
            view.animate(st);
            // freescape.cpp:778-782
            if now % 50 == 0 && self.sim.has_active_groups(w) {
                let (mut view, st) = self.view(w);
                view.run_conditions(Condition::Collided, st);
            }
        }
    }

    /// Put the player at an entrance, as a script's GOTO does. For tests and tools.
    pub fn goto(&mut self, w: &World, area: u8, entrance: u8) -> &[GameEvent] {
        if self.begin() && w.area(area).is_some() {
            self.sim.events.push(GameEvent::Goto { area, entrance });
            let (mut view, st) = self.view(w);
            view.goto_area(area, entrance, st);
            self.finish(w);
        }
        &self.sim.events
    }

    /// Put the eyes somewhere in the current area. For tests and tools: nothing is checked.
    pub fn place(&mut self, position: [f32; 3]) {
        let scale = self.sim.player.scale;
        self.sim.position = position;
        self.sim.player.position = position.map(|c| cell_movement::to_units(c, scale));
    }

    // ---- Queries ----

    /// What the last action did.
    pub fn events(&self) -> &[GameEvent] {
        &self.sim.events
    }

    pub fn ending(&self) -> Option<Ending> {
        self.sim.ending
    }

    pub fn area(&self, w: &World) -> u8 {
        w.areas[self.sim.area].id
    }

    /// The eyes, in world units (32 per cell of a scale 1 area).
    pub fn position(&self) -> [f32; 3] {
        self.sim.position
    }

    /// Eyes, height and scale in the movement's units.
    pub fn player(&self) -> CellPlayer {
        self.sim.player
    }

    /// Yaw and pitch in degrees.
    pub fn view_angles(&self) -> [f32; 2] {
        [self.sim.yaw, self.sim.pitch]
    }

    pub fn gait(&self) -> Gait {
        self.sim.gait
    }

    pub fn crawling(&self) -> bool {
        self.sim.player.height_number == 0
    }

    pub fn strength(&self) -> i32 {
        self.strength_var()
    }

    pub fn score(&self) -> i32 {
        var_get(&self.state, VAR_SCORE)
    }

    pub fn spirits_killed(&self) -> i32 {
        var_get(&self.state, VAR_SPIRITS_KILLED)
    }

    /// The marker of the spirits, from 0 to 64 where the game is lost (castle.cpp:2289). ScummVM only
    /// moves it when the meter rises.
    pub fn spirits_position(&self) -> i32 {
        self.sim.spirits_meter * (SPIRITS_TO_KILL - self.spirits_killed()) / SPIRITS_TO_KILL
    }

    pub fn keys(&self) -> &[u8] {
        &self.state.keys_collected
    }

    pub fn bit(&self, bit: u8) -> bool {
        self.state.bits.get(bit as usize).is_some_and(|b| *b != 0)
    }

    pub fn var(&self, var: u8) -> i32 {
        var_get(&self.state, var as usize)
    }

    pub fn ticks(&self) -> u32 {
        self.sim.ticks
    }

    pub fn explored(&self, area: u8) -> bool {
        bit_get(&self.sim.explored, area as usize)
    }

    /// Whether a ghost of the current area lives: it takes a strength every two seconds.
    pub fn ghost_in_area(&self, w: &World) -> bool {
        self.sim.ghost_in_area(w)
    }

    /// None when the area has no such object.
    pub fn object_state(&self, w: &World, area: u8, id: u8) -> Option<ObjState> {
        w.slot(area, id).map(|s| ObjState {
            invisible: bit_get(&self.sim.hidden, s),
            destroyed: bit_get(&self.sim.destroyed, s),
        })
    }

    /// Whether the object exists and is neither invisible nor destroyed.
    pub fn is_present(&self, w: &World, area: u8, id: u8) -> bool {
        w.slot(area, id).is_some_and(|s| self.sim.present(s))
    }

    /// The current origin of an object in cells; groups move their members.
    pub fn origin(&self, w: &World, area: u8, id: u8) -> Option<[u8; 3]> {
        w.slot(area, id).map(|s| self.sim.origin(&w.objects[s]))
    }

    /// Ids of the solid objects the player overlaps, as a box from the feet to the eyes.
    pub fn embedded_in(&self, w: &World) -> Vec<u8> {
        let area = &w.areas[self.sim.area];
        let eyes = self.sim.player.position;
        let body = (self.sim.player.height_number + 1) * area.scale;
        let feet = eyes[1] as i32 - (body - 1) * 64 - 32;
        let inside = |c: &CellObject| {
            !c.is_flat()
                && c.obj_type != SENSOR
                && [0, 2].iter().all(|a| c.start(*a) < eyes[*a] && eyes[*a] < c.end(*a))
                && (c.start(1) as i32) < eyes[1] as i32
                && (c.end(1) as i32) > feet
        };
        let present = area.moving.iter().filter(|s| self.sim.present(**s as usize));
        let cells = present.filter_map(|s| self.sim.cell(&w.objects[*s as usize]));
        cells.filter(inside).map(|c| c.id as u8).collect()
    }

    /// Whether the original lets the player use an object from here (movement.cpp:253-279). None
    /// when the area has no such object.
    pub fn reach(&self, w: &World, id: u8) -> Option<Reach> {
        let area = &w.areas[self.sim.area];
        let slot = w.slot(area.id, id)?;
        let cell = self.sim.cell(&w.objects[slot])?;
        if cell.size.iter().any(|s| *s as i32 > area.scale * 5) {
            return Some(Reach::TooLarge);
        }
        let mut distance = 0u16;
        for axis in 0..3 {
            let centre = cell.origin[axis] as i32 * 64 + cell.size[axis] as i32 * 32;
            let away = (centre - self.sim.player.position[axis] as i32).unsigned_abs();
            distance = distance.wrapping_add(away as u16);
        }
        let distance = distance as i32 / area.scale;
        Some(if (distance - 300) as i16 >= 0 { Reach::TooFar } else { Reach::Ok })
    }

    fn camera(&self) -> [V3; 3] {
        let (yaw, pitch) = (self.sim.yaw.to_radians(), self.sim.pitch.to_radians());
        let front = [pitch.cos() * yaw.cos(), pitch.sin(), pitch.cos() * yaw.sin()];
        let right = normalized(cross(front, [0.0, 1.0, 0.0]));
        [normalized(front), right, cross(right, front)]
    }

    /// The object under the pointer: of those the ray meets, the one drawn last
    /// (movement.cpp:320-352, area.cpp:603-684).
    pub fn pick(&self, w: &World, ndc: [f32; 2]) -> Pick {
        let half = (FOV_DEGREES / 2.0).to_radians().tan();
        let [front, right, up] = self.camera();
        // The projection mirrors x
        let ray = mad(mad(front, right, -ndc[0] * half), up, ndc[1] * half / ASPECT);
        self.pick_along(w, normalized(ray), front)
    }

    /// What stops an arm that reaches from the head at `from` to a hand at `to`: the first object
    /// the eyes see on the way, and how far from the head. For a player who really has hands.
    pub fn arm_stop(&self, w: &World, from: [f32; 3], to: [f32; 3]) -> Option<(u8, f32)> {
        let arm = sub(to, from);
        let length = dot(arm, arm).sqrt();
        if length == 0.0 {
            return None;
        }
        let way = normalized(arm);
        let objects = w.areas[self.sim.area].drawable.iter();
        let hits = objects.filter_map(|&s| Some((s, self.hit(w, s as usize, from, way)? * RAY)));
        hits.filter(|(_, d)| *d > 0.0 && *d < length)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(s, d)| (w.objects[s as usize].source.id, d))
    }

    /// What a hand at `from` points at, by the same rules as [`Game::pick`], and how far away it is
    /// in world units (infinite for nothing). A hand that is in or behind something the eyes see
    /// touches that thing, at distance 0: nobody reaches through a wall or a shut door.
    pub fn ray(&self, w: &World, from: [f32; 3], direction: [f32; 3]) -> (Pick, f32) {
        let area = &w.areas[self.sim.area];
        if let Some((id, _)) = self.arm_stop(w, self.sim.position, from) {
            return (Pick::Object(id), 0.0);
        }
        let ray = normalized(direction);
        let mut there = self.clone();
        there.sim.position = from;
        let pick = there.pick_along(w, ray, ray);
        let part = match pick {
            Pick::Nothing => None,
            Pick::Floor => self.floor_hit(area, from, ray),
            Pick::Object(id) => there.hit(w, area.slots[id as usize] as usize, from, ray),
        };
        (pick, part.map_or(f32::INFINITY, |d| d * RAY))
    }

    fn pick_along(&self, w: &World, ray: V3, front: V3) -> Pick {
        let area = &w.areas[self.sim.area];
        let eyes = self.sim.position;
        let mut hits: Vec<(u16, f32)> = Vec::new();
        for &s in &area.drawable {
            if let Some(d) = self.hit(w, s as usize, eyes, ray) {
                hits.push((s, d));
            }
        }
        if hits.len() > 1 || (area.outside && !hits.is_empty()) {
            let order = self.draw_order(w, front);
            let rank = |s: u16| order.iter().position(|o| *o == s).map_or(-1, |i| i as i32);
            let mut best = (-2, 1.0);
            let mut hit = NONE;
            // The floor is first in the list and never in the painter's order
            if let Some(d) = self.floor_hit(area, eyes, ray) {
                best = (-1, d);
            }
            for (s, d) in hits {
                let r = rank(s);
                if r > best.0 || (r == best.0 && d < best.1) {
                    (best, hit) = ((r, d), s);
                }
            }
            return if hit == NONE { Pick::Floor } else { Pick::Object(w.objects[hit as usize].source.id) };
        }
        match hits.first() {
            Some((s, _)) => Pick::Object(w.objects[*s as usize].source.id),
            None if self.floor_hit(area, eyes, ray).is_some() => Pick::Floor,
            None => Pick::Nothing,
        }
    }

    /// `Area::addFloor`: a slab whose top is at 0 (area.cpp:932).
    fn floor_hit(&self, area: &AreaData, eyes: V3, ray: V3) -> Option<f32> {
        if !area.outside || ray[1] >= 0.0 || eyes[1] < 0.0 {
            return None;
        }
        Some(-eyes[1] / (ray[1] * RAY)).filter(|d| *d < 1.0)
    }

    /// Where the ray meets the object, as a part of `RAY` (area.cpp:612-660).
    fn hit(&self, w: &World, slot: usize, eyes: V3, ray: V3) -> Option<f32> {
        let o = &w.objects[slot];
        if o.slanted || o.transparent {
            return None;
        }
        let area = &w.areas[self.sim.area];
        let mut b = self.sim.bounds(w, slot, area.scale)?;
        // Thin things are hit within half a pixel
        let tolerance = 0.5 * (FOV_DEGREES / 2.0).to_radians().tan() / HALF_VIEW_WIDTH;
        let distance = if let Some(ends) = o.line {
            let by = self.sim.offset(o, area.scale);
            let (apart, along) = ray_to_segment(eyes, ray, ends.map(|e| mad(e, by, 1.0)));
            if apart > along * tolerance {
                return None;
            }
            along / RAY
        } else {
            let centre = [0, 1, 2].map(|a| (b.min[a] + b.max[a]) * 0.5);
            let pad = dot(sub(centre, eyes), ray) * tolerance;
            for a in 0..3 {
                if pad > 0.0 && b.min[a] == b.max[a] {
                    b.min[a] -= pad;
                    b.max[a] += pad;
                }
            }
            sweep(eyes, ray, &b)?
        };
        (distance < 1.0 && !(distance == 0.0 && distance.is_sign_negative())).then_some(distance)
    }

    /// Object indices in the order they are painted (area.cpp:342-374).
    fn draw_order(&self, w: &World, front: V3) -> Vec<u16> {
        let area = &w.areas[self.sim.area];
        let near = if area.outside { 2.0 } else { 0.5 };
        let far = if area.outside { 999_400.0 } else { 9994.0 };
        let camera = self.eye_off_walls(w, near + 1.0);

        // area.cpp:272-276
        let right = cross(front, [0.0, 1.0, 0.0]);
        let right = if dot(right, right) < 0.0001 { [1.0, 0.0, 0.0] } else { normalized(right) };
        let up = normalized(cross(right, front));
        let wide = (FOV_DEGREES / 2.0).to_radians().tan();
        let high = wide / ASPECT;
        let flip = |v: V3| v.map(|c| -c);
        let planes = [
            mad(right, front, wide),
            mad(flip(right), front, wide),
            mad(up, front, high),
            mad(flip(up), front, high),
        ];
        // aabbIntersectsViewVolume (area.cpp:256-309)
        let seen = |b: &Aabb| {
            let at = dot(camera, front);
            b.reach(front) - at >= near - 32.0
                && -b.reach(flip(front)) - at <= far + 32.0
                && planes.iter().all(|p| b.reach(*p) - dot(camera, *p) >= -32.0)
        };
        let global = |s: &&u16| w.objects[**s as usize].cell.is_some_and(|c| c.global);
        let local = |s: &&u16| !global(s);
        let load_order = area.moving.iter().filter(global).chain(area.moving.iter().filter(local));
        let mut list: Vec<(u16, Aabb)> = Vec::new();
        for &s in load_order {
            if self.sim.bounds(w, s as usize, area.scale).is_some_and(|b| seen(&b)) {
                let o = &w.objects[s as usize];
                let by = sub(self.sim.offset(o, area.scale), camera);
                list.push((s, o.sort_bounds.moved(by)));
            }
        }
        for _ in 1..list.len() {
            let mut changed = false;
            for j in 0..list.len() - 1 {
                if !paints_in_order(&list[j].1, &list[j + 1].1) {
                    list.swap(j, j + 1);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        list.into_iter().map(|(s, _)| s).collect()
    }

    /// `Area::separateCameraFromWall` (area.cpp:749-793)
    fn eye_off_walls(&self, w: &World, separation: f32) -> V3 {
        let area = &w.areas[self.sim.area];
        let mut cam = self.sim.position;
        for _ in 0..4 {
            let mut adjusted = false;
            for &s in &area.drawable {
                let Some(b) = self.sim.bounds(w, s as usize, area.scale) else { continue };
                if cam[1] <= b.min[1] || cam[1] >= b.max[1] {
                    continue;
                }
                let away = [0, 2].map(|a| cam[a] - cam[a].clamp(b.min[a], b.max[a]));
                let distance = (away[0] * away[0] + away[1] * away[1]).sqrt();
                if distance >= separation {
                    continue;
                }
                if distance > 0.0001 {
                    cam[0] += away[0] / distance * (separation - distance);
                    cam[2] += away[1] / distance * (separation - distance);
                } else {
                    let low = [0, 2].map(|a| cam[a] - b.min[a]);
                    let high = [0, 2].map(|a| b.max[a] - cam[a]);
                    let i = if low[0].min(high[0]) <= low[1].min(high[1]) { 0 } else { 1 };
                    cam[2 * i] +=
                        if low[i] < high[i] { -(low[i] + separation) } else { high[i] + separation };
                }
                adjusted = true;
            }
            if !adjusted {
                break;
            }
        }
        cam
    }

    /// Yaw and pitch that put the middle of the view on a visible part of the object. Tries its
    /// middle and a grid of points on its bounds.
    pub fn aim_at(&self, w: &World, id: u8) -> Option<[f32; 2]> {
        let area = &w.areas[self.sim.area];
        let slot = w.slot(area.id, id)?;
        let b = self.sim.bounds(w, slot, area.scale)?;
        let by = self.sim.offset(&w.objects[slot], area.scale);
        let line = w.objects[slot].line.map(|ends| ends.map(|e| mad(e, by, 1.0)));
        const PARTS: [f32; 5] = [0.5, 0.25, 0.75, 0.03, 0.97];
        let eyes = self.sim.position;
        let try_point = |point: V3| {
            let to = sub(point, eyes);
            let flat = (to[0] * to[0] + to[2] * to[2]).sqrt();
            let yaw = to[2].atan2(to[0]).to_degrees().rem_euclid(360.0);
            let pitch = to[1].atan2(flat).to_degrees().clamp(-89.9, 90.0);
            let (y, p) = (yaw.to_radians(), pitch.to_radians());
            let front = normalized([p.cos() * y.cos(), p.sin(), p.cos() * y.sin()]);
            self.hit(w, slot, eyes, front)?;
            (self.pick_along(w, front, front) == Pick::Object(id)).then_some([yaw, pitch])
        };
        if let Some([a, b]) = line {
            return PARTS.iter().find_map(|t| try_point(mad(a, sub(b, a), *t)));
        }
        let at = |t: V3| [0, 1, 2].map(|a| b.min[a] + (b.max[a] - b.min[a]) * t[a]);
        if let Some(aim) = try_point(at([0.5; 3])) {
            return Some(aim);
        }
        // The faces towards the eyes
        for axis in 0..3 {
            let side = if eyes[axis] < b.min[axis] {
                0.0
            } else if eyes[axis] > b.max[axis] {
                1.0
            } else {
                continue;
            };
            for u in PARTS {
                for v in PARTS {
                    let mut t = [u, v, v];
                    t[axis] = side;
                    if axis == 0 {
                        t[1] = u;
                    }
                    if let Some(aim) = try_point(at(t)) {
                        return Some(aim);
                    }
                }
            }
        }
        None
    }

    /// A hash of what the player has achieved: object states, bits, variables and keys. Position,
    /// time, score and strength are left out.
    pub fn progress_key(&self) -> u64 {
        let mut h = StateHasher::default();
        self.sim.hidden.hash(&mut h);
        self.sim.destroyed.hash(&mut h);
        self.state.bits.hash(&mut h);
        self.state.keys_collected.hash(&mut h);
        for (i, v) in self.state.vars.iter().enumerate() {
            if *v != 0 && ![VAR_SCORE, VAR_SHIELD, VAR_CRAWLING].contains(&i) {
                (i, v).hash(&mut h);
            }
        }
        h.finish()
    }

    /// `progress_key` with the place, posture, strength and moving groups of the player. The view and
    /// the clock are left out.
    pub fn state_key(&self) -> u64 {
        let mut h = StateHasher::default();
        self.progress_key().hash(&mut h);
        let s = &self.sim;
        (s.area, s.player.position, s.player.height_number, s.gait).hash(&mut h);
        (self.strength_var(), s.ending, &s.groups, &s.origins).hash(&mut h);
        h.finish()
    }
}

/// A folded-multiply hash: the keys are taken after every move of a search, and need no protection
/// against chosen input.
struct StateHasher(u64);

impl Default for StateHasher {
    fn default() -> Self {
        StateHasher(0x243F_6A88_85A3_08D3)
    }
}

impl Hasher for StateHasher {
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(word));
        }
    }

    fn write_u64(&mut self, word: u64) {
        let product = (self.0 ^ word) as u128 * 0xF39C_C060_5CED_C835u128;
        self.0 = (product as u64 ^ (product >> 64) as u64).rotate_left(23) ^ 0xA409_3822_299F_31D0;
    }

    fn finish(&self) -> u64 {
        let product = self.0 as u128 * 0x9E37_79B9_7F4A_7C15u128;
        product as u64 ^ (product >> 64) as u64
    }
}

/// How far a ray passes from a segment, and how far along (area.cpp:589-601).
fn ray_to_segment(from: V3, ray: V3, [a, b]: [V3; 2]) -> (f32, f32) {
    let (segment, offset) = (sub(b, a), sub(from, a));
    let (dd, ds, ss) = (dot(ray, ray), dot(ray, segment), dot(segment, segment));
    let (dof, sof) = (dot(ray, offset), dot(segment, offset));
    let denominator = dd * ss - ds * ds;
    let t = if ss <= 0.0 {
        0.0
    } else if denominator > 0.0 {
        ((dd * sof - ds * dof) / denominator).clamp(0.0, 1.0)
    } else {
        (sof / ss).clamp(0.0, 1.0)
    };
    let along = ((ds * t - dof) / dd).max(0.0);
    let apart = sub(mad(from, ray, along), mad(a, segment, t));
    (dot(apart, apart).sqrt(), along)
}

/// `sweepAABB` for a point: the face it enters by, None when it starts past it (sweepAABB.cpp:46-112).
fn sweep(from: V3, ray: V3, b: &Aabb) -> Option<f32> {
    let mut first: Option<f32> = None;
    for axis in 0..3 {
        let step = ray[axis] * RAY;
        if step == 0.0 {
            continue;
        }
        let face = if step > 0.0 { b.min[axis] } else { b.max[axis] };
        let s = (face - from[axis]) / step;
        let within = |a: usize| {
            let at = s * ray[a] * RAY;
            at >= b.min[a] - from[a] && at <= b.max[a] - from[a]
        };
        if s >= 0.0 && s < first.unwrap_or(1.0) && within((axis + 1) % 3) && within((axis + 2) % 3) {
            first = Some(s);
        }
    }
    first
}

/// Whether B may be painted after A: closer on some axis, with A closer on none (area.cpp:313-340,
/// 356-368). Both relative to the camera.
fn paints_in_order(a: &Aabb, b: &Aabb) -> bool {
    let mut b_closer = false;
    for axis in 0..3 {
        let (min_a, max_a, min_b, max_b) = (a.min[axis], a.max[axis], b.min[axis], b.max[axis]);
        if min_a < max_b && min_b < max_a {
            continue; // they overlap on this axis
        }
        let (negative_a, negative_b) = (min_a < 0.0, min_b < 0.0);
        let a_closer = if negative_a != (max_a < 0.0) {
            true
        } else if negative_b != (max_b < 0.0) {
            false
        } else if negative_a != negative_b {
            continue;
        } else {
            let mut difference = min_b - min_a;
            if difference == 0.0 {
                difference = max_b - max_a;
            }
            (difference < 0.0) == negative_b
        };
        if a_closer {
            return false;
        }
        b_closer = true;
    }
    b_closer
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/CMEDF");
        World::parse(&std::fs::read(path).expect("CMEDF")).expect("world")
    }

    fn at(w: &World, area: u8, entrance: u8) -> Game {
        let mut game = Game::new(w, false);
        game.goto(w, area, entrance);
        game
    }

    /// Give the ghost 28:125 a place in the player's body.
    fn ghost_on_player(w: &mut World, game: &mut Game) {
        let slot = w.slot(28, 125).unwrap();
        let cell = game.sim.player.position.map(|p| (p >> 6) as u8);
        w.objects[slot].source.pos_units = cell;
        w.objects[slot].cell.as_mut().unwrap().size = [1; 3];
        assert_eq!(w.objects[slot].member, NONE);
        game.sim.stale = true;
    }

    /// movement.cpp:1030, 1060
    #[test]
    fn a_ghost_neither_crushes_nor_bumps() {
        let mut w = world();
        let entrance = w.entrance_ids(28).next().unwrap();
        let mut game = at(&w, 28, entrance);
        ghost_on_player(&mut w, &mut game);
        let slot = w.slot(28, 125).unwrap();
        let cell = game.sim.cell(&w.objects[slot]).unwrap();
        game.sim.movement.prepare(&game.sim.player);
        assert!(game.sim.movement.crushes(&cell, game.sim.player.position));
        let strength = game.strength();
        let (mut view, _) = game.view(&w);
        view.set_object(28, 125, ObjState { invisible: false, destroyed: false });
        game.settle_objects(&w);
        assert_eq!((game.strength(), game.sim.crushed), (strength, false));

        game.sim.events.clear();
        (game.sim.movement.collided, game.sim.movement.blocked) = (125, true);
        game.after_move(&w);
        let wrong = |e: &GameEvent| matches!(e, GameEvent::Bump | GameEvent::Code { id: 125, .. });
        assert!(!game.sim.events.iter().any(wrong), "{:?}", game.sim.events);
    }

    /// castle.cpp:1640-1667 against execution_freescape.cpp:707
    #[test]
    fn destroy_makes_nothing_drop() {
        let w = world();
        let mut game = at(&w, 73, 1);
        for _ in 0..2 {
            game.sim.drop = false;
            game.view(&w).0.destroy_object(73, 25);
            assert!(!game.sim.drop && !game.is_present(&w, 73, 25));
        }
        game.view(&w).0.set_object(73, 25, ObjState { invisible: true, destroyed: true });
        assert!(game.sim.drop, "INVIS does");
    }

    /// group.h `isActive`
    #[test]
    fn only_a_visible_group_past_its_first_step_is_active() {
        let w = world();
        let mut game = at(&w, 65, 10);
        let g = w.areas[game.sim.area].groups[0] as usize;
        let object = w.groups[g].object as usize;
        game.sim.set_visible(&w, 65, object, true, false);
        game.sim.groups[g] = GroupState { step: 0, active: true };
        assert!(!game.sim.has_active_groups(&w));
        game.sim.groups[g].step = 1;
        assert!(game.sim.has_active_groups(&w));
        game.sim.set_visible(&w, 65, object, false, false);
        assert!(!game.sim.has_active_groups(&w));
    }

    /// castle.cpp:876-883
    #[test]
    fn a_fatal_fall_behind_the_last_door_still_wins() {
        let w = world();
        for (area, ending) in [(WIN_AREA, Ending::Won), (65, Ending::Fallen)] {
            let mut game = Game::new(&w, false);
            game.sim.area = w.area_index[area as usize] as usize;
            var_set(&mut game.state, VAR_SHIELD, 0);
            game.sim.fallen = true;
            game.sim.movement.fall_cells = 200;
            game.check_ended(&w);
            assert_eq!(game.ending(), Some(ending));
        }
    }

    /// castle.cpp:771, freescape.cpp:1654
    #[test]
    fn entrances_look_up_no_further_than_straight() {
        let w = world();
        for (area, entrance) in [(12, 6), (78, 1), (78, 2), (83, 28)] {
            assert_eq!(at(&w, area, entrance).sim.pitch, 90.0, "{area}:{entrance}");
        }
    }

    /// area.cpp:272-276
    #[test]
    fn the_view_straight_up_has_a_fixed_right_side() {
        let w = world();
        let game = at(&w, 1, w.start_entrance);
        let up = game.draw_order(&w, [0.0, 1.0, 0.0]);
        for lean in [[0.005, 1.0, 0.0], [0.0, 1.0, 0.005], [-0.005, 1.0, 0.0]] {
            assert_eq!(game.draw_order(&w, normalized(lean)), up, "{lean:?}");
        }
    }
}
