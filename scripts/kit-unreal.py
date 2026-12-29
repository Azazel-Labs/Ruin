#!/usr/bin/env python3
"""Uses the integration kit's Unreal project as a studio would that has no Rust and no copy of this repository.

    cargo xtask kit --to KIT
    cargo xtask package --to PACKAGE
    python scripts/kit-unreal.py KIT PACKAGE WORK [--only build|run] [--keep]
        [--engine "C:/Program Files/Epic Games/UE_5.8"]

It copies the project and the package to the new folder WORK, checks that a build stops and says why when the package is
missing or doesn't fit, then packages the game for Development and for Shipping with a PATH that has no cargo or rustc,
and runs the selftest of each. It needs Windows, Unreal and a GPU, so CI doesn't run it: run it by hand after changing
the plugin or its renderer. WORK goes afterwards, unless something failed or it was told to stay.
"""

import argparse
import json
import os
import pathlib
import shutil
import subprocess
import sys

CONFIGURATIONS = ("Development", "Shipping")


def without_rust():
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith(("CARGO", "RUST", "RUIN"))}
    rust = ("cargo.exe", "rustc.exe", "rustup.exe")
    paths = [p for p in env["PATH"].split(os.pathsep) if p and not any((pathlib.Path(p) / r).exists() for r in rust)]
    env["PATH"] = os.pathsep.join(paths)
    for name in ("cargo", "rustc"):
        assert not shutil.which(name, path=env["PATH"]), f"{name} is still on the PATH"
    return env


def main():
    args = argparse.ArgumentParser()
    args.add_argument("kit", type=pathlib.Path)
    args.add_argument("package", type=pathlib.Path)
    args.add_argument("work", type=pathlib.Path)
    args.add_argument("--engine", type=pathlib.Path, default="C:/Program Files/Epic Games/UE_5.8")
    args.add_argument("--only", choices=("build", "run"), help="half of it, and WORK stays: run needs the GPU")
    args.add_argument("--keep", action="store_true")
    args = args.parse_args()
    env = without_rust()
    work = args.work.resolve()
    if args.only != "run":
        build(args, env, work)
    if args.only != "build":
        run(env, work)
    if not (args.keep or args.only):
        shutil.rmtree(work)
    print("ok")


def run(env, work):
    """The selftest of each packaged game."""
    for configuration in CONFIGURATIONS:
        # The game itself, and not the small program beside it that starts it.
        exe = next((work / configuration / "Windows/RuinKitSample/Binaries/Win64").glob("RuinKitSample*.exe"))
        report = work / f"{configuration}.txt"
        report.unlink(missing_ok=True)
        ran = subprocess.run([exe, "-RuinSelftest", f"-RuinReport={report}", "-RenderOffscreen", "-ResX=1280", "-ResY=720",
                              "-unattended", "-nosplash", "-nosound"], env=env, timeout=600)
        said = report.read_text(encoding="utf-8-sig") if report.exists() else "no report"
        print(f"{configuration}, packaged:\n{said}", flush=True)
        assert ran.returncode == 0 and "RUIN SELFTEST: PASS" in said, f"{configuration} left with {ran.returncode}"


def build(args, env, work):
    """Checks the builds that have to stop, and packages the game."""
    assert not work.exists(), f"{work} is there already: name a new folder"
    game = work / "game"
    shutil.copytree(args.kit / "unreal", game)
    project = game / "RuinKitSample.uproject"
    packages = game / "RuinPackages"
    ours = packages / "desktop"
    manifest = json.loads((args.package / "ruin-package.json").read_text(encoding="utf-8"))
    batch = args.engine / "Engine/Build/BatchFiles"

    def stops(name, says, change=None, configuration="Development", files=None):
        """A build with the package changed, or with none, has to stop and say `says`."""
        shutil.rmtree(packages, ignore_errors=True)
        if change or files:
            shutil.copytree(args.package, ours)
            its = json.loads(json.dumps(manifest))
            if change:
                change(its)
            (ours / "ruin-package.json").write_text(json.dumps(its), encoding="utf-8")
            if files:
                files(ours)
        done = subprocess.run([batch / "Build.bat", "RuinKitSample", "Win64", configuration, f"-Project={project}",
                               "-WaitMutex"], env=env, capture_output=True, text=True, errors="replace")
        assert done.returncode != 0 and says in done.stdout, f"{name}: wanted {says!r}, and it said:\n{done.stdout}"
        print(f"{name}: {says}", flush=True)

    library = manifest["library"]
    stops("missing", "it has no packages at all")
    stops("platform", "there's no package for Win64 or windows-x86_64", lambda m: m.update(platform="another-platform"))
    stops("development", "that a Shipping target can use", lambda m: m.update(configuration="development"), "Shipping")
    stops("inspector", "has the development inspector", lambda m: m.update(features=["inspector"]), "Shipping")
    stops("version", "is Ruin 0.1.0, and this kit is Ruin", lambda m: m.update(ruin="0.1.0"))
    stops("abi", "isn't of this kit's C API", lambda m: m.update(abi=1))
    stops("shaders", "was built with another shaders/ruin_paint.hlsl",
          lambda m: m["interface"].update({"shaders/ruin_paint.hlsl": "0" * 64}))
    stops("no-library", f"has no {library}, which its manifest names", files=lambda f: (f / library).unlink())
    stops("another-library", "isn't the library that its manifest is about",
          files=lambda f: (f / library).write_bytes(b"!<arch>\n"))
    stops("outside", "names a library outside its package", lambda m: m.update(library="../" + library))

    shutil.rmtree(packages, ignore_errors=True)
    shutil.copytree(args.package, ours)
    for configuration in CONFIGURATIONS:
        out = work / configuration
        subprocess.run([batch / "RunUAT.bat", "BuildCookRun", f"-project={project}", "-platform=Win64",
                        f"-clientconfig={configuration}", "-build", "-cook", "-stage", "-pak", "-archive",
                        f"-archivedirectory={out}", "-nop4", "-utf8output", "-unattended"], env=env, check=True)


sys.exit(main())
