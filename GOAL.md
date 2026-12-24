# GOAL — current milestone and next steps

> **This file is the session handover.** Read it first, update it last.
> One milestone per working session.

## Current milestone: 0 — workspace + data reader

**Status: in progress (started 2026-12-24)**

### Done
- [x] Repo skeleton: `crates/freescape-data`, `crates/freescape-engine`, `docs/`, `tests/`
- [x] AGENTS.md with the full plan, rules, and the asset map
- [x] `freescape-data`: rolling-XOR decrypt (`CMEDF`, `CML*`), area index at 0xC8,
      area headers (flags, objectCount, areaId, cPtr, scale, colors, nameIndex,
      extraColors), EGA colour map at 0x0A, language strings at 0x11
- [x] Golden test: 104 areas + names vs `C:\Modding\CastleMaster\export_new\*.json`
      and `tools/dos_probe/dump_areas_dos.py` output — **8/8 tests pass**
      (data copied into `tests/data/`; golden JSON at `tests/golden_dos_db.json`)
- [ ] Object-level parse (types 1–14, colours, FCL bytes) — **next milestone 1 work**

### Next steps (in order)
1. ~~Rust parser + goldens~~ **DONE**
2. Object-level parse in `freescape-data`: area objects from `cPtr` (types 1–14,
   ordinates, colours, FCL condition bytes). Reference: `parser.js`
   `parseCastleDosDB` area loop onwards + ScummVM `freescape/area.cpp`.
   Golden: object counts per area vs `export_new/area_N.json`.
3. Then milestone 1: `freescape-engine` Bevy crate renders area 1 (WILDERNESS)
   flat-shaded with EGA palette, first-person walk on desktop.
4. Decide workspace layout: add a root `Cargo.toml` workspace when the engine
   crate appears (golden tests currently locate root assets by file scan).

### Open questions / risks
- The `CMEDF` in `CastMa\` is the DOS master DB; `CME.DAT` is the encrypted
  per-game data? Verify with the Python prober before writing the Rust parser.
- 3DCK I/II formats are NOT yet researched (milestone 5) — do not speculatively
  design the data layer around them.

## Session log (newest first)

- **2026-12-24** — Milestone 0 COMPLETE: parser written (dos_db.rs, lang.rs),
  8/8 tests green incl. golden (104 areas + names vs Python prober).
  Two subagent fixes: golden test paths + `name_index` key. XOR semantics
  confirmed: seed increments every byte incl. the two untouched ones, so byte
  i>1 XORs with seed_start+i.
- **2026-12-24** — Milestone 0 started: skeleton + AGENTS.md + GOAL.md written.
  Next: Rust parser + goldens.