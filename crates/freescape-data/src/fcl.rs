//! FCL (Freescape Command Language) parser — Rust port of ScummVM's
//! `freescape/language/8bitDetokeniser.cpp` (8-bit DOS variant).
//!
//! FCL bytecode lives in the tail bytes of entrance/interactive objects
//! (`FObject::fcl_bytes`). Layout: a sequence of (conditional-flag byte,
//! opcode, args...) tuples. The top 2 bits of each conditional byte select
//! the trigger: 00 collided, 01 timeout, 10 shot, 11 activated. The low
//! 6 bits are the opcode.
//!
//! Golden contract: instruction streams must match the JS parser
//! (`C:\Modding\CastleMaster\web-release\castlemaster-vr\fcl_parser.js`)
//! run under node over all Castle Master areas.

/// Opcode → token name, per ScummVM's switch in detokenise8bitCondition.
/// Index = opcode (0..=48). None = unhandled (ScummVM errors; we record
/// Unknown so golden diffs show it instead of crashing).
pub const OPCODE_NAMES: [&str; 49] = [
    "NOP",        // 0
    "ADDVAR",     // 1  add 3-byte value to score
    "ADDVAR",     // 2  add 1-byte value to energy
    "TOGVIS",     // 3  (unary)
    "VIS",        // 4  (unary)
    "INVIS",      // 5  (unary)
    "TOGVIS",     // 6  (binary)
    "VIS",        // 7  (binary)
    "INVIS",      // 8  (binary)
    "ADDVAR",     // 9  add (1, vN)
    "SUBVAR",     // 10 subtract (1, vN)
    "VARNOTEQ",   // 11 if var != value then end
    "SETBIT",     // 12
    "CLEARBIT",   // 13
    "BITNOTEQ",   // 14 if bit != value then end
    "SOUND",      // 15
    "DESTROY",    // 16
    "DESTROY",    // 17
    "GOTO",       // 18
    "ADDVAR",     // 19 add (vN, 1) — shield variant in ScummVM case 19
    "SETVAR",     // 20
    "SWAPJET",    // 21
    "UNKNOWN22",  // 22 unused in CM
    "UNKNOWN23",  // 23 unused in CM
    "UNKNOWN24",  // 24 unused in CM
    "SPFX",       // 25 special effects (border/palette)
    "REDRAW",     // 26
    "DELAY",      // 27
    "SYNCSND",    // 28 sync sound
    "TOGGLEBIT",  // 29
    "INVISQ",     // 30 if object invisible then end
    "INVISQ",     // 31 if object visible then end
    "INVISQ",     // 32 remote-area invis check (object, area)
    "INVISQ",     // 33 remote-area vis check (object, area)
    "PRINT",      // 34 show message
    "SCREEN",     // 35
    "SETFLAGS",   // 36
    "STARTANIM",  // 37
    "UNKNOWN38",  // 38
    "UNKNOWN39",  // 39
    "UNKNOWN40",  // 40
    "LOOP",       // 41
    "AGAIN",      // 42
    "UNKNOWN43",  // 43
    "ELSE",       // 44
    "ENDIF",      // 45
    "IFGTEQ",     // 46 if var >= value
    "IFLTEQ",     // 47 if var <= value
    "EXECUTE",    // 48 execute area/entrance script
];

/// Arguments required per opcode (ScummVM argumentsRequiredByOpcode[49]).
const OPCODE_ARGS: [u8; 49] = [
    0, 3, 1, 1, 1, 1, 2, 2,
    2, 1, 1, 2, 1, 1, 2, 1,
    1, 2, 2, 1, 2, 0, 0, 0,
    1, 1, 0, 1, 1, 1, 1, 1,
    2, 2, 1, 1, 1, 1, 0, 0,
    0, 1, 0, 0, 0, 0, 2, 2,
    1,
];

/// Conditional trigger encoded in the top 2 bits of the flag byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    Collided,
    Timeout,
    Shot,
    Activated,
}

impl Condition {
    pub fn from_bits(b: u8) -> Condition {
        match b & 0xC0 {
            0x40 => Condition::Timeout,
            0x80 => Condition::Shot,
            0xC0 => Condition::Activated,
            _ => Condition::Collided,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Condition::Collided => "COLLIDED",
            Condition::Timeout => "TIMEOUT",
            Condition::Shot => "SHOT",
            Condition::Activated => "ACTIVATED",
        }
    }
}

/// One parsed FCL instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FclInstruction {
    /// Trigger this instruction runs under.
    pub condition: Condition,
    /// Token name (see OPCODE_NAMES).
    pub token: &'static str,
    /// Raw opcode byte.
    pub opcode: u8,
    /// Source argument (0 if none). For ADDVAR-by-index: the variable slot.
    pub source: u16,
    /// Destination argument. Signed: ADDVAR values are int8/int32 per
    /// ScummVM ((int8) casts on opcodes 2/19, int32 on opcode 1).
    pub destination: i32,
    /// Additional argument (remote-area id for opcodes 32/33, sync flag for 28).
    pub additional: u16,
}

/// Parse FCL bytecode into instructions. Empty input → empty vector
/// (ScummVM errors on empty; Castle Master has objects without FCL).
pub fn parse_fcl(bytes: &[u8]) -> Vec<FclInstruction> {
    let mut out = Vec::new();
    if bytes.is_empty() {
        return out;
    }
    let size = bytes.len();
    let mut bp = 0usize;
    let mut old_cond: Option<Condition> = None;

    while bp < size {
        let flag = bytes[bp];
        let cond = Condition::from_bits(flag);
        // Conditional runs restart whenever the trigger changes (ScummVM
        // emits ENDIF/IF around the switch); we just record the condition
        // per instruction — the VM (milestone 2b) groups runs.
        let _ = &mut old_cond;

        let opcode = flag & 0x3F;
        bp += 1;
        if opcode > 48 {
            break; // ScummVM errors here; stop instead (robustness)
        }
        let n_args = OPCODE_ARGS[opcode as usize] as usize;
        if bp + n_args > size {
            break; // truncated: stop (matches ScummVM's break)
        }

        let mut instr = FclInstruction {
            condition: cond,
            token: OPCODE_NAMES[opcode as usize],
            opcode,
            source: 0,
            destination: 0,
            additional: 0,
        };

        // Per-opcode special handling (ScummVM switch).
        match opcode {
            1 => {
                // add 3-byte value to score (v61); ScummVM: source=61, int32
                instr.source = 61;
                instr.destination = ((bytes[bp] as i32)
                    | ((bytes[bp + 1] as i32) << 8)
                    | ((bytes[bp + 2] as i32) << 16));
                bp += 3;
            }
            2 => {
                // energy v62; ScummVM: source=62, (int8) cast
                instr.source = 62;
                instr.destination = bytes[bp] as i8 as i32;
                bp += 1;
            }
            19 => {
                // shield: CM overrides k8bitVariableShield to 29
                // (castle.cpp:44; the 63 default is Driller's). (int8) cast.
                instr.source = 29;
                instr.destination = bytes[bp] as i8 as i32;
                bp += 1;
            }
            9 => {
                // ADDVAR (1, vN): ScummVM source=var, destination=1
                instr.source = bytes[bp] as u16;
                instr.destination = 1;
                bp += 1;
            }
            10 => {
                // SUBVAR (1, vN): ScummVM source=var, destination=1
                instr.source = bytes[bp] as u16;
                instr.destination = 1;
                bp += 1;
            }
            11 => {
                instr.source = bytes[bp] as u16;
                instr.destination = bytes[bp + 1] as i8 as i32;
                bp += 2;
            }
            14 => {
                instr.source = bytes[bp] as u16;
                instr.destination = bytes[bp + 1] as i8 as i32;
                bp += 2;
            }
            30 => {
                instr.source = bytes[bp] as u16;
                instr.additional = 1; // invisible
                bp += 1;
            }
            31 => {
                instr.source = bytes[bp] as u16;
                instr.additional = 0; // visible
                bp += 1;
            }
            32 => {
                instr.source = bytes[bp] as u16;
                instr.destination = bytes[bp + 1] as i32; // remote area
                instr.additional = 1;
                bp += 2;
            }
            33 => {
                instr.source = bytes[bp] as u16;
                instr.destination = bytes[bp + 1] as i32;
                instr.additional = 0;
                bp += 2;
            }
            21 | 26 | 42 | 44 | 45 => {
                // no arguments
            }
            25 => {
                // SPFX: 8-bit splits nibbles (DOS variant)
                instr.source = ((bytes[bp] >> 4) & 0x0F) as u16;
                instr.destination = (bytes[bp] & 0x0F) as i32;
                bp += 1;
            }
            28 => {
                // SYNC SND carries a sound-id argument (JS fcl_parser.js:
                // args [sound]); skipping the byte desynced every later
                // instruction of the stream (turn 87 gate decode).
                instr.source = bytes[bp] as u16;
                bp += 1;
                instr.additional = 1; // sync sound marker
            }
            _ => {
                // generic: fill source/destination from the arg bytes
                if n_args >= 1 {
                    instr.source = bytes[bp] as u16;
                }
                if n_args >= 2 {
                    instr.destination = bytes[bp + 1] as i32;
                }
                bp += n_args;
            }
        }

        out.push(instr);
    }

    out
}

/// Raw FCL dump for golden comparison: one entry per instruction as
/// (condition bits, opcode, raw argument bytes). Mirrors the loop in
/// `fcl_parser.js` `parseFCLCondition` exactly: flag byte carries cond
/// (top 2 bits) + opcode (low 6 bits); args = OPCODE_ARGS[opcode] bytes;
/// truncated tail stops the parse (ScummVM behaviour).
pub fn parse_fcl_raw(bytes: &[u8]) -> Vec<(u8, u8, Vec<u8>)> {
    let mut out = Vec::new();
    let size = bytes.len();
    let mut bp = 0usize;
    while bp < size {
        let flag = bytes[bp];
        let cond = flag & 0xC0;
        let opcode = flag & 0x3F;
        bp += 1;
        if opcode > 48 {
            break;
        }
        let n = OPCODE_ARGS[opcode as usize] as usize;
        if bp + n > size {
            break;
        }
        out.push((cond, opcode, bytes[bp..bp + n].to_vec()));
        bp += n;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_raw_dump() {
        // shot|GOTO with args 5, 26
        let raw = parse_fcl_raw(&[0x92, 5, 26]);
        assert_eq!(raw.len(), 1);
        assert_eq!(raw[0], (0x80, 18, vec![5, 26]));
    }

    #[test]
    fn test_empty() {
        assert!(parse_fcl(&[]).is_empty());
    }

    #[test]
    fn test_nop() {
        // byte = flag(0x00 collided) | opcode(0 NOP) — SAME byte, per ScummVM
        let ins = parse_fcl(&[0x00]);
        assert_eq!(ins.len(), 1);
        assert_eq!(ins[0].token, "NOP");
        assert_eq!(ins[0].condition, Condition::Collided);
    }

    #[test]
    fn test_conditions() {
        assert_eq!(Condition::from_bits(0x00), Condition::Collided);
        assert_eq!(Condition::from_bits(0x40), Condition::Timeout);
        assert_eq!(Condition::from_bits(0x80), Condition::Shot);
        assert_eq!(Condition::from_bits(0xC0), Condition::Activated);
    }

    #[test]
    fn test_shot_goto() {
        // shot (0x80) | GOTO (18) = 0x92, then 2 args: area id, entrance id
        let ins = parse_fcl(&[0x92, 5, 26]);
        assert_eq!(ins.len(), 1);
        assert_eq!(ins[0].token, "GOTO");
        assert_eq!(ins[0].condition, Condition::Shot);
        assert_eq!(ins[0].source, 5);
        assert_eq!(ins[0].destination, 26);
    }

    #[test]
    fn test_addvar_score() {
        // collided (0x00) | ADDVAR score (1) = 0x01, 3-byte arg = 100
        let ins = parse_fcl(&[0x01, 100, 0, 0]);
        assert_eq!(ins.len(), 1);
        assert_eq!(ins[0].token, "ADDVAR");
        assert_eq!(ins[0].source, 61);
        assert_eq!(ins[0].destination, 100);
    }

    #[test]
    fn test_truncated() {
        // GOTO needs 2 args but only 1 present → stop, no instruction
        let ins = parse_fcl(&[0x12, 5]);
        assert!(ins.is_empty());
    }

    #[test]
    fn test_run_of_instructions() {
        // collided NOP (0x00), then shot GOTO (0x80|18=0x92) with args
        let ins = parse_fcl(&[0x00, 0x92, 1, 2]);
        assert_eq!(ins.len(), 2);
        assert_eq!(ins[0].token, "NOP");
        assert_eq!(ins[1].token, "GOTO");
        assert_eq!(ins[1].condition, Condition::Shot);
    }
}