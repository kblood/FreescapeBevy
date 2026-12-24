# GOAL — current milestone and next steps

> **This file is the session handover.** Read it first, update it last.
> One milestone per working session.

## Current milestone: 1 — object parse done, Bevy renderer next

**Status: object-level parse COMPLETE (2026-12-24), 13/13 tests green**

### Done
- [x] Repo skeleton + AGENTS.md + GOAL.md
- [x] `freescape-data`: rolling-XOR decrypt, DOS DB parse (104 areas), EGA map,
      language strings, name resolution — golden verified
- [x] **Object-level parse** (`objects.rs`): 9-byte headers, types 0–15,
      group children/offsets, packed colours, ordinates, raw FCL bytes —
      **golden: 2125 objects across 104 areas, 0 mismatches** (type, origin,
      size vs `export_new`)
- [x] Scheduled wake-up task: daily 04:15, continues GOAL.md autonomously

### Next steps (milestone 1 — Bevy renderer)
1. Root `Cargo.toml` workspace + `crates/freescape-engine` Bevy 0.20.1 crate
   (match other GameDev projects' pin: `bevy = "=0.20.1"`)
2. `freescape-data`: add `parse_all_areas()` convenience + entrance/exit
   classification hooks (raw FCL kept; classification lands with milestone 2)
3. Engine: load area 1 (WILDERNESS), build meshes from cubes/rectangles/
   pyramids/polygons (type→geometry table in ScummVM `area.cpp`), EGA palette
   via `map_ega_color`, flat shading
4. First-person rig: WASD + mouse, collision via AABBs (see castle-ir notes:
   `solidBox` vs `rawExtent` distinction matters)
5. Run on desktop, screenshot WILDERNESS, compare against `area_1.obj` render

### Known quirks to preserve (do NOT "fix")
- XOR seed increments on every byte incl. the two untouched ones
- Group offsets use `v > 127 ? v - 255 : v` (128 → -127, not two's complement)
- Export file order ≠ DB offset order; match areas by `area_id`
- Golden `origin`/`size` are f64 (scale division can be fractional)

## Session log (newest first)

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