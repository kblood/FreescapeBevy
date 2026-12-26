#!/usr/bin/env python3
"""Turn 21: pixel-diff the in-engine border overlay against the decoded CME.DAT
border bitmap.

The in-engine DIAG capture is window-sized (e.g. 1280x720). It is downsampled
with nearest-neighbour sampling to the 320x200 border grid, then compared with
the decoded bitmap OUTSIDE the view rectangle (inside the view rect the 3D
scene shows through and cannot be compared).

Usage: python tools/border_diff.py shots/border_test.png
"""
import sys
import os

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

W, H = 320, 200
VIEW = (40, 32, 280, 152)


def load_png_rgb(path):
    """Minimal PNG reader via powershell System.Drawing (no PIL available)."""
    import subprocess

    ps = (
        "Add-Type -AssemblyName System.Drawing; "
        f"$b=[System.Drawing.Bitmap]::FromFile('{os.path.abspath(path)}'); "
        "$out=@(); "
        "for($y=0;$y -lt $b.Height;$y+=1){for($x=0;$x -lt $b.Width;$x+=1){"
        "$c=$b.GetPixel($x,$y);$out+=($c.R -shl 16 -bor $c.G -shl 8 -bor $c.B)}}"
        "; $b.Dispose(); $out -join ','"
    )
    # Too slow for full frame; sample only the grid we need instead.
    return None


def decode_border():
    src = open(os.path.join(os.path.dirname(__file__), "border_probe.py")).read()
    src = src.replace('if __name__ == "__main__":\n    main()', "pass")
    ns = {}
    exec(src, ns)
    data = open(
        os.path.join(os.path.dirname(__file__), "..", "tests", "data", "CME.DAT"),
        "rb",
    ).read()
    return ns["decode"](data)


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        return 1
    img = decode_border()
    vx0, vy0, vx1, vy1 = VIEW
    # Sample grid: every 2nd pixel of the 320x200 grid.
    import subprocess

    pts = []
    for y in range(0, H, 2):
        for x in range(0, W, 2):
            if vx0 <= x < vx1 and vy0 <= y < vy1:
                continue
            pts.append((x, y))
    xs = ",".join(str(p[0]) for p in pts)
    ys = ",".join(str(p[1]) for p in pts)
    # A full command line would exceed the Windows limit; use a script file.
    ps_path = os.path.join(os.path.dirname(__file__), "..", "target", "fixbuild", "border_diff_sample.ps1")
    ps = (
        "Add-Type -AssemblyName System.Drawing; "
        f"$b=[System.Drawing.Bitmap]::FromFile('{os.path.abspath(sys.argv[1])}'); "
        "$sx=$b.Width/320.0; $sy=$b.Height/200.0; "
        f"$xs='{xs}'.Split(','); $ys='{ys}'.Split(','); "
        "$out=@(); for($i=0;$i -lt $xs.Count;$i++){"
        "$c=$b.GetPixel([int]([double]$xs[$i]*$sx+0.5),[int]([double]$ys[$i]*$sy+0.5));"
        "$out+=($c.R -shl 16 -bor $c.G -shl 8 -bor $c.B)}; $b.Dispose(); $out -join ','"
    )
    os.makedirs(os.path.dirname(ps_path), exist_ok=True)
    with open(ps_path, "w") as f:
        f.write(ps)
    out = subprocess.run(
        ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", ps_path],
        capture_output=True,
        text=True,
    ).stdout.strip()
    got = [int(v) for v in out.split(",") if v]
    if len(got) != len(pts):
        print(f"sample count mismatch: got {len(got)} want {len(pts)}")
        return 1
    pal = [
        (0, 0, 0), (0, 0, 170), (0, 170, 0), (0, 170, 170),
        (170, 0, 0), (170, 0, 170), (170, 85, 0), (170, 170, 170),
        (85, 85, 85), (85, 85, 255), (85, 255, 85), (85, 255, 255),
        (255, 85, 85), (255, 85, 255), (255, 255, 85), (255, 255, 255),
    ]
    bad = 0
    per_row = {}
    for (x, y), g in zip(pts, got):
        idx = img[y * W + x]
        r, g2, b = pal[idx]
        gr, gg, gb = (g >> 16) & 255, (g >> 8) & 255, g & 255
        if abs(gr - r) > 24 or abs(gg - g2) > 24 or abs(gb - b) > 24:
            bad += 1
            per_row[y] = per_row.get(y, 0) + 1
    total = len(pts)
    print(f"mismatch {bad}/{total} ({100.0 * bad / total:.1f}%)")
    rows = sorted(per_row)
    line = []
    for r in range(0, H, 2):
        n = per_row.get(r, 0)
        line.append(f"{r}:{n}")
    print("per-row bad:", " ".join(line))


if __name__ == "__main__":
    sys.exit(main())
