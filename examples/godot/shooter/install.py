#!/usr/bin/env python3
"""Puts a Ruin HUD in Godot's Third Person Shooter demo: `python examples/godot/shooter/install.py path/to/tps-demo`.

The demo is https://github.com/godotengine/tps-demo: clone it first. This adds Ruin's extension (`../install.py` builds
it), the page and its script, and lists the script as an autoload. Nothing of the demo's is changed but project.godot.
`--film` adds film.gd too, which plays the demo by itself.
"""

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
parser.add_argument("project", type=Path, help="the folder of the demo")
parser.add_argument("--film", action="store_true", help="also add what plays it by itself")
args = parser.parse_args()

subprocess.run([sys.executable, here.parent / "install.py", args.project], check=True)
folder = args.project / "ruin"
folder.mkdir(exist_ok=True)
scripts = {"RuinHud": "hud.gd"} | ({"RuinFilm": "film.gd"} if args.film else {})
for name in ["hud.html", "hud.css", *scripts.values()]:
    shutil.copy2(here / name, folder / name)

settings = args.project / "project.godot"
text = settings.read_text(encoding="utf-8")
for name, script in scripts.items():
    line = f'{name}="*res://ruin/{script}"\n'
    if line not in text:
        text = text.replace("[autoload]\n\n", f"[autoload]\n\n{line}", 1)
settings.write_text(text, encoding="utf-8", newline="\n")
print("Open the demo in Godot and press Play.")
