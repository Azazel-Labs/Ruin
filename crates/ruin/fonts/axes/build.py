"""Rebuild Axes.ttf, a small variable font, with the already-installed fontTools package; tests use the checked-in font.

Every letter is a rectangle whose place and advance say where the font is in its design space, so a test tells which
axes were set from a box's width or a glyph's edges:

- `wdth` (50 to 200) is the advance: 500 at 100, 250 at 50 and 1000 at 200, the rectangle's right edge 50 short of it.
- `wght` (100 to 900) is the rectangle's bottom: 100 at 400, 0 at 900 and 160 at 100.
- `opsz` (8 to 72) is its left edge: 50 at 14, 0 at 8 and 200 at 72.
- `slnt` (-10 to 0) leans its top right by 100 at -10.
- `TALL` (0 to 100), an axis of the font's own, is its top: 700 at 0 and 900 at 100 (`x`: 500 and 700).

It has the features the tests of named alternates ask for too: `ss01`, `ss02`, `cv01`, `swsh`, `salt`, `ornm` and
`nalt` turn `a` into letters of other heights.
"""

from pathlib import Path

from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib.tables.TupleVariation import TupleVariation

AXES = [
    ("wght", 100, 400, 900, "Weight"),
    ("wdth", 50, 100, 200, "Width"),
    ("opsz", 8, 14, 72, "Optical size"),
    ("slnt", -10, 0, 0, "Slant"),
    ("TALL", 0, 0, 100, "Tallness"),
]
CHARS = [chr(c) for c in range(0x20, 0x7F)]
ALTERNATES = ["ss01", "ss02", "cv01.1", "cv01.2", "swsh.1", "swsh.2", "salt", "ornm", "nalt"]
# Each corner of the rectangle (bottom left, top left, top right, bottom right), then the four phantom points.
VARIATIONS = [
    ({"wdth": (-1, -1, 0)}, [(0, 0), (0, 0), (-250, 0), (-250, 0), (0, 0), (-250, 0), (0, 0), (0, 0)]),
    ({"wdth": (0, 1, 1)}, [(0, 0), (0, 0), (500, 0), (500, 0), (0, 0), (500, 0), (0, 0), (0, 0)]),
    ({"wght": (-1, -1, 0)}, [(0, 60), (0, 0), (0, 0), (0, 60), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ({"wght": (0, 1, 1)}, [(0, -100), (0, 0), (0, 0), (0, -100), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ({"opsz": (-1, -1, 0)}, [(-50, 0), (-50, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ({"opsz": (0, 1, 1)}, [(150, 0), (150, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ({"slnt": (-1, -1, 0)}, [(0, 0), (100, 0), (100, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ({"TALL": (0, 1, 1)}, [(0, 0), (0, 200), (0, 200), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]),
]


def rectangle(top):
    pen = TTGlyphPen(None)
    pen.moveTo((50, 100))
    pen.lineTo((50, top))
    pen.lineTo((450, top))
    pen.lineTo((450, 100))
    pen.closePath()
    return pen.glyph()


def main():
    names = {c: f"uni{ord(c):04X}" for c in CHARS}
    order = [".notdef", *names.values(), *(f"a.{tag}" for tag in ALTERNATES)]
    fb = FontBuilder(1000, isTTF=True)
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap({ord(c): name for c, name in names.items()})
    glyphs = {name: rectangle(500 if c.islower() else 700) for c, name in names.items()}
    glyphs[".notdef"] = rectangle(700)
    glyphs[names[" "]] = TTGlyphPen(None).glyph()
    glyphs.update({f"a.{tag}": rectangle(300 + 20 * i) for i, tag in enumerate(ALTERNATES)})
    fb.setupGlyf(glyphs)
    fb.setupHorizontalMetrics({name: (500, 0 if name == names[" "] else 50) for name in order})
    fb.setupHorizontalHeader(ascent=800, descent=-200)
    fb.setupOS2(
        sTypoAscender=800, sTypoDescender=-200, usWinAscent=800, usWinDescent=200, sxHeight=500, sCapHeight=700
    )
    fb.setupNameTable({"familyName": "Ruin Axes", "styleName": "Regular"})
    fb.setupPost()
    fb.setupFvar(
        AXES,
        [{"location": {"wght": 900, "wdth": 200, "opsz": 14, "slnt": 0, "TALL": 0}, "stylename": "Wide Heavy"}],
    )
    fb.setupGvar(
        {
            name: [
                TupleVariation(axes, blank_deltas(deltas) if name == names[" "] else deltas)
                for axes, deltas in VARIATIONS
            ]
            for name in order
        }
    )
    a = names["a"]
    fea = [f"feature {tag} {{ sub {a} by a.{tag}; }} {tag};" for tag in ("ss01", "ss02")]
    fea += [f"feature {tag} {{ sub {a} from [a.{tag}.1 a.{tag}.2]; }} {tag};" for tag in ("cv01", "swsh")]
    fea += [f"feature {tag} {{ sub {a} from [a.{tag}]; }} {tag};" for tag in ("salt", "ornm", "nalt")]
    addOpenTypeFeaturesFromString(fb.font, "languagesystem DFLT dflt;\nlanguagesystem latn dflt;\n" + "\n".join(fea))
    # The same bytes each time.
    fb.font["head"].created = fb.font["head"].modified = 0
    fb.font.recalcTimestamp = False
    fb.save(Path(__file__).parent / "Axes.ttf")


def blank_deltas(deltas):
    """The deltas of a glyph with no points: its phantom points' alone."""
    return deltas[4:]


if __name__ == "__main__":
    main()
