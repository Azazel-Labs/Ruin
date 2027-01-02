#!/usr/bin/env python3
"""Builds ruin_capi and copies it, with Ruin's C# bindings and shaders, into the Unity sample's package.

Run it from anywhere, before opening the project and after changing Ruin: `python examples/unity/sync.py`
(`--debug` for a debug build). The library has Ruin's inspector in it, which RuinOverlay opens in the editor and in
development builds: give it `--no-inspector` for the game you ship. It has Google's emoji font too (5 MB), which
`--no-emoji` leaves out. It copies the library into Runtime/Plugins,
Ruin.g.cs, Element.g.cs, Ruin.cs, Element.cs, Model.cs, ByName.cs, View3D.cs, Show3D.cs, Charts3D.cs, Solids3D.cs, Curves3D.cs, Gizmos3D.cs, Drawing.cs, Narrator.cs and Translation.cs into Runtime/Bindings, and the shaders' math into Runtime/Shaders; all are made from
Ruin's sources, so git ignores them.
Close Unity first: the editor keeps a native library it has loaded open until it quits.
"""

import os
import platform
import shutil
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
runtime = root / "examples" / "unity" / "Packages" / "com.azazel-labs.ruin" / "Runtime"
# What the package has of Ruin's C API besides the library: each folder under Runtime, where its files are in
# crates/ruin-capi, and which. scripts/plugins.py puts the same in the bundle people download.
MADE = {
    "Bindings": ("bindings/csharp", ("Ruin.g.cs", "Element.g.cs", "Ruin.cs", "Element.cs", "Model.cs", "ByName.cs", "View3D.cs", "Show3D.cs", "Charts3D.cs", "Solids3D.cs", "Curves3D.cs", "Gizmos3D.cs", "Drawing.cs", "Narrator.cs", "Translation.cs")),
    "Shaders": ("shaders", ("ruin_paint.hlsl", "ruin_world.hlsl", "ruin_fx.hlsl", "ruin_view3d.hlsl")),
}


def main():
    debug = "--debug" in sys.argv[1:]
    command = ["cargo", "build", "-p", "ruin-capi"] if debug else ["cargo", "library"]
    features = [f for f in ("emoji", "inspector") if f"--no-{f}" not in sys.argv[1:]]
    if features:
        command += ["--features", ",".join(features)]
    subprocess.run(command, cwd=root, check=True)

    target = Path(os.environ.get("CARGO_TARGET_DIR") or root / "target")
    library = {"Windows": "ruin_capi.dll", "Darwin": "libruin_capi.dylib"}.get(platform.system(), "libruin_capi.so")
    built = target / ("debug" if debug else "release") / library
    (runtime / "Plugins").mkdir(parents=True, exist_ok=True)
    shutil.copy2(built, runtime / "Plugins" / library)
    if "emoji" in features:
        shutil.copy2(root / "crates" / "ruin-emoji" / "OFL.txt", runtime / "Plugins" / "NotoColorEmoji-OFL.txt")
    for folder, (source, names) in MADE.items():
        (runtime / folder).mkdir(parents=True, exist_ok=True)
        for name in names:
            shutil.copy2(root / "crates" / "ruin-capi" / source / name, runtime / folder / name)
    print(f"copied {built.name}, the C# bindings and the shaders into {runtime}")


if __name__ == "__main__":
    main()
