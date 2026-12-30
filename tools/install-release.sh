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
# Installed builds have no tests/data fallback (turn 56): without CME.DAT
# the border overlay silently skips, without CME.EXE the mountains do.
mkdir -p "$DST/data"
# CME.EXE too: the area-name font decodes from the unpacked EXE stream.
cp "$ROOT/tests/data/CME.DAT" "$ROOT/tests/data/CME.EXE" "$DST/data/"
echo "installed $( "${SRC}" | wc -c | tr -d ' ' ) bytes to $DST"
