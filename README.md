# FreescapeBevy

A from-scratch Rust/Bevy reimplementation of the **Freescape** 3D engine — the
solid-geometry system behind Castle Master (1990) and other DOS classics. The
first game running on it is **Castle Master**, aiming for semantic parity
with the ScummVM Freescape engine and the community JS/VR port (verified
against both references, opcode by opcode).

Long-term targets: load 3DCK I/II projects (anyone can build Freescape
worlds), then port the engine down to Amiga and C64.

## Status

What there is:

- 104 areas, 2533 objects parsed from the original DOS data (`tests/data/`)
- Movement, collision, crawling, sensors, clock and winning by one port of the
  original rules (`freescape_data::rules`), the same at any frame rate
- All FCL opcodes classified; VM semantics follow ScummVM
  (`instruction.cpp`); vars grow on demand like ScummVM's unbounded map
- Open doorways show the live room behind them, up to 4 doorways deep, on the
  desktop and in both VR eyes (`FREESCAPE_PORTALS=0` switches this off)
- Sensors, ghosts, spirit death, ACTIVATED (F) interactions, win/lose states
- HUD: status line (keys/shield/spirits/score) + message band, EGA palette

Verification is headless — see `AGENTS.md` for build recipes and the smoke
modes (`--smoke`, `--smoke-counts`, `--smoke-fcl-coverage`,
`--smoke-messages`, `--smoke-anims`, `--smoke-activate`, `--smoke-exec-all`).
Golden tests cross-check the parser against the JS reference port.

## Controls

| Input | Action |
|---|---|
| Click | Grab mouse (look) — walking works without grabbing |
| Mouse | Look |
| W/A/S/D | Walk |
| Left click (grabbed) | Shoot |
| F | Activate what you aim at (levers, buttons, sensors) |
| C | Toggle crawl (lower to pass low passages; standing up needs headroom) |
| Left Shift | Switch between walking and running |
| R / Enter / Space | Restart after death/win |
| Esc | Release mouse |

## Building

```bash
# Dev build (with audio; needs a sound device at runtime):
cargo build -p freescape-engine

# Silent Linux build without audio deps:
cargo build --release -p freescape-engine --no-default-features --features x11

# Tests (golden data + VM + engine unit tests):
cargo test --workspace
```

In a browser: `node tools/build-web.mjs <dir>` makes a folder of static files for any web server
(needs `rustup target add wasm32-unknown-unknown` and `wasm-bindgen-cli`). The original game is not
in it: the page asks for the player's own `CMEDF`, `CMLE`, `CME.EXE` and `CME.DAT` and keeps them in
that browser.

VR (OpenXR, experimental): build with `--features xr` and start with `--xr`
(or `FREESCAPE_XR=1`). Without the switch, or without a headset, it is the
desktop game. Left stick walks (hold the grip to run), right stick turns, right
trigger shoots, B uses, X cycles crawl/walk/run, Y opens the menu; the right grip
at the hip puts the weapon away. `--smoke-xr` and `--render-vr [area] [dir]`
check the VR code without a headset (the latter needs a GPU and saves pictures);
`--render-portals [dir]` does the same for the view through doorways.

Run from the repo root (it finds `tests/data/CMEDF` + `CMLE`), or install with
a `data/` directory next to the binary.

## Layout

```
crates/freescape-data   DOS DB parser, FCL VM, goldens — pure Rust, no Bevy
crates/freescape-engine Bevy game: renderer, player, portals, FCL wiring, HUD
tests/data/             Castle Master DOS data (decrypted-ready copies)
tools/                  Icon generation, N09 deploy script, capture helper
docs/                   Portals plan and other design notes
```

`AGENTS.md` has the repo rules, milestone table, build recipes and the Bevy
0.20 feature gotchas worth knowing. `GOAL.md` is the running parity log.
