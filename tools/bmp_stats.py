#!/usr/bin/env python3
"""Programmatic visual verification for FreescapeBevy renders.

The agent model cannot see images, so "looking at" a render is impossible.
This tool extracts objective pixel statistics from a 24-bit BMP produced by
`freescape-engine --render-view`, so the agent can still verify its own work:
is the frame non-blank, are the right colours present, is the sky/ground
split where expected, are black openings detectable.

Usage:
    python tools/bmp_stats.py render.bmp
    python tools/bmp_stats.py render.bmp --bands 6
"""
import sys
import struct
from collections import Counter


def read_bmp(path):
    with open(path, "rb") as f:
        data = f.read()
    if data[0:2] != b"BM":
        raise ValueError(f"{path}: not a BMP")
    offset = struct.unpack("<I", data[10:14])[0]
    width = struct.unpack("<i", data[18:22])[0]
    height = struct.unpack("<i", data[22:26])[0]
    bpp = struct.unpack("<H", data[28:30])[0]
    if bpp != 24:
        raise ValueError(f"{path}: expected 24-bit BMP, got {bpp}-bit")
    bottom_up = height > 0
    height = abs(height)
    row_bytes = width * 3
    padded = (row_bytes + 3) // 4 * 4
    rows = []  # top-down
    for y in range(height):
        src_y = (height - 1 - y) if bottom_up else y
        base = offset + src_y * padded
        row = []
        for x in range(width):
            b = data[base + x * 3]
            g = data[base + x * 3 + 1]
            r = data[base + x * 3 + 2]
            row.append((r, g, b))
        rows.append(row)
    return width, height, rows


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    bands = 10
    if "--bands" in sys.argv:
        bands = int(sys.argv[sys.argv.index("--bands") + 1])
    path = args[0] if args else "render.bmp"

    width, height, rows = read_bmp(path)
    flat = [px for row in rows for px in row]
    total = len(flat)
    counter = Counter(flat)

    print(f"{path}: {width}x{height} = {total} px, {len(counter)} unique colours")
    print("top colours (R,G,B  count  pct):")
    for colour, count in counter.most_common(10):
        print(f"  {colour}  {count}  {100.0 * count / total:.1f}%")

    near_black = sum(1 for (r, g, b) in flat if r < 16 and g < 16 and b < 16)
    print(f"near-black px: {near_black} ({100.0 * near_black / total:.1f}%)")

    distinct = len(counter)
    verdict = "NON-BLANK (geometry present)" if distinct > 3 else "SUSPICIOUS (near-blank)"
    print(f"verdict: {verdict}")

    print(f"vertical brightness profile ({bands} bands, mean 0-255):")
    for band in range(bands):
        y0, y1 = band * height // bands, (band + 1) * height // bands
        vals = [(r + g + b) / 3 for row in rows[y0:y1] for (r, g, b) in row]
        avg = sum(vals) / len(vals) if vals else 0
        bar = "#" * int(avg / 8)
        print(f"  band {band} (y {y0:>3}-{y1:<3}): {avg:5.0f} {bar}")


if __name__ == "__main__":
    main()