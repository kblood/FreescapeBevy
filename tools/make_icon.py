"""Generate the EGA-style Castle Master icon (tools/castlemaster-icon.png).

64x64 pixel art upscaled 4x with nearest-neighbour → 256x256 PNG.
Palette: classic EGA (black sky, yellow moon, grey castle, brown gate).
"""
from PIL import Image

W = H = 64
SCALE = 4

# EGA-ish palette
BLACK = (0, 0, 0)
BLUE = (0, 0, 170)
DARK_GRAY = (85, 85, 85)
GRAY = (170, 170, 170)
LIGHT_GRAY = (85, 85, 85)
BROWN = (170, 83, 0)
YELLOW = (255, 255, 85)
GREEN = (0, 170, 0)
DARK_GREEN = (0, 85, 0)
RED = (170, 0, 0)

px = [[BLACK] * W for _ in range(H)]


def rect(x0, y0, x1, y1, c):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            if 0 <= x < W and 0 <= y < H:
                px[y][x] = c


def circle(cx, cy, r, c):
    for y in range(cy - r, cy + r + 1):
        for x in range(cx - r, cx + r + 1):
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r:
                if 0 <= x < W and 0 <= y < H:
                    px[y][x] = c


# Sky: black night with a few stars
for i, (sx, sy) in enumerate([(6, 5), (14, 11), (25, 4), (38, 8), (58, 6), (50, 18), (9, 22)]):
    px[sy][sx] = GRAY if i % 2 else YELLOW

# Moon
circle(50, 10, 5, YELLOW)
circle(52, 9, 4, BLACK)  # crescent bite

# Ground
rect(0, 52, W - 1, H - 1, DARK_GREEN)
rect(0, 52, W - 1, 52, GREEN)

# Central keep
rect(22, 22, 41, 51, GRAY)
rect(22, 22, 22, 51, DARK_GRAY)
rect(41, 22, 41, 51, DARK_GRAY)
# Keep crenellations
for x in range(22, 42, 4):
    rect(x, 19, x + 1, 21, GRAY)

# Side towers
for tx in (12, 45):
    rect(tx, 16, tx + 7, 51, GRAY)
    rect(tx, 16, tx, 51, DARK_GRAY)
    rect(tx + 7, 16, tx + 7, 51, DARK_GRAY)
    for x in range(tx, tx + 8, 3):
        rect(x, 13, x + 1, 15, GRAY)
    # Tower window
    rect(tx + 3, 22, tx + 4, 25, BLACK)

# Keep windows + banner
rect(27, 27, 28, 31, BLACK)
rect(35, 27, 36, 31, BLACK)
rect(30, 16, 33, 21, RED)  # banner
rect(31, 12, 32, 16, DARK_GRAY)  # pole
rect(32, 12, 35, 13, RED)  # flag

# Gate: arch + door
for y in range(38, 52):
    half = 4 if y >= 42 else int(((42 - y) ** 2) ** 0.5) + 3
    rect(32 - half, y, 31 + half, y, BROWN)
rect(32, 44, 32, 51, BLACK)  # door seam

img = Image.new("RGB", (W * SCALE, H * SCALE))
for y in range(H):
    for x in range(W):
        img.paste(px[y][x], (x * SCALE, y * SCALE, (x + 1) * SCALE, (y + 1) * SCALE))
img.save("tools/castlemaster-icon.png")
print("icon written: tools/castlemaster-icon.png", img.size)