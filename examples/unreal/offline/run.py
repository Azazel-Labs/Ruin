#!/usr/bin/env python3
"""Runs the Unreal plugin's self-test without Unreal.

    python examples/unreal/offline/run.py [folder for the pictures]

The plugin's shaders are compiled by dxc (DXC names it, else the one on the PATH, with SPIR-V in it), its C++ in
Source/RuinRender over standin/UnrealStandIn.h, and its Rust as it is; what they ask of the graphics card is carried out with
wgpu, on any GPU or Mesa's lavapipe. It needs a C++20 compiler, and Ferreal checked out beside Ruin, as the plugin does.

It checks the plugin's own logic and shaders. It can't check that they compile in Unreal, nor what Unreal does with them: see
"Without Unreal" in examples/unreal/README.md.
"""

import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[2]
plugin = here.parent / "Plugins" / "RuinUnreal"
dxc = os.environ.get("DXC", "dxc")


def source(name, folder):
    """The shader file, with the math RuinRender.Build.cs copies beside it in place of its includes."""
    text = (plugin / "Shaders" / "Private" / f"{name}.usf").read_text(encoding="utf-8")
    math = lambda m: (root / "crates" / "ruin-capi" / "shaders" / f"ruin_{m[1].lower()}.hlsl").read_text(encoding="utf-8")
    text = re.sub(r'#include "/Plugin/RuinUnreal/Private/Ruin(\w+)Math\.ush"', math, text)
    text = text.replace('#include "/Engine/Public/Platform.ush"', "")
    path = folder / f"{name}.hlsl"
    path.write_text(text, encoding="utf-8")
    return path


def compile_shaders(folder):
    """SPIR-V for every shader the C++ names, as name-entry.spv."""
    jobs, sources = [], {}
    for file in sorted((plugin / "Source" / "RuinRender" / "Private").glob("*.cpp")):
        text = file.read_text(encoding="utf-8")
        named = re.findall(r'"/Plugin/RuinUnreal/Private/(\w+)\.usf", "(\w+)", SF_(\w)', text)
        if file.name == "RuinViews.cpp":
            named = [("RuinView3D", *m) for m in re.findall(r'RUIN_VIEW_SHADER\(\w+, "(\w+)", SF_(\w)', text)]
        for name, entry, stage in named:
            profile = {"V": "vs_6_0", "P": "ps_6_0"}[stage]
            out = folder / f"{name}-{entry}.spv"
            command = [dxc, "-nologo", "-spirv", "-fvk-use-dx-layout", "-HV", "2021", "-T", profile, "-E", entry]
            sources[name] = sources.get(name) or source(name, folder)
            jobs.append(subprocess.Popen([*command, sources[name], "-Fo", out]))
    if any([job.wait() for job in jobs]):
        sys.exit("a shader doesn't compile")


manifest = here / "Cargo.toml"
subprocess.run(["cargo", "build", "--locked", "--manifest-path", manifest], check=True)
with tempfile.TemporaryDirectory() as folder:
    compile_shaders(Path(folder))
    run = ["cargo", "run", "-q", "--locked", "--manifest-path", manifest, "--", folder, *sys.argv[1:2]]
    sys.exit(subprocess.run(run).returncode)
