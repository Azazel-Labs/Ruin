#!/usr/bin/env python3
"""Builds the code people have, written for the last release, with this one, as they will on upgrading.

    python3 scripts/careful/upgrade.py --old CHECKOUT

It lays the last release's samples over this checkout, as it's meant for a checkout of its own on CI: the `ruin` command and
its samples, the Bevy, macroquad, Rhai, Rune, Godot, installer, handheld, e-reader, terminal, Cloud Phone, Android and TV
ones, the C examples and the C# tests. cargo-semver-checks
(scripts/breaking.py) compares signatures; this finds what it can't: a type that's no longer inferred, a trait that's
ambiguous now, a C function that's gone. What stops building must be something a `breaking` note tells people of.
Without such a note it stops the release. With one, the careful review reads whether the note is enough to fix it.
"""
import argparse, glob, os, shutil, subprocess, sys

import common

SAMPLES = ["examples", "crates/ruin/src/bin", "crates/ruin/examples", "crates/ruin-capi/bindings/csharp/tests"]
CC = ["gcc", "-std=c99", "-O1", "-Wall", "-Wextra", "-Werror", "-pedantic", "-Icrates/ruin-capi/include"]
CARGO = ["cargo", "check"]


def builds(root):
    """(what, folder, command) for everything to build in the checkout at `root`."""
    out = [
        ("The `ruin` command and its samples", ".", [*CARGO, "-p", "ruin", "--features", "cli,inspector", "--bins"]),
        ("Ruin's own examples", ".", [*CARGO, "-p", "ruin", "--all-features", "--examples"]),
        ("Bevy", "examples/bevy", [*CARGO, "--all-targets"]),
        ("macroquad", "examples/macroquad", [*CARGO, "--all-targets"]),
        ("Rhai", "examples/rhai", [*CARGO, "--all-targets"]),
        ("Rune", "examples/rune", [*CARGO, "--all-targets"]),
        ("Godot", "examples/godot", [*CARGO, "--all-targets"]),
        ("The installer", "examples/installer", [*CARGO, "--all-targets"]),
        ("The handhelds' launcher", "examples/handheld", [*CARGO, "--all-targets"]),
        ("Linux phones", "examples/linux-phone", [*CARGO, "--all-targets"]),
        ("The e-readers' app", "examples/ereader", [*CARGO, "--all-targets"]),
        ("The terminal", "examples/terminal", [*CARGO, "--all-targets"]),
        ("Cloud Phone", "examples/cloud-phone", [*CARGO, "--target", "wasm32-unknown-unknown"]),
        ("Android", "examples/android", [*CARGO, "--target", "aarch64-linux-android"]),
        ("The TV app", "examples/tv", [*CARGO, "--target", "aarch64-linux-android"]),
    ]
    library = "target/release/libruin_capi.a"
    for path in sorted(glob.glob(f"{root}/examples/c/*.c")):
        name = os.path.basename(path)
        out.append((f"C, {name}", ".", [*CC, f"examples/c/{name}", library, "-lpthread", "-ldl", "-lm", "-o", "target/sample"]))
    out.append(("C#", ".", ["dotnet", "run", "--project", "crates/ruin-capi/bindings/csharp/tests", "-p:SkipCargo=true"]))
    return [b for b in out if os.path.isdir(os.path.join(root, b[1]))]


def build(root, folder, command):
    """(whether it built, its errors, all it said)."""
    env = {**os.environ, "CARGO_TERM_COLOR": "never", "RUIN_CAPI_LIB": os.path.join(root, "target/release/libruin_capi.so"), 
           "DOTNET_NOLOGO": "1", "DOTNET_CLI_TELEMETRY_OPTOUT": "1"}
    done = subprocess.run(command, cwd=os.path.join(root, folder), env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8", errors="replace")
    errors = [line for line in done.stdout.splitlines() if line.startswith("error") or ": error" in line]
    return done.returncode == 0, "; ".join(errors[:4]) or done.stdout.strip()[-500:], done.stdout


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--old", required=True, help="a checkout of the last release")
    args = ap.parse_args()
    if not os.environ.get("CI"):
        sys.exit("This lays older files over the checkout it's in: it runs on CI, or with CI=1 in a checkout of its own")
    old, new, last = os.path.abspath(args.old), common.ROOT, common.last_release()
    report = common.Report(f"Code written for {last}, built with this")
    there = [p for p in SAMPLES if os.path.exists(os.path.join(old, p))]
    # A sample's new files would be built with its old ones otherwise.
    shutil.rmtree(os.path.join(new, "examples"))
    subprocess.run(["git", "checkout", "--quiet", last, "--", *there], cwd=new, check=True)
    # The engine integrations ask crates.io for the last release's Ruin. Someone who upgrades asks for this one, which
    # their .cargo/config.toml then takes from this checkout.
    now = common.changes.Repo(new).version()
    for path in glob.glob(f"{new}/examples/**/Cargo.toml", recursive=True):
        with open(path, encoding="utf-8") as f:
            text = f.read()
        with open(path, "w", encoding="utf-8") as f:
            f.write(common.changes.required(text, last[1:], now))
    library = ["cargo", "build", "--release", "--locked", "-p", "ruin-capi"]
    subprocess.run(library, cwd=new, check=True)
    old_library = False
    rows, broken = [], []
    for what, folder, command in builds(new):
        fine, why, log = build(new, folder, command)
        said = "builds"
        if not fine:
            print(log, flush=True)
            # Only what built with the last release can have been broken since.
            if command[0] in ("gcc", "dotnet") and not old_library:
                subprocess.run(library, cwd=old, check=True)
                old_library = True
            if build(old, folder, command)[0]:
                said = "**no longer builds**"
                broken.append((what, why))
            else:
                said = "didn't build with the last release either"
        rows.append((what, said))
    report.say("| Sample | |\n|---|---|")
    for row in rows:
        report.say(f"| {row[0]} | {row[1]} |")
    report.say()
    for what, why in broken:
        if common.breaks():
            report.say(f"- {what} no longer builds: {why}. The careful review reads whether a breaking note says how to fix it")
        else:
            report.problem(f"{what}, as the last release had it, no longer builds, and no note in changes/ says that anything breaks: {why}")
    report.end()


if __name__ == "__main__":
    main()
