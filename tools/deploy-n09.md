# Deploy to N09 — staged 2026-12-27 (turn 56)

Status: **staged, not run** — `DESKTOP-N09QOSU` is still `unreachable` in
the T3 environment list (LAN/Tailscale ping answers, but the T3 session
does not). No sshd on N09, so the delegate thread is the only channel.
When the link answers, run the steps below via the N09 delegate.

## Artifact

- Git bundle of `master` @ `4615de9` (831 315 bytes), staged at
  `tools/freescapebevy-n09.bundle` in this repo.
  sha256: `1d0b2ece32779e3c56678348a2daee395a0f8526a03b28036b02240476c929f6`
- Transfer: upload the bundle via a short URL (tmpfiles rejects the
  `.bundle` extension — upload as `.zip`; git detects the bundle by
  content). No game data in the bundle by design: N09 needs its own
  `tests/data/CMEDF` + `CMLE` + `CME.DAT` + `BG_RAW.bin` for tests —
  copy them over separately or skip `cargo test` there.

## What this adds over the previous staged deploy

- Border on by default, moat plate restored, skybox yaw follow.
- `BG_RAW.bin` + `CME.DAT` shipped by `install-release.sh` /
  `deploy-n09.sh` (both were silently missing → no mountains, no border).
- DIAG screenshot un-gated from debug (release headless captures work).
- Desktop shortcut lives in `Desktop/AI-projekter` on Windows.

## Steps on N09 (delegate message body)

1. `curl -sL -o /tmp/fb.zip "<direct url>"`, then verify:
   `echo "1d0b2ece32779e3c56678348a2daee395a0f8526a03b28036b02240476c929f6  /tmp/fb.zip" | sha256sum -c -`
2. Clone: `git clone -q /tmp/fb.zip ~/FreescapeBevy` (bundle detected by
   content). Verify: `git -C ~/FreescapeBevy log --oneline -1` shows `4615de9`.
3. Copy `tests/data/{CMEDF,CMLE,CME.DAT,BG_RAW.bin}` into the clone (short
   URL) if golden tests should run there.
4. Deploy: `bash ~/FreescapeBevy/tools/deploy-n09.sh ~/FreescapeBevy`
   (builds the release, installs to `~/.local/share/castlemaster/`,
   writes the `.desktop` entry).
5. Verify: `~/.local/share/castlemaster/freescape-engine --smoke` exit 0;
   launch from the application menu once.
6. Never kill user instances by image name; capture PIDs first (AGENTS.md).
