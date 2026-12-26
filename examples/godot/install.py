#!/usr/bin/env python3
"""Puts Ruin in a Godot project: `python examples/godot/install.py path/to/your/project`.

It builds the extension for this computer (release; `--debug` for a debug build) and copies it into the project's
addons/ruin, with ruin.gdextension and the C# node, and lists it in the project's .godot/extension_list.cfg. Run it
again to update, with Godot closed: it keeps a library it has loaded open. For the other systems you ship on, run it
there and commit what it adds to addons/ruin/bin.

The inspector (Ctrl+Shift+W) is in debug builds only.
"""

import argparse
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
parser.add_argument("project", type=Path, help="the folder with your project.godot")
parser.add_argument("--debug", action="store_true", help="a debug build, with the inspector")
parser.add_argument("--no-emoji", action="store_true", help="without Google's emoji font, 5 MB less")
args = parser.parse_args()
if not (args.project / "project.godot").is_file():
    sys.exit(f"install.py: there's no project.godot in {args.project}")

command = ["cargo", "build", "--locked"]
command += ["--no-default-features", "--features", ",".join((["inspector"] if args.debug else []) + ([] if args.no_emoji else ["emoji"]))]
command += [] if args.debug else ["--release"]
subprocess.run(command, cwd=here, check=True)

system, library = {
    "Windows": ("windows", "ruin_godot.dll"),
    "Darwin": ("macos", "libruin_godot.dylib"),
}.get(platform.system(), ("linux", "libruin_godot.so"))
machine = {"amd64": "x86_64", "x86_64": "x86_64", "arm64": "arm64", "aarch64": "arm64"}.get(
    platform.machine().lower(), platform.machine().lower()
)
target = Path(os.environ.get("CARGO_TARGET_DIR") or here / "target")
built = target / ("debug" if args.debug else "release") / library

addon = args.project / "addons" / "ruin"
(addon / "bin").mkdir(parents=True, exist_ok=True)
name = f"{Path(library).stem}.{system}.{machine}{Path(library).suffix}"
shutil.copy2(built, addon / "bin" / name)
for source in (here / "project" / "addons" / "ruin").glob("*.cs"):
    shutil.copy2(source, addon / source.name)
if not args.no_emoji:
    shutil.copy2(here.parents[1] / "crates" / "ruin-emoji" / "OFL.txt", addon / "NotoColorEmoji-OFL.txt")

# Every library that's there, so one folder serves each system it was run on.
libraries = []
for path in sorted((addon / "bin").iterdir()):
    if m := re.fullmatch(r"(?:lib)?ruin_godot\.(\w+)\.(\w+)\.(?:dll|so|dylib)", path.name):
        for kind in ("debug", "release"):
            libraries.append(f'{m[1]}.{kind}.{m[2]} = "bin/{path.name}"')
gdextension = (here / "project" / "ruin.gdextension").read_text(encoding="utf-8")
configuration = gdextension.split("[libraries]")[0].replace("reloadable = true\n", "")
(addon / "ruin.gdextension").write_text(
    configuration + "[libraries]\n\n" + "\n".join(libraries) + "\n", encoding="utf-8", newline="\n"
)

# Godot lists the extensions it finds as it first scans a project, and up to 4.8 it crashes when it then quits at once, as
# `--import` does (https://github.com/godotengine/godot/issues/111048). One that's listed already is fine.
listed = args.project / ".godot" / "extension_list.cfg"
extensions = listed.read_text(encoding="utf-8").splitlines() if listed.is_file() else []
extension = "res://addons/ruin/ruin.gdextension"
if extension not in extensions:
    listed.parent.mkdir(exist_ok=True)
    listed.write_text("\n".join([*extensions, extension]) + "\n", encoding="utf-8", newline="\n")

print(f"Ruin is in {addon}. In GDScript its node is RuinView, and in C# RuinPage (build the project once first).")
