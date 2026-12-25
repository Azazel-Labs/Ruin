#!/usr/bin/env python3
"""Puts Ruin and its race HUD into a checkout of Unity's Boat Attack: `python install.py path/to/BoatAttack`.

It builds Ruin's library into the package (`../sync.py`), then copies the package into the project's Packages, the HUD
into Assets/Ruin and its page into Assets/StreamingAssets/Ruin. `--film` adds RaceFilm.cs, which made the README's clip.
None of the game's own files change.
"""

import shutil
import subprocess
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
if len(arguments) != 1:
    sys.exit(__doc__)
game = Path(arguments[0]).resolve()
if not (game / "Assets" / "Scripts" / "GameSystem" / "RaceManager.cs").exists():
    sys.exit(f"{game} doesn't look like Boat Attack: get it from https://github.com/Unity-Technologies/BoatAttack")

subprocess.run([sys.executable, str(here.parent / "sync.py")], check=True)

package = "com.azazel-labs.ruin"
shutil.copytree(here.parent / "Packages" / package, game / "Packages" / package, dirs_exist_ok=True)

scripts = game / "Assets" / "Ruin"
page = game / "Assets" / "StreamingAssets" / "Ruin"
for folder in (scripts, page):
    folder.mkdir(parents=True, exist_ok=True)
for name in ("RaceHud.cs", *(["RaceFilm.cs"] if "--film" in sys.argv else [])):
    shutil.copy2(here / name, scripts / name)
for name in ("race.html", "race.css"):
    shutil.copy2(here / name, page / name)
print(f"put Ruin's race HUD into {game}")
