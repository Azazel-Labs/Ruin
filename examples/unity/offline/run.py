#!/usr/bin/env python3
"""Runs the Unity package's GPU drawing without Unity, and checks its pictures against the CPU renderer's.

    python examples/unity/offline/run.py [folder for the pictures]

The package's C# is compiled over UnityStandIn.cs, which writes down what it asks of the graphics card; its shaders, taken out
of their ShaderLab files, are compiled by dxc (DXC names it, else the one on the PATH, with SPIR-V in it); and player/
carries it out with wgpu, on any GPU or Mesa's lavapipe. It needs the .NET 8 SDK and Rust too.

It checks the package's own logic and shaders. It can't check what Unity itself does with them: see "Without Unity" in
examples/unity/README.md.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[2]
package = root / "examples" / "unity" / "Packages" / "com.azazel-labs.ruin"
dxc = os.environ.get("DXC", "dxc")
target = Path(os.environ.get("CARGO_TARGET_DIR") or root / "target")


def passes(shader):
    """Each pass of a ShaderLab file: its name, state, entry points, keywords and code."""
    text = re.sub(r"//.*", "", shader.read_text(encoding="utf-8"))
    shared = text.split("HLSLINCLUDE")[1].split("ENDHLSL")[0]
    body = text.split("SubShader")[1]
    common, *each = re.split(r"\n\s*Pass\s*\{", body)
    for one in each:
        head, code = one.split("HLSLPROGRAM")
        code = code.split("ENDHLSL")[0]
        state = lambda key, default: next(
            (m[1].strip() for part in (head, common) for m in re.finditer(rf"^\s*{key} (.+)$", part, re.M)), default
        )
        # What the shared part has keywords for is the High Definition pipeline, which isn't stood in for.
        keywords = re.search(r"#pragma multi_compile_local_fragment (.+)", code)
        yield (
            re.search(r'Name "(\w+)"', head)[1],
            (state("Blend", "One Zero"), state("ZTest", "LEqual"), state("ZWrite", "On"), state("ColorMask", "RGBA")),
            [re.search(rf"#pragma {stage} (\w+)", code)[1] for stage in ("vertex", "fragment")],
            ["" if k == "_" else k for k in keywords[1].split()] if keywords else [""],
            re.sub(r"#pragma.*", "", shared + code),
        )


def compile_shaders(work):
    """SPIR-V for every pass, and a line for each in shaders.txt."""
    copy = work / "Packages" / package.name
    shutil.copytree(package / "Runtime", copy / "Runtime", ignore=shutil.ignore_patterns("Plugins", "Bindings", "Shaders"))
    shaders = copy / "Runtime" / "Shaders"
    shaders.mkdir()
    for name in ("ruin_paint.hlsl", "ruin_world.hlsl", "ruin_fx.hlsl", "ruin_view3d.hlsl"):
        shutil.copy2(root / "crates" / "ruin-capi" / "shaders" / name, shaders / name)

    jobs, lines = [], []

    def job(source, entry, profile, keyword, out):
        # As in a project whose colors are in gamma space, which is what the stand-in says it is.
        defines = ["SHADER_API_D3D12", "UNITY_COLORSPACE_GAMMA", *([keyword] if keyword else [])]
        command = [dxc, "-nologo", "-spirv", "-fvk-use-dx-layout", "-HV", "2021", "-I", work, "-T", profile, "-E", entry]
        jobs.append((out.name, [*command, *(f"-D{d}" for d in defines), source, "-Fo", out]))

    for shader in sorted((copy / "Runtime" / "Resources" / "Ruin").glob("*.shader")):
        for index, (name, state, (vertex, fragment), keywords, code) in enumerate(passes(shader)):
            if name == "Show":
                continue  # Unity's own math, over the screen.
            source = work / f"{shader.stem}-{name}.hlsl"
            source.write_text(code, encoding="utf-8")
            first = work / f"{shader.stem}-{name}.vs.spv"
            job(source, vertex, "vs_6_0", "", first)
            for keyword in keywords:
                second = work / f"{shader.stem}-{name}-{keyword}.fs.spv"
                job(source, fragment, "ps_6_0", keyword, second)
                made = [f"Ruin/{shader.stem}", str(index), keyword, *state, first.name, vertex, second.name, fragment]
                lines.append("|".join(made))
    with ThreadPoolExecutor(8) as pool:
        results = pool.map(lambda j: (j[0], subprocess.run(j[1]).returncode), jobs)
        failed = [name for name, code in results if code]
    if failed:
        sys.exit(f"these don't compile: {', '.join(failed)}")
    (work / "shaders.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")


subprocess.run(["cargo", "build", "-p", "ruin-capi"], cwd=root, check=True)
library = {"win32": "ruin_capi.dll", "darwin": "libruin_capi.dylib"}.get(sys.platform, "libruin_capi.so")
env = {**os.environ, "RUIN_CAPI_LIB": str(target / "debug" / library)}
player = here / "player" / "Cargo.toml"
subprocess.run(["cargo", "build", "--manifest-path", player], check=True)
subprocess.run(["dotnet", "build", "--nologo", "-v", "q", here / "Offline.csproj"], check=True)
with tempfile.TemporaryDirectory() as folder:
    work = Path(folder)
    compile_shaders(work)
    # As Direct3D, Metal and Vulkan have depth; the other way round; and with one sample a pixel.
    kinds = ("reversed", "forward", "plain")
    run = ["dotnet", "run", "--no-build", "--project", here / "Offline.csproj", "--"]
    drawing = [subprocess.Popen([*run, work / f"{kind}.trace", kind, root / "examples"], env=env) for kind in kinds]
    if any([each.wait() for each in drawing]):
        sys.exit("the package didn't draw the pages")
    failed = False
    for kind in kinds:
        print(f"{kind}:", flush=True)
        play = ["cargo", "run", "-q", "--manifest-path", player, "--", work / f"{kind}.trace", work]
        play += [f"{sys.argv[1]}/{kind}"] if len(sys.argv) > 1 else []
        failed |= subprocess.run(play).returncode != 0
sys.exit("the pictures differ" if failed else 0)
