# Graphics parity plan (turn 16, slot 3)

Goal: our Bevy engine must present Castle Master like the original game —
same border presentation, HUD panel, background art and viewport details —
not only the same 3D world. Reference implementations: ScummVM
(`engines/freescape/games/castle/castle.cpp`, `borderScreen`,
`processBorder`, HUD drawing) and the JS port
(`web-release/castlemaster-vr/vr-render.js`). Verification rig:
`tools/spotcap.sh` (headless captures of both engines at the same named
spots) + `docs/spot-compare.html`.

Status today: geometry, object placement and object palette are at parity
(29 unit tests + `--gate-walk`). Missing: everything *around* and *behind*
the 3D view, plus pose/orientation parity.

## P0 — Orientation / pose parity (prerequisite)

- ScummVM headless path currently ignores `_rotation` (yaw 0 and 180 give
  the same frame): find where the camera heading is derived
  (`movement.cpp` / `area.cpp` render path) and whether the dummy-driver
  surface path skips a rotation update; fix the patch or the pose input.
- Our engine: verify `entrance_yaw` / `FREESCAPE_CAM` yaw against the
  game's opening view (village facing the castle house).
- Deliverable: per-spot yaw values in `tools/spots.txt` that make BOTH
  engines face the same direction as the original at each spot; side-by-side
  captures agree on orientation.
- Acceptance: 6/6 spots visually oriented like the original in both engines.

## P1 — Border presentation

- Port `loadBorder` / `borderScreen` / `processBorder` semantics: stone side
  panels, top banner ("Castle Master" + eye/flag ornaments), bottom panel
  strip. Source of the bitmaps: game data (CMEDF/CMLE border screens) via
  ScummVM's border loader as the reference decode.
- Render as textured 2D quads in Bevy (screen-space layer, no 3D depth),
  with the 3D view inset exactly where the original insets it.
- Acceptance: spawn capture shows the same frame layout as ScummVM's.

## P2 — HUD panel widgets

- Strength bar, keys/strong/destroyed counters, area-name label
  ("WILDERNESS"), eye/compass icon: data-driven from game state we already
  track (`GameState.strength`, keys, destroyed count, area name).
- Acceptance: HUD values change live during `--gate-walk` and match
  ScummVM's panel in captures.

## P3 — 2D background art

- Mountains ridge, moon, clouds behind the geometry (area 1 reference).
  Locate the asset source in ScummVM (`castle.cpp` background blits) and in
  the JS port; decode the same pixels; draw as a fixed-distance backdrop
  layer that parallaxes exactly like the reference.
- Acceptance: spawn/gate captures show the ridge + moon in the same screen
  positions as ScummVM at the same yaw.

## P4 — Viewport details

- Waterline strip at the ground edge, ground dithering/texture, palette
  exactness of flat fills; compare via per-region colour histograms between
  our headless dump and ScummVM's dump at each spot.
- Acceptance: histogram diff per spot region below a tuned threshold;
  user visual sign-off on `docs/spot-compare.html`.

## Cross-cutting rules

- Every phase keeps the harness green: `cargo test --target-dir
  target/fixbuild` (29+ tests) and `--gate-walk` PASS.
- Every phase ends with: `tools/spotcap.sh --all`, regenerate the compare
  page, commit, push.
- Game data never enters git (fetched via `tools/fetch-cm-data.sh`).
- Headless-only verification: no windows on the user's desktop
  (`SDL_VIDEODRIVER=dummy` + `FREESCAPE_SHOT_OUT`; `FREESCAPE_SHOT_QUIT=1`).

## Milestone

**M7 — Graphics parity.** Closed when P0–P4 acceptance criteria are met and
the user signs off on the regenerated compare page. Estimation: P0 small
(days), P1–P3 medium each (border decode + layer is the bulk), P4 tuning.
After M7: start menu, WebXR milestone 4, 3DCK loader (5), Amiga/C64 (6).
## Status (turn 38)

| Gren | Status | Bevvis / note |
|------|--------|----------------|
| P0 orientering/pose | **done** | yaw-bro `scummvm_heading = our_yaw + 90`; spots i raw units, meter-konvertering `raw*32/(scale*256)` pr. areal; spawn+gate brugergodkendte referencer |
| P1 border | **done (mesh-vejen)** | root cause: frustum-culling paa z=-0.25; `p()*0.25` giver fuld 320x200 border 1:1 (stenpaneler, banner, bundpanel, manee) |
| P2 HUD-widgeter | **done** | styrkebaelke (dynamisk fyld), dynamisk statuslaengde (noeger/strong/destroyed via status_update), areal-navn - alle inde i VIEW_RECT; eye-ikon i statisk border-kunst |
| P3 baggrundskunst | **done (bjerge)** | planar bit-plane-dekode (`decode_planar_rows`) + HT=56: graa/hvide bjergtoppe som ScummVM; maane/skyer ligger i border-kunst |
| P4 viewport-detaljer | **delvis** | jordfarve praecist pr. areal; vandlinje ren (ingen blaa stribe); palette-eksakhed +/-3/255 paa gra tone; dither = screen-space per-pixel i ScummVM (tinygl r1/r2) - kraver post-process/tekstur-pipeline, afventer |

Acceptance: 6/6 par recapturet m. border og compare-side (`tools/make_compare.py`); brugergodkendelse afventer.
