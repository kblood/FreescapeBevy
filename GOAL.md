# GOAL — current milestone and next steps

> **This file is the session handover.** Read it first, update it last.
> One milestone per working session.

## Current milestone: 2 — FCL parse done, VM execution next

**Status: FCL parser + golden verified vs JS reference (2026-12-24), 25/25 tests green**

### Done
- [x] Milestone 0: repo + data reader (commits `114bf16`)
- [x] Object-level parse + golden: 2125 objects / 104 areas, 0 mismatches (`11200b2`)
- [x] Milestone 1 engine: Bevy 0.20.1 renderer, EGA palette, ScummVM
      gfx.cpp geometry, FPS rig (`7bd4269`)
- [x] `--smoke` headless mode: 104 areas, 2533 objects, 15136 triangles,
      1585 colliders, 0 failures + AABB collision with wall sliding (`1c4c9b9`)
- [x] **FCL parse (milestone 2a)**: `fcl.rs` (ScummVM 8bitDetokeniser
      semantics), `global_fcl.rs` (GBCT table), golden vs JS reference:
      6 blocks / 44 instructions, 0 mismatches (`fdf0602`)
- [x] Scheduled wake-up task: daily 04:15

### KEY FINDING (do not re-derive)
Castle Master DOS entrances carry NO inline FCL (all type-0 objects are
objSize 9). Navigation = id-254 connection blobs (entranceId→targetArea
pairs). The game's FCL = GLOBAL condition table: GBCT u16 LE at 0x48 →
[numConds][len, FCL bytes]+ (6 blocks, 44 instructions in CMEDF). ScummVM
runs these every collision/shot/10s-timer (executeLocalGlobalConditions).

### Next steps (milestone 2b — FCL VM)
1. Game-state model: bits, variables (score v61, energy v62, shield v63),
   object visibility/destroyed flags, current area.
2. VM execution of global conditions: COLLIDED/TIMEOUT/SHOT/ACTIVATED
   triggers; GOTO (area transition), VIS/INVIS/TOGVIS/DESTROY object
   state, SETBIT/CLEARBIT/TOGGLEBIT, PRINT (message id), SOUND.
3. Entrance classification: parse the id-254 connection blobs into the
   navigation graph (JS: parser.js connectionMap; export_new areas have
   `connections`).
4. Wire the VM into freescape-engine: shooting a door runs its FCL.

### Known quirks to preserve (do NOT "fix")
- XOR seed increments on every byte incl. the two untouched ones
- Group offsets use `v > 127 ? v - 255 : v` (128 → -127, not two's complement)
- Export file order ≠ DB offset order; match areas by `area_id`
- Golden `origin`/`size` are f64 (scale division can be fractional)
- FCL flag byte = condition (top 2 bits) + opcode (low 6 bits) — ONE byte
- Bevy 0.20 API: `Camera { clear_color }` separate from `Camera3d::default()`;
  `AccumulatedMouseMotion` resource; `CursorOptions.grab_mode`;
  `DirectionalLight.shadow_maps_enabled`; `emissive: LinearRgba`

## Session log (newest first)

- **2026-12-24** — Milestone 2a: FCL parser (ScummVM semantics) + GBCT
  global-condition table + golden vs JS reference (6 blocks, 44 instrs,
  0 mismatches). KEY FINDING: CM entrances have no inline FCL; game FCL
  is global. Also: --smoke mode + AABB collision (1c4c9b9). 25/25 tests.
- **2026-12-24** — Milestone 1 engine: workspace root + freescape-engine
  (Bevy 0.20.1), palette/geom/main written, `cargo build` OK. Smoke-run af
  plain binary HÆNGER (window blocking) — tilføj `--smoke` headless mode.
  Basalt opdateret: 280k ctx (int8 KV), 32768 max output.
- **2026-12-24** — Object parse done: `objects.rs` (types 0–15, groups, colours,
  ordinates, raw FCL). Golden `tests/golden_objects.json` (2125 objects, 104
  areas) — 0 mismatches. 13/13 tests green. Scheduled daily wake-up created.
  Next: milestone 1 Bevy renderer (workspace root + freescape-engine crate).
- **2026-12-24** — Milestone 0 COMPLETE: parser written (dos_db.rs, lang.rs),
  8/8 tests green incl. golden (104 areas + names vs Python prober).
  Two subagent fixes: golden test paths + `name_index` key. XOR semantics
  confirmed: seed increments every byte incl. the two untouched ones, so byte
  i>1 XORs with seed_start+i.
- **2026-12-24** — Milestone 0 started: skeleton + AGENTS.md + GOAL.md written.
  Next: Rust parser + goldens.