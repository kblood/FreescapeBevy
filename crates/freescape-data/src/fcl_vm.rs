//! FCL virtual machine — executes parsed FCL instructions against game state.
//!
//! Mirrors the JS reference (`vr-fcl.js` executeFCL/executeFCLStream) and
//! ScummVM instruction.cpp semantics:
//!
//! - Triggers: each instruction runs only when its condition matches the
//!   dispatch (COLLIDED on movement, SHOT on firing, TIMEOUT every ~10 s).
//!   ACTIVATED blocks are never dispatched by the engine-wide passes.
//! - Conditional control flow: VARNOTEQ(11)/BITNOTEQ(14)/INVISQ(30)/VISQ(31)/
//!   RINVIS(32)/RVIS(33)/IFGTEQ(46)/IFLTEQ(47) open skip regions; ELSE(44)/
//!   ENDIF(45) resolve them. Signed int8 comparison for 46/47.
//! - Effects: VIS/INVIS/TOGVIS/DESTROY flip object flags (local or remote
//!   area), GOTO switches the current area, SETBIT/CLEARBIT/TOGGLEBIT write
//!   bits 1..=32, ADDVAR/SUBVAR write vars (score v61, energy v62, shield
//!   v29 in Castle Master — clamped for energy/shield, not for score).
//! - No early-out after GOTO: the stream tail runs against the NEW area.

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
    /// Is the object list of `area` known (for RINVIS/RVIS "missing = false")?
    fn has_area(&self, area: u8) -> bool;
}

/// Engine-wide game state the VM mutates.
#[derive(Debug, Clone)]
pub struct FclState {
    pub bits: [u8; MAX_BITS],
    pub vars: Vec<i32>,
    pub score: i32,
    pub energy: i32,
    pub shield: i32,
    pub max_energy: i32,
    pub max_shield: i32,
    /// Messages printed by PRINT (message id → text resolved by the engine).
    pub printed: Vec<u8>,
    /// Area transitions requested by GOTO (area, entrance), in order.
    pub gotos: Vec<(u8, u8)>,
    /// Multi-hop GOTO chain (launch cinematic) detected at execution time.
    pub cinematic: Option<CinematicGoto>,
}

/// A multi-hop GOTO chain — the launch-cinematic pattern from vr-fcl.js:
/// several GOTOs separated ONLY by REDRAWs. The engine paces the hops
/// (~150 ms each) and runs the trailing instructions after the last hop.
#[derive(Debug, Clone)]
pub struct CinematicGoto {
    /// (area, entrance) per hop, in order.
    pub steps: Vec<(u8, u8)>,
    /// Index into the instruction slice where the trailing part starts
    /// (after the final GOTO; the engine drops interleaved REDRAWs).
    pub trailing_from: usize,
}

impl Default for FclState {
    fn default() -> Self {
        // CastleEngine::initGameState (castle.cpp:400-421): shield var 29 = 16,
        // energy var 62 = 1, var[8] = 128 (the "-1" sign bit), shield max 24.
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
            max_energy: 100,
            max_shield: 24,
            printed: Vec::new(),
            gotos: Vec::new(),
            cinematic: None,
        }
    }
}

/// What happened during one stream execution (for the engine + tests).
#[derive(Debug, Default)]
pub struct FclEffects {
    /// True if at least one instruction executed (ScummVM's return value).
    pub executed: bool,
    /// Objects whose visibility/destroyed state changed: (area, id).
    pub mutated: Vec<(u8, u8)>,
    /// Sound requests: (sound id, sync). Opcode 15 SOUND (async), 28
    /// SYNCSND. The engine maps ids to synthesised effects — the original
    /// samples live in a separate data file we don't have (the JS port
    /// synthesises too, vr-sound.js SOUND_TABLE).
    pub sounds: Vec<(u8, bool)>,
    /// Animation requests: target object ids (group id OR a child id of the
    /// group). Opcode 37 STARTANIM — ScummVM instruction.cpp:783 resolves the
    /// id to its group and calls start() (active = true, step NOT reset).
    /// LOOP (41) / AGAIN (42) are tokenised by the parser but implemented by
    /// neither ScummVM nor the JS port — inert, correctly so.
    pub anims: Vec<u8>,
    /// SPFX colour-remap requests: (src, dst) EGA indices. Opcode 25 —
    /// ScummVM executeSPFX (instruction.cpp:380-447, DOS branch): a
    /// persistent, stateful remap on the current area, applied by the
    /// engine via `apply_spfx`.
    pub spfx: Vec<(u8, u8)>,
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

/// Signed int8 comparison helper (ScummVM casts both sides to int8).
fn s8(v: i32) -> i8 {
    (v & 0xFF) as i8
}

/// Execute one instruction stream against `view` + `state`.
///
/// `trigger` selects which condition-tagged instructions run: an instruction
/// runs only when `instr.condition` matches the trigger's condition set.
/// Castle Master dispatches COLLIDED (movement), SHOT (firing) and TIMEOUT
/// (~10 s) — ACTIVATED is never dispatched engine-wide.
pub fn execute_stream(
    instructions: &[FclInstruction],
    trigger: Condition,
    view: &mut dyn AreaView,
    state: &mut FclState,
) -> FclEffects {
    let mut fx = FclEffects::default();
    if instructions.is_empty() {
        return fx; // instruction.cpp:157-161 — empty stream executes nothing
    }

    // Skip-region stack: (depth at which the region opened, skip flag).
    let mut depth: usize = 0;
    let mut skip = false;
    let mut skip_depth: usize = 0;

    for (ip, instr) in instructions.iter().enumerate() {
        // Trigger filter: only instructions tagged with the dispatched
        // condition run. (ScummVM checkConditional.)
        if instr.condition != trigger {
            continue;
        }

        match instr.opcode {
            // ── Conditional control flow ──────────────────────────────
            11 => {
                // VARNOTEQ: skip region if var != value
                depth += 1;
                if !skip {
                    let v = var_get(state, instr.source as usize);
                    if v != instr.destination as i32 {
                        skip = true;
                        skip_depth = depth - 1;
                    }
                }
            }
            14 => {
                // BITNOTEQ: skip region if bit != value
                depth += 1;
                if !skip {
                    let bit = bit_index(instr.source);
                    let b = state.bits.get(bit).copied().unwrap_or(0);
                    if b as i32 != instr.destination as i32 {
                        skip = true;
                        skip_depth = depth - 1;
                    }
                }
            }
            30 => {
                // INVISQ: skip if object invisible
                depth += 1;
                if !skip {
                    if let Some(o) = view.object(view.current_area(), instr.source as u8) {
                        if o.invisible {
                            skip = true;
                            skip_depth = depth - 1;
                        }
                    }
                    // missing object: no skip (instruction.cpp:456-459)
                }
            }
            31 => {
                // VISQ: skip if object visible
                depth += 1;
                if !skip {
                    if let Some(o) = view.object(view.current_area(), instr.source as u8) {
                        if !o.invisible {
                            skip = true;
                            skip_depth = depth - 1;
                        }
                    }
                }
            }
            32 => {
                // RINVIS: remote area — skip if object invisible there
                depth += 1;
                if !skip {
                    let area = instr.source as u8;
                    let id = instr.destination as u8;
                    if view.has_area(area) {
                        if let Some(o) = view.object(area, id) {
                            if o.invisible {
                                skip = true;
                                skip_depth = depth - 1;
                            }
                        }
                    }
                }
            }
            33 => {
                // RVIS: remote area — skip if object visible there
                depth += 1;
                if !skip {
                    let area = instr.source as u8;
                    let id = instr.destination as u8;
                    if view.has_area(area) {
                        match view.object(area, id) {
                            Some(o) => {
                                if !o.invisible {
                                    skip = true;
                                    skip_depth = depth - 1;
                                }
                            }
                            // missing remote object → visible → skip
                            None => {
                                skip = true;
                                skip_depth = depth - 1;
                            }
                        }
                    }
                }
            }
            46 | 47 => {
                // IFGTEQ / IFLTEQ — signed int8 comparison
                depth += 1;
                if !skip {
                    let v = s8(var_get(state, instr.source as usize));
                    let cmp = instr.destination as i8;
                    let ok = if instr.opcode == 46 { v >= cmp } else { v <= cmp };
                    if !ok {
                        skip = true;
                        skip_depth = depth - 1;
                    }
                }
            }
            44 => {
                // ELSE: flip skip at the current region depth
                if !skip {
                    fx.executed = true;
                }
                if depth == skip_depth + 1 {
                    skip = !skip;
                } else if !skip {
                    skip = true;
                    skip_depth = depth.saturating_sub(1);
                }
            }
            45 => {
                // ENDIF: close region
                if !skip {
                    fx.executed = true;
                }
                if skip && depth == skip_depth + 1 {
                    skip = false;
                }
                depth = depth.saturating_sub(1);
            }
            18 if !skip => {
                // GOTO: single hop records the transition (engine switches
                // area, tail keeps running). A run of GOTOs separated ONLY
                // by REDRAWs is a launch cinematic (vr-fcl.js GOTO case):
                // the cinematic owns the rest of the stream.
                fx.executed = true;
                let mut steps = vec![(instr.source as u8, instr.destination as u8)];
                let mut j = ip + 1;
                let mut last_goto = ip;
                while j < instructions.len() {
                    let t = &instructions[j];
                    if t.opcode == 26 {
                        j += 1; // REDRAW
                        continue;
                    }
                    if t.opcode == 18 {
                        steps.push((t.source as u8, t.destination as u8));
                        last_goto = j;
                        j += 1;
                        continue;
                    }
                    break;
                }
                if steps.len() > 1 {
                    state.cinematic = Some(CinematicGoto {
                        steps,
                        trailing_from: last_goto + 1,
                    });
                    break; // the cinematic owns the stream
                }
                execute_effect(instr, view, state, &mut fx);
            }
            _ => {
                if skip {
                    continue;
                }
                fx.executed = true;
                execute_effect(instr, view, state, &mut fx);
            }
        }
    }

    fx
}

/// Bit index from a 1-based bit number (ScummVM bits 1..=32).
fn bit_index(n: u16) -> usize {
    (n as usize).min(MAX_BITS - 1)
}

/// Execute one non-control-flow instruction's effect.
fn execute_effect(
    instr: &FclInstruction,
    view: &mut dyn AreaView,
    state: &mut FclState,
    fx: &mut FclEffects,
) {
    match instr.opcode {
        // ── Object visibility ─────────────────────────────────────────
        4 | 7 => set_vis(instr, view, fx, false), // VIS
        5 | 8 => set_vis(instr, view, fx, true),  // INVIS
        3 | 6 => toggle_vis(instr, view, fx),     // TOGVIS
        16 | 17 => {
            // DESTROY: destroyed + invisible are independent bits, but the
            // JS port's render/collision predicates test both, so set both
            // (destroyed implies not drawn; invisible keeps queries simple).
            let area = target_area(instr, view);
            let id = target_id(instr);
            if let Some(mut o) = view.object(area, id) {
                o.destroyed = true;
                o.invisible = true;
                view.set_object(area, id, o);
                fx.mutated.push((area, id));
            }
        }
        // ── Area transition ───────────────────────────────────────────
        18 => {
            // GOTO: record the transition. The engine switches the current
            // area; the stream tail keeps executing (no early-out).
            state.gotos.push((instr.source as u8, instr.destination as u8));
        }
        // ── Bits ──────────────────────────────────────────────────────
        12 => {
            // SETBIT
            let b = bit_index(instr.source);
            if (1..=32).contains(&instr.source) {
                state.bits[b] = 1;
            }
        }
        13 => {
            // CLEARBIT
            let b = bit_index(instr.source);
            if (1..=32).contains(&instr.source) {
                state.bits[b] = 0;
            }
        }
        29 => {
            // TOGGLEBIT
            let b = bit_index(instr.source);
            if (1..=32).contains(&instr.source) {
                state.bits[b] ^= 1;
        }
        }
        // ── Variables ─────────────────────────────────────────────────
        1 => {
            // ADDVAR score (3-byte value); ScummVM does NOT clamp score
            state.score += instr.destination as i32;
            state.vars[VAR_SCORE] = state.score;
        }
        2 => {
            // ADDVAR energy; clamped [0, max]
            state.energy = (state.energy + instr.destination as i32).clamp(0, state.max_energy);
            state.vars[VAR_ENERGY] = state.energy;
        }
        19 => {
            // ADDVAR shield; clamped [0, max]
            state.shield = (state.shield + instr.destination as i32).clamp(0, state.max_shield);
            state.vars[VAR_SHIELD] = state.shield;
        }
        9 => {
            // ADDVAR by index (clamped for energy/shield slots)
            let idx = instr.source as usize;
            let v = var_get(state, idx) + 1;
            let v = if idx == VAR_ENERGY {
                v.clamp(0, state.max_energy)
            } else if idx == VAR_SHIELD {
                v.clamp(0, state.max_shield)
            } else {
                v
            };
            var_set(state, idx, v);
            sync_mirrors(state);
        }
        20 => {
            // SETVAR: vars[idx] = value. The score/energy/shield mirrors are
            // re-clamped by sync_mirrors (JS vr-fcl.js SETVAR case does the
            // same; 43 SETVAR instructions in the CM data).
            let idx = instr.source as usize;
            var_set(state, idx, instr.destination as i32);
            sync_mirrors(state);
        }
        10 => {
            // SUBVAR by index (never clamped — instruction.cpp:546-554)
            let idx = instr.source as usize;
            let v = var_get(state, idx) - 1;
            var_set(state, idx, v);
            sync_mirrors(state);
        }
        // ── Messages / sound / misc (engine-side effects) ────────────
        34 => {
            // PRINT: message id (source). Riddle ids >= 129 are handled by
            // the engine (msgIdx - 129).
            state.printed.push(instr.source as u8);
        }
        15 | 28 => {
            // SOUND / SYNCSND: record the request for the engine (id =
            // source, sync = opcode 28). No state mutation here.
            fx.sounds.push((instr.source as u8, instr.opcode == 28));
        }
        37 => {
            // STARTANIM: record the target id for the engine (group or child
            // id — the engine resolves it to the group, ScummVM-style).
            fx.anims.push(instr.source as u8);
        }
        25 => {
            // SPFX: persistent area colour remap — record (src, dst)
            // nibbles for the engine (apply_spfx).
            fx.spfx.push((instr.source as u8, instr.destination as u8));
        }
        // 26 REDRAW, 27 DELAY, 35 SCREEN,
        // 36 SETFLAGS, 41 LOOP, 42 AGAIN, 48 EXECUTE:
        // engine-side or animation-system concerns; recorded as executed
        // but no state mutation here (milestone 2b scope: state + GOTO).
        _ => {}
    }
}

fn sync_mirrors(state: &mut FclState) {
    state.score = state.vars[VAR_SCORE];
    state.energy = state.vars[VAR_ENERGY].clamp(0, state.max_energy);
    state.shield = state.vars[VAR_SHIELD].clamp(0, state.max_shield);
}

/// Target area for an instruction: remote (args[0]) or current.
fn target_area(instr: &FclInstruction, view: &dyn AreaView) -> u8 {
    match instr_additional_area(instr) {
        Some(a) if view.has_area(a) => a,
        _ => view.current_area(),
    }
}

/// Target object id: for 2-arg forms args[1], else args[0].
fn target_id(instr: &FclInstruction) -> u8 {
    if instr_additional_area(instr).is_some() {
        instr.destination as u8
    } else {
        instr.source as u8
    }
}

/// Remote-area form: opcodes 6/7/8 (2-arg TOGVIS/VIS/INVIS) carry the area
/// in source; 1-arg forms (3/4/5) are local.
fn instr_additional_area(instr: &FclInstruction) -> Option<u8> {
    match instr.opcode {
        6 | 7 | 8 => Some(instr.source as u8),
        _ => None,
    }
}

fn set_vis(instr: &FclInstruction, view: &mut dyn AreaView, fx: &mut FclEffects, invisible: bool) {
    let area = target_area(instr, view);
    let id = target_id(instr);
    if let Some(mut o) = view.object(area, id) {
        o.invisible = invisible;
        view.set_object(area, id, o);
        fx.mutated.push((area, id));
    }
}

fn toggle_vis(instr: &FclInstruction, view: &mut dyn AreaView, fx: &mut FclEffects) {
    let area = target_area(instr, view);
    let id = target_id(instr);
    if let Some(mut o) = view.object(area, id) {
        o.invisible = !o.invisible;
        view.set_object(area, id, o);
        fx.mutated.push((area, id));
    }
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
        // +100, 250 is -6.
        let mut view = TestView::new();
        let mut st = FclState::default();
        st.energy = 5;
        let ins = parse_fcl(&[0x02, 100]); // +100 → 105 → clamp to max (100)
        execute_stream(&ins, Condition::Collided, &mut view, &mut st);
        assert_eq!(st.energy, 100);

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
}
