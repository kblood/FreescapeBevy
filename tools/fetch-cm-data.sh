#!/usr/bin/env bash
# Fetch the Castle Master DOS data files into tests/data/ (NOT tracked in git:
# the repo is public-safe code-only; the data ships with the game on 4CE).
# Source: C:\Modding\CastleMaster\CastMa (the user's local game data).
set -euo pipefail
SRC="/c/Modding/CastleMaster/CastMa"
DST="$(dirname "$0")/../tests/data"
mkdir -p "$DST"
for f in CMEDF CMLE CME.DAT CME.EXE; do
  if [ -f "$SRC/$f" ]; then
    cp -f "$SRC/$f" "$DST/$f"
    echo "fetched $f from $SRC"
  else
    case "$f" in CME.*) echo "WARN: $f missing (its tests will skip)"; continue;; esac
    echo "ERROR: $SRC/$f missing — copy the game data dir or adjust SRC" >&2
    exit 1
  fi
done
echo "tests/data ready (git-ignored)"
