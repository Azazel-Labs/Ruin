"""Imports Taffy's browser-measured layout fixtures into conform/taffy.

Usage: python scripts/import-taffy-fixtures.py <taffy checkout>

Taffy (MIT, see conform/taffy/LICENSE) keeps an HTML page per test under test_fixtures/<group>/ and, under
tests/xml/<group>/, the layout Chrome gave each page's #test-root in four variants (border-box or content-box,
ltr or rtl). This copies the pages as they are, and their base style sheet without its rule for the width of
Chrome's scrollbars, which `ruin-conform` sets itself, and turns the XML into one line per
variant in conform/taffy/expected/<group>.txt:

    <test>__<variant> <rounded 0|1> <box>

where a box is `x,y,w,h` (relative to its containing block, as the fixtures measure it) followed by its children
in brackets, `[<box> <box> ...]`, when it has any. The pages conform/taffy/own.txt lists are Ruin's own, measured with
scripts/measure-fixtures.py: they stay.
"""

import os
import re
import shutil
import sys
import xml.etree.ElementTree as ET

src = sys.argv[1]
here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "..", "conform", "taffy")

# Ruin's own pages, measured by scripts/measure-fixtures.py, are kept: their pages and lines, by group.
own = {}
own_list = os.path.join(out, "own.txt")
for line in open(own_list, encoding="utf-8").read().split() if os.path.exists(own_list) else []:
    g, t = line.split("/")
    page = open(os.path.join(out, "test_fixtures", g, t + ".html"), encoding="utf-8").read()
    kept = [l for l in open(os.path.join(out, "expected", g + ".txt"), encoding="utf-8").read().splitlines()
            if l.split("__")[0] == t]
    own.setdefault(g, []).append((t, page, kept))

for sub in ["test_fixtures", "expected", "scripts"]:
    shutil.rmtree(os.path.join(out, sub), ignore_errors=True)
os.makedirs(os.path.join(out, "scripts", "gentest"))
sheet = open(os.path.join(src, "scripts", "gentest", "test_base_style.css"), encoding="utf-8").read()
sheet, bars = re.subn(r"(/\*[^*]*\*/\s*)?::-webkit-scrollbar\s*\{[^}]*\}\s*", "", sheet)
assert bars == 1, "the rule for the scrollbars isn't as it was"
with open(os.path.join(out, "scripts", "gentest", "test_base_style.css"), "w", encoding="utf-8", newline="\n") as w:
    w.write(sheet)
shutil.copy(os.path.join(src, "LICENSE"), os.path.join(out, "LICENSE"))


def num(v):
    f = float(v)
    return str(int(f)) if f == int(f) else repr(f)


def box(node):
    s = ",".join(num(node.get(k)) for k in ["x", "y", "width", "height"])
    kids = [box(c) for c in node if c.tag == "node"]
    return s + ("[" + " ".join(kids) + "]" if kids else "")


groups = sorted(os.listdir(os.path.join(src, "test_fixtures")))
os.makedirs(os.path.join(out, "expected"))
total = 0
for g in groups:
    shutil.copytree(os.path.join(src, "test_fixtures", g), os.path.join(out, "test_fixtures", g))
    xml_dir = os.path.join(src, "tests", "xml", g)
    lines = []
    for f in sorted(os.listdir(xml_dir)):
        test = ET.parse(os.path.join(xml_dir, f)).getroot()
        rounded = "0" if test.get("use-rounding") == "false" else "1"
        root = test.find("expectations").find("node")
        lines.append(f"{test.get('name')} {rounded} {box(root)}")
    for t, page, kept in own.get(g, []):
        with open(os.path.join(out, "test_fixtures", g, t + ".html"), "w", encoding="utf-8", newline="\n") as w:
            w.write(page)
        lines += kept
    lines.sort()
    with open(os.path.join(out, "expected", g + ".txt"), "w", encoding="utf-8", newline="\n") as w:
        w.write("\n".join(lines) + "\n")
    total += len(lines)
    print(f"{g}: {len(os.listdir(os.path.join(src, 'test_fixtures', g)))} pages, {len(lines)} cases")
print(f"{total} cases")
