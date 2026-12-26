# Deploy #6 to N09 — staged 2026-12-26 (turn 16 cycle)

Status: **staged, not run** — `DESKTOP-N09QOSU` is unreachable in the T3
environment list. When the machine answers, run the steps below via the N09
delegate thread (the only channel; no sshd there).

## Artifact

- Git bundle of `master` @ `8f46609` (post data-scrub history, 607 810 bytes).
  sha256: `8c9ff006baa98915af6c06288c6fb7159568a893355f5354868e60c823a0c8d5`
- Direct download (verified byte-identical sender-side):
  `https://tmpfiles.org/dl/1798248274.5ddb7d46d42c1397/wLAKqfscSK4O/f6_clean.zip`
- **No game data in the bundle** (turn 16 scrub): N09 needs its own
  `tests/data/CMEDF`+`CMLE` copy for the golden tests — copy them over
  separately (short URL) or skip `cargo test` there.
  Note the tmpfiles `/dl/<id>/<user>/<name>` form: the bare
  `/dl/<user>/<name>` URL serves an HTML interstitial, not the file.
- Host pitfalls: catbox dedupes by content and served the `.bundle` upload as
  0 bytes; tmpfiles rejects the `.bundle` extension — upload as `.zip`.

## What deploy #6 adds over #5 (`4aed74b`)

- Whole `freescape-data` crate sync (N09 tree had 49+6 tests vs 51+8 local).
- FCL parser fix: SYNC-SND (opcode 28) width — the gate-opens-on-plaque-shot
  decode depends on it.
- `--gate-test` / `--gate-walk` headless modes.
- Version banner + window title (v0.9.1), z-fight offset, aperture offset.

## Steps on N09 (delegate message body)

1. `curl -sL -o /tmp/f6.zip "<direct url>"` then
   `echo "bb07be58...  /tmp/f6.zip" | sha256sum -c -` (full sha above).
2. The file is a **git bundle** despite the `.zip` name (git detects the
   bundle header by content): `git clone -q /tmp/f6.zip /tmp/f6src`, then
   `git -C /tmp/f6src log --oneline -1` must show `fa7e47d`.
3. In `/home/caldor/Games/FreescapeBevy/build`: copy `crates/freescape-data`
   and `crates/freescape-engine/src` + `examples` + `build.rs` from the clone.
4. Build: `cargo build --release --no-default-features --features x11`
   (cargo is NOT on the non-login PATH; the two audio-gated `sfx.rs` tests
   never run there — expected).
5. Verify: `--smoke`, `--gate-test`, `--gate-walk` all exit 0.
6. Never kill user instances by image name; capture PIDs first (AGENTS.md).
