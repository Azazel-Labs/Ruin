#!/usr/bin/env python3
"""Gets Cold Berth ready to build: `python examples/unreal/ColdBerth/Scripts/setup.py`.

Copies what it uses of Epic's (Manny, the rifle and their animations) from the templates that come with your Unreal
Engine into Content, which isn't in the repository. `--engine` says where Unreal is, if it isn't found.
"""

import argparse
import os
import shutil
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
parser.add_argument("--engine", type=Path, help="the folder of Unreal Engine 5.8")
args = parser.parse_args()

places = [args.engine] if args.engine else [
    Path(os.environ.get("ProgramFiles", "C:/Program Files")) / "Epic Games/UE_5.8",
    Path("/Users/Shared/Epic Games/UE_5.8"),
]
engine = next((p for p in places if (p / "Engine").is_dir()), None)
if not engine:
    sys.exit("can't find Unreal Engine 5.8: say where it is with --engine")

templates = engine / "Templates"
shared = templates / "TemplateResources"
COPIES = {
    shared / "High/Characters/Content": "Characters",
    shared / "Standard/Weapons/Content": "Weapons",
    templates / "TP_FirstPerson/Content/Variant_Shooter/Anims": "Variant_Shooter/Anims",
}
for source, to in COPIES.items():
    if not source.is_dir():
        sys.exit(f"{source} is missing: add the templates to Unreal 5.8 in the Epic Games Launcher (Options)")
    shutil.copytree(source, root / "Content" / to, dirs_exist_ok=True)
    print("copied", to)
