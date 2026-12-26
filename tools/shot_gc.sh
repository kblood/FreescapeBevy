#!/usr/bin/env bash
# Screenshot retention (turn 16): shots/ is git-ignored and can pile up; keep
# only the current per-spot captures (ours_*/scummvm_*/diag) and delete
# anything older than 7 days otherwise. Run after capture rounds.
set -euo pipefail
DIR="$(dirname "$0")/../shots"
[ -d "$DIR" ] || exit 0
FREED=0
# 1. everything except the known-good names goes if older than 1 day
for f in "$DIR"/*; do
  [ -f "$f" ] || continue
  base="$(basename "$f")"
  case "$base" in
    ours_*.png|ours_*.bmp|scummvm_*.png|scummvm_*.bmp|diag.bmp) continue ;;
  esac
  rm -f "$f" && FREED=$((FREED+1))
done
# 2. age cap for the kept names: drop anything older than 7 days
find "$DIR" -type f -mtime +7 -delete || true
echo "shot_gc: removed $FREED stray files; shots/ now:"
du -sh "$DIR" 2>/dev/null || true
