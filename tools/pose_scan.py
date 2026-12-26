#!/usr/bin/env python3
"""P0 unit-space scan: run ScummVM headless at spot * k for a grid of scale
factors and print per-capture colour statistics (green ground / teal wall /
grey geometry / black sky). The k where the stats resemble our engine's own
spawn view is the bridge between our metres-space and ScummVM's space.

Usage: python tools/pose_scan.py [spot-name] [k1 k2 ...]
"""
import subprocess
import sys

SCUMMVM = "C:/Devstuff/Tools/portable/scummvm-install/bin/scummvm.exe"
GAMEDIR = "C:/Devstuff/Tools/Amiga-spil/ScummVM-CastleMaster"
SPOTS = {
    "spawn": (1, "14.00 0.00 -125.00"),
    "gate": (1, "63.00 1.00 -88.00"),
}

PS_STATS = r"""
Add-Type -AssemblyName System.Drawing
$b = [System.Drawing.Bitmap]::FromFile('{path}')
$g = 0; $t = 0; $gr = 0; $bl = 0; $n = 0
for ($y = 34; $y -lt 150; $y += 2) {
  for ($x = 42; $x -lt 278; $x += 2) {
    $c = $b.GetPixel($x, $y); $n++
    if ($c.G -gt 100 -and $c.R -lt 80 -and $c.B -lt 80) { $g++ }
    elseif ($c.R -lt 80 -and $c.G -gt 120 -and $c.B -gt 120) { $t++ }
    elseif ([math]::Abs($c.R - $c.G) -lt 20 -and [math]::Abs($c.G - $c.B) -lt 20 -and $c.R -gt 60 -and $c.R -lt 200) { $gr++ }
    elseif ($c.R -lt 40 -and $c.G -lt 40 -and $c.B -lt 40) { $bl++ }
  }
}
$b.Dispose()
Write-Output ("{0} {1} {2}" -f $g, $t, $gr)
"""


def capture(name: str, k: float, outdir: str) -> str:
    area, coords = SPOTS[name]
    x, y, z = [float(v) for v in coords.split()]
    bmp = f"{outdir}/scan_{name}_k{int(k)}.bmp"
    env_data = f"{x * k},{y * k},{z * k},90"
    subprocess.run(
        [
            "cmd", "/c",
            f'set SDL_VIDEODRIVER=dummy&& set FREESCAPE_SPOT_LOAD={name}&& '
            f'set FREESCAPE_SPOT_AREA={area}&& set FREESCAPE_SPOT_DATA={env_data}&& '
            f'set FREESCAPE_SHOT_OUT={bmp}&& "{SCUMMVM}" --path="C:\\Modding\\CastleMaster\\CastMa" --auto-detect',
        ],
        cwd=GAMEDIR,
        capture_output=True,
        timeout=90,
    )
    png = bmp.replace(".bmp", ".png")
    subprocess.run(
        [
            "powershell", "-NoProfile", "-Command",
            f"Add-Type -AssemblyName System.Drawing; $b=[System.Drawing.Bitmap]::FromFile('{bmp}'); "
            f"$b.Save('{png}', [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose()",
        ],
        capture_output=True,
        timeout=60,
    )
    return png


def stats(png: str) -> tuple[int, int, int]:
    r = subprocess.run(
        ["powershell", "-NoProfile", "-Command", PS_STATS.replace("{path}", png)],
        capture_output=True, text=True, timeout=120,
    )
    parts = r.stdout.split()
    return tuple(int(v) for v in parts[:3])  # type: ignore[return-value]


def main() -> None:
    name = sys.argv[1] if len(sys.argv) > 1 else "spawn"
    ks = [float(v) for v in sys.argv[2:]] or [1.0, 2.0, 4.0, 8.0, 16.0, 32.0]
    outdir = "shots"
    for k in ks:
        png = capture(name, k, outdir)
        g, t, gr = stats(png)
        print(f"k={k:5.1f}  green={g:5d}  teal={t:5d}  grey={gr:5d}  ({png})")


if __name__ == "__main__":
    main()
