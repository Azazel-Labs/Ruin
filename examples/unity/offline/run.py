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
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[2]
package = root / "examples" / "unity" / "Packages" / "com.azazel-labs.ruin"
dxc = os.environ.get("DXC", "dxc")
target = Path(os.environ.get("CARGO_TARGET_DIR") or root / "target")


def passes(shader):
    """Each pass of a ShaderLab file: its name, state, defines and code."""
    text = re.sub(r"//.*", "", shader.read_text(encoding="utf-8"))
    shared = text.split("HLSLINCLUDE")[1].split("ENDHLSL")[0]
    body = text.split("SubShader")[1]
    common, *each = re.split(r"\n\s*Pass\s*\{", body)
    for one in each:
        head, code = one.split("HLSLPROGRAM")
        state = lambda key, default: next(
            (m[1].strip() for part in (head, common) for m in re.finditer(rf"^\s*{key} (.+)$", part, re.M)), default
        )
        code = shared + code.split("ENDHLSL")[0]
        keywords = re.search(r"#pragma multi_compile_local_fragment (.+)", code)
        yield (
            re.search(r'Name "(\w+)"', head)[1],
            (state("Blend", "One Zero"), state("ZTest", "LEqual"), state("ZWrite", "On")),
            keywords[1].split() if keywords else [""],
            re.sub(r"#pragma.*", "", code),
        )


def compile_shaders(work):
    """SPIR-V for every pass, and a line for each in shaders.txt."""
    copy = work / "Packages" / package.name
    shutil.copytree(package / "Runtime", copy / "Runtime", ignore=shutil.ignore_patterns("Plugins", "Bindings", "Shaders"))
    shaders = copy / "Runtime" / "Shaders"
    shaders.mkdir()
    for name in ("ruin_paint.hlsl", "ruin_fx.hlsl", "ruin_view3d.hlsl"):
        shutil.copy2(root / "crates" / "ruin-capi" / "shaders" / name, shaders / name)

    jobs, lines = [], []

    def job(source, entry, profile, keyword, out):
        define = ["-D", keyword] if keyword else []
        command = [dxc, "-nologo", "-spirv", "-fvk-use-dx-layout", "-HV", "2021", "-I", work, "-T", profile, "-E", entry]
        jobs.append(subprocess.Popen([*command, *define, "-D", "SHADER_API_D3D12", source, "-Fo", out]))

    for shader in sorted((copy / "Runtime" / "Resources" / "Ruin").glob("*.shader")):
        for index, (name, state, keywords, code) in enumerate(passes(shader)):
            if name == "Show":
                continue  # Unity's own math, over the screen.
            source = work / f"{shader.stem}-{name}.hlsl"
            source.write_text(code, encoding="utf-8")
            vertex = work / f"{shader.stem}-{name}.vs.spv"
            job(source, "Vertex", "vs_6_0", "", vertex)
            for keyword in keywords:
                fragment = work / f"{shader.stem}-{name}-{keyword}.fs.spv"
                job(source, "Fragment", "ps_6_0", keyword, fragment)
                lines.append("|".join([f"Ruin/{shader.stem}", str(index), keyword, *state, vertex.name, fragment.name]))
    if any(j.wait() for j in jobs):
        sys.exit("a shader doesn't compile")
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
    failed = False
    # As Direct3D, Metal and Vulkan have depth; the other way round; and with one sample a pixel.
    for kind in ("reversed", "forward", "plain"):
        trace = work / f"{kind}.trace"
        run = ["dotnet", "run", "--no-build", "--project", here / "Offline.csproj", "--", trace, kind, root / "examples"]
        subprocess.run(run, check=True, env=env)
        print(f"{kind}:", flush=True)
        play = ["cargo", "run", "-q", "--manifest-path", player, "--", trace, work]
        play += [f"{sys.argv[1]}/{kind}"] if len(sys.argv) > 1 else []
        failed |= subprocess.run(play).returncode != 0
sys.exit("the pictures differ" if failed else 0)
