#!/usr/bin/env python3
"""Puts a Ruin HUD in Unreal's Third Person template: `python examples/unreal/ThirdPerson/install.py path/to/YourGame`.

Make the project first: in Unreal 5.8, Games, Third Person, C++, with the Combat variant. This names Ruin's plugin in
the project, copies the page into Pages and the HUD into the game's source, and adds the modules it uses to the game's
Build.cs. Nothing else of the project's is changed. `--film` adds RuinFightFilm too, which plays by itself.
"""

import argparse
import json
import re
import shutil
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
parser.add_argument("project", type=Path, help="the folder of the project, with its .uproject")
parser.add_argument("--film", action="store_true", help="also add what plays it by itself")
args = parser.parse_args()

projects = list(args.project.glob("*.uproject"))
combat = list(args.project.glob("Source/*/Variant_Combat/CombatCharacter.h"))
if len(projects) != 1 or not combat:
    sys.exit(f"{args.project} isn't a C++ project made from the Third Person template with its Combat variant")
module = combat[0].parents[1]

project = json.loads(projects[0].read_text(encoding="utf-8-sig"))
plugins = str(here.parent / "Plugins").replace("\\", "/")
if plugins not in project.setdefault("AdditionalPluginDirectories", []):
    project["AdditionalPluginDirectories"].append(plugins)
if not any(p["Name"] == "RuinUnreal" for p in project.setdefault("Plugins", [])):
    project["Plugins"].append({"Name": "RuinUnreal", "Enabled": True})
projects[0].write_text(json.dumps(project, indent="\t") + "\n", encoding="utf-8")

build = module / f"{module.name}.Build.cs"
text = build.read_text(encoding="utf-8-sig")
if '"RuinUnreal"' not in text:
    modules = '"RuinUnreal", "RuinRender", "SlateCore", "NavigationSystem"'
    text, changed = re.subn(r"(PublicDependencyModuleNames\.AddRange\(new string\[\] \{)", rf"\1\n\t\t\t{modules},", text, count=1)
    if not changed:
        sys.exit(f"add {modules} to the modules in {build}, and run this again")
    build.write_text(text, encoding="utf-8")

names = ["RuinFightHud"] + (["RuinFightFilm"] if args.film else [])
(module / "Ruin").mkdir(exist_ok=True)
for name in names:
    for kind in (".h", ".cpp"):
        shutil.copy2(here / (name + kind), module / "Ruin" / (name + kind))
pages = args.project / "Pages"
pages.mkdir(exist_ok=True)
for name in ("fight.html", "fight.css"):
    shutil.copy2(here / name, pages / name)
print("Build the project, open /Game/Variant_Combat/Lvl_Combat and press Play.")
