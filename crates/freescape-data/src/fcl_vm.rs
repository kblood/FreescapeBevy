//! FCL virtual machine: executes parsed FCL instructions against game state,
//! following ScummVM's `language/execution_freescape.cpp` for Castle Master 1
//! DOS (and the Castle overrides in `games/castle/castle.cpp`). Line numbers
//! in the comments below refer to `execution_freescape.cpp` unless another
//! file is named.
//!
//! - A stream is a list of blocks: consecutive instructions with the same
//!   trigger. A block runs when its trigger is among the dispatched ones. All
//!   blocks of one trigger share one skip state; triggers never share it.
//! - A failed test does not end the stream in Castle Master; it skips to the
//!   matching ELSE/ENDIF, or to the end of that trigger's code.
//! - GOTO switches the area at once. The rest of the stream addresses objects
//!   in the NEW area, and the last GOTO decides where the player ends up.
//! - EXECUTE runs another object's code and ends the block it stands in.

use crate::fcl::{Condition, FclInstruction};

/// Castle Master variable slots (state.js CASTLE_VAR_*).
pub const VAR_SCORE: usize = 61;
pub const VAR_ENERGY: usize = 62;
pub const VAR_SHIELD: usize = 29;

/// Max bits (ScummVM: bits 1..=32; index 0 unused).
pub const MAX_BITS: usize = 33;
/// Initial variable-table size. The table GROWS on demand (ScummVM stores
/// vars in an unbounded `HashMap<uint16, int32>`); the CM data uses indices
/// up to 242, well past the old fixed 64 — a `% MAX_VARS` wrap silently
/// corrupted them. Reads beyond the table return 0 (HashMap-missing semantics).
pub const INITIAL_VARS: usize = 512;

/// Variable read with HashMap-missing semantics (out of range = 0).
pub fn var_get(state: &FclState, idx: usize) -> i32 {
    state.vars.get(idx).copied().unwrap_or(0)
}

/// Variable write; grows the table on demand like the ScummVM HashMap.
pub fn var_set(state: &mut FclState, idx: usize, v: i32) {
    if idx >= state.vars.len() {
        state.vars.resize(idx + 1, 0);
    }
    state.vars[idx] = v;
}

/// Keys the player can carry (castle.cpp:2256).
pub const MAX_KEYS: usize = 10;
/// Set to a key number by a script to hand the key over (castle.cpp:2255).
const VAR_NEW_KEY: usize = 32;
/// Number of keys collected (castle.cpp:2257).
const VAR_KEY_COUNT: usize = 31;
/// Nested EXECUTE limit. ScummVM has none; the CMEDF scripts nest two deep.
const MAX_CALL_DEPTH: usize = 16;

/// Which object an instruction targets: local area or a remote area id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Local,
    Remote(u8),
}

/// One object's runtime state (mirrors JS obj.invisible / obj.destroyed).
#[derive(Debug, Clone, Copy, Default)]
pub struct ObjState {
    pub invisible: bool,
    pub destroyed: bool,
}

/// The area view the VM reads/writes through. The engine implements this
/// over its parsed areas; tests use a simple map.
pub trait AreaView {
    /// Current area id.
    fn current_area(&self) -> u8;
    /// Object state in an area (None = object not present).
    fn object(&self, area: u8, id: u8) -> Option<ObjState>;
    /// Set object state in an area.
    fn set_object(&mut self, area: u8, id: u8, state: ObjState);
    /// Destroy an object that is there, as Castle's DESTROY does (castle.cpp:1640).
    fn destroy_object(&mut self, area: u8, id: u8) {
        self.set_object(area, id, ObjState { invisible: true, destroyed: true });
    }
    /// Is the object list of `area` known (for RINVIS/RVIS "missing = false")?
    fn has_area(&self, area: u8) -> bool;

    /// Copy object `id` of the global area 255 into `area`, as
    /// `Area::addObjectFromArea` does (area.cpp:890). Return true when
    /// `object(area, id)` finds it afterwards. Called when VIS or TOGVIS names
    /// an object the current area lacks. Only the named object is copied: a
    /// member of a global group arrives without its group.
    fn import_global(&mut self, _area: u8, _id: u8) -> bool {
        false
    }

    /// Code of the object (not entrance) `id` in `area`; `Some(empty)` when
    /// the object exists but has no code. Needed for EXECUTE.
    fn object_code(&self, _area: u8, _id: u8) -> Option<Vec<FclInstruction>> {
        None
    }

    /// Code of the entrance `id` in area 255, the last resort of EXECUTE.
    fn global_entrance_code(&self, _id: u8) -> Option<Vec<FclInstruction>> {
        None
    }

    /// Perform a GOTO now, like `CastleEngine::gotoArea` (castle.cpp:634):
    /// change what `current_area` returns, place the player, score a first
    /// visit and, for `entrance > 0`, run the new area's and the global
    /// COLLIDED conditions. Those can be run by calling `execute_stream` on
    /// `self` and merging the result into `fx` with `FclEffects::merge`.
    ///
    /// Return true when the switch was made. With the default (false) the VM
    /// only records the GOTO in `state.gotos`, or a chain of them in
    /// `state.cinematic`, and addresses the new area for the rest of the
    /// stream; the caller moves the player afterwards.
    fn enter_area(
        &mut self,
        _area: u8,
        _entrance: u8,
        _state: &mut FclState,
        _fx: &mut FclEffects,
    ) -> bool {
        false
    }
}

/// Engine-wide game state the VM mutates.
#[derive(Debug, Clone)]
pub struct FclState {
    pub bits: [u8; MAX_BITS],
    pub vars: Vec<i32>,
    /// `score`, `energy` and `shield` mirror `vars` 61, 62 and 29 (the last two
    /// clamped to 0..=max). A caller may write either side: a changed mirror is
    /// copied to its variable before the next stream runs, otherwise the
    /// variable decides.
    pub score: i32,
    pub energy: i32,
    pub shield: i32,
    pub max_energy: i32,
    pub max_shield: i32,
    /// Messages printed by PRINT (message id → text resolved by the engine).
    pub printed: Vec<u8>,
    /// Area transitions requested by GOTO (area, entrance), in order. The
    /// player ends up where the LAST one leads.
    pub gotos: Vec<(u8, u8)>,
    /// Multi-hop GOTO chain (launch cinematic) detected at execution time.
    pub cinematic: Option<CinematicGoto>,
    /// Keys the VM handed over at a REDRAW, in order (castle.cpp:1692).
    pub keys_collected: Vec<u8>,
    /// Mirror values after the last sync: [score, energy, shield]. Tells which
    /// side of a mirror the caller changed.
    pub synced: [i32; 3],
}

/// GOTOs of one trigger separated only by REDRAW, SCREEN and DELAY, which change
/// no game state. Produced only for views without `AreaView::enter_area`: the
/// caller paces the hops and then runs the trailing instructions.
#[derive(Debug, Clone)]
pub struct CinematicGoto {
    /// (area, entrance) per hop, in order.
    pub steps: Vec<(u8, u8)>,
    /// Index into the instruction slice of the first instruction after the
    /// final GOTO. The tail belongs to the final area.
    pub trailing_from: usize,
}

impl Default for FclState {
    fn default() -> Self {
        // castle.cpp:824-826: shield 16, energy 1, var 8 = 128. Maxima:
        // shield 24 (castle.cpp:97), energy 63 (freescape.cpp:327).
        let mut vars = vec![0; INITIAL_VARS];
        vars[8] = 128;
        vars[29] = 16;
        vars[62] = 1;
        Self {
            bits: [0; MAX_BITS],
            vars,
            score: 0,
            energy: 1,
            shield: 16,
            max_energy: 63,
            max_shield: 24,
            printed: Vec::new(),
            gotos: Vec::new(),
            cinematic: None,
            keys_collected: Vec::new(),
            synced: [0, 1, 16],
        }
    }
}

/// One presentation effect of a stream, tagged with the area it applies to
/// where a GOTO earlier in the stream makes that matter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FclEvent {
    /// Clears the pending temporary messages (castle.cpp:700).
    Goto { area: u8, entrance: u8 },
    Print(u8),
    /// EXECUTE clears the pending temporary messages (line 65).
    ClearMessages,
    /// The "no effect" message of a called object that did nothing (line 74).
    NoEffect,
    Sound { id: u8, sync: bool },
    StartAnim { area: u8, id: u8 },
    Spfx { area: u8, src: u8, dst: u8 },
    Redraw,
    /// Units of 1/50 second.
    Delay(u8),
    /// A key was handed over at a REDRAW.
    Key(u8),
}

/// What happened during one stream execution (for the engine + tests).
#[derive(Debug, Default)]
pub struct FclEffects {
    /// ScummVM's return value (line 188): true if the LAST block that ran
    /// executed anything besides tests.
    pub executed: bool,
    /// Objects whose visibility/destroyed state changed: (area, id).
    pub mutated: Vec<(u8, u8)>,
    /// Sound requests: (sound id, sync). Opcode 15 SOUND (async), 28
    /// SYNCSND. The engine maps ids to synthesised effects — the original
    /// samples live in a separate data file we don't have (the JS port
    /// synthesises too, vr-sound.js SOUND_TABLE).
    pub sounds: Vec<(u8, bool)>,
    /// Animation requests: target object ids (group id OR a child id of the
    /// group). Opcode 37 STARTANIM (line 888) resolves the id to its group
    /// and starts it unless it is destroyed; the step is not reset. The ids
    /// belong to the area in `FclEvent::StartAnim`.
    pub anims: Vec<u8>,
    /// SPFX colour-remap requests: (src, dst) EGA indices. Opcode 25 (line
    /// 500, DOS branch): a persistent remap on the current area, applied by
    /// the engine via `apply_spfx`.
    pub spfx: Vec<(u8, u8)>,
    /// All presentation effects in execution order.
    pub events: Vec<FclEvent>,
}

impl FclEffects {
    /// Append the effects of a stream that ran inside this one. `executed`
    /// keeps its value: a nested stream does not change the outer result.
    pub fn merge(&mut self, inner: FclEffects) {
        self.mutated.extend(inner.mutated);
        self.sounds.extend(inner.sounds);
        self.anims.extend(inner.anims);
        self.spfx.extend(inner.spfx);
        self.events.extend(inner.events);
    }
}

/// Apply one SPFX request to an area's persistent colour-remap table.
/// Mirrors the JS reference (`executeSpfx` in vr-fcl.js):
/// SPFX(0,1) points the area's usual background at its under-fire one;
/// SPFX(0,0) / SPFX(15,15) removes that entry; any other (src,dst) pair
/// is a generic persistent remap. Key colour 0 is never remapped on
/// lookup (see `spfx_lookup`).
pub fn apply_spfx(remaps: &mut Vec<(u8, u8)>, usual_bg: u8, under_fire_bg: u8, src: u8, dst: u8) {
    let (src, dst) = (src & 0x0F, dst & 0x0F);
    let set = |remaps: &mut Vec<(u8, u8)>, from: u8, to: u8| {
        remaps.retain(|&(f, _)| f != from);
        remaps.push((from, to));
    };
    if src == 0 && dst == 1 {
        set(remaps, usual_bg, under_fire_bg);
    } else if (src == 0 && dst == 0) || (src == 15 && dst == 15) {
        remaps.retain(|&(f, _)| f != usual_bg);
    } else {
        set(remaps, src, dst);
    }
}

/// Look up a remapped EGA index; key colour 0 is never remapped.
pub fn spfx_lookup(remaps: &[(u8, u8)], idx: u8) -> u8 {
    if idx == 0 {
        return 0;
    }
    remaps.iter().rev().find(|&&(f, _)| f == idx).map(|&(_, t)| t).unwrap_or(idx)
}

/// The set of triggers a dispatch satisfies (`checkConditional`, line 558).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Triggers {
    pub collided: bool,
    pub timeout: bool,
    pub shot: bool,
    pub activated: bool,
}

impl Triggers {
    /// A dispatch of a single trigger.
    pub fn only(condition: Condition) -> Self {
        Self {
            collided: condition == Condition::Collided,
            timeout: condition == Condition::Timeout,
            shot: condition == Condition::Shot,
            activated: condition == Condition::Activated,
        }
    }

    pub fn contains(self, condition: Condition) -> bool {
        match condition {
            Condition::Collided => self.collided,
            Condition::Timeout => self.timeout,
            Condition::Shot => self.shot,
            Condition::Activated => self.activated,
        }
    }
}

/// Execute one instruction stream for a single trigger.
pub fn execute_stream(
    instructions: &[FclInstruction],
    trigger: Condition,
    view: &mut dyn AreaView,
    state: &mut FclState,
) -> FclEffects {
    execute_code(instructions, Triggers::only(trigger), view, state)
}

/// Execute one instruction stream for a set of triggers (`executeCode`,
/// line 100).
pub fn execute_code(
    instructions: &[FclInstruction],
    triggers: Triggers,
    view: &mut dyn AreaView,
    state: &mut FclState,
) -> FclEffects {
    let area = view.current_area();
    let mut vm = Vm { view, state, fx: FclEffects::default(), area, call_depth: 0, stopped: false };
    sync_vars(vm.state);
    let executed = vm.run_code(instructions, triggers);
    vm.fx.executed = executed;
    vm.fx
}

/// Per-trigger flow state (`FCLControlFlow`, instruction.h:51). The depths go
/// negative when a stream has more ENDIFs than tests.
#[derive(Default)]
struct Flow {
    skip: bool,
    skip_depth: i32,
    depth: i32,
}

struct Vm<'a> {
    view: &'a mut dyn AreaView,
    state: &'a mut FclState,
    fx: FclEffects,
    /// The area objects are looked up in; follows every GOTO.
    area: u8,
    call_depth: usize,
    /// A GOTO chain was handed to the caller, who runs the rest.
    stopped: bool,
}

impl Vm<'_> {
    /// Run every block whose trigger was dispatched. The result is that of
    /// the last such block (line 188).
    fn run_code(&mut self, code: &[FclInstruction], triggers: Triggers) -> bool {
        let mut flows: [Flow; 4] = Default::default();
        let mut executed = false;
        let mut start = 0;
        while start < code.len() && !self.stopped {
            let condition = code[start].condition;
            let end = code[start..]
                .iter()
                .position(|i| i.condition != condition)
                .map_or(code.len(), |n| start + n);
            if triggers.contains(condition) {
                executed = self.run_block(code, start, end, &mut flows[condition as usize]);
            }
            start = end;
        }
        executed
    }

    /// Run `code[start..end]` (lines 125-316).
    fn run_block(&mut self, code: &[FclInstruction], start: usize, end: usize, flow: &mut Flow) -> bool {
        let mut executed = false;
        let mut loop_head = start;
        let mut loop_iterations = 0;
        let mut ip = start;
        while ip < end && !self.stopped {
            let instr = &code[ip];
            let is_test = matches!(instr.opcode, 11 | 14 | 30..=33 | 46 | 47);
            // Lines 129-135: the depth counts skipped instructions too.
            if is_test {
                flow.depth += 1;
            } else if instr.opcode == 45 {
                flow.depth -= 1;
            }

            if flow.skip {
                // Lines 137-152: only the ELSE or ENDIF of the failed test
                // resumes; tests inside the region are not evaluated.
                match instr.opcode {
                    44 if flow.skip_depth == flow.depth - 1 => flow.skip = false,
                    45 if flow.skip_depth == flow.depth => flow.skip = false,
                    _ => {}
                }
                ip += 1;
                continue;
            }

            executed |= !is_test; // line 154
            match instr.opcode {
                11 | 14 | 30..=33 | 46 | 47 | 44 => {
                    // A failed test skips (lines 194-222, 292-313), and so
                    // does an ELSE reached from the branch that ran.
                    if instr.opcode == 44 || !self.test_passes(instr) {
                        flow.skip = true;
                        flow.skip_depth = flow.depth - 1;
                    }
                }
                45 => {}
                41 => {
                    loop_head = ip;
                    loop_iterations = instr.source;
                }
                42 => {
                    // The body runs `source` times (line 171). An AGAIN
                    // without a LOOP is an error in ScummVM, ignored here.
                    if loop_iterations > 1 {
                        ip = loop_head;
                    }
                    loop_iterations = loop_iterations.saturating_sub(1);
                }
                18 => self.goto(code, ip),
                48 => {
                    // Line 260: ends this block, not the later blocks.
                    self.call(instr.source as u8);
                    ip = end;
                }
                _ => self.effect(instr),
            }
            ip += 1;
        }
        executed
    }

    /// True when the code guarded by a test instruction runs.
    fn test_passes(&self, instr: &FclInstruction) -> bool {
        let var = || var_get(self.state, instr.source as usize);
        match instr.opcode {
            // VARNOTEQ, line 600: the full variable against an unsigned byte.
            11 => var() == (instr.destination & 0xFF),
            // BITNOTEQ, line 840.
            14 => {
                let bit = self.state.bits.get(instr.source as usize).copied().unwrap_or(0);
                bit as i32 == (instr.destination & 0xFF)
            }
            // INVISQ / VISQ, line 540: an object the area lacks counts as
            // invisible.
            30 | 31 => {
                let object = self.view.object(self.area, instr.source as u8);
                let invisible = object.map_or(true, |o| o.invisible);
                invisible != (instr.opcode == 30)
            }
            // RINVIS / RVIS, lines 544-555. An unknown area fails RVIS only.
            // A missing object is an assertion failure in ScummVM; here it
            // counts as visible, so a view that has not loaded the area keeps
            // the door in 71:2 (RINVIS 65,24) shut.
            32 | 33 => {
                if !self.view.has_area(instr.source as u8) {
                    return instr.opcode == 32;
                }
                let object = self.view.object(instr.source as u8, instr.destination as u8);
                let invisible = object.is_some_and(|o| o.invisible);
                invisible != (instr.opcode == 32)
            }
            // IFGTEQ / IFLTEQ, lines 575 and 587: both sides as int8.
            46 => var() as i8 >= instr.destination as i8,
            47 => var() as i8 <= instr.destination as i8,
            _ => true,
        }
    }

    /// GOTO, line 812.
    fn goto(&mut self, code: &[FclInstruction], ip: usize) {
        let (area, entrance) = (code[ip].source as u8, code[ip].destination as u8);
        self.state.gotos.push((area, entrance));
        self.fx.events.push(FclEvent::Goto { area, entrance });
        if self.view.enter_area(area, entrance, self.state, &mut self.fx) {
            self.area = self.view.current_area();
            sync_vars(self.state);
            return;
        }
        if self.call_depth == 0 {
            if let Some(chain) = goto_chain(code, ip) {
                self.state.gotos.pop();
                self.fx.events.pop();
                self.state.cinematic = Some(chain);
                self.stopped = true;
                return;
            }
        }
        if self.view.has_area(area) {
            self.area = area;
        }
    }

    /// EXECUTE, line 338: the object in the current area, else in area 255,
    /// else an entrance of area 255.
    fn call(&mut self, id: u8) {
        if self.call_depth >= MAX_CALL_DEPTH {
            return;
        }
        self.call_depth += 1;
        let object = self.view.object_code(self.area, id).or_else(|| self.view.object_code(255, id));
        if let Some(code) = object {
            // Line 356: dispatched as shot, collided and activated at once,
            // whatever triggered the caller. Timer code does not run.
            let triggers = Triggers { shot: true, collided: true, activated: true, timeout: false };
            if !code.is_empty() {
                self.fx.events.push(FclEvent::ClearMessages);
            }
            if !self.run_code(&code, triggers) {
                self.fx.events.push(FclEvent::NoEffect);
            }
        } else if let Some(code) = self.view.global_entrance_code(id) {
            let triggers = Triggers { shot: true, collided: true, activated: true, timeout: true };
            self.run_code(&code, triggers); // line 352
        }
        self.call_depth -= 1;
    }

    /// REDRAW also hands over a key set by the script (castle.cpp:1692).
    fn redraw(&mut self) {
        self.fx.events.push(FclEvent::Redraw);
        if let Some(key) = collect_key(self.state) {
            self.fx.events.push(FclEvent::Key(key));
        }
    }

    /// Area and object an object instruction names: (area, object) when the
    /// second operand is above 0, else an object of the current area (e.g.
    /// line 658).
    fn target(&self, instr: &FclInstruction) -> (u8, u8) {
        if instr.destination > 0 {
            (instr.source as u8, instr.destination as u8)
        } else {
            (self.area, instr.source as u8)
        }
    }

    fn set_object(&mut self, area: u8, id: u8, object: ObjState) {
        self.view.set_object(area, id, object);
        self.fx.mutated.push((area, id));
    }

    /// The object, copied from area 255 when the current area lacks it (lines
    /// 728-752 and 786-797). ScummVM copies into the current area only, so a
    /// remote target that is missing stays missing.
    fn object_or_import(&mut self, area: u8, id: u8) -> Option<(ObjState, bool)> {
        if let Some(object) = self.view.object(area, id) {
            return Some((object, false));
        }
        if area != self.area || !self.view.import_global(area, id) {
            return None;
        }
        self.view.object(area, id).map(|object| (object, true))
    }

    /// Everything that is not control flow.
    fn effect(&mut self, instr: &FclInstruction) {
        let source = instr.source as u8;
        match instr.opcode {
            // VIS, line 715. A destroyed object stays destroyed.
            4 | 7 => {
                let (area, id) = self.target(instr);
                if let Some((mut object, _)) = self.object_or_import(area, id) {
                    object.invisible = false;
                    self.set_object(area, id, object);
                }
            }
            // INVIS, line 678: nothing to do when the object is missing.
            5 | 8 => {
                let (area, id) = self.target(instr);
                if let Some(mut object) = self.view.object(area, id) {
                    object.invisible = true;
                    self.set_object(area, id, object);
                }
            }
            // TOGVIS, line 769: a copied object becomes visible.
            3 | 6 => {
                let (area, id) = self.target(instr);
                if let Some((mut object, imported)) = self.object_or_import(area, id) {
                    object.invisible = !imported && !object.invisible;
                    self.set_object(area, id, object);
                }
            }
            // DESTROY, castle.cpp:1640.
            16 | 17 => {
                let (area, id) = self.target(instr);
                if self.view.object(area, id).is_some() {
                    self.view.destroy_object(area, id);
                    self.fx.mutated.push((area, id));
                }
            }
            // SETBIT / CLEARBIT / TOGGLEBIT, lines 819-838: bits 1..=32.
            12 | 13 | 29 if (1..=32).contains(&instr.source) => {
                let bit = &mut self.state.bits[instr.source as usize];
                *bit = match instr.opcode {
                    12 => 1,
                    13 => 0,
                    _ => *bit ^ 1,
                };
            }
            // ADDVAR, line 607: energy and shield are clamped, nothing else.
            1 | 2 | 9 | 19 => {
                let index = instr.source as usize;
                let value = var_get(self.state, index).wrapping_add(instr.destination);
                let value = match index {
                    VAR_ENERGY => clamp_to(value, self.state.max_energy),
                    VAR_SHIELD => clamp_to(value, self.state.max_shield),
                    _ => value,
                };
                self.write_var(index, value);
            }
            // SUBVAR, line 634: never clamped.
            10 => {
                let index = instr.source as usize;
                let value = var_get(self.state, index).wrapping_sub(instr.destination);
                self.write_var(index, value);
            }
            // SETVAR, line 644: never clamped.
            20 => self.write_var(instr.source as usize, instr.destination),
            15 | 28 => {
                let sync = instr.opcode == 28;
                self.fx.sounds.push((source, sync));
                self.fx.events.push(FclEvent::Sound { id: source, sync });
            }
            // SPFX, line 466, ends with a redraw.
            25 => {
                let dst = instr.destination as u8;
                self.fx.spfx.push((source, dst));
                self.fx.events.push(FclEvent::Spfx { area: self.area, src: source, dst });
                self.redraw();
            }
            26 => self.redraw(),
            27 => self.fx.events.push(FclEvent::Delay(source)),
            34 => {
                self.state.printed.push(source);
                self.fx.events.push(FclEvent::Print(source));
            }
            37 => {
                self.fx.anims.push(source);
                self.fx.events.push(FclEvent::StartAnim { area: self.area, id: source });
            }
            // NOP, SCREEN and SETFLAGS do nothing (lines 161, 283-288).
            _ => {}
        }
    }

    fn write_var(&mut self, index: usize, value: i32) {
        var_set(self.state, index, value);
        refresh_mirrors(self.state);
    }
}

/// The GOTO chain that starts at `ip`, or None when a single GOTO does.
/// Instructions with another trigger do not run, so they neither join the
/// chain nor break it.
fn goto_chain(code: &[FclInstruction], ip: usize) -> Option<CinematicGoto> {
    let mut steps = Vec::new();
    let mut trailing_from = ip;
    for (i, instr) in code.iter().enumerate().skip(ip) {
        if instr.condition != code[ip].condition {
            continue;
        }
        match instr.opcode {
            18 => {
                steps.push((instr.source as u8, instr.destination as u8));
                trailing_from = i + 1;
            }
            26 | 27 | 35 => {}
            _ => break,
        }
    }
    (steps.len() > 1).then_some(CinematicGoto { steps, trailing_from })
}

/// Hand over the key a script put in variable 32, if any
/// (`CastleEngine::tryToCollectKey`, castle.cpp:2254). ScummVM calls this once
/// a frame and at every REDRAW; the VM does the latter.
pub fn collect_key(state: &mut FclState) -> Option<u8> {
    let key = var_get(state, VAR_NEW_KEY);
    if key <= 0 {
        return None;
    }
    var_set(state, VAR_NEW_KEY, 0);
    if state.keys_collected.len() >= MAX_KEYS {
        return None;
    }
    let count = var_get(state, VAR_KEY_COUNT);
    var_set(state, VAR_KEY_COUNT, count + 1);
    if let Some(bit) = state.bits.get_mut(key as usize) {
        *bit = 1;
    }
    state.keys_collected.push(key as u8);
    Some(key as u8)
}

fn clamp_to(value: i32, max: i32) -> i32 {
    value.min(max).max(0)
}

/// Copy mirrors the caller changed to their variables, then refresh them.
fn sync_vars(state: &mut FclState) {
    let mirrors = [(VAR_SCORE, state.score), (VAR_ENERGY, state.energy), (VAR_SHIELD, state.shield)];
    for (i, (index, value)) in mirrors.into_iter().enumerate() {
        if value != state.synced[i] {
            var_set(state, index, value);
        }
    }
    refresh_mirrors(state);
}

fn refresh_mirrors(state: &mut FclState) {
    state.score = var_get(state, VAR_SCORE);
    state.energy = clamp_to(var_get(state, VAR_ENERGY), state.max_energy);
    state.shield = clamp_to(var_get(state, VAR_SHIELD), state.max_shield);
    state.synced = [state.score, state.energy, state.shield];
}

#[cfg(test)]
mod fuzz_tests {
    use super::*;
    use crate::fcl::parse_fcl;

    /// Deterministic xorshift64* — no rand dependency, reproducible seeds.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            self.0 = x;
            x.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }
        fn byte(&mut self) -> u8 {
            (self.next() >> 33) as u8
        }
        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
    }

    struct FuzzView;
    impl AreaView for FuzzView {
        fn current_area(&self) -> u8 { 1 }
        fn object(&self, _: u8, _: u8) -> Option<ObjState> { None }
        fn set_object(&mut self, _: u8, _: u8, _: ObjState) {}
        fn has_area(&self, _: u8) -> bool { true }
    }

    /// Invariants that must hold for ANY input stream under ANY trigger:
    /// - no panic (the test failing IS the panic signal)
    /// - bits stay in {0, 1}
    /// - energy/shield stay clamped to [0, max]
    /// - score mirrors vars[61]
    #[test]
    fn test_fuzz_random_streams() {
        let mut rng = Rng(0x1234_5678_9ABC_DEF0);
        let triggers = [
            Condition::Collided,
            Condition::Shot,
            Condition::Timeout,
            Condition::Activated,
        ];
        for iter in 0..2000 {
            let len = rng.below(41) as usize; // 0..=40 bytes
            let bytes: Vec<u8> = (0..len).map(|_| rng.byte()).collect();
            let trigger = triggers[(iter % 4) as usize];
            let instrs = parse_fcl(&bytes);

            let mut state = FclState::default();
            // Randomise starting state to explore skip paths and clamps.
            // NOTE: energy/shield are seeded IN RANGE — the VM clamps on
            // WRITE (opcodes 9/10/19 → sync_mirrors), per ScummVM; an
            // out-of-range initial value is the caller's bug to prevent
            // (the engine always starts valid). Score has no invariant.
            for b in state.bits.iter_mut() {
                *b = (rng.below(2)) as u8;
            }
            state.energy = rng.below(state.max_energy as u64 + 1) as i32; // 0..=max
            state.shield = rng.below(state.max_shield as u64 + 1) as i32; // 0..=max
            state.score = rng.below(1000) as i32 - 500;
            // Mirror consistency: the VM syncs score↔vars[61] on WRITE
            // (opcodes 1/9/10); seed both sides equal so the invariant
            // "score == vars[61]" holds when no score opcode runs.
            state.vars[VAR_SCORE] = state.score;

            let mut view = FuzzView;
            let _fx = execute_stream(&instrs, trigger, &mut view, &mut state);

            // ── Invariants ────────────────────────────────────────────
            for (i, b) in state.bits.iter().enumerate() {
                assert!(*b <= 1, "iter {}: bit {} = {}", iter, i, b);
            }
            assert!(
                (0..=state.max_energy).contains(&state.energy),
                "iter {}: energy {} out of [0, {}]",
                iter, state.energy, state.max_energy
            );
            assert!(
                (0..=state.max_shield).contains(&state.shield),
                "iter {}: shield {} out of [0, {}]",
                iter, state.shield, state.max_shield
            );
            assert_eq!(state.score, state.vars[VAR_SCORE], "iter {}: score mirror", iter);
        }
    }

    /// Longer streams with structured-ish bytes (flag bytes from real
    /// conditions, opcodes 0..49) exercise skip regions harder.
    #[test]
    fn test_fuzz_structured_streams() {
        let mut rng = Rng(0xDEAD_BEEF_CAFE_1234);
        for iter in 0..1000 {
            let mut bytes = Vec::new();
            let n = 1 + rng.below(30);
            for _ in 0..n {
                // flag byte: random condition bits + opcode 0..=49
                let cond = rng.below(4) << 6;
                let op = rng.below(50);
                bytes.push((cond | op) as u8);
                // random argument bytes
                let args = rng.below(3);
                for _ in 0..args {
                    bytes.push(rng.byte());
                }
            }
            let instrs = parse_fcl(&bytes);
            let trigger = if iter % 2 == 0 { Condition::Collided } else { Condition::Shot };
            let mut state = FclState::default();
            let mut view = FuzzView;
            let _fx = execute_stream(&instrs, trigger, &mut view, &mut state);

            for (i, b) in state.bits.iter().enumerate() {
                assert!(*b <= 1, "iter {}: bit {} = {}", iter, i, b);
            }
            assert!((0..=state.max_energy).contains(&state.energy), "iter {} energy", iter);
            assert!((0..=state.max_shield).contains(&state.shield), "iter {} shield", iter);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fcl::parse_fcl;

    /// Simple test area view.
    struct TestView {
        current: u8,
        objects: std::collections::HashMap<(u8, u8), ObjState>,
        areas: Vec<u8>,
    }

    impl TestView {
        fn new() -> Self {
            Self {
                current: 1,
                objects: std::collections::HashMap::new(),
                areas: vec![1, 2, 255],
            }
        }
        fn add(&mut self, area: u8, id: u8, invisible: bool) {
            self.objects.insert((area, id), ObjState { invisible, destroyed: false });
        }
    }

    impl AreaView for TestView {
        fn current_area(&self) -> u8 { self.current }
        fn object(&self, area: u8, id: u8) -> Option<ObjState> {
            self.objects.get(&(area, id)).copied()
        }
        fn set_object(&mut self, area: u8, id: u8, state: ObjState) {
            self.objects.insert((area, id), state);
        }
        fn has_area(&self, area: u8) -> bool { self.areas.contains(&area) }
    }

    #[test]
    fn test_setvar_writes_and_mirrors() {
        // SETVAR v20=7 · SETVAR v61 (score)=500 · SETVAR v29 (shield)=99.
        let ins = parse_fcl(&[0x14, 20, 7, 0x14, 61, 200, 0x14, 29, 99]);
        assert_eq!(ins.len(), 3);
        let mut view = TestView::new();
        let mut state = FclState::default();
        execute_stream(&ins, Condition::Collided, &mut view, &mut state);
        assert_eq!(state.vars[20], 7);
        assert_eq!(state.score, 200, "score mirror synced from var 61");
        assert_eq!(state.shield, state.max_shield.min(99), "shield clamped");
        assert_eq!(state.vars[29], 99, "raw var keeps the written value");
    }

    #[test]
    fn test_vars_never_wrap_past_old_limit() {
        // CM data writes var indices up to 242 (u8 operands cap at 255); the
        // old `% 64` wrapped 197 -> 5 and corrupted live slots. FCL operands
        // are one byte, so indices stay <= 255 — inside INITIAL_VARS (512).
        let ins = parse_fcl(&[0x14, 250, 7]);
        let mut view = TestView::new();
        let mut state = FclState::default();
        execute_stream(&ins, Condition::Collided, &mut view, &mut state);
        assert_eq!(var_get(&state, 250), 7);
        assert_eq!(var_get(&state, 250 % 64), 0, "no wrap into low slots");
        // Unwritten high index reads as 0 (ScummVM HashMap-missing semantics).
        assert_eq!(var_get(&state, 5000), 0);
        // var_set still grows past the initial table for programmatic writes.
        var_set(&mut state, 600, 42);
        assert_eq!(var_get(&state, 600), 42);
    }

    #[test]
    fn test_cinematic_chain() {
        // collided GOTO(5→26) REDRAW GOTO(7→9) PRINT(3): two hops separated
        // ONLY by REDRAW — a launch cinematic. The tail (PRINT) is deferred
        // to after the last hop; no plain goto is recorded.
        let ins = parse_fcl(&[0x12, 5, 26, 0x1A, 0x12, 7, 9, 0x22, 3]);
        assert_eq!(ins.len(), 4); // GOTO, REDRAW, GOTO, PRINT
        let mut view = TestView::new();
        let mut state = FclState::default();
        let fx = execute_stream(&ins, Condition::Collided, &mut view, &mut state);
        assert!(fx.executed);
        assert!(state.gotos.is_empty(), "chain hops are not plain gotos");
        let cin = state.cinematic.expect("cinematic set");
        assert_eq!(cin.steps, vec![(5, 26), (7, 9)]);
        assert_eq!(cin.trailing_from, 3); // index after the second GOTO
    }

    #[test]
    fn test_single_goto_still_records() {
        // GOTO followed by a non-REDRAW instruction: plain transition.
        let ins = parse_fcl(&[0x12, 5, 26, 0x22, 3]);
        let mut view = TestView::new();
        let mut state = FclState::default();
        execute_stream(&ins, Condition::Collided, &mut view, &mut state);
        assert!(state.cinematic.is_none());
        assert_eq!(state.gotos, vec![(5, 26)]);
    }

    #[test]
    fn test_trigger_filter() {
        // SHOT-tagged SETBIT: flag = 0x80 | 12 = 0x8C
        let ins = parse_fcl(&[0x8C, 5]); // shot | SETBIT 5
        let mut view = TestView::new();
        let mut st = FclState::default();
        let fx = execute_stream(&ins, Condition::Collided, &mut view, &mut st);
        assert!(!fx.executed);
        assert_eq!(st.bits[5], 0);

        let fx = execute_stream(&ins, Condition::Shot, &mut view, &mut st);
        assert!(fx.executed);
        assert_eq!(st.bits[5], 1);
    }

    #[test]
    fn test_setbit_clearbit_togglebit() {
        let ins = parse_fcl(&[0x00, 12, 5, 0x00, 13, 5, 0x00, 29, 5]);
        let mut view = TestView::new();
        let mut st = FclState::default();
        execute_stream(&ins, Condition::Collided, &mut view, &mut st);
        // set → 1, clear → 0, toggle → 1
        assert_eq!(st.bits[5], 1);
    }

    #[test]
    fn test_varnoteq_skip() {
        // BITNOTEQ(3, 1) SETBIT(7) ENDIF — "skip if bit3 != 1".
        // Flag bytes COMBINE condition (top 2 bits) + opcode (low 6): 
        // 0x00|14 = 14 (BITNOTEQ), 0x00|12 = 12 (SETBIT), 0x00|45 = 45 (ENDIF).
        // bit3=0 → 0 != 1 → skip → no set.
        let bytes = vec![14, 3, 1, 12, 7, 45];
        let ins = parse_fcl(&bytes);
        let mut view = TestView::new();
        let mut st = FclState::default();
        execute_stream(&ins, Condition::Collided, &mut view, &mut st);
        assert_eq!(st.bits[7], 0, "region should have been skipped");

        // bit3=1 → condition false → region runs
        let mut st2 = FclState::default();
        st2.bits[3] = 1;
        execute_stream(&ins, Condition::Collided, &mut view, &mut st2);
        assert_eq!(st2.bits[7], 1, "region should have run");
    }

    #[test]
    fn test_goto_records_transition() {
        // shot | GOTO(26, 3)
        let ins = parse_fcl(&[0x92, 26, 3]);
        let mut view = TestView::new();
        let mut st = FclState::default();
        let fx = execute_stream(&ins, Condition::Shot, &mut view, &mut st);
        assert!(fx.executed);
        assert_eq!(st.gotos, vec![(26, 3)]);
    }

    #[test]
    fn test_invisq_guard() {
        // object 9 invisible → INVISQ(9) skips the SETBIT that follows
        let mut view = TestView::new();
        view.add(1, 9, true); // invisible
        let bytes = vec![30, 9, 12, 11, 45]; // INVISQ 9, SETBIT 11, ENDIF
        let ins = parse_fcl(&bytes);
        let mut st = FclState::default();
        execute_stream(&ins, Condition::Collided, &mut view, &mut st);
        assert_eq!(st.bits[11], 0, "invisible object → region skipped");

        // object visible → INVISQ condition false → runs
        view.add(1, 9, false);
        let mut st2 = FclState::default();
        execute_stream(&ins, Condition::Collided, &mut view, &mut st2);
        assert_eq!(st2.bits[11], 1, "visible object → region runs");
    }

    #[test]
    fn test_destroy_sets_flags() {
        // collided | DESTROY(16) obj 4
        let ins = parse_fcl(&[0x10, 4]);
        let mut view = TestView::new();
        view.add(1, 4, false);
        let mut st = FclState::default();
        let fx = execute_stream(&ins, Condition::Collided, &mut view, &mut st);
        assert!(fx.executed);
        let o = view.object(1, 4).unwrap();
        assert!(o.destroyed && o.invisible);
        assert!(fx.mutated.contains(&(1, 4)));
    }

    #[test]
    fn test_addvar_score_no_clamp() {
        // opcode 1: add 3-byte value to score. ScummVM/JS build the value as
        // b0 | b1<<8 | b2<<16 — 0xFFFFFF is POSITIVE 16777215 (no sign
        // extension); "no clamping" means the sum is kept as-is.
        let ins = parse_fcl(&[0x01, 0xFF, 0xFF, 0xFF]);
        let mut view = TestView::new();
        let mut st = FclState::default();
        st.score = 5;
        execute_stream(&ins, Condition::Collided, &mut view, &mut st);
        assert_eq!(st.score, 5 + 16777215);
        assert_eq!(st.vars[VAR_SCORE], st.score);
    }

    #[test]
    fn test_addvar_energy_clamped() {
        // opcode 2: energy clamped to [0, max]. Values are int8: 100 stays
        // +100, 250 is -6. The maximum is 63 (freescape.cpp:327).
        let mut view = TestView::new();
        let mut st = FclState::default();
        st.energy = 5;
        let ins = parse_fcl(&[0x02, 100]); // +100 → 105 → clamp to 63
        execute_stream(&ins, Condition::Collided, &mut view, &mut st);
        assert_eq!(st.energy, 63);

        st.energy = 5;
        let ins2 = parse_fcl(&[0x02, 250]); // -6 → clamp to 0
        execute_stream(&ins2, Condition::Collided, &mut view, &mut st);
        assert_eq!(st.energy, 0);
    }

    #[test]
    fn test_spfx_recorded() {
        // opcode 25: one byte packs src (high nibble) + dst (low nibble)
        let ins = parse_fcl(&[0x00, 25, 0x01]); // SPFX(0,1)
        let mut view = TestView::new();
        let mut st = FclState::default();
        let fx = execute_stream(&ins, Condition::Collided, &mut view, &mut st);
        assert_eq!(fx.spfx, vec![(0, 1)]);
    }

    #[test]
    fn test_apply_spfx_under_fire_toggle() {
        let mut remaps = Vec::new();
        apply_spfx(&mut remaps, 5, 9, 0, 1); // usual 5 -> under-fire 9
        assert_eq!(spfx_lookup(&remaps, 5), 9);
        apply_spfx(&mut remaps, 5, 9, 0, 0); // reverses
        assert_eq!(spfx_lookup(&remaps, 5), 5);
        apply_spfx(&mut remaps, 5, 9, 15, 15); // also reverses (no-op here)
        assert_eq!(spfx_lookup(&remaps, 5), 5);
    }

    #[test]
    fn test_apply_spfx_generic_and_key_guard() {
        let mut remaps = Vec::new();
        apply_spfx(&mut remaps, 5, 9, 3, 7);
        assert_eq!(spfx_lookup(&remaps, 3), 7);
        apply_spfx(&mut remaps, 5, 9, 3, 2); // overwrite, not duplicate
        assert_eq!(remaps.len(), 1);
        assert_eq!(spfx_lookup(&remaps, 3), 2);
        apply_spfx(&mut remaps, 5, 9, 0, 4); // generic remap of 0 stored...
        assert_eq!(spfx_lookup(&remaps, 0), 0); // ...but key colour never remapped
    }

    #[test]
    fn test_print_records_message() {
        // opcode 34: PRINT message 8
        let ins = parse_fcl(&[0x00, 34, 8]);
        let mut view = TestView::new();
        let mut st = FclState::default();
        execute_stream(&ins, Condition::Collided, &mut view, &mut st);
        assert_eq!(st.printed, vec![8]);
    }

    /// STARTANIM (opcode 37) records the target id in FclEffects.anims
    /// (ScummVM instruction.cpp:783 — the engine resolves id → group).
    #[test]
    fn test_startanim_recorded() {
        let instrs = vec![FclInstruction {
            condition: Condition::Collided,
            token: "STARTANIM",
            opcode: 37,
            source: 42,
            destination: 0,
            additional: 0,
        }];
        let mut view = TestView::new();
        let mut state = FclState::default();
        let fx = execute_stream(&instrs, Condition::Collided, &mut view, &mut state);
        assert_eq!(fx.anims, vec![42]);
        assert!(fx.executed);
    }

    /// A view that can do everything `AreaView` offers.
    struct FullView {
        base: TestView,
        code: std::collections::HashMap<(u8, u8), Vec<u8>>,
        entrance_code: std::collections::HashMap<u8, Vec<u8>>,
    }

    impl FullView {
        fn new() -> Self {
            Self { base: TestView::new(), code: Default::default(), entrance_code: Default::default() }
        }
    }

    impl AreaView for FullView {
        fn current_area(&self) -> u8 { self.base.current }
        fn object(&self, area: u8, id: u8) -> Option<ObjState> { self.base.object(area, id) }
        fn set_object(&mut self, area: u8, id: u8, state: ObjState) { self.base.set_object(area, id, state) }
        fn has_area(&self, area: u8) -> bool { self.base.has_area(area) }
        fn import_global(&mut self, area: u8, id: u8) -> bool {
            let Some(o) = self.base.object(255, id) else { return false };
            self.base.set_object(area, id, o);
            true
        }
        fn object_code(&self, area: u8, id: u8) -> Option<Vec<FclInstruction>> {
            self.base.object(area, id)?;
            Some(parse_fcl(self.code.get(&(area, id)).map_or(&[], |c| c.as_slice())))
        }
        fn global_entrance_code(&self, id: u8) -> Option<Vec<FclInstruction>> {
            self.entrance_code.get(&id).map(|c| parse_fcl(c))
        }
        fn enter_area(&mut self, area: u8, _: u8, state: &mut FclState, fx: &mut FclEffects) -> bool {
            self.base.current = area;
            state.vars[VAR_SCORE] += 17500;
            // The COLLIDED conditions of the new area run inside the GOTO.
            let conditions = parse_fcl(&[34, area]);
            let inner = execute_stream(&conditions, Condition::Collided, self, state);
            fx.merge(inner);
            true
        }
    }

    fn run(bytes: &[u8], trigger: Condition, view: &mut dyn AreaView, st: &mut FclState) -> FclEffects {
        execute_stream(&parse_fcl(bytes), trigger, view, st)
    }

    const C: Condition = Condition::Collided;

    /// Opcodes with the trigger in the top bits.
    const SHOT: u8 = 0x80;
    const TIMER: u8 = 0x40;
    const ACT: u8 = 0xC0;

    #[test]
    fn missing_object_counts_as_invisible() {
        for (op, runs) in [(30, 0), (31, 1)] {
            let mut st = FclState::default();
            run(&[op, 77, 12, 5], C, &mut TestView::new(), &mut st);
            assert_eq!(st.bits[5], runs, "opcode {op}");
        }
    }

    #[test]
    fn remote_visibility_tests() {
        // (opcode, area, object, code runs). Object 9 of area 2 is invisible,
        // 8 is visible, area 70 does not exist.
        for (op, area, id, runs) in
            [(32, 2, 9, 0), (32, 2, 8, 1), (33, 2, 9, 1), (33, 2, 8, 0), (32, 70, 1, 1), (33, 70, 1, 0)]
        {
            let mut view = TestView::new();
            view.add(2, 9, true);
            view.add(2, 8, false);
            let mut st = FclState::default();
            run(&[op, area, id, 12, 5], C, &mut view, &mut st);
            assert_eq!(st.bits[5], runs, "opcode {op} on {area}:{id}");
        }
    }

    #[test]
    fn vis_and_togvis_copy_a_global_object() {
        for (op, hidden) in [(4, true), (4, false), (3, true), (3, false)] {
            let mut view = FullView::new();
            view.base.add(255, 9, hidden);
            let fx = run(&[op, 9], C, &mut view, &mut FclState::default());
            assert!(!view.object(1, 9).expect("copied").invisible, "opcode {op}");
            assert_eq!(view.object(255, 9).unwrap().invisible, hidden, "the original is untouched");
            assert_eq!(fx.mutated, vec![(1, 9)]);
        }
        // INVIS and a remote VIS do not copy.
        for code in [&[5u8, 9][..], &[7, 2, 9]] {
            let mut view = FullView::new();
            view.base.add(255, 9, true);
            run(code, C, &mut view, &mut FclState::default());
            assert!(view.object(1, 9).is_none() && view.object(2, 9).is_none());
        }
    }

    #[test]
    fn togvis_flips_a_present_object_and_vis_keeps_destroyed() {
        let mut view = TestView::new();
        view.add(1, 9, false);
        run(&[3, 9], C, &mut view, &mut FclState::default());
        assert!(view.object(1, 9).unwrap().invisible);
        run(&[16, 9, 4, 9], C, &mut view, &mut FclState::default());
        let o = view.object(1, 9).unwrap();
        assert!(o.destroyed && !o.invisible);
    }

    #[test]
    fn two_operand_forms_name_a_remote_object() {
        let mut view = TestView::new();
        for area in [1, 2] {
            view.add(area, 2, false);
            view.add(area, 9, false);
        }
        run(&[17, 2, 9], C, &mut view, &mut FclState::default());
        assert!(view.object(2, 9).unwrap().destroyed);
        assert!(!view.object(1, 2).unwrap().destroyed);
        // An unknown area is not the current one.
        let fx = run(&[8, 70, 9], C, &mut view, &mut FclState::default());
        assert!(fx.mutated.is_empty());
    }

    #[test]
    fn goto_chain_ignores_other_triggers() {
        // COLLIDED GOTO, SHOT GOTO: two separate single hops.
        let code = [18, 2, 1, SHOT | 18, 2, 7];
        for (trigger, entrance) in [(C, 1), (Condition::Shot, 7)] {
            let mut st = FclState::default();
            run(&code, trigger, &mut TestView::new(), &mut st);
            assert!(st.cinematic.is_none());
            assert_eq!(st.gotos, vec![(2, entrance)]);
        }
    }

    #[test]
    fn goto_chain_spans_screen_and_delay() {
        let code = [18, 1, 4, 35, 0, 26, 27, 31, 18, 2, 7, 35, 0, 8, 2, 9];
        let mut st = FclState::default();
        run(&code, C, &mut TestView::new(), &mut st);
        let chain = st.cinematic.expect("chain");
        assert_eq!(chain.steps, vec![(1, 4), (2, 7)]);
        assert_eq!(chain.trailing_from, 5);
    }

    #[test]
    fn code_after_goto_addresses_the_new_area() {
        // GOTO 2; INVIS 9. Works without `enter_area` too.
        let mut plain = TestView::new();
        let mut full = FullView::new();
        for v in [&mut plain, &mut full.base] {
            v.add(1, 9, false);
            v.add(2, 9, false);
        }
        let views: [&mut dyn AreaView; 2] = [&mut plain, &mut full];
        for view in views {
            run(&[18, 2, 1, 5, 9], C, view, &mut FclState::default());
            assert!(!view.object(1, 9).unwrap().invisible);
            assert!(view.object(2, 9).unwrap().invisible);
        }
    }

    #[test]
    fn enter_area_runs_inside_the_stream() {
        // Two hops, then PRINT 9. Each hop runs its conditions before the
        // stream goes on, and what it does to the variables is kept.
        let mut view = FullView::new();
        let mut st = FclState::default();
        let fx = run(&[18, 2, 1, 26, 18, 1, 3, 34, 9], C, &mut view, &mut st);
        assert!(st.cinematic.is_none());
        assert_eq!(st.gotos, vec![(2, 1), (1, 3)]);
        assert_eq!(st.printed, vec![2, 1, 9]);
        assert_eq!((st.score, view.current_area()), (35000, 1));
        assert_eq!(
            fx.events,
            vec![
                FclEvent::Goto { area: 2, entrance: 1 },
                FclEvent::Print(2),
                FclEvent::Redraw,
                FclEvent::Goto { area: 1, entrance: 3 },
                FclEvent::Print(1),
                FclEvent::Print(9),
            ]
        );
    }

    #[test]
    fn execute_runs_the_target_as_shot_collided_and_activated() {
        let mut view = FullView::new();
        view.base.add(1, 9, false);
        view.code.insert((1, 9), vec![12, 1, SHOT | 12, 2, ACT | 12, 3, TIMER | 12, 4]);
        // Same trigger after EXECUTE: dropped in its block, run in a later one.
        let code = [48, 9, 12, 5, SHOT | 0, 12, 6];
        let mut st = FclState::default();
        run(&code, C, &mut view, &mut st);
        assert_eq!(st.bits[1..=6], [1, 1, 1, 0, 0, 1]);
    }

    #[test]
    fn execute_prefers_the_local_object_then_global_then_entrance() {
        let mut view = FullView::new();
        view.base.add(1, 9, false);
        view.base.add(255, 9, false);
        view.base.add(255, 8, false);
        view.code.insert((1, 9), vec![12, 1]);
        view.code.insert((255, 9), vec![12, 2]);
        view.code.insert((255, 8), vec![12, 3]);
        view.entrance_code.insert(8, vec![12, 4]);
        view.entrance_code.insert(7, vec![TIMER | 12, 5]);
        let mut st = FclState::default();
        for id in [9, 8, 7, 6] {
            run(&[48, id], C, &mut view, &mut st);
        }
        assert_eq!(st.bits[1..=5], [1, 0, 1, 0, 1]);
    }

    #[test]
    fn execute_reports_no_effect_and_survives_recursion() {
        let mut view = FullView::new();
        view.base.add(1, 9, false);
        view.base.add(1, 8, false);
        view.code.insert((1, 9), vec![48, 9]);
        view.code.insert((1, 8), vec![14, 3, 1, 12, 5]);
        let mut st = FclState::default();
        run(&[48, 9], C, &mut view, &mut st);
        let fx = run(&[48, 8], C, &mut view, &mut st);
        assert_eq!(fx.events, vec![FclEvent::ClearMessages, FclEvent::NoEffect]);
    }

    #[test]
    fn loop_repeats_its_body() {
        // SETBIT 1, LOOP 3 { v20 += 1 }, SETBIT 2; a second loop in the same block.
        let mut st = FclState::default();
        run(&[12, 1, 41, 3, 9, 20, 42, 12, 2, 41, 2, 9, 21, 42], C, &mut TestView::new(), &mut st);
        assert_eq!((st.vars[20], st.vars[21]), (3, 2));
        assert_eq!(st.bits[1..=2], [1, 1]);
    }

    #[test]
    fn nested_tests_resume_at_their_own_else() {
        // IF b1 { IF b2 { b10 } ELSE { b11 } } ELSE { b12 }; b13
        let code = [14, 1, 1, 14, 2, 1, 12, 10, 44, 12, 11, 45, 44, 12, 12, 45, 12, 13];
        for (b1, b2, expected) in
            [(1, 1, [1, 0, 0, 1]), (1, 0, [0, 1, 0, 1]), (0, 1, [0, 0, 1, 1]), (0, 0, [0, 0, 1, 1])]
        {
            let mut st = FclState::default();
            st.bits[1] = b1;
            st.bits[2] = b2;
            run(&code, C, &mut TestView::new(), &mut st);
            assert_eq!(st.bits[10..=13], expected, "b1={b1} b2={b2}");
        }
    }

    #[test]
    fn unclosed_test_skips_the_later_blocks_of_its_trigger_only() {
        // C: IF b1 (fails) b5 | S: b6 | C: b7 | C after S: ENDIF, b8
        let code = [14, 1, 1, 12, 5, SHOT | 12, 6, 12, 7, 45, 12, 8];
        let mut st = FclState::default();
        let both = Triggers { shot: true, collided: true, ..Default::default() };
        execute_code(&parse_fcl(&code), both, &mut TestView::new(), &mut st);
        assert_eq!(st.bits[5..=8], [0, 1, 0, 1]);
    }

    #[test]
    fn executed_is_the_result_of_the_last_block() {
        // C: SETBIT | S: - | C: failing test.
        let code = [12, 5, SHOT | 12, 6, 14, 1, 1, 12, 7];
        let fx = run(&code, C, &mut TestView::new(), &mut FclState::default());
        assert!(!fx.executed);
        let fx = run(&code[..5], C, &mut TestView::new(), &mut FclState::default());
        assert!(fx.executed);
    }

    #[test]
    fn varnoteq_compares_an_unsigned_byte() {
        let mut st = FclState::default();
        st.vars[20] = 200;
        run(&[11, 20, 200, 12, 5], C, &mut TestView::new(), &mut st);
        st.vars[20] = -56;
        run(&[11, 20, 200, 12, 6], C, &mut TestView::new(), &mut st);
        assert_eq!(st.bits[5..=6], [1, 0]);
    }

    #[test]
    fn ordered_tests_compare_int8() {
        // 128 is -128 as int8: the global condition on v8 relies on it.
        for (value, ge, le) in [(128, 0, 1), (0, 1, 1), (127, 1, 0)] {
            let mut st = FclState::default();
            st.vars[8] = value;
            run(&[46, 8, 0, 12, 5], C, &mut TestView::new(), &mut st);
            run(&[47, 8, 0, 12, 6], C, &mut TestView::new(), &mut st);
            assert_eq!(st.bits[5..=6], [ge, le], "v8={value}");
        }
    }

    #[test]
    fn variables_decide_and_mirrors_follow() {
        let mut view = TestView::new();
        let mut st = FclState::default();
        // SETVAR is not clamped; the next ADDVAR starts from the raw value.
        run(&[20, 29, 99, 19, 200], C, &mut view, &mut st); // 99 - 56 = 43
        assert_eq!((st.vars[29], st.shield), (24, 24));
        // SUBVAR may go below 0; the mirror does not.
        run(&[20, 29, 0, 10, 29], C, &mut view, &mut st);
        assert_eq!((st.vars[29], st.shield), (-1, 0));
        // A caller may change either side between streams.
        st.shield = 10;
        run(&[19, 255], C, &mut view, &mut st);
        assert_eq!((st.vars[29], st.shield), (9, 9));
        st.vars[29] = 5;
        run(&[19, 255], C, &mut view, &mut st);
        assert_eq!((st.vars[29], st.shield), (4, 4));
    }

    #[test]
    fn redraw_hands_over_the_key() {
        let mut st = FclState::default();
        run(&[20, 32, 3, 26, 20, 32, 4], C, &mut TestView::new(), &mut st);
        assert_eq!((st.bits[3], st.bits[4]), (1, 0));
        assert_eq!((st.vars[31], st.vars[32]), (1, 4), "key 4 waits for the frame");
        assert_eq!(st.keys_collected, vec![3]);
        // Ten keys at most; an eleventh is dropped.
        st.keys_collected = vec![1; MAX_KEYS];
        assert_eq!(collect_key(&mut st), None);
        assert_eq!((st.bits[4], st.vars[31], st.vars[32]), (0, 1, 0));
    }
}
