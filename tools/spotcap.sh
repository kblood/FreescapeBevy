#!/usr/bin/env bash
# spotcap.sh (turn 16): one-command parity capture pipeline.
#
# Replaces the ad-hoc env-var dance: reads the shared tools/spots.txt and
# drives BOTH engines headless at the same named spot, dumping frames:
#   ScummVM (patched debug build): SDL_VIDEODRIVER=dummy, FREESCAPE_SPOT_LOAD,
#     FREESCAPE_SPOT_AREA, FREESCAPE_SPOT_DATA, FREESCAPE_SHOT_OUT -> BMP
#   FreescapeBevy: FREESCAPE_SPOT_LOAD + FREESCAPE_SHOT_QUIT -> shots/diag.bmp
# Each BMP is converted to PNG next to it; the BMP is removed afterwards
# (tools/shot_gc.sh handles the rest of the retention policy).
#
# usage:
#   tools/spotcap.sh --spot spawn [--engine scummvm|ours|both] [--outdir shots]
#   tools/spotcap.sh --all
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SPOTS="$ROOT/tools/spots.txt"
ENGINE=both
SPOT=""
OUT="$ROOT/shots"
mkdir -p "$OUT"
while [ $# -gt 0 ]; do
  case "$1" in
    --engine) ENGINE="$2"; shift 2 ;;
    --spot)   SPOT="$2"; shift 2 ;;
    --all)    SPOT=""; shift ;;
    --outdir) OUT="$2"; shift 2 ;;
    *) echo "spotcap: unknown arg $1" >&2; exit 2 ;;
  esac
# Turn 25: ScummVM runs with a different CWD, so FREESCAPE_SHOT_OUT must be
# absolute.
case "$OUT" in
  /*) ;;
  [A-Za-z]:*) ;;
  *) OUT="$PWD/$OUT" ;;
esac

done
[ -f "$SPOTS" ] || { echo "spotcap: missing $SPOTS" >&2; exit 1; }

names="$(awk '!/^#/ && NF {print $1}' "$SPOTS")"
if [ -n "$SPOT" ]; then
  names="$SPOT"
fi

SCUMMVM_EXE="C:/Devstuff/Tools/portable/scummvm-install/bin/scummvm.exe"
SCUMMVM_CWD="C:/Devstuff/Tools/Amiga-spil/ScummVM-CastleMaster"
OURS_EXE="$ROOT/target/fixbuild/debug/freescape-engine.exe"

bmp2png() { # $1 = bmp path, $2 = png path
  local wbmp wpng
  wbmp="$(cygpath -w "$1")"
  wpng="$(cygpath -w "$2")"
  powershell -NoProfile -Command "Add-Type -AssemblyName System.Drawing; \$b=[System.Drawing.Bitmap]::FromFile('$wbmp'); \$b.Save('$wpng', [System.Drawing.Imaging.ImageFormat]::Png); \$b.Dispose()" 2>/dev/null
  rm -f "$1"
}

for name in $names; do
  line="$(awk -v s="$name" '$1==s' "$SPOTS")"
  if [ -z "$line" ]; then
    echo "spotcap: no spot named '$name' in $SPOTS" >&2
    continue
  fi
  # Entrance-derived spots (turn 86): "name entrance area:id" arrives via
  # gotoArea/traverseEntrance in BOTH engines (no fitted coordinates).
  set -- $line
  if [ "$2" = "entrance" ]; then
    ent="$3"
    if [ "$ENGINE" = "scummvm" ] || [ "$ENGINE" = "both" ]; then
      ( cd "$SCUMMVM_CWD" \
        && SDL_VIDEODRIVER=dummy \
           FREESCAPE_NO_INTRO=1 FREESCAPE_ENTRANCE_LOAD="$ent" \
           FREESCAPE_SHOT_OUT="$OUT/scummvm_$name.bmp" \
           "$SCUMMVM_EXE" --path="C:\Modding\CastleMaster\CastMa" castlemaster \
           > /tmp/spotcap_scummvm.log 2>&1 )
      if [ -f "$OUT/scummvm_$name.bmp" ]; then
        bmp2png "$OUT/scummvm_$name.bmp" "$OUT/scummvm_$name.png"
        echo "spotcap: scummvm $name (entrance $ent) -> $OUT/scummvm_$name.png"
      else
        echo "spotcap: scummvm $name FAILED (see /tmp/spotcap_scummvm.log)" >&2
      fi
    fi
    if [ "$ENGINE" = "ours" ] || [ "$ENGINE" = "both" ]; then
      ( cd "$ROOT" \
        && FREESCAPE_NO_INTRO=1 FREESCAPE_DIAG=1 FREESCAPE_SHOT_QUIT=1 \
           FREESCAPE_DIAG_STEPS=12 FREESCAPE_WINDOW="320,200" \
           FREESCAPE_ENTRANCE_LOAD="$ent" \
           "$OURS_EXE" > /tmp/spotcap_ours.log 2>&1 )
      if [ -f "$ROOT/shots/diag.bmp" ]; then
        mv "$ROOT/shots/diag.bmp" "$OUT/ours_$name.bmp"
        bmp2png "$OUT/ours_$name.bmp" "$OUT/ours_$name.png"
        echo "spotcap: ours $name (entrance $ent) -> $OUT/ours_$name.png"
      else
        echo "spotcap: ours $name FAILED (see /tmp/spotcap_ours.log)" >&2
      fi
    fi
    continue
  fi
  read -r _ area x y z yaw <<< "$line"
  data="$x,$y,$z,$yaw"
  # Yaw convention bridge (turn 17): spots.txt stores OUR yaw (0 = +z_raw in
  # flipped world); ScummVM heading 0 = +x, 90 = +z, so add 90 degrees.
  sheader=$(( (yaw + 90) % 360 ))
  # Turn 25: spots.txt is in RAW units (canonical). ScummVM uses the spot y
  # directly as eye height in raw units (14 raw = 1.75 m), so add the eye
  # offset in raw units; x/z pass through unchanged.
  sey=$(awk 'BEGIN{printf "%.4f", '"$y"' + 14}')
  # spots.txt z is OUR (flipped) convention; ScummVM's applySpotByName
  # flips z again, so pass the negated value.
  sz=$(awk 'BEGIN{printf "%.4f", -1 * '"$z"'}')
  sdata="$x,$sey,$sz,$sheader"
  if [ "$ENGINE" = "scummvm" ] || [ "$ENGINE" = "both" ]; then
    ( cd "$SCUMMVM_CWD" \
      && SDL_VIDEODRIVER=dummy \
         FREESCAPE_SPOT_LOAD="$name" \
         FREESCAPE_SPOT_AREA="$area" \
         FREESCAPE_SPOT_DATA="$sdata" \
         FREESCAPE_SHOT_OUT="$OUT/scummvm_$name.bmp" \
         "$SCUMMVM_EXE" --path="C:\Modding\CastleMaster\CastMa" --auto-detect \
         > /tmp/spotcap_scummvm.log 2>&1 )
    if [ -f "$OUT/scummvm_$name.bmp" ]; then
      bmp2png "$OUT/scummvm_$name.bmp" "$OUT/scummvm_$name.png"
      echo "spotcap: scummvm $name -> $OUT/scummvm_$name.png"
    else
      echo "spotcap: scummvm $name FAILED (see /tmp/spotcap_scummvm.log)" >&2
    fi
  fi
  if [ "$ENGINE" = "ours" ] || [ "$ENGINE" = "both" ]; then
    ( cd "$ROOT" \
      && FREESCAPE_NO_INTRO=1 FREESCAPE_DIAG=1 FREESCAPE_SHOT_QUIT=1 \
         FREESCAPE_SPOT_LOAD="$name" \
         "$OURS_EXE" > /tmp/spotcap_ours.log 2>&1 )
    if [ -f "$ROOT/shots/diag.bmp" ]; then
      mv "$ROOT/shots/diag.bmp" "$OUT/ours_$name.bmp"
      bmp2png "$OUT/ours_$name.bmp" "$OUT/ours_$name.png"
      echo "spotcap: ours $name -> $OUT/ours_$name.png"
    else
      echo "spotcap: ours $name FAILED (see /tmp/spotcap_ours.log)" >&2
    fi
  fi
done