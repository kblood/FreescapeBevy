# Bot completion plan (`--bot-complete`)

Goal: the bot reaches **GAME WON** (area 74) and exits 0 within 900 s,
reproducible in 2 consecutive runs. Timeout must exit 1 (currently the
`max_secs` cap exits 0, which masks failure).

Current state (commit `df817e6`): BFS plan to area 74 + grid-A* navigation
with group-shifted colliders, trigger-volume avoidance, gate shooting,
settle/dodge/escape/probe recovery, de-embed. Bot opens the entrance gate
and traverses 1 → 2 → 83/20, but loops **2 ↔ 13** and wedges at the
collider 27/28 corner pocket in area 2 (`(54.9, -46.6)`).

## M1 — Diagnose (evidence only, no behaviour change)

1. Add `examples/bot_diag.rs`: load area 2 with ghost import, print
   group 50's resolved children, their static colliders, and the
   geometry of objs 27, 28, 41, 43. Confirm whether 27/28 shift.
2. Instrument `complete_tick`: on every waypoint timeout, log the
   current group phase (`group_delta_map` for the blocking child) and
   whether the failed waypoint cell was free at path-build time.
3. Verify the 13 → 2 bounce: with `player_control.after(bot_tick)`
   in place, confirm the fire is no longer stale-flag; classify any
   remaining bounce as seed-miss vs. path-through-trigger.
4. Fix `bot_tick`'s `max_secs` exit code: timeout → exit 1, win → exit 0.

Exit: findings recorded below; every observed failure classified as
(a) shifted-collider, (b) avoid-sealed route, or (c) spawn-volume.

## M2 — Tabu + phase-aware replanning

1. Remember failed waypoint cells per edge (cell hash → penalty);
   A* cost for tabu cells rises, decays after 30 s.
2. On second failure of the same edge, replan after waiting for a
   favourable group phase: sample `group_delta_map` over one ANIM
   cycle and only attempt when the blocking child's delta leaves the
   route free.
3. Never fall back to a straight line; wait-and-retry (already
   partially in place) with tabu so retries differ.

Exit: area 2 → 68 via obj 41 completes without blocking the edge,
in a 300 s run.

## M3 — Portal progress guard

1. Track area revisits: if the bot returns to the previous area twice
   via the same entry edge, blacklist that entry edge for the run and
   replan from the entry area.
2. Keep `no_back` (no A→B→A first hop) and the spawn escape; verify
   neither reintroduces the immediate bounce.

Exit: no A↔B cycle longer than 2 transitions in a 540 s run.

## M4 — Full completion

1. Run `--bot-complete 900` twice consecutively.
2. Require `GAME WON`, exit 0, ≤ 900 s, deaths recorded (target: 0
   after M2/M3 fixes; investigate any crush deaths).

Exit: both runs win. Mark `.pi/goal.json` done.

## M5 — Hardening

1. `cargo test -p freescape-data -p freescape-engine` green;
   `--smoke` and `--smoke-fcl-coverage` pass.
2. Document `--bot-complete` (usage, exit codes) in `GOAL.md`.
3. Commit each milestone separately; no push unless asked.

## Findings (fill in during M1)

- (pending)
