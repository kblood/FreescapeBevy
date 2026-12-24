# GOAL — current milestone and next steps

> **This file is the session handover.** Read it first, update it last.
> One milestone per working session.

## Current milestone: 1 — Bevy renderer built, visual check pending

**Status: engine bygger (2026-12-24), 13/13 tests green**

### Done
- [x] Repo skeleton + AGENTS.md + GOAL.md
- [x] `freescape-data`: rolling-XOR decrypt, DOS DB parse (104 areas), EGA map,
      language strings, name resolution — golden verified
- [x] **Object-level parse** (`objects.rs`): 9-byte headers, types 0–15,
      group children/offsets, packed colours, ordinates, raw FCL bytes —
      **golden: 2125 objects across 104 areas, 0 mismatches** (type, origin,
      size vs `export_new`)
- [x] Scheduled wake-up task: daily 04:15, continues GOAL.md autonomously
- [x] **Milestone 1 engine compiled**: root workspace + `freescape-engine`
      (Bevy 0.20.1): `palette.rs` (EGA 16), `geom.rs` (cube/rectangle/
      pyramid/polygon → triangles, ScummVM gfx.cpp face-colour mapping),
      `main.rs` (area load, colour-grouped meshes, FPS rig, WASD+mouse,
      sky from area flags). `cargo build` OK.

### Next steps (milestone 1 — rest)
1. Smoke-test the binary WITHOUT opening a blocking window in CI:
   add a `--smoke` mode (like OpenCityBevy) that builds the scene headless
   and exits; NEVER run the plain binary from an agent shell (it hangs).
2. Verify WILDERNESS visually: user runs `cargo run -p freescape-engine`, 
   compares against `C:\Modding\CastleMaster\export_new\area_1.obj`.
3. Collision: AABB walk (solidBox vs rawExtent distinction from castle-ir).
4. Then milestone 2: FCL VM.

### Known quirks to preserve (do NOT "fix")
- XOR seed increments on every byte incl. the two untouched ones
- Group offsets use `v > 127 ? v - 255 : v` (128 → -127, not two's complement)
- Export file order ≠ DB offset order; match areas by `area_id`
- Golden `origin`/`size` are f64 (scale division can be fractional)
- Bevy 0.20 API: `Camera { clear_color }` separate from `Camera3d::default()`;
  `AccumulatedMouseMotion` resource (not EventReader); `CursorOptions.grab_mode`;
  `DirectionalLight.shadow_maps_enabled`; `emissive: LinearRgba`

## Session log (newest first)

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