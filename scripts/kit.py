#!/usr/bin/env python3
"""Uses Ruin's integration kit as a game would that has no Rust and no copy of this repository.

    cargo xtask kit --to KIT
    cargo xtask package --to PACKAGE
    python scripts/kit.py KIT PACKAGE

It copies both out of the repository, builds and runs the kit's samples there with a PATH that has no cargo or rustc,
and then breaks the package in each way that the kit promises to notice, and checks that it's told what's wrong. CI runs
it on every push.
"""

import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile


def without_rust():
    """The environment with no folder on the PATH that has Rust in it, and none of Rust's variables."""
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith(("CARGO", "RUST"))}
    rust = ("cargo", "rustc", "rustup", "cargo.exe", "rustc.exe", "rustup.exe")
    paths = [p for p in env["PATH"].split(os.pathsep) if p and not any((pathlib.Path(p) / r).exists() for r in rust)]
    env["PATH"] = os.pathsep.join(paths)
    for name in ("cargo", "rustc"):
        found = shutil.which(name, path=env["PATH"])
        assert not found, f"{found} is still on the PATH"
    return env


def main():
    kit, package = (pathlib.Path(a).resolve() for a in sys.argv[1:3])
    env = without_rust()
    # The programs by their paths, in case one shared a folder with Rust (as /usr/bin can).
    cmake, ctest = shutil.which("cmake"), shutil.which("ctest")
    assert cmake and ctest, "this needs CMake"
    work = pathlib.Path(tempfile.mkdtemp(prefix="ruin-kit-"))
    shutil.copytree(kit, work / "kit")
    shutil.copytree(package, work / "package")
    # As source control on Windows may give it back.
    crlf = work / "kit/shaders/ruin_paint.hlsl"
    crlf.write_bytes(crlf.read_bytes().replace(b"\n", b"\r\n"))
    manifest = json.loads((package / "ruin-package.json").read_text(encoding="utf-8"))

    def configure(build, folder="package", platform=manifest["platform"], configuration="release", extra=()):
        return subprocess.run(
            [cmake, "-S", work / "kit/samples", "-B", work / build, f"-DRUIN_PACKAGE={(work / folder).as_posix()}",
             f"-DRUIN_PLATFORM={platform}", f"-DRUIN_CONFIGURATION={configuration}", *extra],
            cwd=work, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")

    done = configure("build")
    print(done.stdout, done.stderr)
    assert done.returncode == 0, "the samples weren't configured"
    subprocess.run([cmake, "--build", work / "build", "--config", "Release"], cwd=work, env=env, check=True)
    subprocess.run([ctest, "--test-dir", work / "build", "-C", "Release", "--output-on-failure"], cwd=work, env=env,
                   check=True)

    # The check a program makes as it starts, with a library whose shader isn't the one that the kit was made with.
    header = work / "kit/include/ruin_kit.h"
    header.write_text(re.sub(r"0x[0-9a-f]{16}u\) \{", "0x1u) {", header.read_text(encoding="utf-8"), count=1),
                      encoding="utf-8")
    # All of it again: MSBuild doesn't notice a header that changed under the system's temporary folder.
    subprocess.run([cmake, "--build", work / "build", "--config", "Release", "--target", "ruin-menu", "--clean-first"],
                   cwd=work, env=env, check=True, stdout=subprocess.DEVNULL)
    menu = next(p for p in (work / "build").rglob("ruin-menu*") if p.name in ("ruin-menu", "ruin-menu.exe"))
    stopped = subprocess.run([menu], capture_output=True, text=True)
    assert stopped.returncode != 0 and "the library's ruin_paint.hlsl isn't the kit's" in stopped.stderr, stopped
    print("at run time: the library's ruin_paint.hlsl isn't the kit's")

    def broken(name, says, change=None, files=None, **want):
        """The package with something changed: the configuration has to stop, and say `says`."""
        folder = work / "broken" / name
        shutil.copytree(work / "package", folder)
        its = json.loads(json.dumps(manifest))
        if change:
            change(its)
            (folder / "ruin-package.json").write_text(json.dumps(its), encoding="utf-8")
        if files:
            files(folder)
        stopped = configure(f"broken-{name}", f"broken/{name}", **want)
        # CMake wraps a message's lines.
        said = " ".join(stopped.stderr.split())
        assert stopped.returncode != 0 and says in said, f"{name}: wanted {says!r}, and it said:\n{stopped.stderr}"
        print(f"{name}: {says}")

    def shaders(its):
        its["interface"]["shaders/ruin_paint.hlsl"] = "0" * 64

    library = manifest["library"]
    broken("missing", "there's no package for", files=lambda f: (f / "ruin-package.json").unlink())
    broken("version", "is Ruin 0.1.0, and this kit is Ruin", lambda m: m.update(ruin="0.1.0"))
    broken("abi", "is C API (RUIN_ABI_VERSION) 1, and this kit is", lambda m: m.update(abi=1))
    broken("format", "is manifest format 9", lambda m: m.update(format=9))
    broken("platform", "not another-platform", platform="another-platform")
    broken("configuration", "for the configuration release, not shipping", configuration="shipping")
    broken("shaders", "was built with another shaders/ruin_paint.hlsl than this kit's", shaders)
    broken("panic", 'panic = "abort"', lambda m: m.update(panic="abort"))
    broken("no-library", f"has no {library}, which its manifest names", files=lambda f: (f / library).unlink())
    broken("another-library", "isn't the library that its manifest is about",
           files=lambda f: (f / library).write_bytes(b"!<arch>\n"))
    broken("outside", "names a library outside its package", lambda m: m.update(library="../package/" + library))
    broken("not-json", "can't be read", files=lambda f: (f / "ruin-package.json").write_text("{"))

    shutil.rmtree(work)
    print("ok: the kit works without Rust, and says what's wrong with a package that doesn't fit")


main()
