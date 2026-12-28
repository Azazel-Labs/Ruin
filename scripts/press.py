#!/usr/bin/env python3
"""Puts the press kit together for the site: the page in press/, the README's pictures, and a zip of it all.

    python3 scripts/press.py site/press

Fails when the page links to a file that isn't there.
"""
import re
import shutil
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PICTURES = {"hero.png": "ruin-hero.png", "social.png": "ruin-social.png"}
# What only the page needs.
PAGE = {"index.html", "inter.woff"}
ZIP = "ruin-press-kit.zip"


def build(out):
    shutil.copytree(ROOT / "press", out, dirs_exist_ok=True)
    (out / "pictures").mkdir(exist_ok=True)
    for source, name in PICTURES.items():
        shutil.copyfile(ROOT / "docs/readme" / source, out / "pictures" / name)

    files = sorted(f for f in out.rglob("*") if f.is_file() and f.name not in PAGE | {ZIP})
    with zipfile.ZipFile(out / ZIP, "w", zipfile.ZIP_DEFLATED) as kit:
        for f in files:
            kit.write(f, Path(ZIP).stem / f.relative_to(out))

    page = (out / "index.html").read_text(encoding="utf-8")
    links = {link for link in re.findall(r'(?:href|src)="([^"#]+)"', page) if "://" not in link}
    links |= set(re.findall(r'url\("([^"]+)"\)', page))
    missing = sorted(link for link in links if not (out / link).is_file())
    if missing:
        sys.exit(f"press/index.html links to what isn't there: {', '.join(missing)}")
    print(f"{out}: {len(files)} files in {ZIP}, {len(links)} links on the page")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    build(Path(sys.argv[1]))
