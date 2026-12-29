# Portal Milestone Plan (Milestone 3 — Portals)

Status: **done** (2026-12-29), in `crates/freescape-engine/src/portals.rs`, but not
yet seen in a headset. What was built is neither option A nor B below: far rooms are
ordinary meshes posed at their doorway and cut per pixel in the fragment shader, with
no extra camera, pass or stencil. The plan is kept for its traps. Reference: `C:\Modding\CastleMaster\web-release\castlemaster-vr\vr-portals.js`
(1449 lines, proof-of-concept) + `docs\webxr\castle-master-field-notes.md` §4–7.

## Goal

Render Castle Master doorways as see-through portals: looking through an opening
in area A shows the destination area B's 3D scene with correct parallax, instead
of a flat/black pane.

## Reference design (vr-portals.js, PoC)

Stencil portal pipeline:

1. **Aperture mask** — draw each active portal's aperture *faces* into the stencil
   buffer with a reference bit (ref=1). Only the aperture faces, never the whole
   door object.
2. **Destination pass** — render a clone of the destination area's scene, masked to
   where `stencil == ref`. It calls `renderer.clearDepth()`, so whatever the mask
   covers is repainted regardless of near-scene depth.
3. **Pose** — `portalDestTransform` / `positionDestGroup` place the destination
   group relative to the portal. The PoC is **translation only** (no yaw/scale
   correction across the doorway boundary — a known limitation).
4. **Activation** (`findActivePortalsIn`) — screen-size aware: a portal activates
   when its largest dimension projects to ≥ 8% of screen height
   (`PORTAL_MIN_SCREEN_FRAC = 0.08`). Renders up to `MAX_SIBLINGS = 10` portals per
   area (sorted by ndc-distance), nesting up to `NESTED_MAX_DEPTH = 4` (each level
   consumes one stencil bit; WebGL limit is 8).
5. **Caching** — destination scenes cached by `area.id`, built lazily, never
   disposed (~20 areas in Castle Master).

## Opening detection (field notes §4–5) — do not guess

- **Index 0 = key colour**: never drawn (face skipped entirely).
- **Index 1 = `#000000`** in the DOS palette: *is* drawn (used by type-3 "window"
  panels).
- **Masonry is never black** → "the material is black and untextured" is a reliable
  test for *this is the opening* (`isOpeningMaterial` / `assignPortalApertures`).
- **A GOTO object is a trigger, not a window**: the trigger often sits on a sill or
  bottom rail, with the actual opening authored as a *different* object beside it
  (N.EAST TOWER: trigger `a8/o11`, black pane `a8/o17`; GUARD ROOM: rail `a30/o6`,
  black slot `a30/o8`). The renderer must go looking for the opening rather than
  assume the trigger is it.
- **`objAABB` inflates zero-thickness axes by ±2** — right for physics, wrong for
  every geometric question about the panel. Use raw origin/size (`rawExtent()`) for
  plane tests.
- CM never subtracts a doorway's hole from the containing wall's AABB either — no
  AABB question can distinguish "there's a hole here" from "there's stone here".

## Traps (do not re-derive these builds)

- **B148 — no shared compass.** Areas share no world origin and not even north.
  True travel rotations over all 262 portals: `-90:79, 180:60, 0:59, 90:59`.
  Snapping |R|≈90→0 rotated ~198 doorways wrong and was reverted. The correct rule
  is geometric: travel direction on emerging = "from that room's own aperture toward
  the arrival point" (`destTravelYawDeg`). The castle cannot be laid out as one
  consistent world (only 30% of cycle-closing doorways close within 8 units; worst
  off by 7247).
- **B149 — sky key colour.** An area's `skyColor` can be 0 (indoors). Key colour
  means "don't draw", *including the sky* — otherwise the backdrop is drawn as a
  black box filling every portal into that area.
- **B156 — selective aperture.** Masking the whole GOTO object made the courtyard
  well's six stone faces all become portal. Only aperture faces get the stencil mask.
- **clearDepth ordering.** The destination pass clears depth, so decoration standing
  proud of an opening must draw *before* the mask (renderOrder 0) to survive.
- **Draw-call budget.** Quest's bottleneck is draw calls (~150 calls/eye target);
  the B157/B158 draw-call optimisations were reverted because they broke on Quest.
  Each active portal is a full extra scene render — budget carefully.

## Bevy/Rust mapping

Bevy has no built-in stencil portals. Options:

- **A. Texture-based portal (recommended for the PoC).** Render the destination area
  from a virtual camera into an offscreen image (Bevy render target), then draw a
  quad at the aperture sampling that texture. Avoids stencil; parallax is
  approximate (2D projection). Fastest to validate.
- **B. Stencil via render graph.** Bevy 0.20 render-graph custom nodes for the
  stencil mask + masked destination pass. True 3D see-through with parallax. More
  complex; needs depth/stencil attachments.
- **C. Multiple cameras + render layers.** Bevy cameras filtered by `render_layers`,
  combined with scissor/viewport for the aperture region. Middle ground.

**Recommendation:** start with **A (texture-based)** to validate the pipeline and
pose math, then upgrade to B if parallax quality demands it. The JS PoC itself has
minimal pose math, so A is enough for first validation.

## Phased plan

- **P0 — Aperture detection (data, golden-testable).** Identify portal aperture
  objects in `freescape-data` (black/untextured faces; trigger ≠ window rule). No
  rendering. Acceptance: golden test listing apertures for known doorways
  (`a8/o17`, `a30/o8`).
- **P1 — Single-portal PoC (texture-based).** One doorway renders the destination
  area to a texture + blits it to the aperture quad. Acceptance: smoke + a visual
  check of one door (e.g. courtyard → well).
- **P2 — Pose math.** Yaw/scale correction across the doorway boundary
  (`destTravelYawDeg` logic). Acceptance: doors with nonzero travel rotation read
  correctly.
- **P3 — Siblings + activation.** Multiple active portals + screen-size activation.
  Acceptance: looking slightly off-axis still shows the portal.
- **P4 — Nesting + draw-call budget.** Nested portals to depth 4, draw-call
  budgeting for Quest.

## Open questions (need the user)

1. Texture-based vs stencil: is approximate parallax acceptable for Castle Master's
   doors, or is true 3D see-through required from the start?
2. Is Quest/WebXR a hard target for portals (draw-call budget), or desktop-first?
3. Should destination scenes react to state changes (object destroyed in the other
   room), or is staleness-until-travelled acceptable (the JS PoC accepts staleness)?

## Review of the texture version (2026-12-29) and acceptance for its replacement

The texture path (`portal_render`, now removed) was not a base to build on: it
stretched a 640x480-style image over the opening, rebuilt only when the portal list
changed (so the view froze while the player moved), and drew portals on closed doors.

Its checks passed anyway, so they were replaced too:

- `smoke-portal` ("6/6 showing destination geometry") only required one pixel that
  is not sky. It covered the first 6 areas and never looked at closed doors.
- `portal_pipeline` and `portal_stats` placed the camera on the far side of the
  doorway (`ctr + d * dist`; the comment says between centre and doorway, which is
  `ctr - d * dist`). `portal_stats` printed MATCH because only the total was compared.
- `--render-portal 73 --to 74` showed the final room through a73/o3, which starts
  invisible (locked until key 3).

The replacement has checks for (T = `portals/tests.rs`, R = `--render-portals`):

- [x] All 28 initially closed doors, a73/o3 included, give no portal; opening one at
      runtime makes it appear without leaving the room. (T, R)
- [x] Moving the camera sideways, with the portal list unchanged, changes the view
      through the opening, and two eyes 64 mm apart get different, correct views. (R)
- [x] Rotation counts per bucket (-90/0/90/180), not only the total, from a camera
      inside the source room. All 257 poses equal those of the ThreeJS code; three
      doorways (a5/o2, a7/o23, a23/o27) turn by 50 degrees. (T)
- [x] Pictures of a vertical door, an outdoor view, a nested view and a closed door,
      looked at by a person or agent, not only counted in pixels. (R; looked at by an
      agent on 2026-12-29)
