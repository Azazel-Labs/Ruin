"""Builds Vertical.ttf, the font the tests of vertical text use: see README.md. Needs fontTools."""

from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

UPEM, ASCENT, DESCENT = 1000, 880, -120


def box(x0, y0, x1, y1):
    pen = TTGlyphPen(None)
    pen.moveTo((x0, y0))
    pen.lineTo((x0, y1))
    pen.lineTo((x1, y1))
    pen.lineTo((x1, y0))
    pen.closePath()
    return pen.glyph()


# Name: its character, how wide it is, how tall it is, and its ink.
GLYPHS = {
    ".notdef": (None, 1000, 1000, (100, 0, 900, 700)),
    "space": (" ", 300, 1000, None),
    "A": ("A", 700, 1000, (50, 0, 650, 700)),
    "I": ("I", 300, 1000, (100, 0, 200, 700)),
    "V": ("V", 700, 1000, (50, 0, 650, 700)),
    "one": ("1", 600, 1000, (100, 0, 500, 700)),
    "two": ("2", 600, 1000, (100, 0, 500, 700)),
    "han": ("\u5263", 1000, 1000, (50, -70, 950, 830)),
    "a": ("\u3042", 1000, 1000, (50, -70, 950, 830)),
    # At the bottom of its cell across, and at the top right of it down.
    "yo": ("\u3087", 1000, 1000, (200, -70, 800, 500)),
    "yo.vert": (None, 1000, 1000, (350, 130, 950, 700)),
    "stop": ("\u3002", 1000, 1000, (50, -70, 300, 180)),
    "stop.vert": (None, 1000, 1000, (700, 580, 950, 830)),
    # Half as tall as the rest, down the line.
    "corner": ("\u300c", 1000, 1000, (600, -70, 950, 830)),
    "corner.vert": (None, 1000, 500, (50, 0, 950, 300)),
    "dash": ("\u30fc", 1000, 1000, (100, 340, 900, 420)),
    "dash.vert": (None, 1000, 1000, (460, -20, 540, 780)),
    # Brackets with no form for vertical lines.
    "paren": ("\uff08", 1000, 1000, (650, -70, 950, 830)),
    "one.hwid": (None, 500, 1000, (100, 0, 400, 700)),
    "two.hwid": (None, 500, 1000, (100, 0, 400, 700)),
}

FEATURES = """
languagesystem DFLT dflt;
languagesystem kana dflt;
languagesystem hani dflt;
feature vert { sub yo by yo.vert; sub stop by stop.vert; sub corner by corner.vert; sub dash by dash.vert; } vert;
feature hwid { sub one by one.hwid; sub two by two.hwid; } hwid;
feature kern { pos A V -200; } kern;
"""


def main():
    names = list(GLYPHS)
    fb = FontBuilder(UPEM, isTTF=True)
    fb.setupGlyphOrder(names)
    fb.setupCharacterMap({ord(c): n for n, (c, *_) in GLYPHS.items() if c})
    fb.setupGlyf({n: box(*ink) if ink else TTGlyphPen(None).glyph() for n, (_, _, _, ink) in GLYPHS.items()})
    fb.setupHorizontalMetrics({n: (w, ink[0] if ink else 0) for n, (_, w, _, ink) in GLYPHS.items()})
    fb.setupHorizontalHeader(ascent=ASCENT, descent=DESCENT)
    # Each glyph's top is an ascent above its baseline, but the half as tall one's, which is at 400.
    top = lambda tall: ASCENT if tall == UPEM else 400
    fb.setupVerticalMetrics({n: (t, top(t) - ink[3] if ink else 0) for n, (_, _, t, ink) in GLYPHS.items()})
    fb.setupVerticalHeader(ascent=500, descent=-500)
    fb.setupNameTable({"familyName": "Ruin Vertical", "styleName": "Regular"})
    fb.setupOS2(sTypoAscender=ASCENT, sTypoDescender=DESCENT, usWinAscent=ASCENT, usWinDescent=-DESCENT)
    fb.setupPost()
    fb.addOpenTypeFeatures(FEATURES)
    # The same bytes each time.
    fb.font["head"].created = fb.font["head"].modified = 0
    fb.font.recalcTimestamp = False
    fb.save(Path(__file__).with_name("Vertical.ttf"))


if __name__ == "__main__":
    main()
