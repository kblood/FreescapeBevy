//! `cell_movement` against ScummVM's own C++.
//!
//! `cell_movement_golden.txt` holds, for each session of pseudo-random commands on synthetic
//! boxes, the hash of what the C++ answered. To compare line by line, on the real areas too,
//! build the C++ with `cell_movement_oracle.sh` and run with
//! `CELL_MOVEMENT_ORACLE=<path of oracle.exe>`; `CELL_MOVEMENT_BLESS=1` rewrites the golden
//! file from the C++.

use freescape_data::cell_movement::*;
use freescape_data::{global_structure_ids, parse_area_objects, FObject};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cell_movement_golden.txt");

#[derive(Clone, Debug)]
enum Cmd {
    Area { scale: i32, objects: Vec<CellObject> },
    Limits { flying: bool, body: i32, climb: i32, fall: i32 },
    Place([i16; 3]),
    Move { start: bool, target: [i16; 3] },
    Crushes(usize),
    Player { eyes: [i16; 3], height: i32, flying: bool },
    Step { yaw: i32, sign: i32, index: usize },
    Rise(usize),
    Lower(usize),
    Drop,
    Enter { entrance: [u8; 3], last: [f32; 3] },
    Smooth { index: usize, direction: [f32; 2], dt: f32 },
}

/// Runs commands on the port, and records them with the answers in the oracle's format.
struct Driver {
    movement: CellMovement,
    core: [i16; 3],
    player: CellPlayer,
    world: [f32; 3],
    commands: String,
    answers: Vec<String>,
    /// Actions that ended blocked, climbed, fell, fell too far, slid, raised.
    seen: [usize; 6],
}

impl Driver {
    fn new() -> Self {
        Driver {
            movement: CellMovement::new(),
            core: [0; 3],
            player: CellPlayer { position: [0; 3], height_number: 1, scale: 1, flying: false },
            world: [0.0; 3],
            commands: String::new(),
            answers: Vec::new(),
            seen: [0; 6],
        }
    }

    fn record(&mut self, cmd: &Cmd) {
        let out = &mut self.commands;
        match cmd {
            Cmd::Area { scale, objects } => {
                write!(out, "A {scale} {}", objects.len()).unwrap();
                for o in objects {
                    let ([a, b, c], [d, e, f]) = (o.origin, o.size);
                    write!(out, " {} {} {a} {b} {c} {d} {e} {f} {}", o.id, o.obj_type, o.global as u8).unwrap();
                }
            }
            Cmd::Limits { flying, body, climb, fall } => {
                write!(out, "L {} {body} {climb} {fall}", *flying as u8).unwrap()
            }
            Cmd::Place([x, y, z]) => write!(out, "P {x} {y} {z}").unwrap(),
            Cmd::Move { start, target: [x, y, z] } => write!(out, "M {} {x} {y} {z}", *start as u8).unwrap(),
            Cmd::Crushes(i) => write!(out, "C {i}").unwrap(),
            Cmd::Player { eyes: [x, y, z], height, flying } => {
                write!(out, "E {x} {y} {z} {height} {}", *flying as u8).unwrap()
            }
            Cmd::Step { yaw, sign, index } => write!(out, "S {yaw} {sign} {index}").unwrap(),
            Cmd::Rise(index) => write!(out, "U {index}").unwrap(),
            Cmd::Lower(index) => write!(out, "D {index}").unwrap(),
            Cmd::Drop => out.push('R'),
            Cmd::Enter { entrance: [x, y, z], last } => {
                let [a, b, c] = last.map(f32::to_bits);
                write!(out, "T {x} {y} {z} {a:x} {b:x} {c:x}").unwrap()
            }
            Cmd::Smooth { index, direction, dt } => {
                let [c, s] = direction.map(f32::to_bits);
                write!(out, "W {index} {c:x} {s:x} {:x}", dt.to_bits()).unwrap()
            }
        }
        out.push('\n');
    }

    fn run(&mut self, cmd: Cmd) {
        self.record(&cmd);
        let mut engine = true;
        let mut result = 0;
        let mut smooth = String::new();
        let letter = match cmd {
            Cmd::Area { scale, objects } => {
                // The oracle keeps the player's world position over a change of area
                self.player = CellPlayer {
                    position: self.world.map(|c| to_units(c, scale)),
                    scale,
                    flying: false,
                    ..self.player
                };
                self.movement.objects = objects;
                self.movement.prepare(&self.player);
                'A'
            }
            Cmd::Limits { flying, body, climb, fall } => {
                self.movement.flying = flying;
                self.movement.body = body;
                self.movement.max_climb = climb;
                self.movement.max_fall = fall;
                engine = false;
                'L'
            }
            Cmd::Place(p) => {
                self.core = p;
                engine = false;
                'P'
            }
            Cmd::Move { start, target } => {
                if start {
                    self.movement.start_action();
                }
                result = self.movement.move_to(&mut self.core, target) as i32;
                engine = false;
                'M'
            }
            Cmd::Crushes(i) => {
                result = self.movement.crushes(&self.movement.objects[i], self.core) as i32;
                engine = false;
                'C'
            }
            Cmd::Player { eyes, height, flying } => {
                self.player = CellPlayer { position: eyes, height_number: height, flying, ..self.player };
                self.world = to_world(eyes, self.player.scale);
                'E'
            }
            Cmd::Step { yaw, sign, index } => {
                self.movement.step_on_cells(&mut self.player, yaw as f32, sign, &STEPS, index);
                self.world = to_world(self.player.position, self.player.scale);
                'S'
            }
            Cmd::Rise(index) => {
                let tries = self.player.flying || self.player.height_number < MAX_HEIGHT_NUMBER;
                result = self.movement.rise_on_cells(&mut self.player, STEPS[index]) as i32;
                if tries {
                    self.world = to_world(self.player.position, self.player.scale);
                }
                self.seen[5] += result as usize;
                'U'
            }
            Cmd::Lower(index) => {
                let height = self.player.height_number;
                self.movement.lower_on_cells(&mut self.player, STEPS[index]);
                if self.player.flying {
                    self.world = to_world(self.player.position, self.player.scale);
                } else {
                    // Crouching keeps what is finer than the units
                    self.world[1] -= 32.0 * (height - self.player.height_number) as f32;
                }
                'D'
            }
            Cmd::Drop => {
                result = self.movement.drop_on_cells(&mut self.player).too_far as i32;
                if !self.player.flying {
                    self.world = to_world(self.player.position, self.player.scale);
                }
                'R'
            }
            Cmd::Enter { entrance, last } => {
                let CellPlayer { height_number, scale, flying, .. } = self.player;
                self.player = enter_area(entrance, last, height_number, scale, flying);
                // The sums of traverseEntrance (movement.cpp:221-230), which a drop then rounds to units
                let half_cell = 16.0 / scale as f32;
                for axis in 0..3 {
                    self.world[axis] = if entrance[axis] == 255 {
                        last[axis]
                    } else {
                        let origin = (32 * entrance[axis] as i32) as f32 / scale as f32;
                        if axis == 1 && !flying {
                            origin + (32 * (height_number + 1)) as f32 - half_cell
                        } else {
                            origin + half_cell
                        }
                    };
                }
                'T'
            }
            Cmd::Smooth { index, direction, dt } => {
                let distance = STEPS[index] as f32 * 5.0 * dt;
                let slide = self
                    .movement
                    .smooth_on_cells(&mut self.player, &mut self.world, direction, distance)
                    .expect("a unit direction moves");
                let [a, b, c] = self.world.map(f32::to_bits);
                smooth = format!(
                    " w {a:x} {b:x} {c:x} s{} {}",
                    slide.collided,
                    (slide.blocked && slide.chosen == 0) as u8
                );
                self.seen[4] += (slide.chosen != 0) as usize;
                'W'
            }
        };
        let m = &self.movement;
        if matches!(letter, 'M' | 'S' | 'W') {
            for (i, flag) in [m.blocked, m.climbed, m.fell, m.fell_too_far].into_iter().enumerate() {
                self.seen[i] += flag as usize;
            }
        }
        let [x, y, z] = if engine { self.player.position } else { self.core };
        let [tx, ty, tz] = m.target;
        self.answers.push(format!(
            "{letter} {x} {y} {z} r{result} h{} o{} {}{}{}{}{} c{} t {tx} {ty} {tz}{smooth}",
            self.player.height_number,
            m.collided,
            m.blocked as u8,
            m.climbed as u8,
            m.fell as u8,
            m.fell_too_far as u8,
            m.flying as u8,
            m.fall_cells,
        ));
    }
}

/// xorshift64*
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 16
    }
    /// In `low..=high`.
    fn range(&mut self, low: i32, high: i32) -> i32 {
        low + (self.next() % (high - low + 1) as u64) as i32
    }
    fn one_in(&mut self, n: i32) -> bool {
        self.range(1, n) == 1
    }
}

/// Boxes around (40, 0, 40), so that a player there meets walls, steps, floors and ceilings.
fn random_objects(rng: &mut Rng, scale: i32, spread: i32) -> Vec<CellObject> {
    let count = rng.range(0, 24);
    let mut objects: Vec<CellObject> = (0..count)
        .map(|i| {
            let obj_type = [1, 1, 1, 2, 3, 3, 4, 6, 9, 10, 11, 12, 14][rng.range(0, 12) as usize];
            let largest = if rng.one_in(3) { 4 * scale + 6 } else { 2 * scale + 1 };
            let mut size = [0; 3].map(|_| rng.range(1, largest).min(100) as u8);
            if obj_type == 2 {
                size = [0; 3];
            } else if obj_type == 3 || obj_type >= 10 {
                size[rng.range(0, 2) as usize] = 0;
            }
            let high = if rng.one_in(2) { 0 } else { 3 * scale };
            CellObject {
                id: rng.range(0, 250) as u16,
                obj_type,
                origin: [
                    (40 + rng.range(-spread, spread)).max(0) as u8,
                    rng.range(0, high.min(120)) as u8,
                    (40 + rng.range(-spread, spread)).max(0) as u8,
                ],
                size,
                global: i >= count - 3,
            }
        })
        .collect();
    // Bytes that wrap
    if rng.one_in(8) && !objects.is_empty() {
        objects[0].origin = [0; 3].map(|_| rng.range(0, 255) as u8);
        if objects[0].obj_type != 2 {
            objects[0].size = [0; 3].map(|_| rng.range(0, 255) as u8);
        }
    }
    objects
}

fn near(rng: &mut Rng, from: [i16; 3], by: i32) -> [i16; 3] {
    from.map(|c| (c as i32 + rng.range(-by, by)) as i16)
}

/// The bare movement: any position, any target, any limits.
fn core_session(rng: &mut Rng, d: &mut Driver) {
    for _ in 0..60 {
        let scale = rng.range(1, 28);
        let objects = random_objects(rng, scale.min(10), 12);
        let count = objects.len() as i32;
        d.run(Cmd::Area { scale, objects });
        for _ in 0..6 {
            let flying = rng.one_in(3);
            let body = if flying { 0 } else { rng.range(1, 2) * rng.range(1, scale) };
            let climb = rng.range(1, scale);
            d.run(Cmd::Limits { flying, body, climb, fall: 2 * climb });
            let around = [40 * 64, 3 * 64, 40 * 64];
            let mut place = near(rng, around, 14 * 64);
            if rng.one_in(3) {
                place = place.map(|c| c & !63);
            }
            if rng.one_in(2) {
                place[1] = 0;
            }
            if rng.one_in(30) {
                place = [0; 3].map(|_| rng.next() as i16);
            }
            d.run(Cmd::Place(place));
            for _ in 0..12 {
                let by = [3, 40, 200, 900][rng.range(0, 3) as usize];
                let mut target = near(rng, d.core, by);
                for axis in 0..3 {
                    if rng.one_in(4) || (axis == 1 && !flying && !rng.one_in(10)) {
                        target[axis] = d.core[axis];
                    }
                }
                if rng.one_in(200) {
                    target = [0; 3].map(|_| rng.next() as i16);
                }
                d.run(Cmd::Move { start: !rng.one_in(10), target });
                if count > 0 && rng.one_in(3) {
                    d.run(Cmd::Crushes(rng.range(0, count - 1) as usize));
                }
            }
        }
    }
}

/// What a player does in an area, from an entrance.
fn play(rng: &mut Rng, d: &mut Driver, entrance: [u8; 3], actions: usize) {
    let last = d.world;
    let height = rng.range(0, 1);
    let eyes = d.player.position;
    d.run(Cmd::Player { eyes, height, flying: rng.one_in(12) });
    d.run(Cmd::Enter { entrance, last });
    d.run(Cmd::Drop);
    let mut yaw = rng.range(0, 71) * 5;
    for _ in 0..actions {
        match rng.range(0, 29) {
            0 => d.run(Cmd::Rise(rng.range(0, 2) as usize)),
            1 => d.run(Cmd::Lower(rng.range(0, 2) as usize)),
            2 => d.run(Cmd::Drop),
            3..=6 => yaw = rng.range(0, 71) * 5,
            7..=16 => {
                // Pythagorean directions, the same on every C library
                let (a, b) = [(3.0, 4.0), (5.0, 12.0), (0.0, 1.0), (8.0, 15.0), (20.0, 21.0)][rng.range(0, 4) as usize];
                let c = f32::hypot(a, b);
                let mut direction = [a / c, b / c];
                if rng.one_in(2) {
                    direction.swap(0, 1);
                }
                for i in 0..2 {
                    if rng.one_in(2) {
                        direction[i] = -direction[i];
                    }
                }
                let index = rng.range(0, 2) as usize;
                for _ in 0..rng.range(1, 8) {
                    d.run(Cmd::Smooth { index, direction, dt: [0.016, 0.033, 0.1][rng.range(0, 2) as usize] });
                }
            }
            _ => d.run(Cmd::Step {
                yaw,
                sign: if rng.one_in(5) { -1 } else { 1 },
                index: rng.range(0, 2) as usize,
            }),
        }
    }
}

fn player_session(rng: &mut Rng, d: &mut Driver) {
    for _ in 0..25 {
        let scale = rng.range(1, 28);
        let objects = random_objects(rng, scale, 4 * scale.min(9));
        d.run(Cmd::Area { scale, objects });
        for _ in 0..4 {
            let mut entrance = [
                (40 + rng.range(-20, 20)) as u8,
                rng.range(0, 3 * scale) as u8,
                (40 + rng.range(-20, 20)) as u8,
            ];
            for axis in 0..3 {
                if rng.one_in(15) {
                    entrance[axis] = 255;
                }
            }
            play(rng, d, entrance, 60);
        }
    }
}

fn synthetic_sessions() -> Vec<(String, Driver)> {
    (0..40)
        .map(|i| {
            let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ (i + 1));
            let mut d = Driver::new();
            let kind = if i % 2 == 0 {
                core_session(&mut rng, &mut d);
                "core"
            } else {
                player_session(&mut rng, &mut d);
                "player"
            };
            (format!("{kind}{i}"), d)
        })
        .collect()
}

/// FNV-1a over the lines.
fn hash(lines: &[String]) -> u64 {
    lines.iter().flat_map(|l| l.bytes().chain([b'\n'])).fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

fn oracle() -> Option<PathBuf> {
    std::env::var_os("CELL_MOVEMENT_ORACLE").map(PathBuf::from)
}

/// The C++'s answers to the commands of `d`.
fn ask(oracle: &Path, d: &Driver) -> Vec<String> {
    let mut child = Command::new(oracle)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the oracle runs");
    let mut stdin = child.stdin.take().unwrap();
    let commands = d.commands.clone();
    let writer = std::thread::spawn(move || stdin.write_all(commands.as_bytes()).unwrap());
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(output.status.success(), "oracle: {:?}", output.status);
    String::from_utf8(output.stdout).unwrap().lines().map(str::to_owned).collect()
}

fn compare(name: &str, d: &Driver, expected: &[String]) {
    let commands: Vec<&str> = d.commands.lines().collect();
    for (i, (ours, theirs)) in d.answers.iter().zip(expected).enumerate() {
        assert_eq!(ours, theirs, "{name}, command {i}: {:?}", &commands[i.saturating_sub(3)..=i]);
    }
    assert_eq!(d.answers.len(), expected.len(), "{name}");
}

#[test]
fn synthetic_moves_match_the_original() {
    let sessions = synthetic_sessions();
    let mut golden = String::new();
    let mut seen = [0; 6];
    let mut total = 0;
    for (name, d) in &sessions {
        total += d.answers.len();
        for (sum, n) in seen.iter_mut().zip(d.seen) {
            *sum += n;
        }
        if let Some(oracle) = oracle() {
            let expected = ask(&oracle, d);
            compare(name, d, &expected);
            writeln!(golden, "{name} {} {:016x}", expected.len(), hash(&expected)).unwrap();
        } else {
            writeln!(golden, "{name} {} {:016x}", d.answers.len(), hash(&d.answers)).unwrap();
        }
    }
    println!("{total} commands; blocked, climbed, fell, fell too far, slid, rose: {seen:?}");
    assert!(seen.iter().all(|&n| n > 500), "the sessions must reach every outcome: {seen:?}");
    if oracle().is_some() && std::env::var_os("CELL_MOVEMENT_BLESS").is_some() {
        std::fs::write(GOLDEN, &golden).unwrap();
    }
    let expected = std::fs::read_to_string(GOLDEN).unwrap().replace('\r', "");
    for (ours, theirs) in golden.lines().zip(expected.lines()) {
        assert_eq!(ours, theirs);
    }
    assert_eq!(golden.lines().count(), expected.lines().count());
}

struct RealArea {
    id: u8,
    scale: i32,
    objects: Vec<FObject>,
}

fn real_areas() -> Vec<RealArea> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/CMEDF");
    let dec = freescape_data::rolling_xor_decrypt(&std::fs::read(path).expect("CMEDF"), 24);
    let db = freescape_data::parse_dos_db(&dec).unwrap();
    db.areas
        .iter()
        .map(|a| RealArea {
            id: a.area_id,
            scale: a.scale as i32,
            objects: parse_area_objects(&dec, a.offset, a.object_count, a.scale).unwrap(),
        })
        .collect()
}

/// The objects an area starts with, and all it may show.
fn real_cells(area: &RealArea, pool: &[FObject], all: bool) -> Vec<CellObject> {
    let ids = global_structure_ids(&area.objects);
    let global = pool.iter().filter(|g| {
        g.obj_type != 0 && ids.contains(&g.id) && !area.objects.iter().any(|o| o.obj_type != 0 && o.id == g.id)
    });
    cell_objects(&area.objects, global, |o| all || !o.initially_invisible())
}

/// Every entrance of every area, with the hidden objects and without; needs the oracle.
#[test]
fn real_areas_match_the_original() {
    let Some(oracle) = oracle() else {
        eprintln!("skipped: CELL_MOVEMENT_ORACLE is not set");
        return;
    };
    let areas = real_areas();
    let pool = &areas.iter().find(|a| a.id == 255).unwrap().objects;
    let mut d = Driver::new();
    let mut rng = Rng(0xCA57_1E);
    let mut entrances = 0;
    for area in areas.iter().filter(|a| a.id != 255) {
        for all in [false, true] {
            d.run(Cmd::Area { scale: area.scale, objects: real_cells(area, pool, all) });
            for e in area.objects.iter().filter(|o| o.obj_type == 0 && o.id < 254) {
                entrances += 1;
                play(&mut rng, &mut d, e.pos_units, 250);
            }
        }
    }
    println!("{entrances} entries, {} commands; {:?}", d.answers.len(), d.seen);
    compare("real areas", &d, &ask(&oracle, &d));
}

const RUN: usize = 2;
const EAST: i32 = 0;

fn cube(id: u16, origin: [u8; 3], size: [u8; 3]) -> CellObject {
    CellObject { id, obj_type: 1, origin, size, global: false }
}

/// A standing player whose feet are over `cell`, after the drop that follows entering.
fn standing(scale: i32, cell: [u8; 3], objects: &[CellObject]) -> Driver {
    let mut d = Driver::new();
    d.run(Cmd::Area { scale, objects: objects.to_vec() });
    d.run(Cmd::Enter { entrance: cell, last: [0.0; 3] });
    d.run(Cmd::Drop);
    d
}

/// Checks the port's own answers too when the C++ is there.
fn feet_cells(d: &Driver) -> i32 {
    if let Some(oracle) = oracle() {
        compare("case", d, &ask(&oracle, d));
    }
    (d.player.position[1] as i32 - (((d.player.height_number + 1) * d.player.scale - 1) * 64 + 32)) / 64
}

#[test]
fn climbs_as_many_cells_as_the_scale() {
    for scale in [1, 2, 5] {
        for (high, climbs) in [(scale, true), (scale + 1, false)] {
            let step = cube(7, [22, 0, 10], [40, high as u8, 20]);
            let mut d = standing(scale, [20, 0, 20], &[step]);
            d.run(Cmd::Step { yaw: EAST, sign: 1, index: RUN });
            assert_eq!(d.movement.climbed, climbs, "scale {scale}, {high} cells");
            assert_eq!(d.movement.blocked, !climbs);
            assert_eq!(d.movement.collided, 7);
            assert_eq!(feet_cells(&d), if climbs { high } else { 0 });
        }
    }
}

#[test]
fn falls_twice_the_scale_unhurt() {
    for scale in [1, 2, 5] {
        for (high, hurt) in [(2 * scale, false), (2 * scale + 1, true)] {
            let ledge = cube(7, [10, 0, 10], [11, high as u8, 20]);
            let floor = CellObject { obj_type: 3, ..cube(8, [0, 0, 0], [100, 0, 100]) };
            let mut d = standing(scale, [20, high as u8, 20], &[ledge, floor]);
            assert_eq!(feet_cells(&d), high);
            d.run(Cmd::Step { yaw: EAST, sign: 1, index: RUN });
            assert_eq!((d.movement.fell, d.movement.fell_too_far), (!hurt, hurt), "scale {scale}, {high} cells");
            assert_eq!(d.movement.fall_cells as i32, high);
            // The DOS release lands on the object below either way
            assert_eq!(d.movement.collided, 8);
            assert_eq!(feet_cells(&d), 0);
        }
    }
}

#[test]
fn entering_an_area_drops_the_player() {
    let mut d = standing(2, [20, 9, 20], &[]);
    assert_eq!(feet_cells(&d), 0);
    assert_eq!(d.movement.fall_cells, 9);
    // 255 keeps the axis of the last position: here world x 100, in an area of scale 2
    d.run(Cmd::Enter { entrance: [255, 0, 30], last: [100.0, 0.0, 0.0] });
    assert_eq!([d.player.position[0], d.player.position[2]], [400, 30 * 64 + 32]);
    assert_eq!(feet_cells(&d), 0);
}

#[test]
fn stands_up_only_under_enough_room() {
    for (ceiling, room) in [(3, false), (4, true)] {
        let mut d = Driver::new();
        d.run(Cmd::Area { scale: 2, objects: vec![cube(9, [10, ceiling, 10], [20, 1, 20])] });
        d.run(Cmd::Player { eyes: [20 * 64, 96, 20 * 64], height: 0, flying: false });
        d.run(Cmd::Rise(0));
        assert_eq!(d.player.height_number, room as i32, "ceiling at {ceiling}");
        assert_eq!(feet_cells(&d), 0);
    }
}

#[test]
fn running_backwards_is_walking() {
    let mut d = standing(1, [40, 0, 40], &[]);
    let x = d.player.position[0];
    d.run(Cmd::Step { yaw: EAST, sign: -1, index: RUN });
    assert_eq!(x - d.player.position[0], 30);
    d.run(Cmd::Step { yaw: EAST, sign: 1, index: RUN });
    assert_eq!(d.player.position[0] - x, 170);
    feet_cells(&d);
}

#[test]
fn object_list_of_an_area() {
    let areas = real_areas();
    let pool = &areas.iter().find(|a| a.id == 255).unwrap().objects;
    for area in areas.iter().filter(|a| a.id != 255) {
        let cells = real_cells(area, pool, true);
        // Entrances and groups are out, sensors have no size, area objects come first
        assert!(cells.iter().all(|c| (1..15).contains(&c.obj_type)));
        assert!(cells.iter().all(|c| c.obj_type != 2 || c.size == [0; 3]));
        assert!(cells.windows(2).all(|w| w[0].global <= w[1].global));
        // Nothing takes the id of the synthetic floor, which would read as no object
        assert!(cells.iter().all(|c| c.id != 0), "area {}", area.id);
    }
}
