#!/usr/bin/env python3
"""Builds ruin_capi and copies it, with Ruin's C# bindings, into the Unity sample's package.

Run it from anywhere, before opening the project and after changing Ruin: `python examples/unity/sync.py`
(`--debug` for a debug build). It copies the library into Runtime/Plugins and Ruin.g.cs and Ruin.cs into
Runtime/Bindings; both are made from Ruin's sources, so git ignores them. Close Unity first: the editor keeps a
native library it has loaded open until it quits.
"""

import os
import platform
import shutil
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
runtime = root / "examples" / "unity" / "Packages" / "com.azazel-labs.ruin" / "Runtime"
debug = "--debug" in sys.argv[1:]

command = ["cargo", "build", "-p", "ruin-capi"] + ([] if debug else ["--release"])
subprocess.run(command, cwd=root, check=True)

target = Path(os.environ.get("CARGO_TARGET_DIR") or root / "target")
library = {"Windows": "ruin_capi.dll", "Darwin": "libruin_capi.dylib"}.get(platform.system(), "libruin_capi.so")
built = target / ("debug" if debug else "release") / library

plugins = runtime / "Plugins"
bindings = runtime / "Bindings"
for folder in (plugins, bindings):
    folder.mkdir(parents=True, exist_ok=True)
shutil.copy2(built, plugins / library)
for name in ("Ruin.g.cs", "Ruin.cs"):
    shutil.copy2(root / "crates" / "ruin-capi" / "bindings" / "csharp" / name, bindings / name)
print(f"copied {built.name} and the C# bindings into {runtime}")
