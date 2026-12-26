#!/usr/bin/env bash
# Fetch the Castle Master DOS data files into tests/data/ (NOT tracked in git:
# the repo is public-safe code-only; the data ships with the game on 4CE).
# Source: C:\Modding\CastleMaster\CastMa (the user's local game data).
set -euo pipefail
SRC="/c/Modding/CastleMaster/CastMa"
DST="$(dirname "$0")/../tests/data"
mkdir -p "$DST"
for f in CMEDF CMLE CME.DAT; do
  if [ -f "$SRC/$f" ]; then
    cp -f "$SRC/$f" "$DST/$f"
    echo "fetched $f from $SRC"
  else
    if [ "$f" = "CME.DAT" ]; then echo "WARN: $f missing (border decode test will skip)"; continue; fi
    echo "ERROR: $SRC/$f missing — copy the game data dir or adjust SRC" >&2
    exit 1
  fi
done
echo "tests/data ready (git-ignored)"
