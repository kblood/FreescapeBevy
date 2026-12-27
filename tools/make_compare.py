#!/usr/bin/env python3
"""Rebuild docs/spot-compare.html from shots/{scummvm,ours}_<spot>.png.

Usage: python tools/make_compare.py [outdir]
Each spot in tools/spots.txt becomes one row: ScummVM left, ours right.
"""
import base64
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SHOTS = os.path.join(ROOT, "shots")
SPOTS = os.path.join(ROOT, "tools", "spots.txt")
OUT = os.path.join(ROOT, "docs", "spot-compare.html")


def main() -> None:
    outdir = sys.argv[1] if len(sys.argv) > 1 else SHOTS
    spots = []
    with open(SPOTS, encoding="utf-8") as fh:
        for line in fh:
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            spots.append(line.split()[0])
    def diff_pct(pa: str, pb: str) -> float:
        """Mean absolute pixel difference at 160x100 after downscale."""
        from PIL import Image
        a = Image.open(pa).convert("RGB").resize((160, 100))
        b = Image.open(pb).convert("RGB").resize((160, 100))
        pa_, pb_ = a.load(), b.load()
        tot = 0
        for y in range(100):
            for x in range(160):
                ca = pa_[x, y]
                cb = pb_[x, y]
                tot += abs(ca[0] - cb[0]) + abs(ca[1] - cb[1]) + abs(ca[2] - cb[2])
        return tot / (160 * 100 * 3) * 100.0 / 255.0

    def data_uri(path: str) -> str:
        # Self-contained page: images are embedded as base64 data URIs, so
        # the single HTML file renders on any machine (no repo, no server,
        # no relative ../shots/ paths).
        with open(path, "rb") as fh:
            return "data:image/png;base64," + base64.b64encode(fh.read()).decode()

    rows = []
    for name in spots:
        a = os.path.join(outdir, f"scummvm_{name}.png")
        b = os.path.join(outdir, f"ours_{name}.png")
        if not (os.path.exists(a) and os.path.exists(b)):
            print(f"skip {name}: missing capture")
            continue
        d = diff_pct(a, b)
        rows.append(
            f"""
    <section>
      <h2>{name} — pixel-diff {d:.1f}%</h2>
      <div class="pair">
        <figure><figcaption>ScummVM</figcaption><img src="{data_uri(a)}" alt="scummvm {name}"></figure>
        <figure><figcaption>FreescapeBevy</figcaption><img src="{data_uri(b)}" alt="ours {name}"></figure>
      </div>
    </section>"""
        )
    html = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Castle Master - spot parity compare</title>
<style>
  body {{ font-family: sans-serif; margin: 16px; }}
  h1 {{ font-size: 18px; }}
  section {{ margin-bottom: 24px; }}
  h2 {{ font-size: 14px; margin: 8px 0; }}
  .pair {{ display: flex; gap: 12px; flex-wrap: wrap; }}
  figure {{ margin: 0; }}
  figcaption {{ font-size: 12px; margin-bottom: 4px; }}
  img {{ width: 480px; image-rendering: pixelated; border: 1px solid #555; }}
</style>
</head>
<body>
<h1>Castle Master - 6 spot parity (ScummVM headless vs FreescapeBevy)</h1>{''.join(rows)}
</body>
</html>
"""
    with open(OUT, "w", encoding="utf-8") as fh:
        fh.write(html)
    print(f"wrote {OUT} with {len(rows)} pairs")


if __name__ == "__main__":
    main()
