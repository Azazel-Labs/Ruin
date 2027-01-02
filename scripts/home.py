#!/usr/bin/env python3
"""Makes the front page of Ruin's site, from home/index.html and what's on the site already.

    python3 scripts/home.py site   # once the notes, the docs and the standards report are there, and before scripts/menu.py

It fills in the page's {{WORDS}}: the newest three releases with illustrated notes, how many of the web standards' tests pass
(conform/badge.json), and links. The Bench workflow draws the chart that the README and front page share.

Its clips and pictures aren't in the repository: one commit in a reference of its own, refs/media/home, has them in media/,
which pages.yml puts at home/media/. Clips are H.264 with a still for each, and small, as a phone plays them too.

The playground was the front page once. home/index.html sends links to it on to playground/, and this puts a page at
vr.html's old address that does the same.
"""
import html
import json
import re
import sys
from pathlib import Path

import menu

ROOT = Path(__file__).resolve().parent.parent
CODE = f"{menu.GITHUB}/blob/main"
MOVED = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Ruin in a headset</title>
<link rel="canonical" href="https://azazel-labs.github.io/Ruin/playground/vr.html">
<script>location.replace("playground/vr.html" + location.search + location.hash)</script>
<meta name="viewport" content="width=device-width, initial-scale=1">
</head>
<body>
<p>This page is now at <a href="playground/vr.html">playground/vr.html</a>.</p>
</body>
</html>
"""


def newest(site):
    out = ""
    for folder in menu.newest_notes(site):
        head = menu.Head(site, f"notes/{folder}")
        out += (
            f'    <li><img src="{html.escape(head.picture)}" alt="" width="1280" height="720" loading="lazy">\n'
            f'      <div><h3><a href="notes/{folder}/">Ruin {folder}</a></h3><p>{html.escape(menu.news(head))}</p></div></li>\n'
        )
    return out


def page(site, text):
    passes = re.fullmatch(r"([\d,]+) of ([\d,]+) pass", json.loads((site / "conform/badge.json").read_text(encoding="utf-8"))["message"])
    values = {
        "NEWEST": newest(site), "PASSES": passes[1], "TESTS": passes[2], "GITHUB": menu.GITHUB, "CODE": CODE,
        # The site's docs are the newest release's, and one from before they were written has none (scripts/site_docs.py).
        "README": f"{CODE}/README.md", "START": "docs/start/" if (site / "docs/start/index.html").is_file() else f"{CODE}/docs/start.md",
    }  # fmt: skip
    return re.sub(r"\{\{([A-Z]+)\}\}", lambda m: values[m[1]], text)


def main(site):
    site = Path(site)
    text = (ROOT / "home/index.html").read_text(encoding="utf-8")
    (site / "index.html").write_text(page(site, text), encoding="utf-8", newline="\n")
    (site / "vr.html").write_text(MOVED, encoding="utf-8", newline="\n")
    print(f"{site}: the front page is made")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
