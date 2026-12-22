#!/usr/bin/env python3
"""Makes assets/text.ttf and assets/text-bold.ttf: Noto Sans with Latin, Greek and Cyrillic only.

Needs fontTools. Run:
  python3 assets/build-text-font.py path/to/NotoSans-Regular.ttf
  python3 assets/build-text-font.py path/to/NotoSans-Bold.ttf

Noto Sans carries a heavy hinting program, and iced runs it again for every line of text
on every frame: that was a third of all CPU time while scrolling. Here the program is gone.
The license is in assets/text-font-license.txt.
"""

import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables.ttProgram import Program

FAMILY = "151W Sans"
LETTERS = (
    "U+0020-007E,U+00A0-024F,U+0259,U+02B0-02FF,U+0300-036F,U+0370-03FF,U+0400-052F,"
    "U+1E00-1EFF,U+2000-209F,U+20A0-20BF,U+2100-214F,U+2190-2199,U+2212,U+FB01-FB02,U+FFFD"
)


def keep_letters(font):
    options = subset.Options(hinting=False, notdef_outline=True)
    options.layout_features = ["kern", "mark", "mkmk", "ccmp", "locl", "liga"]
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=subset.parse_unicodes(LETTERS))
    subsetter.subset(font)


def add_empty_hinting(font):
    """With no program at all the renderer computes its own hints, which is slow too."""
    font["prep"] = newTable("prep")
    font["prep"].program = Program()
    font["prep"].program.fromAssembly(["PUSHW[]", "511", "SCANCTRL[]", "PUSHB[]", "4", "SCANTYPE[]"])


def rename(font, style):
    """Own name, so the installed Noto Sans is never picked instead."""
    names = {1: FAMILY, 2: style, 4: FAMILY, 6: FAMILY.replace(" ", "-")}
    if style != "Regular":
        names[4] += f" {style}"
        names[6] += f"-{style}"
    table = font["name"]
    table.names = [record for record in table.names if record.nameID in (0, 13, 14)]
    for name_id, text in names.items():
        table.setName(text, name_id, 3, 1, 0x409)


def main():
    font = TTFont(sys.argv[1])
    is_bold = font["OS/2"].usWeightClass >= 700
    keep_letters(font)
    add_empty_hinting(font)
    rename(font, "Bold" if is_bold else "Regular")
    font.save(Path(__file__).with_name("text-bold.ttf" if is_bold else "text.ttf"))


if __name__ == "__main__":
    main()
