//! The player movement of Castle Master 1 DOS, in integers.
//!
//! Port of ScummVM's `EclipseCellMovement` (`engines/freescape/cellmovement.cpp`,
//! the original at DOS 0x8EAE) as `CastleEngine::initDOS` builds it
//! (games/castle/dos.cpp:216-218): `EclipseCellMovement(true, true)` with
//! `_landsTooFar` set, so `_facesInVolume` and `_dos` are constant here. The
//! callers of `movement.cpp` follow in the second half.
//!
//! Units: 64 per cell, a cell is `32 / scale` world units. The arithmetic wraps
//! at 16 bits (8 bits for cells) as in the original. The ground is at 0: the
//! floor `Area::addFloor` gives areas 1 and 2 is not an object here
//! (movement.cpp:837-839).

use crate::objects::FObject;

/// The player keeps this far from faces (cellmovement.cpp:423, `_radius`).
pub const RADIUS: i16 = 10;
/// The area the player keeps to, on x and z (cellmovement.cpp:39).
pub const AREA_LIMIT: i16 = 127 * 64;
/// Crawl, walk and run steps of the DOS release (castle.cpp:75-78, 88-90).
pub const STEPS: [i32; 3] = [15, 30, 200];
/// The same with ScummVM's smooth movement (castle.cpp:75-78).
pub const SMOOTH_STEPS: [i32; 3] = [15, 30, 120];
/// Highest `CellPlayer::height_number`, standing (castle.cpp:69-70).
pub const MAX_HEIGHT_NUMBER: i32 = 1;

const SENSOR: u8 = 2;
const RECTANGLE: u8 = 3;
const DOWN_PYRAMID: u8 = 7;
const LINE: u8 = 10;
const GROUP: u8 = 15;

/// Sign of a wrapped 16-bit difference (cellmovement.cpp:46-48).
fn diff(a: i16, b: i16) -> i16 {
    a.wrapping_sub(b)
}

/// The cell of a coordinate (cellmovement.h:65).
pub fn cell_of(coord: i16) -> u8 {
    (coord >> 6) as u8
}

/// `a * b / c`, halves up on the magnitudes (cellmovement.cpp:51-60).
fn mul_div(a: i16, b: i16, c: i16) -> i16 {
    let product = a as i32 * b as i32;
    let dividend = product.abs();
    let divisor = (c as i32).abs();
    if dividend == 0 || divisor == 0 {
        return 0;
    }
    let mut quotient = dividend / divisor;
    if dividend % divisor >= divisor / 2 {
        quotient += 1;
    }
    (if (product < 0) != (c < 0) { -quotient } else { quotient }) as i16
}

/// An object as the movement code sees it: a box, in cells (cellmovement.h:29-43).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellObject {
    pub id: u16,
    pub obj_type: u8,
    pub origin: [u8; 3],
    pub size: [u8; 3],
    /// Comes from the global area 255. Only orders the list: the DOS release does not read it.
    pub global: bool,
}

impl CellObject {
    /// cellmovement.cpp:62-64
    pub fn is_flat(&self) -> bool {
        self.obj_type == RECTANGLE || self.obj_type >= LINE
    }

    pub fn end_cell(&self, axis: usize) -> u8 {
        self.origin[axis].wrapping_add(self.size[axis])
    }

    pub fn start(&self, axis: usize) -> i16 {
        (self.origin[axis] as i16) << 6
    }

    pub fn end(&self, axis: usize) -> i16 {
        (self.end_cell(axis) as i16) << 6
    }

    pub fn length(&self, axis: usize) -> i16 {
        (self.size[axis] as i16) << 6
    }

    /// Whether `coord` is within the extent on `axis`, both ends included (cellmovement.cpp:66-68).
    pub fn spans(&self, axis: usize, coord: i16) -> bool {
        diff(coord, self.start(axis)) >= 0
            && diff(self.start(axis).wrapping_add(self.length(axis)), coord) >= 0
    }

    /// `toCellObject` (movement.cpp:818-829). File units are cells whatever the scale: ScummVM
    /// divides by the scale of the area on loading and multiplies by it here. `None` for what
    /// `prepareCellMovement` leaves out: entrances and groups (movement.cpp:840-841).
    pub fn from_object(obj: &FObject, global: bool) -> Option<CellObject> {
        // Castle Master's types have 4 bits, and one object a fixed-up type (8bitBinaryLoader.cpp:310-331)
        let obj_type = match (obj.id, obj.obj_type) {
            (224, 29) => DOWN_PYRAMID,
            (_, t) => t & 0x0F,
        };
        if obj_type == 0 || obj_type == GROUP {
            return None;
        }
        Some(CellObject {
            id: obj.id as u16,
            obj_type,
            origin: obj.pos_units,
            // The original's sensors have no size
            size: if obj_type == SENSOR { [0; 3] } else { obj.size_units },
            global,
        })
    }
}

/// The object list of `prepareCellMovement` (movement.cpp:835-851): area objects in file order,
/// then the imported global ones in the file order of area 255, not in import order.
/// `present` tells whether an object is neither invisible nor destroyed.
pub fn cell_objects<'a>(
    local: impl IntoIterator<Item = &'a FObject>,
    global: impl IntoIterator<Item = &'a FObject>,
    mut present: impl FnMut(&FObject) -> bool,
) -> Vec<CellObject> {
    let local = local.into_iter().map(|o| (o, false));
    let global = global.into_iter().map(|o| (o, true));
    local
        .chain(global)
        .filter(|(o, _)| present(o))
        .filter_map(|(o, global)| CellObject::from_object(o, global))
        .collect()
}

/// `EclipseCellMovement` for Castle Master DOS. Keep one instance for the whole game: part of
/// its state carries over from one move to the next, as in the original's memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellMovement {
    /// Area objects, then global ones.
    pub objects: Vec<CellObject>,
    pub flying: bool,
    /// Cells the player is tall.
    pub body: i32,
    /// Cells.
    pub max_climb: i32,
    /// Cells.
    pub max_fall: i32,

    /// Object whose collision code runs after the action, 0 for none.
    pub collided: u16,
    /// A face stopped the player.
    pub blocked: bool,
    pub climbed: bool,
    pub fell: bool,
    pub fell_too_far: bool,
    /// How far the last fall went.
    pub fall_cells: u8,
    /// Where the last move ended.
    pub target: [i16; 3],

    position: [i16; 3],
    desired: [i16; 3],
    delta: [i16; 3],
    volume_max: [i16; 3],
    volume_min: [i16; 3],
    /// Where a collision stops the sweep.
    corrected: [i16; 3],
    /// On top of the object of that collision.
    corrected_climb: [i16; 3],
    /// Away from its face.
    corrected_back: [i16; 3],
    /// The closest of the corrected positions so far.
    end: [i16; 3],
    climb_target: [i16; 3],
    end_back: [i16; 3],
    fall_from: [i16; 3],
    height: i16,
    /// Of the last correction: 1 for a solid object, 2 for a flat one.
    shape: u8,
    falling: bool,
    below_distance: i16,
    /// Index of the object below; valid when `below_id` is not 0.
    below: usize,
    below_id: u16,
}

impl Default for CellMovement {
    fn default() -> Self {
        Self::new()
    }
}

impl CellMovement {
    /// cellmovement.cpp:70-82, 422-452
    pub fn new() -> Self {
        CellMovement {
            objects: Vec::new(),
            flying: false,
            body: 1,
            max_climb: 1,
            max_fall: 2,
            collided: 0,
            blocked: false,
            climbed: false,
            fell: false,
            fell_too_far: false,
            fall_cells: 0,
            target: [0; 3],
            position: [0; 3],
            desired: [0; 3],
            delta: [0; 3],
            volume_max: [0; 3],
            volume_min: [0; 3],
            corrected: [0; 3],
            corrected_climb: [0; 3],
            corrected_back: [0; 3],
            end: [0; 3],
            climb_target: [0; 3],
            end_back: [0; 3],
            fall_from: [0; 3],
            height: 0,
            shape: 0,
            falling: false,
            below_distance: 0,
            below: 0,
            below_id: 0,
        }
    }

    /// Clears what the last action recorded (cellmovement.cpp:93-99).
    pub fn start_action(&mut self) {
        self.collided = 0;
        self.blocked = false;
        self.climbed = false;
        self.fell = false;
        self.fell_too_far = false;
    }

    // `_bits` (cellmovement.cpp:454-460) holds the signs of `_delta`.
    fn decreases(&self, axis: usize) -> bool {
        self.delta[axis] < 0
    }

    fn increases(&self, axis: usize) -> bool {
        self.delta[axis] > 0
    }

    fn moves_on(&self, axis: usize) -> bool {
        self.delta[axis] != 0
    }

    /// cellmovement.cpp:462-464
    fn in_bounds(x: i16, z: i16) -> bool {
        (0..AREA_LIMIT).contains(&x) && (0..AREA_LIMIT).contains(&z)
    }

    /// The distance from the position along the axes, as a wrapped word (cellmovement.cpp:467-474).
    fn manhattan(&self, point: [i16; 3]) -> i16 {
        (0..3).fold(0u16, |sum, axis| {
            let difference = point[axis].wrapping_sub(self.position[axis]);
            sum.wrapping_add(difference.wrapping_abs() as u16)
        }) as i16
    }

    /// The coordinate on `axis` where the path reaches `value` on `along` (cellmovement.cpp:477-479).
    fn proportional(&self, value: i16, axis: usize, along: usize) -> i16 {
        self.position[axis].wrapping_add(mul_div(
            value.wrapping_sub(self.position[along]),
            self.delta[axis],
            self.delta[along],
        ))
    }

    /// How far the player's top is over the object where the path is cut. It follows x even on
    /// a face across z (cellmovement.cpp:482-487).
    fn height_over(&mut self, obj: &CellObject) -> i16 {
        let y = self.proportional(self.corrected[0], 1, 0);
        self.corrected[1] = y;
        self.corrected_back[1] = y;
        y.wrapping_add(self.height).wrapping_sub(obj.start(1))
    }

    /// Keeps a correction that stops the player sooner than the ones before (cellmovement.cpp:490-511).
    fn use_if_closer(&mut self, obj: &CellObject) {
        let difference = diff(self.manhattan(self.end), self.manhattan(self.corrected));
        if difference < 0 {
            return;
        }
        let shape = if obj.is_flat() { 2 } else { 1 };
        if difference == 0 && self.shape != 0 {
            // As close: a flat object over a solid one, and of the same shape, the higher climb
            if self.shape > shape {
                return;
            }
            if self.shape == shape && diff(self.climb_target[1], self.corrected_climb[1]) >= 0 {
                return;
            }
        }
        self.shape = shape;
        self.collided = obj.id;
        self.blocked = true;
        self.climb_target = self.corrected_climb;
        self.end_back = self.corrected_back;
        self.end = self.corrected;
    }

    /// Whether `obj` reaches into the swept volume, or ends on it (cellmovement.cpp:514-520).
    fn in_volume(&self, obj: &CellObject, axis: usize) -> bool {
        diff(obj.start(axis), self.volume_max[axis]) < 0
            && diff(obj.end(axis), self.volume_min[axis]) >= 0
    }

    /// A face out of the swept volume stops nothing on its axis (cellmovement.cpp:523-530).
    fn outside_volume(&self, axis: usize, face: i16) -> bool {
        face < self.volume_min[axis] || face > self.volume_max[axis]
    }

    /// cellmovement.cpp:533-535
    fn before_start(obj: &CellObject, axis: usize, value: i16) -> bool {
        diff(value, obj.start(axis).wrapping_sub(RADIUS)) < 0
    }

    /// The DOS release keeps the far edge (cellmovement.cpp:538-541).
    fn past_end(obj: &CellObject, axis: usize, value: i16) -> bool {
        let edge = obj.start(axis).wrapping_add(obj.length(axis)).wrapping_add(RADIUS);
        diff(value, edge) > 0
    }

    /// On faces across z, the DOS release keeps the top (cellmovement.cpp:544-547).
    fn over_top(&self, obj: &CellObject, axis: usize) -> bool {
        let over = diff(self.corrected[1], obj.start(1).wrapping_add(obj.length(1)));
        if axis == 2 { over > 0 } else { over >= 0 }
    }

    /// A face across x or z: false when `obj` needs nothing more (cellmovement.cpp:550-585).
    fn correct_across(&mut self, obj: &CellObject, axis: usize) -> bool {
        let other = 2 - axis;
        let face = if self.decreases(axis) {
            obj.end(axis).wrapping_add(RADIUS)
        } else if self.increases(axis) {
            obj.start(axis).wrapping_sub(RADIUS)
        } else {
            return true;
        };
        self.corrected[axis] = face;
        if self.outside_volume(axis, face) {
            return true;
        }
        let along = self.proportional(face, other, axis);
        self.corrected[other] = along;
        self.corrected_climb[other] = along;
        self.corrected_back[other] = along;
        if Self::before_start(obj, other, along) {
            return !self.decreases(other);
        }
        if Self::past_end(obj, other, along) {
            return !self.increases(other);
        }
        if self.height_over(obj) < 0 {
            return !self.decreases(1);
        }
        if self.over_top(obj, axis) {
            return !self.increases(1);
        }

        self.corrected_climb[1] = obj.end(1);
        let less = face.wrapping_sub(RADIUS + 1);
        let more = face.wrapping_add(RADIUS + 1);
        let (onto, back) = if self.decreases(axis) { (less, more) } else { (more, less) };
        self.corrected_climb[axis] = onto;
        self.corrected_back[axis] = back;
        self.use_if_closer(obj);
        false
    }

    /// A face across y: false when `obj` needs nothing more. `corrected_climb` keeps its last
    /// value here (cellmovement.cpp:588-617).
    fn correct_on_y(&mut self, obj: &CellObject) -> bool {
        let face = if self.decreases(1) {
            obj.end(1).wrapping_add(RADIUS)
        } else if self.increases(1) {
            obj.start(1).wrapping_sub(RADIUS)
        } else {
            return true;
        };
        self.corrected[1] = face;
        if self.outside_volume(1, face) {
            return true;
        }
        let z = self.proportional(face, 2, 1);
        self.corrected[2] = z;
        self.corrected_back[2] = z;
        if Self::before_start(obj, 2, z) {
            return !self.decreases(2);
        }
        if Self::past_end(obj, 2, z) {
            return !self.increases(2);
        }
        let x = self.proportional(z, 0, 2);
        self.corrected[0] = x;
        self.corrected_back[0] = x;
        if Self::before_start(obj, 0, x) {
            return !self.decreases(0);
        }
        if Self::past_end(obj, 0, x) {
            return !self.increases(0);
        }
        self.corrected_back[1] = if self.decreases(1) {
            face.wrapping_add(RADIUS)
        } else {
            face.wrapping_sub(RADIUS)
        };
        self.use_if_closer(obj);
        false
    }

    /// The closest object under the point the player would fall from (cellmovement.cpp:620-643).
    fn find_object_below(&mut self) {
        self.below_distance = self.fall_from[1];
        self.below_id = 0;
        for (i, obj) in self.objects.iter().enumerate() {
            let distance = self.fall_from[1].wrapping_sub(obj.end(1));
            if distance < 0 {
                continue;
            }
            if [0, 2].iter().any(|&axis| {
                diff(obj.start(axis), self.fall_from[axis]) > 0
                    || diff(obj.end(axis), self.fall_from[axis]) < 0
            }) {
                continue;
            }
            let closer = self.below_distance.wrapping_sub(distance);
            if closer < 0 {
                continue;
            }
            self.below_distance = distance;
            // Of the objects as far, a flat one is kept
            if closer == 0 && !obj.is_flat() {
                continue;
            }
            self.below = i;
            self.below_id = obj.id;
        }
    }

    /// Moves onto the object that stopped the player if their whole height fits there
    /// (cellmovement.cpp:646-662).
    fn climb(&mut self) {
        let to = self.climb_target;
        let no_room = self.objects.iter().any(|obj| {
            diff(obj.start(1).wrapping_sub(self.height), to[1]) < 0
                && diff(to[1], obj.end(1)) < 0
                && obj.spans(0, to[0])
                && obj.spans(2, to[2])
        });
        if no_room {
            return;
        }
        self.blocked = false;
        self.climbed = true;
        self.desired = to;
    }

    /// The volume the move sweeps, on the feet the whole height of the player: false when it
    /// does not move (cellmovement.cpp:665-702).
    fn start_sweep(&mut self) -> bool {
        self.shape = 0;
        self.falling = !self.flying;
        self.below_id = 0;
        self.height = 0;
        self.climb_target[1] = -1;
        if !self.flying {
            self.fall_from = self.position;
            self.height = (self.body << 6) as i16;
        }

        self.end = self.desired;
        self.end_back = self.desired;
        for axis in 0..3 {
            self.delta[axis] = self.desired[axis].wrapping_sub(self.position[axis]);
            let (low, high) = if self.delta[axis] < 0 {
                (self.desired[axis], self.position[axis])
            } else {
                (self.position[axis], self.desired[axis])
            };
            if axis == 1 && !self.flying {
                self.volume_min[axis] = low.wrapping_add(1);
                self.volume_max[axis] = high.wrapping_add(self.height).wrapping_sub(1);
            } else {
                self.volume_max[axis] = high.wrapping_add(RADIUS - 1);
                self.volume_min[axis] = low.wrapping_sub(RADIUS - 1);
            }
        }
        self.delta != [0; 3]
    }

    /// On the feet, the player follows the object under them up to a radius past its edge
    /// (cellmovement.cpp:705-741).
    fn follow_floor(&mut self) {
        for _ in 0..256 {
            if !self.falling {
                return;
            }
            self.find_object_below();
            if self.below_distance != 0 {
                return;
            }
            if self.below_id == 0 {
                self.falling = false;
                return;
            }
            let obj = self.objects[self.below];
            if [0, 2].iter().all(|&axis| {
                diff(obj.start(axis), self.desired[axis]) < 0
                    && diff(obj.end(axis), self.desired[axis]) >= 0
            }) {
                self.fall_from = self.desired;
                self.find_object_below();
                self.falling = false;
                return;
            }
            if self.moves_on(0) {
                let edge = if self.decreases(0) { obj.start(0) } else { obj.end(0) };
                self.fall_from[0] = edge;
                self.fall_from[2] = self.proportional(edge, 2, 0);
                if diff(self.fall_from[2], obj.start(2)) >= 0
                    && diff(self.fall_from[2], obj.end(2)) < 0
                {
                    self.fall_from[0] = self.past_edge(0, edge);
                    continue;
                }
            }
            if !self.moves_on(2) {
                return;
            }
            let edge = if self.decreases(2) { obj.start(2) } else { obj.end(2) };
            self.fall_from[0] = self.proportional(edge, 0, 2);
            self.fall_from[2] = self.past_edge(2, edge);
        }
    }

    fn past_edge(&self, axis: usize, edge: i16) -> i16 {
        if self.decreases(axis) {
            edge.wrapping_sub(RADIUS)
        } else {
            edge.wrapping_add(RADIUS)
        }
    }

    /// Cuts the sweep at the faces of the objects in its volume (cellmovement.cpp:744-753).
    fn stop_at_faces(&mut self) {
        for i in 0..self.objects.len() {
            let obj = self.objects[i];
            if (0..3).all(|axis| self.in_volume(&obj, axis))
                && self.correct_across(&obj, 0)
                && self.correct_on_y(&obj)
            {
                self.correct_across(&obj, 2);
            }
        }
    }

    /// The player falls off the floor, unless a face stops them first and they may climb onto
    /// it (cellmovement.cpp:756-777).
    fn end_sweep(&mut self) {
        if self.falling && diff(self.manhattan(self.fall_from), self.manhattan(self.end)) < 0 {
            self.blocked = false;
            self.fall_from[1] = self.fall_from[1].wrapping_sub(self.below_distance);
            self.desired = self.fall_from;
            self.fall_cells = cell_of(self.below_distance);
            // `_landsTooFar`: a fall too far still collides with what is below
            self.collided = self.below_id;
            if self.fall_cells as i32 <= self.max_fall {
                self.fell = true;
            } else {
                self.fell_too_far = true;
            }
            return;
        }
        self.desired = self.end_back;
        if self.collided == 0 {
            self.collided = self.below_id;
        }
        let up = cell_of(self.climb_target[1].wrapping_sub(self.desired[1]));
        if !self.flying && self.climb_target[1] >= 0 && up as i32 <= self.max_climb {
            self.climb();
        }
    }

    /// Moves `position` towards `target` (the feet, unless flying); true when it changed
    /// (cellmovement.cpp:779-808). `target` is left alone when the move is refused or null.
    pub fn move_to(&mut self, position: &mut [i16; 3], target: [i16; 3]) -> bool {
        self.position = *position;
        self.desired = target;

        // Coordinates that would wrap in the original are refused, and out of the area the player moves freely
        let refused = |coord: i16| matches!((coord >> 8) as u8, 0x7F | 0x9F);
        if refused(target[0]) || refused(target[2]) {
            return false;
        }
        if Self::in_bounds(position[0], position[2]) {
            if !self.start_sweep() {
                return false;
            }
            self.follow_floor();
            self.stop_at_faces();
            self.end_sweep();
        }

        let changed = *position != self.desired;
        *position = self.desired;
        self.target = self.desired;
        changed
    }

    /// Whether `obj`, the radius around it included, covers the player from the feet to the
    /// eyes, which are at `position` (cellmovement.cpp:811-817).
    pub fn crushes(&self, obj: &CellObject, position: [i16; 3]) -> bool {
        for axis in [0, 2] {
            if diff(obj.start(axis).wrapping_sub(RADIUS), position[axis]) >= 0
                || diff(obj.end(axis).wrapping_add(RADIUS), position[axis]) < 0
            {
                return false;
            }
        }
        let top = (self.body - 1 + obj.end_cell(1) as i32) as u8;
        diff(obj.start(1), position[1]) < 0 && diff((top as i16) << 6, position[1]) >= 0
    }

    /// How deep, in units, the feet stand in the box of an object with its radius around it: the way
    /// out along x or z of the deepest one, 0 outside all. Not in ScummVM; see [`Self::keep_out`].
    fn depth(&self, feet: [i16; 3]) -> i32 {
        let height = (self.body * 64) as i16;
        let ways = |obj: &CellObject| {
            if feet[1].wrapping_add(height - 1) <= obj.start(1) || feet[1] >= obj.end(1) {
                return 0;
            }
            let way = |axis: usize| {
                let (at, radius) = (feet[axis] as i32, RADIUS as i32);
                (at - obj.start(axis) as i32 + radius).min(obj.end(axis) as i32 + radius - at)
            };
            way(0).min(way(2)).max(0)
        };
        self.objects.iter().map(ways).max().unwrap_or(0)
    }

    /// Whether a move on one floor went into an object, and which of x and z it may keep.
    ///
    /// The original only compares how far away the faces are, and a face the player is a unit past
    /// lies behind them. A move almost along a wall then counts as shorter than the way back to the
    /// face, and the player drifts through the wall. The original turns by 10 degrees and hardly
    /// gets there; with free headings, or the short moves of smooth movement, any wall leaks
    /// (ScummVM's does too). One unit deep is what a move beside a wall may leave behind.
    pub fn keep_out(&self, player: &CellPlayer, from: [i16; 3]) -> Option<[bool; 2]> {
        let to = player.position;
        if player.flying || to[1] != from[1] || to == from {
            return None;
        }
        let depth = |x: i16, z: i16| self.depth([x, to[1].wrapping_sub(self.feet_below_eyes(player)), z]);
        let most = depth(from[0], from[2]).max(1);
        if depth(to[0], to[2]) <= most {
            return None;
        }
        let far = |axis: usize| (to[axis] as i32 - from[axis] as i32).abs();
        let mut one = [([true, false], [to[0], from[2]]), ([false, true], [from[0], to[2]])];
        if far(2) > far(0) {
            one.reverse();
        }
        let kept = one.iter().find(|(_, at)| depth(at[0], at[1]) <= most);
        Some(kept.map_or([false; 2], |(keeps, _)| *keeps))
    }
}

/// A world coordinate in the original's units, for an area of this scale (movement.cpp:812-815).
pub fn to_units(coord: f32, scale: i32) -> i16 {
    let unit = 2.0 * scale as f32;
    (coord * unit + 0.5).floor() as i32 as i16
}

/// A world coordinate in cells (movement.cpp:807-809).
pub fn to_cells(coord: f32, scale: i32) -> i32 {
    (coord * scale as f32 / 32.0 + 0.5).floor() as i32
}

/// The world position of `position` (movement.cpp:868-872, `positionFromCells`).
pub fn to_world(position: [i16; 3], scale: i32) -> [f32; 3] {
    position.map(|unit| unit as f32 / (2.0 * scale as f32))
}

/// The original's heading: cosine and sine in 64ths (movement.cpp:887-889). Forward is
/// `(cos, sin)` on x and z; a step to the left is `yaw + 90` (movement.cpp:529).
pub fn heading(yaw_degrees: f32) -> [i32; 2] {
    let angle = yaw_degrees * 0.017_453_292;
    [angle.cos(), angle.sin()].map(|f| (64.0 * f + 0.5).floor() as i32)
}

/// How far a step goes on x and z, rounded down before the sign (movement.cpp:890-894).
pub fn step_offset(heading: [i32; 2], step: i32, sign: i32) -> [i32; 2] {
    heading.map(|factor| sign * (factor * step).div_euclid(64))
}

/// What the callers keep of the player between actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellPlayer {
    /// The eyes, in units of the current area.
    pub position: [i16; 3],
    /// 0 crawling, 1 standing.
    pub height_number: i32,
    /// Of the current area.
    pub scale: i32,
    pub flying: bool,
}

/// What dropping onto the floor did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellDrop {
    pub cells: u8,
    /// More than the player may fall: it hurts (movement.cpp:984-989, castle.cpp:855-871).
    pub too_far: bool,
}

/// What a frame of smooth movement did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlideMove {
    /// Where the chosen move ended, at the feet.
    pub end: [i16; 3],
    /// Which goal was taken: 0 the whole move, 1 along x, 2 along z.
    pub chosen: usize,
    /// Object met by the whole move, also when the player then slides.
    pub collided: u16,
    /// Whether a face stopped the whole move.
    pub blocked: bool,
}

/// Where an entrance puts the eyes (`traverseEntrance`, movement.cpp:145-232): the middle of its
/// cell on x and z, the eyes in the top cell of the body on y. An entrance byte of 255 (a
/// negative origin in ScummVM, 8bitBinaryLoader.cpp:499-512) keeps that axis of `last_world`, the
/// world position of the last action, whose units had the scale of the area it was in.
pub fn enter_area(
    entrance: [u8; 3],
    last_world: [f32; 3],
    height_number: i32,
    scale: i32,
    flying: bool,
) -> CellPlayer {
    let mut position = [0; 3];
    for axis in 0..3 {
        position[axis] = if entrance[axis] == 255 {
            to_units(last_world[axis], scale)
        } else {
            let above = if axis == 1 && !flying { 64 * scale * (height_number + 1) - 32 } else { 32 };
            (entrance[axis] as i32 * 64 + above) as i16
        };
    }
    CellPlayer { position, height_number, scale, flying }
}

/// The callers in `movement.cpp`. `objects` must hold the current list (see [`cell_objects`]).
impl CellMovement {
    /// The limits of `prepareCellMovement` (movement.cpp:853-858).
    pub fn prepare(&mut self, player: &CellPlayer) {
        self.flying = player.flying;
        self.body = if player.flying { 0 } else { (player.height_number + 1) * player.scale };
        self.max_climb = player.scale;
        self.max_fall = 2 * player.scale;
        self.start_action();
    }

    /// How far below the eyes a move starts (movement.cpp:1001-1003).
    pub fn feet_below_eyes(&self, player: &CellPlayer) -> i16 {
        if player.flying { 0 } else { ((self.body - 1) * 64 + 32) as i16 }
    }

    /// A step along the heading, from the feet (movement.cpp:874-907). `sign` is -1 backwards,
    /// which is never faster than walking.
    pub fn step_on_cells(
        &mut self,
        player: &mut CellPlayer,
        yaw_degrees: f32,
        sign: i32,
        steps: &[i32; 3],
        step_index: usize,
    ) {
        self.prepare(player);
        let step_index = if sign < 0 && step_index == 2 { 1 } else { step_index };
        let step = steps[step_index] * player.scale;
        let offset = step_offset(heading(yaw_degrees), step, sign);

        let feet = self.feet_below_eyes(player);
        player.position[1] = player.position[1].wrapping_sub(feet);
        let mut target = player.position;
        target[0] = (target[0] as i32 + offset[0]) as i16;
        target[2] = (target[2] as i32 + offset[1]) as i16;
        self.move_to(&mut player.position, target);
        player.position[1] = player.position[1].wrapping_add(feet);
    }

    /// Stands up, or flies up by `step` (movement.cpp:910-941). True when the player rose.
    pub fn rise_on_cells(&mut self, player: &mut CellPlayer, step: i32) -> bool {
        self.prepare(player);
        let mut target = player.position;
        if player.flying {
            target[1] = (target[1] as i32 + step * player.scale) as i16;
            return self.move_to(&mut player.position, target);
        }
        if player.height_number >= MAX_HEIGHT_NUMBER {
            return false;
        }
        // Standing up moves like flying, straight up
        let height = player.position[1];
        target[1] = (target[1] as i32 + player.scale * 64) as i16;
        self.flying = true;
        self.move_to(&mut player.position, target);
        self.flying = false;
        let raised = player.position[1] == target[1];
        if raised {
            player.height_number += 1;
        } else {
            player.position[1] = height;
        }
        raised
    }

    /// Crouches, or flies down by `step` (movement.cpp:944-958). Crouching lowers the eyes by
    /// 32 world units (`changePlayerHeight`, movement.cpp:362-374).
    pub fn lower_on_cells(&mut self, player: &mut CellPlayer, step: i32) {
        self.prepare(player);
        if player.flying {
            let mut target = player.position;
            target[1] = (target[1] as i32 - step * player.scale) as i16;
            self.move_to(&mut player.position, target);
        } else if player.height_number > 0 {
            player.height_number -= 1;
            player.position[1] = (player.position[1] as i32 - 64 * player.scale) as i16;
        }
    }

    /// The feet drop onto what is below, to the middle of a cell (movement.cpp:962-997). Runs
    /// after entering an area (castle.cpp:656-658) and after an object is hidden or destroyed.
    pub fn drop_on_cells(&mut self, player: &mut CellPlayer) -> CellDrop {
        if player.flying {
            return CellDrop { cells: 0, too_far: false };
        }
        self.prepare(player);
        let legs = ((self.body - 1) * 64) as i16;
        let mut position = player.position;
        position[1] = position[1].wrapping_sub(legs);
        let feet = position[1];
        let target = [position[0], 0, position[2]];
        self.flying = true;
        self.move_to(&mut position, target);
        self.flying = false;
        let cells = cell_of(feet.wrapping_sub(position[1]));
        // Without a fall the player stays, even if the move pushed them away from a face
        if cells != 0 {
            self.fall_cells = cells;
            position[1] = ((position[1] & !0x3F) | 0x20).wrapping_add(legs);
            player.position = position;
        }
        CellDrop { cells, too_far: cells as i32 > self.max_fall }
    }

    /// `tryCellMove` (movement.cpp:1206-1213): a move from the feet towards `goal` (x and z),
    /// which leaves the player where they are. Returns where the feet end.
    pub fn try_cell_move(&mut self, player: &CellPlayer, goal: [i16; 2]) -> [i16; 3] {
        let mut end = player.position;
        end[1] = end[1].wrapping_sub(self.feet_below_eyes(player));
        let target = [goal[0], end[1], goal[1]];
        self.start_action();
        self.move_to(&mut end, target);
        end
    }

    /// The slide of `updatePlayerMovementOnCells` (movement.cpp:1145-1171): the whole move, or
    /// else the axis with the most progress along `direction` (a unit vector on x and z).
    /// Leaves the recorded fall, climb and collision of the chosen move; `player` is not moved.
    pub fn slide_on_cells(
        &mut self,
        player: &CellPlayer,
        goal: [i16; 2],
        direction: [f32; 2],
    ) -> SlideMove {
        self.prepare(player);
        let start = player.position;
        let goals = [goal, [goal[0], start[2]], [start[0], goal[1]]];
        let progress = |end: [i16; 3]| {
            (end[0] as i32 - start[0] as i32) as f32 * direction[0]
                + (end[2] as i32 - start[2] as i32) as f32 * direction[1]
        };
        let mut end = self.try_cell_move(player, goals[0]);
        let (collided, blocked) = (self.collided, self.blocked);
        let mut chosen = 0;
        if blocked && !self.climbed && !self.fell && !self.fell_too_far {
            let mut best = progress(end);
            for i in 1..3 {
                end = self.try_cell_move(player, goals[i]);
                if progress(end) > best + 0.5 {
                    best = progress(end);
                    chosen = i;
                }
            }
            // The chosen move again, as the one that falls, climbs and collides
            end = self.try_cell_move(player, goals[chosen]);
        }
        SlideMove { end, chosen, collided, blocked }
    }

    /// A frame of smooth movement over `distance` world units (movement.cpp:1140-1181).
    /// `world` is the eyes' position, which keeps what is finer than the original's units;
    /// `player.position` follows it. `direction` need not be a unit vector; `None` when it is
    /// too short to be a move (movement.cpp:1140).
    pub fn smooth_on_cells(
        &mut self,
        player: &mut CellPlayer,
        world: &mut [f32; 3],
        direction: [f32; 2],
        distance: f32,
    ) -> Option<SlideMove> {
        let length = (direction[0] * direction[0] + direction[1] * direction[1]).sqrt();
        if length <= 0.5 {
            return None;
        }
        let direction = direction.map(|d| d / length);
        let scale = player.scale;
        player.position = world.map(|coord| to_units(coord, scale));
        let goal = [world[0] + direction[0] * distance, world[2] + direction[1] * distance];
        let slide = self.slide_on_cells(player, goal.map(|coord| to_units(coord, scale)), direction);

        let goals = [goal, [goal[0], world[2]], [world[0], goal[1]]];
        for (i, axis) in [(0, 0), (1, 2)] {
            let goal = goals[slide.chosen][i];
            world[axis] = if slide.end[axis] == to_units(goal, scale) {
                goal
            } else {
                slide.end[axis] as f32 / (2.0 * scale as f32)
            };
        }
        let feet = self.feet_below_eyes(player);
        if slide.end[1] != player.position[1].wrapping_sub(feet) {
            world[1] = (slide.end[1] as i32 + feet as i32) as f32 / (2.0 * scale as f32);
        }
        player.position = world.map(|coord| to_units(coord, scale));
        Some(slide)
    }
}
