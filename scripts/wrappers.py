"""Compiles what `cargo xtask wrappers` writes for several choices of features, to see that each stands by itself.

    python scripts/wrappers.py FOLDER [--skip-missing]

It writes them to FOLDER, without building the library: the header as C99 and C++11, the C# with everything there is for
the features, the Lua, and the Swift where there's a swiftc. It needs gcc and g++, dotnet and luajit; --skip-missing leaves
out what isn't installed.
"""

import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Each feature that adds functions alone, as most mistakes are something that's another's, then some together.
CHOICES = ["", "bind", "components", "gpu", "im", "views3d", "browser", "bind gpu math", "api", "api browser emoji inspector"]
# Each C# extra, and what it needs.
EXTRAS = {"mvvm": "bind"}


def has(tool: str) -> bool:
    if shutil.which(tool):
        return True
    if "--skip-missing" in sys.argv:
        return False
    sys.exit(f"{tool} isn't installed (--skip-missing leaves it out)")


def run(*args: object, **more: object) -> None:
    subprocess.run([str(a) for a in args], check=True, **more)


def main() -> None:
    folders = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(folders) != 1:
        sys.exit(__doc__)
    tools = {tool: has(tool) for tool in ("gcc", "g++", "dotnet", "luajit")}
    for choice in CHOICES:
        features = choice.split()
        print(f"-- {choice or 'no features'}", flush=True)
        folder = pathlib.Path(folders[0]).resolve() / (choice.replace(" ", "-") or "none")
        folder.mkdir(parents=True, exist_ok=True)
        extras = [e for e, needs in EXTRAS.items() if needs in features or "api" in features]
        quoted = lambda names: ", ".join(f'"{n}"' for n in names)
        config = folder / "ruin.toml"
        config.write_text(f"features = [{quoted(features)}]\n\n[csharp]\nextras = [{quoted(extras)}]\n\n[lua]\n\n[swift]\n")
        run("cargo", "xtask", "wrappers", config, "--no-library", cwd=ROOT)
        run("cargo", "xtask", "wrappers", config, "--check", cwd=ROOT)
        made = folder / "ruin"
        strict = ["-Wall", "-Wextra", "-Werror", "-pedantic", "-fsyntax-only", f"-I{made / 'include'}", "-"]
        for tool, language in (("gcc", ["-x", "c", "-std=c99"]), ("g++", ["-x", "c++", "-std=c++11"])):
            if tools[tool]:
                run(tool, *language, *strict, input=b'#include "ruin.h"\n')
        if tools["g++"]:
            run("g++", "-x", "c++", "-std=c++17", *strict, input=b'#include "ruin_element.hpp"\n')
        if tools["dotnet"]:
            run("dotnet", "build", made / "csharp", "--nologo", "-v", "q", "-warnaserror")
        if tools["luajit"]:
            run("luajit", "-e", 'package.path = "?.lua"; assert(require("ruin_native").RUIN_ABI_VERSION)', cwd=made / "lua")
        if shutil.which("swiftc"):
            sources = made / "swift" / "Sources"
            run("swiftc", "-typecheck", "-warnings-as-errors", "-I", sources / "CRuin", sources / "Ruin" / "RuinElement.swift")
    print("every choice of features stands by itself")


main()
