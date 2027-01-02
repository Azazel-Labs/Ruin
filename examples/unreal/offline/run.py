#!/usr/bin/env python3
"""Runs the Unreal plugin's self-test without Unreal.

    python examples/unreal/offline/run.py [folder for the pictures]

The plugin's shaders are compiled by dxc (DXC names it, else the one on the PATH, with SPIR-V in it), its C++ in
Source/RuinRender over standin/UnrealStandIn.h, and its Rust as it is; what they ask of the graphics card is carried out with
wgpu, on any GPU or Mesa's lavapipe. It needs a C++20 compiler.

It checks the plugin's own logic and shaders. It can't check that they compile in Unreal, nor what Unreal does with them: see
"Without Unreal" in examples/unreal/README.md.
"""

import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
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
    (folder / f"{name}.hlsl").write_text(text, encoding="utf-8")


def compile_shader(line, folder):
    """SPIR-V for a shader the program listed: its name, file, entry point, stage and defines."""
    name, file, entry, stage, *defines = line.split()
    profile = {"v": "vs_6_0", "p": "ps_6_0"}[stage]
    command = [dxc, "-nologo", "-spirv", "-fvk-use-dx-layout", "-HV", "2021", "-T", profile, "-E", entry]
    defines = [f"-D{define}" for define in [*defines, f"PIXELSHADER={int(stage == 'p')}"]]
    command += [*defines, folder / f"{file}.hlsl", "-Fo", folder / f"{name}.spv"]
    return subprocess.run(command).returncode == 0


# From the plugin's own folder, so that cargo finds what .cargo/config.toml says: the Ruin beside it, not the released one.
cargo = ["cargo", "run", "-q", "--locked", "--manifest-path", here / "Cargo.toml", "--"]
listed = subprocess.run([*cargo, "--shaders"], cwd=here, check=True, stdout=subprocess.PIPE, text=True).stdout.splitlines()
with tempfile.TemporaryDirectory() as folder:
    for name in {line.split()[1] for line in listed}:
        source(name, Path(folder))
    with ThreadPoolExecutor(8) as pool:
        if not all(list(pool.map(lambda line: compile_shader(line, Path(folder)), listed))):
            sys.exit("a shader doesn't compile")
    print(f"{len(listed)} shaders compiled", flush=True)
    pictures = [Path(p).resolve() for p in sys.argv[1:2]]
    sys.exit(subprocess.run([*cargo, folder, *pictures], cwd=here).returncode)
