"""Rebuild Palettes.ttf, a small color font, with the already-installed fontTools package; tests use the checked-in font.

Every letter is a square an em wide: its left half is painted in the palette's entry 0 and its right half in entry 1.
The palettes, by number:

0. red and lime, for no background in particular;
1. blue and yellow, for dark backgrounds;
2. maroon and navy, for light ones;
3. aqua and fuchsia, for both.
"""

from pathlib import Path

from fontTools.colorLib.builder import ColorPaletteType, buildCOLR, buildCPAL
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

LIGHT, DARK = 1, 2
PALETTES = [
    ([(1, 0, 0, 1), (0, 1, 0, 1)], 0),
    ([(0, 0, 1, 1), (1, 1, 0, 1)], DARK),
    ([(0.5, 0, 0, 1), (0, 0, 0.5, 1)], LIGHT),
    ([(0, 1, 1, 1), (1, 0, 1, 1)], LIGHT | DARK),
]
CHARS = [chr(c) for c in range(0x21, 0x7F)]


def box(left, right):
    pen = TTGlyphPen(None)
    pen.moveTo((left, 0))
    pen.lineTo((left, 1000))
    pen.lineTo((right, 1000))
    pen.lineTo((right, 0))
    pen.closePath()
    return pen.glyph()


def main():
    letters = {c: f"uni{ord(c):04X}" for c in CHARS}
    order = [".notdef", "space", "left", "right", *letters.values()]
    fb = FontBuilder(1000, isTTF=True)
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap({0x20: "space", **{ord(c): name for c, name in letters.items()}})
    glyphs = {name: box(0, 1000) for name in order}
    glyphs |= {"space": TTGlyphPen(None).glyph(), "left": box(0, 500), "right": box(500, 1000)}
    fb.setupGlyf(glyphs)
    fb.setupHorizontalMetrics({name: (1000, 500 if name == "right" else 0) for name in order})
    fb.setupHorizontalHeader(ascent=1000, descent=0)
    fb.setupOS2(sTypoAscender=1000, sTypoDescender=0, usWinAscent=1000, usWinDescent=0, sxHeight=1000, sCapHeight=1000)
    fb.setupNameTable({"familyName": "Ruin Palettes", "styleName": "Regular"})
    fb.setupPost()
    fb.font["COLR"] = buildCOLR({name: [("left", 0), ("right", 1)] for name in letters.values()}, version=0)
    fb.font["CPAL"] = buildCPAL([p for p, _ in PALETTES], [ColorPaletteType(t) for _, t in PALETTES])
    # The same bytes each time.
    fb.font["head"].created = fb.font["head"].modified = 0
    fb.font.recalcTimestamp = False
    fb.save(Path(__file__).parent / "Palettes.ttf")


if __name__ == "__main__":
    main()
