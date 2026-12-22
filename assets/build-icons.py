#!/usr/bin/env python3
"""Draws the app icons and saves them as a small font: assets/icons.ttf.

Run after changing an icon: python3 assets/build-icons.py (needs fontTools).
Every icon lives on a 24x24 grid, y goes down. The codes must match src/ui/icons.rs.
"""

import math
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

GRID = 24
SCALE = 40
EM = GRID * SCALE
STROKE = 2
FIRST_CODE = 0xE000


def area(points):
    pairs = zip(points, points[1:] + points[:1])
    return sum(x1 * y2 - x2 * y1 for (x1, y1), (x2, y2) in pairs)


def fill(points):
    """One contour. All contours turn the same way, so overlapping ones merge."""
    return [points if area(points) > 0 else points[::-1]]


def arc(cx, cy, radius, start=0, end=360, steps=24):
    angles = [math.radians(start + (end - start) * i / steps) for i in range(steps + 1)]
    return [(cx + radius * math.cos(a), cy + radius * math.sin(a)) for a in angles]


def disc(cx, cy, radius, steps=14):
    return fill(arc(cx, cy, radius, steps=steps)[:-1])


def line(*points, width=STROKE):
    half = width / 2
    shapes = []
    for (x1, y1), (x2, y2) in zip(points, points[1:]):
        length = math.hypot(x2 - x1, y2 - y1)
        if length == 0:
            continue
        dx, dy = (y1 - y2) / length * half, (x2 - x1) / length * half
        shapes += fill([(x1 + dx, y1 + dy), (x2 + dx, y2 + dy), (x2 - dx, y2 - dy), (x1 - dx, y1 - dy)])
    for x, y in points:
        shapes += disc(x, y, half)
    return shapes


def ring(cx, cy, radius):
    return line(*arc(cx, cy, radius))


def solid(*points):
    """Filled shape with slightly rounded corners."""
    return fill(list(points)) + line(*points, points[0], width=1.2)


def rect(x1, y1, x2, y2):
    return solid((x1, y1), (x2, y1), (x2, y2), (x1, y2))


def curve(start, control1, control2, end, steps=10):
    """Cubic Bezier curve without its last point."""
    points = []
    for i in range(steps):
        t = i / steps
        weights = ((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t**2 * (1 - t), t**3)
        corners = (start, control1, control2, end)
        points.append(tuple(sum(w * c[axis] for w, c in zip(weights, corners)) for axis in (0, 1)))
    return points


HEART = (
    curve((12, 21), (5, 16), (3, 12), (3, 8.5))
    + curve((3, 8.5), (3, 3), (10, 2), (12, 7))
    + curve((12, 7), (14, 2), (21, 3), (21, 8.5))
    + curve((21, 8.5), (21, 12), (19, 16), (12, 21))
)


def gear():
    teeth = []
    for i in range(8):
        a = math.radians(45 * i)
        teeth += line(
            (12 + 7 * math.cos(a), 12 + 7 * math.sin(a)),
            (12 + 8.8 * math.cos(a), 12 + 8.8 * math.sin(a)),
            width=3,
        )
    return ring(12, 12, 6.6) + ring(12, 12, 2.6) + teeth


REPEAT = (
    line((17, 3), (21, 7), (17, 11))
    + line((3, 11), (3, 7), (21, 7))
    + line((7, 21), (3, 17), (7, 13))
    + line((21, 13), (21, 17), (3, 17))
)

ICONS = [
    ("play", fill([(7, 4), (20, 12), (7, 20)]) + line((7, 4), (20, 12), (7, 20), (7, 4))),
    ("pause", rect(7, 5.5, 9.4, 18.5) + rect(14.6, 5.5, 17, 18.5)),
    ("next", line((6, 5), (16, 12), (6, 19), (6, 5)) + line((18, 5), (18, 19))),
    ("previous", line((18, 5), (8, 12), (18, 19), (18, 5)) + line((6, 5), (6, 19))),
    (
        "shuffle",
        line((3, 7), (7, 7), (17, 17), (21, 17)) + line((3, 17), (7, 17), (17, 7), (21, 7)),
    ),
    ("repeat", REPEAT),
    ("repeat_one", REPEAT + line((10.9, 10.6), (12.4, 9.8), (12.4, 14.2), width=1.7)),
    ("heart", fill(HEART) + line(*HEART, HEART[0])),
    ("heart_outline", line(*HEART, HEART[0])),
    (
        "queue",
        line((4, 6), (20, 6))
        + line((4, 11), (12.5, 11))
        + line((4, 16), (12.5, 16))
        + line((18, 12), (18, 20))
        + line((14, 16), (22, 16)),
    ),
    ("plus", line((12, 5), (12, 19)) + line((5, 12), (19, 12))),
    ("remove", ring(12, 12, 8.6) + line((8, 12), (16, 12))),
    ("dots", disc(5.5, 12, 1.8) + disc(12, 12, 1.8) + disc(18.5, 12, 1.8)),
    ("search", ring(11, 11, 7) + line((16, 16), (21, 21))),
    (
        "home",
        line((3, 11), (12, 3), (21, 11), (21, 21), (3, 21), (3, 11)),
    ),
    ("back", line((15, 5), (8, 12), (15, 19))),
    ("forward", line((9, 5), (16, 12), (9, 19))),
    ("close", line((6, 6), (18, 18)) + line((18, 6), (6, 18))),
    ("settings", gear()),
    (
        "volume",
        line((4, 9), (8, 9), (13, 5), (13, 19), (8, 15), (4, 15), (4, 9))
        + line(*arc(14.4, 12, 4, -48, 48, 8)),
    ),
    (
        "open",
        line((14, 4), (20, 4), (20, 10))
        + line((20, 4), (11, 13))
        + line((10, 6), (4.8, 6), (4.8, 19.2), (18, 19.2), (18, 14)),
    ),
    ("person", ring(12, 8.2, 3.9) + line(*arc(12, 20.2, 7.4, 180, 360, 16))),
    ("power", line((12, 3.5), (12, 12)) + line(*arc(12, 13, 7.6, -52, 232, 24))),
    (
        "pin",
        solid((8.5, 3.5), (15.5, 3.5), (14.6, 9.4), (17.6, 13.8), (6.4, 13.8), (9.4, 9.4))
        + line((12, 13.8), (12, 20.6)),
    ),
]


def glyph(shapes):
    pen = TTGlyphPen(None)
    for shape in shapes:
        points = [(round(x * SCALE), round((GRID - y) * SCALE)) for x, y in shape]
        pen.moveTo(points[0])
        for point in points[1:]:
            pen.lineTo(point)
        pen.closePath()
    return pen.glyph()


def main():
    names = [".notdef"] + [name for name, _ in ICONS]
    glyphs = {name: glyph(shapes) for name, shapes in ICONS}
    glyphs[".notdef"] = glyph([])
    font = FontBuilder(EM, isTTF=True)
    font.setupGlyphOrder(names)
    font.setupCharacterMap({FIRST_CODE + i: name for i, (name, _) in enumerate(ICONS)})
    font.setupGlyf(glyphs)
    font.setupHorizontalMetrics({name: (EM, glyphs[name].xMin if glyphs[name].numberOfContours else 0) for name in names})
    font.setupHorizontalHeader(ascent=EM, descent=0)
    # Without psName the app silently ignores the font.
    font.setupNameTable({"familyName": "151W Icons", "styleName": "Regular", "psName": "151W-Icons"})
    font.setupOS2(sTypoAscender=EM, sTypoDescender=0, sTypoLineGap=0, usWinAscent=EM, usWinDescent=0)
    font.setupPost(keepGlyphNames=False)
    font.save(Path(__file__).with_name("icons.ttf"))


if __name__ == "__main__":
    main()
