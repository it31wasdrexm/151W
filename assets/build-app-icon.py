#!/usr/bin/env python3
"""Draws the app icon, a white cat in headphones on black: assets/icon.svg, icon.png, icon.ico.

Run after changing the icon: python3 assets/build-app-icon.py (needs Pillow).
Every shape lives on a 1024x1024 canvas, y goes down. The SVG and the pictures use the same shapes.
"""

import math
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 1024
CORNER = 224
SUPERSAMPLE = 4
PNG_PX = 512
ICO_SIZES = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (256, 256)]

BLACK = "#000"
WHITE = "#fff"

HEAD = (512, 602, 236, 206)  # center x, center y, radius x, radius y
LEFT_EAR = [(302, 560), (318, 272), (468, 440)]  # corners before rounding
EAR_ROUND = 22
EYES = [(440, 612), (584, 612)]
EYE = (25, 33)
NOSE = [(488, 672), (536, 672), (512, 700)]
BAND = (512, 615, 246)  # center x, center y, radius
BAND_FROM, BAND_TO = 190, 350  # degrees, clockwise from the right
BAND_WIDTH = 46
GAP = 22  # black line between shapes that touch
CUP = (104, 184, 48)  # width, height, corner
CUPS_Y = 650


def mirror(points):
    return [(SIZE - x, y) for x, y in points]


def band_point(angle):
    cx, cy, r = BAND
    a = math.radians(angle)
    return cx + r * math.cos(a), cy + r * math.sin(a)


def cups():
    width, height, _ = CUP
    cx, _, r = BAND
    result = []
    for x in (cx - r, cx + r):
        result.append((x - width / 2, CUPS_Y - height / 2, x + width / 2, CUPS_Y + height / 2))
    return result


def ears():
    return [LEFT_EAR, mirror(LEFT_EAR)]


# ---------- picture ----------

def draw_picture():
    s = SUPERSAMPLE
    big = Image.new("RGBA", (SIZE * s, SIZE * s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(big)

    def box(x1, y1, x2, y2):
        return [x1 * s, y1 * s, x2 * s, y2 * s]

    def circle(center, radius, color):
        x, y = center
        draw.ellipse(box(x - radius, y - radius, x + radius, y + radius), fill=color)

    def arc(width, color):
        cx, cy, r = BAND
        draw.arc(box(cx - r - width / 2, cy - r - width / 2, cx + r + width / 2, cy + r + width / 2),
                 BAND_FROM, BAND_TO, fill=color, width=round(width * s))
        for angle in (BAND_FROM, BAND_TO):
            circle(band_point(angle), width / 2, color)

    draw.rounded_rectangle(box(0, 0, SIZE, SIZE), radius=CORNER * s, fill=BLACK)
    # Head and ears.
    # Ears: a triangle with a thick outline and round corners.
    for ear in ears():
        draw.polygon([(x * s, y * s) for x, y in ear], fill=WHITE)
        draw.line([(x * s, y * s) for x, y in ear + ear[:1]], fill=WHITE, width=EAR_ROUND * 2 * s)
        for corner in ear:
            circle(corner, EAR_ROUND, WHITE)
    cx, cy, rx, ry = HEAD
    draw.ellipse(box(cx - rx, cy - ry, cx + rx, cy + ry), fill=WHITE)
    for eye in EYES:
        x, y = eye
        draw.ellipse(box(x - EYE[0], y - EYE[1], x + EYE[0], y + EYE[1]), fill=BLACK)
    draw.polygon([(x * s, y * s) for x, y in NOSE], fill=BLACK)
    # Headphones: a black outline first, so they stand out from the head.
    arc(BAND_WIDTH + GAP * 2, BLACK)
    arc(BAND_WIDTH, WHITE)
    _, _, corner = CUP
    for x1, y1, x2, y2 in cups():
        draw.rounded_rectangle(box(x1 - GAP, y1 - GAP, x2 + GAP, y2 + GAP), radius=(corner + GAP) * s, fill=BLACK)
        draw.rounded_rectangle(box(x1, y1, x2, y2), radius=corner * s, fill=WHITE)
    return big.resize((SIZE, SIZE), Image.LANCZOS)


# ---------- svg ----------

def svg():
    def points(shape):
        return " ".join(f"{x:.0f},{y:.0f}" for x, y in shape)

    def arc_path():
        (x1, y1), (x2, y2) = band_point(BAND_FROM), band_point(BAND_TO)
        r = BAND[2]
        return f"M{x1:.0f} {y1:.0f}A{r} {r} 0 0 1 {x2:.0f} {y2:.0f}"

    lines = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">',
        "  <!-- Иконка 151W: белый котик в наушниках на чёрном фоне. Рисует assets/build-app-icon.py. -->",
        f'  <rect width="{SIZE}" height="{SIZE}" rx="{CORNER}" fill="{BLACK}"/>',
    ]
    for ear in ears():
        lines.append(f'  <polygon points="{points(ear)}" fill="{WHITE}" stroke="{WHITE}" '
                     f'stroke-width="{EAR_ROUND * 2}" stroke-linejoin="round"/>')
    cx, cy, rx, ry = HEAD
    lines.append(f'  <ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="{WHITE}"/>')
    for x, y in EYES:
        lines.append(f'  <ellipse cx="{x}" cy="{y}" rx="{EYE[0]}" ry="{EYE[1]}" fill="{BLACK}"/>')
    lines.append(f'  <polygon points="{points(NOSE)}" fill="{BLACK}"/>')
    for width, color in ((BAND_WIDTH + GAP * 2, BLACK), (BAND_WIDTH, WHITE)):
        lines.append(f'  <path d="{arc_path()}" fill="none" stroke="{color}" stroke-width="{width}" stroke-linecap="round"/>')
    _, _, corner = CUP
    for x1, y1, x2, y2 in cups():
        lines.append(f'  <rect x="{x1 - GAP:.0f}" y="{y1 - GAP:.0f}" width="{x2 - x1 + GAP * 2:.0f}" '
                     f'height="{y2 - y1 + GAP * 2:.0f}" rx="{corner + GAP}" fill="{BLACK}"/>')
        lines.append(f'  <rect x="{x1:.0f}" y="{y1:.0f}" width="{x2 - x1:.0f}" height="{y2 - y1:.0f}" '
                     f'rx="{corner}" fill="{WHITE}"/>')
    lines.append("</svg>")
    return "\n".join(lines) + "\n"


def main():
    here = Path(__file__).parent
    picture = draw_picture()
    picture.resize((PNG_PX, PNG_PX), Image.LANCZOS).save(here / "icon.png", optimize=True)
    picture.save(here / "icon.ico", sizes=ICO_SIZES)
    (here / "icon.svg").write_text(svg(), encoding="utf-8")


if __name__ == "__main__":
    main()
