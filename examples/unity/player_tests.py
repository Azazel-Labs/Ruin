#!/usr/bin/env python3
"""Builds the Unity sample as a game twice, with Mono and with IL2CPP, and tests Ruin's pages in both.

    python examples/unity/player_tests.py

It needs Windows, the Unity version in ProjectSettings/ProjectVersion.txt with its "Windows Build Support (IL2CPP)", and
a Unity license (a free one will do). Close the project in Unity first. The unit tests can't see what this looks for:
what Unity strips from a build, what IL2CPP can't do, and pages cooked by the build. The games are stripped as far as
Unity can, and have to draw the same pictures. Each opens a small window for some seconds.

The first run compiles every shader, a quarter of an hour's work; after that it's a minute or two. The games, their logs
and their pictures are in examples/unity/Build/player-tests. It exits with 1 when anything fails.
"""

import argparse
import ctypes
import os
import re
import subprocess
import sys
from pathlib import Path

project = Path(__file__).resolve().parent
out = project / "Build" / "player-tests"
PICTURES = ("hud", "page", "shop")


def editor(given):
    """Where Unity is: what was given, or where its Hub puts the project's version."""
    version = re.search(r"m_EditorVersion: (\S+)", (project / "ProjectSettings" / "ProjectVersion.txt").read_text())[1]
    hub = Path(os.environ.get("ProgramFiles", r"C:\Program Files")) / "Unity" / "Hub" / "Editor"
    unity = Path(given) if given else hub / version / "Editor" / "Unity.exe"
    if not unity.is_file():
        sys.exit(f"{unity} isn't there: install Unity {version}, or say where it is with --unity")
    return unity


def can_build(unity, backend):
    variations = unity.parent / "Data" / "PlaybackEngines" / "windowsstandalonesupport" / "Variations"
    return any(variations.glob(f"win64_player_nondevelopment_{backend.lower()}*"))


def hold_to(threads):
    """Holds this and what it starts, compilers too, to some of the computer's threads."""
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.GetCurrentProcess.restype = ctypes.c_void_p
    kernel.SetProcessAffinityMask.argtypes = (ctypes.c_void_p, ctypes.c_size_t)
    if not kernel.SetProcessAffinityMask(kernel.GetCurrentProcess(), (1 << threads) - 1):
        raise ctypes.WinError(ctypes.get_last_error())


def build(unity, backend, stripping, folder):
    log = folder / "build.log"
    settings = project / "ProjectSettings" / "ProjectSettings.asset"
    before = settings.read_bytes()
    try:
        code = subprocess.run([
            unity, "-batchmode", "-projectPath", project, "-executeMethod", "PlayerTestBuild.Build",
            "-testBackend", backend, "-testStripping", stripping, "-testGame", folder / "game" / "game.exe", "-logFile", log,
        ]).returncode
    finally:
        # The build is told its backend in the project's settings, and needs a scene.
        settings.write_bytes(before)
        for scene in ("PlayerTests.unity", "PlayerTests.unity.meta"):
            (project / "Assets" / "PlayerTests" / scene).unlink(missing_ok=True)
    if code != 0:
        print(f"{backend}: the build failed ({code}): see {log}")
    return code == 0


def play(backend, folder):
    results = folder / "results.txt"
    try:
        code = subprocess.run([
            folder / "game" / "game.exe", "-screen-fullscreen", "0", "-screen-width", "960", "-screen-height", "720",
            "-playerTests", results, "-logFile", folder / "game.log",
        ], timeout=120).returncode
    except subprocess.TimeoutExpired:
        code = "it hung"
    lines = results.read_text(encoding="utf-8").splitlines() if results.is_file() else []
    passed = sum(line.startswith("ok ") for line in lines)
    good = code == 0 and passed > 0
    print(f"{backend}: {passed} checks passed" + ("" if good else f", and it failed ({code}): see {folder}"))
    for line in lines:
        if line.startswith("info") or not good and not line.startswith("ok "):
            print(f"  {line}")
    return good


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--unity", help="Unity.exe, where it isn't in the Hub's own folder")
    parser.add_argument("--backend", choices=("Mono", "IL2CPP"), help="only this one")
    parser.add_argument("--stripping", choices=("Minimal", "Low", "Medium", "High"), default="High")
    parser.add_argument("--threads", type=int, help="use no more than this many of the computer's threads")
    parser.add_argument("--no-sync", action="store_true", help="test the library that sync.py copied last")
    args = parser.parse_args()
    if sys.platform != "win32":
        sys.exit("this has only been written for Windows so far")
    unity = editor(args.unity)
    backends = [args.backend] if args.backend else ["Mono", "IL2CPP"]
    for backend in backends:
        if not can_build(unity, backend):
            sys.exit(f"{unity} can't build for Windows with {backend}: add its module in the Unity Hub")
    if args.threads:
        if args.threads < 1:
            sys.exit("--threads has to be 1 or more")
        hold_to(min(args.threads, os.cpu_count() or 1, 64))
    if not args.no_sync:
        subprocess.run([sys.executable, project / "sync.py"], check=True)

    good = True
    for backend in backends:
        folder = out / backend
        folder.mkdir(parents=True, exist_ok=True)
        for old in ("results.txt", *(f"results-{p}.png" for p in PICTURES)):
            (folder / old).unlink(missing_ok=True)
        print(f"{backend}: building", flush=True)
        good = build(unity, backend, args.stripping, folder) and play(backend, folder) and good
    if good and len(backends) == 2:
        for picture in PICTURES:
            one, other = (out / b / f"results-{picture}.png" for b in backends)
            if one.read_bytes() != other.read_bytes():
                print(f"the two draw different pictures: {one} and {other}")
                good = False
    print("all passed" if good else "FAILED")
    sys.exit(0 if good else 1)


if __name__ == "__main__":
    main()
