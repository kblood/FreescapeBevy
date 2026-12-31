#!/usr/bin/env bash
# Compares rooms with the original engine (ScummVM): both arrive at the same entrance, without a
# window or sound, and the pictures are measured and put side by side.
#
#   tools/compare-rooms.sh <out> [area:entrance ...]     no rooms: all of tools/rooms.txt, ~3.5 min
#
# Build first:  cargo build -p freescape-engine --no-default-features     (no sound)
# Writes <out>/result.txt (worst first) and <out>/sheet_N.png (left original, right ours).
# The original's pictures are kept in <out>; use the same folder again to save time.
#
# What still differs is no fault: haunted rooms shake at random in both, bats and ghosts are in
# another place, our cross is larger, our checkers lie on the surface and not on the screen, and
# 78:2 looks up as CME.EXE does.
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd -W 2>/dev/null || pwd)"
EXE="${FREESCAPE_EXE:-$ROOT/target/debug/freescape-engine.exe}"
SCUMMVM="${SCUMMVM_EXE:-C:/Devstuff/Tools/portable/scummvm-install/bin/scummvm.exe}"
SCUMMVM_CWD="${SCUMMVM_CWD:-C:/Devstuff/Tools/Amiga-spil/ScummVM-CastleMaster}"
GAME="${GAME_DIR:-C:\\Modding\\CastleMaster\\CastMa}"
[ $# -ge 1 ] || { sed -n 2,15p "$0"; exit 2; }
mkdir -p "$1"; OUT="$(cd "$1" && (pwd -W 2>/dev/null || pwd))"; shift
if [ $# -eq 0 ]; then mapfile -t ROOMS < <(tr -d '\r' < "$ROOT/tools/rooms.txt"); else ROOMS=("$@"); fi

original() {
  [ -f "$OUT/s_$2.bmp" ] || ( cd "$SCUMMVM_CWD" && SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy \
    FREESCAPE_NO_INTRO=1 FREESCAPE_ENTRANCE_LOAD="$1" FREESCAPE_SHOT_OUT="$OUT/s_$2.bmp" \
    timeout 60 "$SCUMMVM" --path="$GAME" castlemaster > "$OUT/s_$2.log" 2>&1 )
}
ours() {
  rm -rf "$OUT/o_$2"; mkdir -p "$OUT/o_$2/shots"
  ( cd "$OUT/o_$2" && FREESCAPE_PORTALS=0 FREESCAPE_NO_INTRO=1 FREESCAPE_DIAG=1 FREESCAPE_SHOT_QUIT=1 \
    FREESCAPE_DIAG_STEPS=3 FREESCAPE_WINDOW=320,200 FREESCAPE_ENTRANCE_LOAD="$1" \
    timeout 60 "$EXE" > log.txt 2>&1 )
}
# 16 at a time.
for ((i = 0; i < ${#ROOMS[@]}; i += 16)); do
  for room in "${ROOMS[@]:i:16}"; do
    original "$room" "${room/:/_}" &
    ours "$room" "${room/:/_}" &
  done
  wait
done
python - "$OUT" "${ROOMS[@]}" <<'P'
import sys
import numpy as np
from PIL import Image, ImageDraw
out, rooms = sys.argv[1], [r.replace(':', '_') for r in sys.argv[2:]]
rows, missing = [], []
for page in range(0, len(rooms), 16):
    part = rooms[page:page + 16]
    sheet = Image.new('RGB', (8 * 242, (len(part) + 3) // 4 * 140))
    for i, n in enumerate(part):
        try:
            a, b = (Image.open(f'{out}/{f}').convert('RGB') for f in (f's_{n}.bmp', f'o_{n}/shots/diag.bmp'))
        except OSError as e:
            missing.append(n)
            continue
        d = abs(np.asarray(a).astype(int) - np.asarray(b).astype(int)).sum(2) > 30
        rows.append((d[31:152, 40:280].mean() * 100, d.mean() * 100, n))
        x, y = i % 4 * 484, i // 4 * 140
        for k, im in enumerate((a, b)):
            sheet.paste(im.crop((40, 31, 280, 152)), (x + k * 242, y + 16))
        ImageDraw.Draw(sheet).text((x + 4, y + 3), n + '  original | ours', fill='white')
    sheet.save(f'{out}/sheet_{page // 16}.png')
text = '\n'.join(f'{n:8} view {v:6.2f} %  whole {w:6.2f} %' for v, w, n in sorted(rows, reverse=True))
if rows:
    text += f'\nmean of {len(rows)} views: {sum(r[0] for r in rows) / len(rows):.2f} %'
if missing:
    text += '\nNO PICTURE: ' + ' '.join(missing)
print(text)
open(f'{out}/result.txt', 'w').write(text + '\n')
sys.exit(bool(missing))
P
