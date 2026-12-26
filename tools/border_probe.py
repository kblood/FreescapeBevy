#!/usr/bin/env python3
"""P1 probe (turn 19): decode CME.DAT border and locate the view-area rect.

Decodes with the verified 8bitBinImage semantics (RLE run/multi over four
EGA bit-planes), then prints ink profiles per column/row so the stone frame
edges and the inner (view) rectangle can be read off empirically.
"""
import sys

W, H = 320, 200


def decode(data: bytes) -> bytearray:
    pos = 2
    img = bytearray(W * H)

    def exec_cmd(column: int, bit: int) -> int:
        nonlocal pos
        u = data[pos]
        pos += 1
        if u >= 0x80:
            count = 257 - u
            single = True
        else:
            count = u + 1
            single = False
        first = data[pos]
        pos += 1
        col = column
        for i in range(count):
            pixel = first if (single or i == 0) else data[pos]
            if not single and i != 0:
                pos += 1
            for k in range(8):
                x = col + k
                if x >= W:
                    break
                if pixel & (0x80 >> k):
                    img[row * W + x] |= bit
            col += 8
        return 8 * count

    for row in range(H):
        bit = 1
        for _plane in range(4):
            pixels = 0
            while pixels < W:
                pixels += exec_cmd(pixels, bit)
            bit <<= 1
    return img


def main() -> None:
    path = sys.argv[1] if len(sys.argv) > 1 else "tests/data/CME.DAT"
    data = open(path, "rb").read()
    img = decode(data)
    col_ink = [0] * W
    row_ink = [0] * H
    for y in range(H):
        for x in range(W):
            if img[y * W + x]:
                col_ink[x] += 1
                row_ink[y] += 1
    # frame edges: columns/rows with lots of ink; view rect = inner low-ink span
    def first_last(profile, thresh):
        idx = [i for i, v in enumerate(profile) if v > thresh]
        return (idx[0], idx[-1]) if idx else (None, None)
    print("col ink first/last (>20):", first_last(col_ink, 20))
    print("row ink first/last (>20):", first_last(row_ink, 20))
    # inner rectangle: scan middle region for the contiguous low-ink band
    lo_c = hi_c = None
    for x in range(W):
        if col_ink[x] < 40 and 40 < x < W - 40:
            if lo_c is None:
                lo_c = x
            hi_c = x
    lo_r = hi_r = None
    for y in range(H):
        if row_ink[y] < 40 and 20 < y < H - 20:
            if lo_r is None:
                lo_r = y
            hi_r = y
    print("inner low-ink band: x", lo_c, "-", hi_c, " y", lo_r, "-", hi_r)
    # sample a few pixels inside and outside the candidate band
    if lo_c and lo_r:
        print("center pixel idx:", img[(H // 2) * W + W // 2])
        print("frame pixel (5,5) idx:", img[5 * W + 5])


if __name__ == "__main__":
    main()