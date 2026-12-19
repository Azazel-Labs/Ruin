"""Rebuild Features.ttf with the already-installed fontTools package; tests use the checked-in font."""

from pathlib import Path

from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen


# Order fixes the private-use cmap: U+E000 + index selects the feature's output directly.
# Those characters are independent rendering oracles; they need no OpenType feature enabled.
SUBSTITUTIONS = [
    ("smcp", "a"), ("c2sc", "A"), ("pcap", "a"), ("c2pc", "A"),
    ("unic", "a"), ("titl", "A"), ("subs", "a"), ("sups", "a"),
    ("lnum", "0"), ("onum", "0"), ("pnum", "0"), ("tnum", "0"),
    ("frac", "0"), ("afrc", "0"), ("ordn", "0"), ("zero", "0"),
    ("jp78", "一"), ("jp83", "一"), ("jp90", "一"), ("jp04", "一"),
    ("smpl", "一"), ("trad", "一"), ("fwid", "一"), ("pwid", "一"),
    ("ruby", "一"), ("hist", "a"), ("liga", "fi"), ("clig", "fl"),
    ("dlig", "st"), ("hlig", "ct"), ("calt", "x"),
    ("cv01_1", "a"), ("cv01_2", "a"), ("ss01", "a"),
]


def build():
    chars = sorted(set(" AV" + "".join(text for _, text in SUBSTITUTIONS)))
    names = {c: f"uni{ord(c):04X}" for c in chars}
    order = [".notdef", *names.values(), *(f"alt_{tag}" for tag, _ in SUBSTITUTIONS)]
    font = FontBuilder(1000, isTTF=True)
    font.setupGlyphOrder(order)
    cmap = {ord(c): name for c, name in names.items()}
    cmap.update({0xE000 + i: f"alt_{tag}" for i, (tag, _) in enumerate(SUBSTITUTIONS)})
    font.setupCharacterMap(cmap)
    glyphs = {}
    for i, name in enumerate(order):
        pen = TTGlyphPen(None)
        if name != names[" "]:
            # Distinct rectangular silhouettes with equal advances expose substitutions that layout misses.
            width, height = 80 + (i % 9) * 40, 200 + (i // 9) * 70
            pen.moveTo((50, 0))
            pen.lineTo((50 + width, 0))
            pen.lineTo((50 + width, height))
            pen.lineTo((50, height))
            pen.closePath()
        glyphs[name] = pen.glyph()
    font.setupGlyf(glyphs)
    font.setupHorizontalMetrics({name: (600, 50) for name in order})
    font.setupHorizontalHeader(ascent=800, descent=-200)
    font.setupNameTable({
        "familyName": "Sprig Features", "styleName": "Regular",
        "uniqueFontIdentifier": "Sprig Features 1", "fullName": "Sprig Features",
        "psName": "SprigFeatures-Regular", "version": "Version 1.0",
    })
    font.setupOS2(sTypoAscender=800, sTypoDescender=-200, usWinAscent=800, usWinDescent=200)
    font.setupPost()
    features = ["languagesystem DFLT dflt;", "languagesystem latn dflt;", "languagesystem hani dflt;"]
    for tag, text in SUBSTITUTIONS:
        if tag.startswith("cv01_"):
            continue
        source = " ".join(names[c] for c in text)
        features.append(f"feature {tag} {{ sub {source} by alt_{tag}; }} {tag};")
    features.append(f"feature cv01 {{ sub {names['a']} from [alt_cv01_1 alt_cv01_2]; }} cv01;")
    features.append(f"feature kern {{ pos {names['A']} {names['V']} -200; }} kern;")
    addOpenTypeFeaturesFromString(font.font, "\n".join(features))
    font.font["head"].created = font.font["head"].modified = 3406620153
    font.font.recalcTimestamp = False
    font.save(Path(__file__).with_name("Features.ttf"))


if __name__ == "__main__":
    build()
