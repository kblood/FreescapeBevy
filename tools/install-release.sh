#!/usr/bin/env bash
# Install the release build into the user-facing game folder.
# Usage: bash tools/install-release.sh [version-tag]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$ROOT/target/fixbuild/release/freescape-engine.exe"
DST="/c/Devstuff/Tools/Amiga-spil/FreescapeBevy"
if [[ ! -f "$SRC" ]]; then
    echo "install-release: release binary missing at $SRC" >&2
    exit 1
fi
mkdir -p "$DST/saves"
cp "$SRC" "$DST/freescape-engine.exe"
cp "$ROOT/tools/spots.txt" "$DST/saves/spots.txt"
# Skybox art (turn 56): installed builds have no tests/data fallback, so
# BG_RAW.bin must ship next to CMEDF/CMLE or the mountains never spawn.
# CME.DAT likewise: the border overlay decodes it and silently skips
# without it (turn 56, second instance of the same bug).
mkdir -p "$DST/data"
# CME.EXE too: the area-name font decodes from the unpacked EXE stream.
cp "$ROOT/tests/data/BG_RAW.bin" "$ROOT/tests/data/CME.DAT" "$ROOT/tests/data/CME.EXE" "$DST/data/"
echo "installed $( "${SRC}" | wc -c | tr -d ' ' ) bytes to $DST"
