"""Rebuild Emoji.ttf, a small color font, and Plain.ttf, the same characters without color, with the already-installed
fontTools package; tests use the checked-in fonts.

A glyph is a square from the baseline to 0.8 em up. Drawn as it should be, it's green (or blue, for the heart);
in the color of text that is red, or in the red an emoji's parts have on their own, a test sees it's broken.
Its palette for dark backgrounds has green in place of that red, its one for light backgrounds blue, and its second
stylistic set has the grin for the rocket.
"""

from pathlib import Path

from fontTools.colorLib.builder import ColorPaletteType, buildCOLR, buildCPAL
from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

GREEN, BLUE, RED = 0, 1, 2
TEXT = 0xFFFF

CHARS = {
    0x20: "space",
    0x31: "one",
    0x200D: "zwj",
    0x20E3: "keycap",
    0x26AB: "circle",
    0x2764: "heart",
    0xFE0F: "vs16",
    0x1F1EB: "f",
    0x1F1F7: "r",
    0x1F3FD: "tone",
    0x1F44D: "thumb",
    0x1F469: "woman",
    0x1F600: "grin",
    0x1F680: "rocket",
}
BLANK = ["space", "zwj", "vs16"]
COLORS = {
    "grin": GREEN,
    "heart": BLUE,
    "circle": TEXT,
    "one": RED,
    "keycap": RED,
    "f": RED,
    "r": RED,
    "tone": RED,
    "thumb": GREEN,
    "woman": RED,
    "rocket": RED,
    "astronaut": GREEN,
    "flag": GREEN,
    "keycap_one": GREEN,
    "thumb_tone": GREEN,
}
FEATURES = """
languagesystem DFLT dflt;
feature ccmp {
    sub woman zwj rocket by astronaut;
    sub f r by flag;
    sub one vs16 keycap by keycap_one;
    sub thumb tone by thumb_tone;
    sub heart vs16 by heart;
} ccmp;
feature ss02 {
    sub rocket by grin;
} ss02;
"""


def square(size):
    pen = TTGlyphPen(None)
    if size:
        pen.moveTo((0, 0))
        pen.lineTo((0, size))
        pen.lineTo((size, size))
        pen.lineTo((size, 0))
        pen.closePath()
    return pen.glyph()


def build(color):
    order = [".notdef", *CHARS.values(), "astronaut", "flag", "keycap_one", "thumb_tone"]
    fb = FontBuilder(1000, isTTF=True)
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap(CHARS)
    fb.setupGlyf({name: square(0 if name in BLANK or name == ".notdef" else 800) for name in order})
    advance = {name: (0 if name in ("zwj", "vs16") else 1000, 0) for name in order}
    fb.setupHorizontalMetrics(advance)
    fb.setupHorizontalHeader(ascent=900, descent=-200)
    fb.setupOS2(sTypoAscender=900, sTypoDescender=-200, usWinAscent=900, usWinDescent=200)
    name = "Ruin Test Emoji" if color else "Ruin Test Plain"
    fb.setupNameTable({"familyName": name, "styleName": "Regular"})
    fb.setupPost()
    if color:
        fb.font["COLR"] = buildCOLR({name: [(name, color)] for name, color in COLORS.items()}, version=0)
        green, blue, red = (0.0, 170 / 255, 0.0, 1.0), (0.0, 0.0, 1.0, 1.0), (1.0, 0.0, 0.0, 1.0)
        fb.font["CPAL"] = buildCPAL(
            [(green, blue, red), (green, blue, green), (green, blue, blue)],
            [
                ColorPaletteType(0),
                ColorPaletteType.USABLE_WITH_DARK_BACKGROUND,
                ColorPaletteType.USABLE_WITH_LIGHT_BACKGROUND,
            ],
        )
        addOpenTypeFeaturesFromString(fb.font, FEATURES)
    # The same bytes each time.
    fb.font["head"].created = fb.font["head"].modified = 0
    fb.font.recalcTimestamp = False
    fb.save(Path(__file__).parent / ("Emoji.ttf" if color else "Plain.ttf"))


if __name__ == "__main__":
    build(True)
    build(False)
