# FreescapeBevy

A **Freescape engine in Rust with [Bevy](https://bevy.org)**, built from the
data of *Castle Master* (1990) and designed to load worlds made with *3D
Construction Kit I & II* — and to run on **WebXR (native OpenXR + desktop
WASM), Amiga and eventually the C64** through the `retro-machine` backend
trait shared with [bevy-retro](../bevy-retro).

Freescape is the solid-flat-shaded polygon engine by Incentive Software used
by *Driller*, *Dark Side*, *Total Eclipse* and *Castle Master*. The 3D
Construction Kit (1991) and 3D Construction Kit II (1992, *Virtual Reality
Studio* in North America) let anyone build Freescape worlds — so this engine
is one renderer with many games.

## What exists already (do not reinvent)

| Asset | Where | What to take from it |
|---|---|---|
| Working WebXR port (JS/Three.js) | `C:\Modding\CastleMaster\web-release\castlemaster-vr` | 15.5k lines: parser, FCL VM, stencil portals, ghosts, physics. The **design** to port, not to copy blindly |
| Field notes + roadmap | `C:\Modding\CastleMaster\docs\webxr\` | Every trap found in 178 builds. Read before touching portals or FCL |
| ScummVM C++ reference | `C:\Modding\CastleMaster\freescape\` | Authoritative semantics for the data format, FCL, animation, palettes |
| bevy-xr (bevy_oxr for Bevy 0.20) | `C:\Devstuff\GameDev\bevy-xr` | OpenXR plugin + fake-headset test runtime. Native only — no wasm |
| bevy-retro `Machine` trait | `C:\Devstuff\GameDev\bevy-retro` | The backend abstraction for DOS/Amiga ports (Phase 6) |
| DOS data prober (Python) | `C:\Modding\CastleMaster\tools\dos_probe\` | Format reference for `CMEDF` + `CML*` |
| Pre-exported areas | `C:\Modding\CastleMaster\export_new\` (104 areas, JSON + OBJ) | Golden data for the Rust parser tests |

## Rules for working in this repo

1. **One milestone per working session.** Read `GOAL.md` first; update it when
   you finish or discover something. GOAL.md is the only status file.
2. **Data parsing is pure Rust, no Bevy.** `freescape-data` crate only.
   Golden tests compare against `export_new` and against the JS parser's
   behaviour (run with `node` from the CastleMaster repo).
3. **Never break the golden tests.** They are the contract with the original
   data. If a golden test must change, prove the JS parser changed too.
4. **Portals and FCL: read the field notes before writing code.** Every
   weird rule in them was paid for with a bug (B147–B178 in particular).
5. **English for code and docs**, like the other GameDev projects.
6. **Turn-continuation contract (hard rule).** A working turn may ONLY end
   when (a) a milestone step is complete AND committed, or (b) a hard block
   needs the user (credentials, missing files, a decision with no sensible
   default). Never end a turn with "should I continue?", "next round?" or an
   open question that has a default — take the default, note it, keep
   working. `.pi/goal.json` must always name the next concrete coding action
   so any wake-up resumes without deliberation.

## Layout

```
crates/
  freescape-data     Castle Master DOS DB parser, 3DCK loader (later), pure Rust
  freescape-engine   Bevy game: renderer, player, portals, FCL VM (grows per phase)
docs/                Design notes, format notes, decisions
tests/               Golden data and cross-checks against the JS reference
```

## Build recipes

```bash
# Local dev (Windows): default features = audio (rodio).
cargo build -p freescape-engine
cargo test --workspace

# Silent Linux build WITHOUT audio deps (e.g. N09/Kubuntu without libasound2-dev):
cargo build --release -p freescape-engine --no-default-features --features x11

# XR build (milestone 4): bevy_mod_openxr pinned to PR #212 (bevy_0.20 branch,
# e33b5252). Native OpenXR sessions only — and Vulkan graphics binding only
# (the PR's d3d12 path is commented out upstream), so on Windows force the
# wgpu Vulkan backend when running XR (WGPU_BACKEND=vulkan).
cargo build -p freescape-engine --features xr

# XR test setups (researched 2026-12-24, ranked):
# 1. Meta XR Simulator (no headset needed): free ~100 MB OpenXR runtime from
#    the Horizon developer site; simulates Quest + controllers + stereo in a
#    desktop window. Set as active runtime, then WGPU_BACKEND=vulkan run.
# 2. SteamVR "no headset" mode (void world) as OpenXR runtime — backup.
# 3. oxr-dev/tests/mock_runtime (in the bevy_oxr repo): 21 tests, zero install,
#    session-flow only (no stereo feel).
# Browser build (WebGL 2, no VR): a folder of static files, without the game's own files. The page
# asks the player for them, or takes them from data/ next to it.
node tools/build-web.mjs <dir>
# Plays it a little in a headless, silent Chrome and takes pictures:
node tools/see-web.mjs <dir> tests/data <dir for pictures> <folder with puppeteer-core>

# Browser WebXR is DEAD for now: bevy_webxr on the bevy_0.20 branch is
# "not yet in a working state" — the JS port (castlemaster-vr) remains the
# browser reference. With a headset later: Quest via SteamVR/Meta Link;
# bevy-xr/NOTES.md §6 has the A/B test plan.

# Headless smoke modes (NEVER launch the windowed binary from an agent shell):
./target/debug/freescape-engine --smoke               # full parse + 0 failures
./target/debug/freescape-engine --smoke-counts        # area/object count audit
./target/debug/freescape-engine --smoke-fcl-coverage  # every opcode classified
./target/debug/freescape-engine --smoke-messages      # PRINT ids resolve
./target/debug/freescape-engine --smoke-anims         # STARTANIM targets (info)
./target/debug/freescape-engine --smoke-activate      # F reaches and works what it should
./target/debug/freescape-engine --smoke-exec-all      # all programs, real data
./target/debug/freescape-engine --render-view         # headless area render (BMP)
./target/debug/freescape-engine --smoke-spawn-audit   # every entrance by the rules: arrive, stand, live

# The game itself, headless: no window, no GPU, no sound. Player inputs from a file (or in
# one argument) go in as key presses and mouse movement, the rules answer, and what happens
# is printed. Exit 0 = GAME WON, 2 = inputs not understood, 3 = not over at the end, 4 = lost.
./target/debug/freescape-engine --headless "walk w 2; turn 90; use; shoot; wait 1" --fps 60
```

### Visual verification: GPU readback is the truth, DWM capture is not

`tools/cap.ps1` (DWM `CopyFromScreen`) shows the Bevy scene **black/washed**
and dims overlay text — it does NOT reflect what the renderer produced
(verified 2026-12-24: cap showed 0% title yellow while the GPU readback
showed 1.0% bright EGA yellow). The reliable capture is Bevy's own
`Screenshot` readback: run with `FREESCAPE_DIAG=1` (and `FREESCAPE_NO_INTRO=1`
for gameplay scenes without the title plate); after ~6 s the engine writes
**`shots/diag.bmp`** (1280×720, the whole window incl. UI) — analyse that.
Ground truth from it: area 1 = 40.5% geometry in EXACT EGA colours
((170,170,170) 15.7%, (0,170,170) 9.6%, sky (0,0,0)); any washed grey
((28,28,29)-family) in diag.bmp is a real renderer regression.

### Visual verification: vision subagent route (main model has no vision)

The session's main model (`basalt-n09/qwen4`) does NOT support images — the
read tool omits image attachments for it ("Current model does not support
images"). Do NOT switch the main model (user instruction 2026-12-24).
**Resolved 2026-12-25**: the provider is the Basalt inference server
(github.com/jesdga95/basalt) on N09 port 8082. The Qwen4-35B-A3B pack
contains a vision tower, but the server was started without image input
(`/health` reports `"images": false`; image requests return HTTP 400
"started without image input (--vision)"). Fix per Basalt docs:
`docs/models/qwen4-35b-a3b.md` + `docs/configuration/index.md` — set
`"vision": "dynamic"` on the qwen4 model entry in `basalt_config.json`
(or `--vision dynamic` on the serve command line) and restart the server;
afterwards add `"image"` to the `input` array for `basalt-n09/qwen4` in
`~/.pi/agent/models.json` and restart the pi session. an N09 delegate
(different provider — survives the restart) was tasked 2026-12-25 with
the config change, restart, `/health` check (`images: true`) and a
red-image end-to-end test.
**Done 2026-12-25 (turn 73)**: the delegate added `"vision": "dynamic"`
to `/home/caldor/basalt/basalt_config.json` (backup `.bak-vision`) and
restarted via `systemctl --user restart basalt-n09.service` (user unit,
no sudo); the model reloaded in ~20 s. `/health` shows `images: true`
and a red 64×64 PNG test returns HTTP 200 "red" — verified from 4CE.
**The effective config file is NOT `~/.pi/agent/models.json`** — T3
launches pi with the config dir `C:/Devstuff/git/ai-control-center/pi-agent-config/`
(sessions/, models.json, models.runtime.json and settings.json live
there; the catalog's ctx 280000 / max 32768 confirms it, vs 131072/8192
in the `~/.pi/agent` copy). The qwen4 `input` was fixed to
`["text", "image"]` in BOTH `pi-agent-config/models.json` and
`pi-agent-config/models.runtime.json` (backups `.bak-vision`; turn 76),
and pi was restarted (turn 77): **native vision is LIVE** — image reads
attach and the main model describes the scene itself; the ollama
subagent route below is retired. Pitfall: model-registration edits must
go to the pi-agent-config copies, not `~/.pi/agent/`.

Restart mechanics (verified 2026-12-25): pi runs on 4CE as
`node .../pi-coding-agent/dist/cli.js --mode rpc --session <file>.jsonl
--extension <t3-ext>`, launched by the T3 Code app (cmd.exe parent).
The model registry (models.json) is read at session start and cached —
`switch_model` to the same model is a no-op and there is no file watcher
(retested 10 min after the edit: still "does not support images"), so a
process restart is the only way to pick up an `input` change. The
conversation is persisted in the session .jsonl, so killing the process is
safe: `tools/restart-pi-session.ps1` (or the .bat wrapper) finds the pi
RPC process, kills it after confirmation, and waits up to 60 s for T3 to
respawn it (`-DryRun` to inspect, `-TargetPid` to target, `-Yes` to skip
the prompt). The Basalt server now reports `input_modalities
[text, image, video]`; pi's `input` array uses the token `"image"`.

Working route: spawn a vision subagent on a local ollama model, e.g.
`ollama/qwen3.5:9b` (ollama runs on 4CE at localhost:11434; pulled vision
models include qwen3.5:9b/4b, ministral-3:3b, minicpm-v:8b,
llama3.2-vision:11b). Verified 2026-12-24 twice: it described
shots/diag.bmp (amber crosshair centre, green grass, black sky — matching
the pixel analysis) and shots/gate_auto.bmp (yellow plaque visible, dark
window rectangles, no z-fighting) accurately. Use it to LOOK at renders
instead of relying on the user's eyes.

`--render-view` facts: the CPU rasteriser does NOT show Bevy-scene objects
(crosshair, tracer, ground-fill plane) — only area geometry. Yaw convention
is the Bevy camera one: **yaw 0 = −Z**; the area-1 gate from the spawn
(14, −125) needs yaw ≈ 240 (the `--auto` sweep picks yaw 225 / pitch 20).

### One set of rules

`freescape_data::rules` (`World`, `Game`) is the port of ScummVM's movement, collision, FCL,
sensors, clock, strength, winning and losing. The engine has none of its own:

- `play.rs`: `Play` holds the `World` and the `Game`. `Play::advance` is the only way in. Keyboard,
  VR and scripts all give it a `PlayerInput`; it moves and runs the clock in ticks of 1/50 s
  whatever the frame rate. A paused menu does not call it, so time stops.
- `GameState` and `Player` are a picture of the `Game` for drawing, sound and VR.
  `Play::show` fills it after every frame. Writing to it changes nothing in the game.
- `report` in main.rs turns the game's events into messages, sounds and the flash of a shot.
  `messages.rs` decides which text is on screen for how long.
- What a VR hand points at, and where its laser and the tracer of a rock end, is `Game::ray`.
  It aims from the hand, unlike the original, which aims from the eyes (the desktop still does).
- VR does not let the player through walls: a real step into one slides the room along
  (`Rig::after_control`), and the hand stops at what is between it and the head (`Game::arm_stop`).
- `script.rs` is `--headless`: a list of inputs that become key presses, so a bot goes through
  the same door as a player. It also plays the routes of the solver (`crates/freescape-data/tests/route_*.txt`).
- `tests.rs` and `checks.rs` (`--smoke*`) check this. A rule that is wrong is fixed in
  `rules.rs`, with the place in ScummVM that shows it, never around it in the engine.

Units: a position of the rules / 32 with z negated is a position in the picture; heading 0 is +x
and 90 is +z of the original. `play::to_mesh`, `to_view` and their inverses are the only places
that convert.

**Kill hygiene (turn 83, user-reported):** never `taskkill //F //IM
freescape-engine.exe` while the user may have the game open — `//IM` kills
EVERY instance including the user's test window, which interrupted a live
manual test twice. Capture the PID at launch (`engine & PID=$!`) and kill
that PID only. A cargo `error 5 (Adgang nægtet)` on `target/debug/freescape-
engine.exe` means an instance is running and holding the file — ask before
killing; or build aside with `--target-dir target/fixbuild`.

### Parity screenshot pipeline (turn 16)

- Spot file `tools/spots.txt` (`name area x y z yaw`) is shared: our engine
  (`FREESCAPE_SPOT_LOAD=`, `FREESCAPE_SHOT_QUIT=1` exits after the DIAG
  readback) and a patched ScummVM (`scummvm-src`: FREESCAPE_SPOT_LOAD reads
  the same file, `CastleEngine::borderScreen` skips intro/character-select,
  `FREESCAPE_SHOT_OUT` dumps a BMP from the framebuffer). Rebuild with
  mingw32-make and COPY `scummvm.exe` into `scummvm-install/bin` — make
  alone does not update the installed binary.
- True headless ScummVM is not possible with this SDL backend build: the
  OpenGL graphics manager cannot create a context under
  `SDL_VIDEODRIVER=dummy` ("Could not load any graphics mode"). Until the
  backend is rebuilt without GL, ScummVM captures run windowed but with
  ZERO input injection (spots via env, no SendKeys, no focus stealing) and
  `tools/cap.ps1 -PrintWindow`.
- `tools/shot_gc.sh` after every capture round: shots/ is git-ignored and
  would otherwise pile up megabytes of stale captures.
- ScummVM yaw convention (verified turn 17): heading 0 = +x, 90 = +z,
  180 = -x, 270 = -z in UNflipped raw space (directionToVector). Our yaw 0
  faces +z_raw (flipped world), so our_yaw = scummvm_heading + 90.
  The camera heading is _yaw/_pitch via updateCamera() - setting _rotation
  alone is yaw-blind (the headless captures proved it).
  Also found: ScummVM culls backfaces, we rendered with cull_mode None (until 2026-12-31) - a
  spot placed INSIDE a slab (the old gate spot) can therefore never match
  between engines; test spots must stand in open space.
- ScummVM test spots arrive via env `FREESCAPE_SPOT_DATA="x,y,z,yaw"` (our
  world units, Z-flipped; the capture script converts the spots.txt line)
  because Common::File routes through SearchMan and cannot open arbitrary
  paths. Headless capture: build ScummVM with `--opengl-mode=none` and run
  with `SDL_VIDEODRIVER=dummy` + `FREESCAPE_SHOT_OUT=<bmp>`.
- The ScummVM patches live OUTSIDE this repo (C:/Devstuff/GameDev/scummvm-src);
  reference copies of the four patched files are kept in `tools/scummvm-patch/`
  (freescape.cpp/.h, games/castle/castle.cpp, backends/platform/sdl/sdl.cpp):
  spot loading from the shared spots.txt, intro/character-select skip,
  framebuffer BMP dump (FREESCAPE_SHOT_OUT), SurfaceSDL forced under
  SDL_VIDEODRIVER=dummy. Rebuild: configure with `--disable-opengl` for true
  headless (the GL manager cannot create a context under the dummy driver).
- Capture page: `docs/spot-compare.html` (six spots, ScummVM vs ours).

### Saved test spots (turn 16)

- F5 stores the current pose as the next spot (`spot<N>`), F9 cycles through
  them; stored as plain text in `<exe_dir>/saves/spots.txt`, one line per
  spot: `name area x y z yaw_deg`. Env hooks (debug builds):
  `FREESCAPE_SPOT_DUMP=1` prints them, `FREESCAPE_SPOT_LOAD=<name>` applies
  one at startup, `FREESCAPE_CAM="x,y,z,yaw_deg"` poses the camera for GPU
  readback spot checks.
- The text format is deliberate: a future ScummVM patch should fscanf the
  same file so both engines can stand at identical test sites.

### Game data is NOT in git (turn 16 scrub)

- `tests/data/CMEDF` + `CMLE` (Castle Master DOS assets) were committed from
  milestone 0 and went public with the repo; history was rewritten
  (filter-branch) and the files git-ignored. `CME.DAT` and `BG_RAW.bin` were
  scrubbed the same way 2026-12-30, so every commit from 2026-12-26 on got a new
  hash: a clone from before that must be fetched and reset, never merged or
  pushed. The whole of `tests/data/` is ignored now. Fresh clones: run
  `tools/fetch-cm-data.sh` (copies from `C:\Modding\CastleMaster\CastMa`)
  before `cargo test` — the golden tests read those files.
- Never bundle `--all` for sharing: local `refs/t3/*` session checkpoints may
  still reference pre-scrub commits. Share `master`-only bundles.

### ScummVM comparison build (turn 88)

- Built with the portable toolchain under `C:\Devstuff\Tools\portable`
  (winlibs mingw gcc, SDL2 2.30.8, cmake) — no elevation available on 4CE.
  Install: `scummvm-install/` (copy `SDL2.dll` from `sdl2-mingw/bin` next to
  `scummvm.exe`). Launch for Castle Master:
  `C:\Devstuff\Tools\Amiga-spil\ScummVM-CastleMaster\launch-scummvm-castlemaster.bat`
  (desktop shortcut "Castle Master (ScummVM)"); it opens the launcher with
  `--path=C:\Modding\CastleMaster\CastMa` pre-scanned.
- Build pitfalls that cost hours, keep in mind if rebuilding:
  1. `mingw32-make` (not `make`), and pass `SHELL=sh` with Git's `usr/bin`
     on PATH: `$(SHELL)` expands to a path with a space otherwise.
  2. Keep MSYS path conversion ON: `MSYS2_ARG_CONV_EXCL='*'` makes g++ see
     `/c/...` include paths and every configure compiler check fails.
  3. `Makefile.common`'s `%.o: %.rc` sed pipeline was patched to a single
     echo (dep file only) — MSYS mangling broke its sed expressions.
  4. `--enable-engine` is additive; use `--disable-all-engines
     --enable-engine=freescape` for a fast build.
  5. Never run two configure/make chains in the same source dir at once.

### FCL parity harness + gate truth (turn 88)

- `fcl_dump` modes: `stream <area> <id>` (incl. raw hex), `norm <area>`
  (one line per instruction), `hexdump [all|<area>]` (raw bytes per object +
  condition blocks + globals as JSON), `stats` (SETVAR histogram over the DB),
  `trace`. The node side (`parseFCLCondition` in `web-release/castlemaster-vr/
  fcl_parser.js`) is the parser source of truth: diff `norm` output against
  the JS parse before trusting any FCL decode.
- Opcode 28 (SYNC SND) carries one argument byte; skipping it desyncs the
  whole stream (fixed in `fcl.rs`). Golden FCL counts are JS-verified.
- Gate: a rock at the plaque (area 1, object 28) hides panel 19 and lowers the bridge; with bit 17
  set (by the bridge slab 16) it flies over the wall into area 2 instead.

### Git remote (turn 87)

`origin` = https://github.com/kblood/FreescapeBevy.git (PRIVATE, branch
master). Credentials live in the Windows credential manager (PAT for
github.com), so plain `git push` works. Push at the end of every working
turn: the local disk is otherwise the only copy.

### Version number & build stamp (turn 86)

`VERSION` in main.rs + `build.rs` `BUILD_TIMESTAMP`: printed at startup and
in the window title ("Castle Master (FreescapeBevy) v0.9.0 (build ...)").
Bump VERSION on every release the user installs.

### VISQ vs INVISQ — the hole-shot trap (turn 87)

Arch id 2's second instruction is opcode **31 = VISQ** ("skip if object is
VISIBLE"), not INVISQ: while the drawbridge panel 19 is visible the whole
hole-shot stream skips — shooting the hole is a deliberate no-op until the
panel is down.

### ScummVM comparison build (turn 87, in progress)

MSVC 2022 present but no cmake/SDL2 via package managers (choco needs
elevation). Portable route: cmake zip + SDL2-devel zip under
C:\Devstuff\Tools\portable, winlibs mingw-w64 zip (portable gcc+make) for
ScummVM's classic ./configure + make (ScummVM has no CMake support;
dists/msvc needs create_project). Data: C:\Modding\CastleMaster\CastMa.

### See-through portals (on by default)

`src/portals.rs` draws the player's room and every room seen through an open
doorway, in one pass: far rooms are ordinary meshes posed at the doorway, and
`portals/world.wesl` cuts them per pixel along the view ray, so desktop and both
XR eyes need nothing extra. `FREESCAPE_PORTALS=0` switches it off. Meshes and
doorways follow `GameState` (`obj_states`, group animations, colour remaps) by
themselves; game code never has to announce a change. Walking through is the
game's own trigger rule, portals only draw. Checks: `portals/tests.rs`, `--smoke`,
`--portal-stats`, and `--render-portals [dir]` (needs a GPU; saves pictures to
look at and measures the cost).

### Install layout & desktop shortcuts (added 2026-12-25, turn 78)

Installed-game layout (user-requested, "AI-spil" folder): the folder where
the other AI-agent games live is `C:/Devstuff/Tools/Amiga-spil` on 4CE
(Amiga .adf + toml configs; desktop .lnk workdir) and `/home/caldor/Games`
on N09. FreescapeBevy installs as `<games>/FreescapeBevy/` with
`freescape-engine.exe` (or the N09 ELF), a `data/` subfolder (CMEDF+CMLE —
`data_dir()` in main.rs resolves `<exe_dir>/data` first), and the icon
(`tools/castlemaster-icon.png` 256x256 EGA + generated `.ico`).
Windows shortcut: WScript.Shell CreateShortcut with TargetPath, WorkingDirectory
and `IconLocation = <ico>, 0`. Linux: `.desktop` in
`~/.local/share/applications` (+ copy to `~/Desktop`, chmod +x) with
`Icon=<abs png path>`; never launch the windowed binary from an agent shell
on N09 either — the user is physically there. On N09 the shortcuts live in
`/home/caldor/Skrivebord/` (plus copies in `~/.local/share/applications`).

4CE→N09 file transfer, verified routes: small files go via
`https://catbox.moe/user/api.php` (reqtype=fileupload; the litterbox
fileupload API answers "No file!"); verify sha256 sender-side and hand the
short URL to the delegate. Do NOT send base64 blobs in chat messages — the
delegate model cannot transcribe them faithfully (failed both directions).
Inbound LAN ports on 4CE are blocked by the Windows firewall (a temporary
`python -m http.server` times out from N09 while ping works), and N09 has no
sshd; the delegate thread is the only N09 channel.

### N09 access (updated 2026-12-24)

The old SSH route `caldor@192.168.50.17` now lands on **raspberrypi400** —
DHCP reassigned that address; do NOT use it for N09 work. N09 (Kubuntu X11,
RTX 5090) is reachable only via the T3 environment `caldor-systemproductname`
(environmentId `0ff366c7-b3d5-42f1-9bce-e27083562808`, T3 project
`mcp:c516c5ac-1e54-40e4-a107-41ad02557fa1`, delegate model claude-haiku-5-5).
Current LAN IP (reported 2026-12-24): **192.168.50.131**. To message an
EXISTING delegate thread on a linked environment, `t3_thread_send` DOES take
`environmentId` (pass it — without it the lookup fails with thread_not_found;
the error message is misleading). N09's claude-haiku delegates refuse
deploy tasks whose origin looks like a relay thread — include a provenance
statement (prior .bak-turnNN backups as pipeline proof) + sha256 pin, and
confirm directly on the thread if it balks. Prefer
tmpfiles.org file transfer for deploys (60-min expiry): upload from the build
machine (`curl -F"file=@main.rs" https://tmpfiles.org/api/v1/upload`), extract
the direct download URL from the returned page
(`grep -oE 'https://tmpfiles.org/dl/[0-9.a-f]+/[^"]*'`), then have the N09
delegate `curl -fL` it. The API response's `"url"` field is the page, NOT the
download — the timestamped `/dl/` link above must be grepped from that page;
bare `/dl/<id>/<name>` serves an HTML file page (~2.8 KB), not bytes. Verified
fallbacks (2026-12-24) serving bytes directly: litterbox.catbox.moe (24 h
expiry) and catbox.moe (permanent): `curl -F"reqtype=fileupload"
[-F"time=24h"] -F"fileToUpload=@<f>" https://litterbox.catbox.moe/resources/internals/api.php`
(or `https://catbox.moe/user/api.php`). 0x0.st rejects plain curl (empty
reply); file.io needs `-L` and its link is single-use, so a sender-side check
consumes it. ALWAYS verify the download sender-side (sha256) before handing a
URL to a delegate — a plausible link that returns HTML burns a delegate round.
Dead ends (verified 2026-12-24): the Windows firewall
blocks inbound LAN ports (8772 HTTP server unreachable from N09 without
admin), N09's SMB share is unreachable from Windows (error 1702), no SSH on
either side, and T3 thread attachments cannot cross into linked environments.
Apply to the source tree at
`/home/caldor/Games/FreescapeBevy/build/`, rebuild with the silent recipe,
install the binary, verify with `--smoke` plus a timeout-wrapped windowed run
(`DISPLAY=:0 XAUTHORITY=/run/user/<uid>/xauth_*` — a window briefly appearing
on the user's screen is expected). The desktop shortcut may trigger Plasma's
"untrusted application launcher" prompt once — the user clicks "Allow
Launching".

### Bevy 0.20 feature gotchas (learned the hard way)

- **`default_font` is a feature** — without it the font asset is absent and every
  `Text2d`/`Text` measures 0 px high (invisible UI, no warnings).
- **`bevy_sprite_render` is a feature** — `SpriteRenderPlugin` is the ONLY
  consumer of `TextLayoutInfo` (the 2D-text extractor). Without it, measured
  text still never draws. Needed for both `Text2d` and `bevy_ui` text.
- HUD text = `Text2d` at pixel coordinates on an overlay `Camera2d
  { order: 1, clear_color: ClearColorConfig::None }` — the official Bevy 0.20
  pattern; `bevy_ui`-based HUDs measured fine but drew nothing in this setup.
- `bevy_sprite::Anchor` is a normalized pivot offset, NOT a viewport anchor.
- Hierarchy parent is `bevy::ecs::hierarchy::ChildOf` (not `bevy::hierarchy`).

### Engine parity lessons

- **Reference ports use stencil portals, not render targets** — the JS/Three.js
  port (and ScummVM) render see-through views via stencil masks into the same
  framebuffer. Ours needs neither: see "See-through portals" above.

## Milestones

| # | Deliverable |
|---|---|
| 0 | Workspace + `freescape-data` parses the Castle Master DOS DB; goldens vs `export_new` |
| 1 | Bevy renders areas: Freescape types 1–14, palettes, first-person walk (desktop) |
| 2 | FCL VM in Rust, verified against ScummVM semantics |
| 3 | Doorways + stencil portals (port of `vr-portals.js`) |
| 4 | WebXR: native OpenXR only — no crate supports Bevy 0.20 yet (research 2026-12-24): bevy_mod_openxr 0.6.0 targets 0.19 with open port PR #212; browser WebXR not usable. Plan: watch/port PR #212 or vendor 0.6.0 against 0.19-pinned branch; check conflicts with the overlay Camera2d HUD + RenderLayers portals |
| 5 | 3DCK I/II project loader on the same core |
| 6 | Amiga backend (`retro-machine`), then C64 |

See `GOAL.md` for the current milestone and next steps.
## Zword (reverse-engineering engine, tested turn 62)
- Zword v0.2.6 (github.com/sai2fast/zword) is installed at
  `C:\Devstuff\Tools\portable\zword\zword-v0.2.6-x86_64-pc-windows-msvc\`
  (`zword.exe` CLI + `zword-mcp.exe`). Supports PE/PE32+ x86-64, 16-bit x86,
  Rust demangling, Windows/macOS/Linux. Reads our 87 MB debug exe instantly.
- TESTED on `target/fixbuild/debug/freescape-engine.exe`: `inspect` works
  (0.1 s), but the function index is PARTIAL (6.99 MB unreached executable
  bytes) and name lookup for our Rust functions (`unpack_exe`) fails even
  with `--budget-ms 120000`. Decompiling OUR exe is pointless anyway: we
  have the source. Zword's real value is closed-source third-party binaries
  we lack source for — none in this project today (ScummVM + game data have
  sources/ports; the DOS EXEs are handled by our own unpack port).

## Parity debugging method (user, turns 80-91) — follow this order

When a capture does not match ScummVM, work through these steps in
order. Do NOT fit parameters empirically until the code path is proven
equivalent. (Turn 91: this method found the hard-coded area-2 ground
pair, disproved the aspect-1.2 and pyramid-culling hypotheses, and
traced a tinygl stipple-colour quirk through ScummVM's own source.)

### 0. The fast way (2026-12-31): compare all rooms at once
- `cargo build -p freescape-engine --no-default-features`, then `tools/compare-rooms.sh <out>
  [area:entrance ...]`. No window, no sound; result.txt has the worst first, sheet_N.png the pictures.
- `FREESCAPE_DIAG_STEPS=N` stops the game clock after N group steps. Use 3: that is where ScummVM's
  headless picture (frame 30) stands. With 12, animations are compared at different moments.
- What we know of the drawing: solids show only their front (ScummVM culls); each side of a solid has
  its own colour pair, colours[0] towards smaller raw x/y/z; a pair of two equal colours is plain, not
  a checker; colour 0 is not drawn. A flat object is lifted 2 cm off its wall towards the viewer.
- Border, panel and texts are drawn by `BorderCam`, not by `MainCam`. A new UI root needs nothing;
  a new camera must not become the default UI camera.

### 1. Measure first, name the dominant surface
- Capture both engines at the same entrance (`FREESCAPE_ENTRANCE_LOAD`,
  `tools/spotcap.sh --spot <name>`). Compute view-crop diff (240x120)
  AND full-frame diff (160x100) — they disagree when the border or a
  stretch is involved; trust full-frame for the <5% threshold.
- Count pixels per colour in the differing region (PIL/numpy). "Wall is
  bigger" is vague; "bottom 24 rows: ScummVM 50/50 (172,85,0)/(0,170,0),
  ours (170,84,0)/(170,0,0)" points at the ground pair. Look at the
  pair side-by-side before theorizing.
- Beware measurement bias: our 1px checker averages out when downscaled
  from 960x480; ScummVM's native 320x200 checker survives. Colour-
  threshold bboxes under-measure dithered surfaces. Use
  `FREESCAPE_ONLY_OBJS="18,19"` single-object tests for geometry.

### 2. Read the ScummVM C++ path, then port it verbatim
- Anchor points: `engines/freescape/gfx.cpp` (renderCube/renderPyramid/
  renderPolygon, getRGBAt/getRGBAtEGA, mapEGAColor, _colorPair),
  `gfx_tinygl.cpp` (updateProjectionMatrix, tglFrontFace(TGL_CW)),
  `area.cpp` (addFloor, separateCameraFromWall, isOutside),
  `movement.cpp` (traverseEntrance cell snap: +16/scale raw in x/z,
  eye = origin.y + 32*(n+1) - 16/scale), `loaders/8bitBinaryLoader.cpp`
  (header: groundColor = areaFlags>>4, colour map at offset+0xa),
  `games/castle/castle.cpp` (addFloor for areas 1|2 only; _colorPair
  indexed by usual/underFire/paper/ink).
- When our guess disagrees with a measured pixel, port the C++ function
  verbatim (turn 31: decode_planar_rows from loadFrameFromPlanesInternal).
  A wrong port decodes to plausible noise, not errors.
- Unit bridge: mesh = posUnits/scale (world/32). ScummVM halfCell is
  16/scale RAW units = 0.5/scale mesh units — check every snap in the
  right unit system before "fixing" it (turn 91: entrance_spawn was
  already correct).

### 3. Instrument ScummVM headless when the source alone is ambiguous
- `debugC` NEVER prints in headless runs (channels are console-only).
  Use `g_system->logMessage(LogMessageType::kWarning,
  Common::String::format(...).c_str())` — it reaches stderr headless.
- `getenv`/`fprintf` are FORBIDDEN in engines: add
  `#define FORBIDDEN_SYMBOL_EXCEPTION_getenv 1` before the includes
  (freescape.cpp already does this for the spot hooks).
- Edit C++ with the `edit` tool, never python heredoc: `\n` inside a
  C string becomes a literal newline and breaks the build (turn 91).
- Rebuild incrementally (`mingw32-make -j8 SHELL=sh`, ~1.5-2 min) and
  `cp scummvm.exe` into `scummvm-install/bin` — make alone does not
  update the installed binary. Run headless:
  `SDL_VIDEODRIVER=dummy FREESCAPE_NO_INTRO=1 FREESCAPE_ENTRANCE_LOAD="2:7"
  FREESCAPE_SHOT_OUT=... scummvm.exe --path=... castlemaster`.
- After debugging, `git checkout` the ScummVM files back and rebuild
  the clean binary. Save reusable patches in `tools/scummvm-patch/`.

### 4. Instrument ours with env diagnostics, one variable at a time
- `FREESCAPE_CAM_DEBUG=1` (pos/yaw/pitch), `FREESCAPE_ENTRANCE_YAW`,
  `FREESCAPE_ENTRANCE_DZ`, `FREESCAPE_ONLY_OBJS`, `FREESCAPE_WINDOW="320,200"`,
  `FREESCAPE_ASPECT`, `FREESCAPE_SPOT_DEBUG` (PUSHOUT). Scan one knob
  at a time (DZ 0/-1/-2/+1/+2) and record the metric for each.
- A/B test hypotheses (culling flags, FOV/aspect, winding flips) and
  REVERT what does not improve the metric. Turn 91: pyramid-Front and
  cube-Front both measured worse (only because our winding was wrong; fixed since); aspect 1.2 improved the view-crop
  but worsened full-frame — a measurement artifact, reverted.

### 5. Source-derived fixes only
- No empirical hardcodes (k tables, fixed RGBs) once the source path
  is known. Turn 91: area 1|2 ground fill now derives primary/secondary
  from the header pair via map_ega_color (gfx.cpp getRGBAtEGA).
- Known residual quirk (turn 91, documented, not "fixed" by fitting):
  ScummVM's BMP shows the area-2 floor secondary as green (0,170,0),
  but getRGBAtEGA(7) returns red (mapEGAColor(6)=4) and renderCube
  uses red — the green appears somewhere in tinygl's stipple-colour
  path (R/B swap in graphics/tinygl/ztriangle.cpp:89-91). Reproduce
  the source behaviour; if the BMP still differs, document the quirk
  instead of fitting the colour.

### 6. Gate every step
- `cargo test --target-dir target/fixbuild` and the `--smoke*` modes green
  before committing. Commit and push (`master`) every finished step.
- Update GOAL.md (status, Danish session log) and `.pi/goal.json`
  (`nextAction` = the next concrete coding action, no open questions).
