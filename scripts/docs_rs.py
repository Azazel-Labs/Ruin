#!/usr/bin/env python3
"""Builds the API docs of each crate that's published as docs.rs does, so that a release can't be without them.

    python3 scripts/docs_rs.py           # build them, on Linux
    python3 scripts/docs_rs.py --check   # only check that ruin's Cargo.toml names every feature

docs.rs builds a crate after it's out, with the features its Cargo.toml asks for under [package.metadata.docs.rs], on a
machine that has some system libraries and not others. A machine that Ruin is built on has more of them, so this hides
what docs.rs doesn't have.
"""
import argparse, os, shutil, subprocess, sys, tempfile, tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The features that docs.rs can't build, and why.
LEFT_OUT = {"linux-console-kms": "libseat, which docs.rs doesn't have"}
# The system libraries that Ruin's crates look for and docs.rs has. Before adding one, find it in its list:
# https://github.com/rust-lang/crates-build-env/blob/master/linux/packages.txt
HAS = {"libudev"}
# In place of pkg-config, which is how a crate finds a system library.
PKG_CONFIG = """#!/bin/sh
for arg in "$@"; do
  # One can come with the version it wants: "libudev >= 1.0".
  case "${{arg%% *}}" in
    -*|[0-9]*|\\<*|\\>*|=*) ;;
    {has}) ;;
    *) echo "docs.rs doesn't have $arg: leave out the feature that needs it (scripts/docs_rs.py)" >&2; exit 1 ;;
  esac
done
exec {real} "$@"
"""


def crates(root=ROOT):
    """The Cargo.toml of each crate that's published, by name."""
    out = {}
    for folder in sorted(os.listdir(f"{root}/crates")):
        path = f"{root}/crates/{folder}/Cargo.toml"
        if os.path.exists(path):
            with open(path, "rb") as f:
                manifest = tomllib.load(f)
            if manifest["package"].get("publish") is not False:
                out[manifest["package"]["name"]] = manifest
    return out


def asked(manifest):
    """What a crate asks docs.rs for."""
    return manifest["package"].get("metadata", {}).get("docs", {}).get("rs", {})


def problems(manifest, left_out=LEFT_OUT):
    """What's wrong with the features that `ruin` asks docs.rs to build."""
    named, has = set(asked(manifest).get("features", [])), set(manifest["features"]) - {"default"}
    out = [f"`{f}` is new: name it for docs.rs, or say in scripts/docs_rs.py why docs.rs can't build it" for f in sorted(has - named - set(left_out))]
    out += [f"`{f}` isn't a feature" for f in sorted(named - has)]
    return out + [f"docs.rs can't build `{f}`: it needs {left_out[f]}" for f in sorted(named & set(left_out))]


def build(manifests):
    real = shutil.which("pkg-config")
    if not real or sys.platform != "linux":
        sys.exit("This builds the docs on Linux, with pkg-config, as docs.rs does")
    with tempfile.TemporaryDirectory() as folder:
        fake = os.path.join(folder, "pkg-config")
        with open(fake, "w", encoding="utf-8") as f:
            f.write(PKG_CONFIG.format(has="|".join(sorted(HAS)), real=real))
        os.chmod(fake, 0o755)
        env = {**os.environ, "PKG_CONFIG": fake, "DOCS_RS": "1", "RUSTDOCFLAGS": "-D warnings"}
        for name, manifest in manifests.items():
            args = ["--all-features"] if asked(manifest).get("all-features") else ["--features", ",".join(asked(manifest).get("features", []))]
            print(f"-- {name}", flush=True)
            subprocess.run(["cargo", "doc", "--locked", "--lib", "--no-deps", "-p", name, *args], cwd=ROOT, env=env, check=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    manifests = crates()
    wrong = problems(manifests["ruin"])
    for w in wrong:
        print(f"::error file=crates/ruin/Cargo.toml::{w}" if os.environ.get("GITHUB_ACTIONS") else w)
    if wrong:
        sys.exit(1)
    if not args.check:
        build(manifests)


if __name__ == "__main__":
    main()
