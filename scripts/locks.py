#!/usr/bin/env python3
"""Checks that every Cargo.lock in the repository still fits its Cargo.toml and the crates here that it uses.

The samples with a workspace of their own have a Cargo.lock of their own, which goes stale when Ruin's crates change
what they depend on: git merges that without a word, and only a build of the sample with `--locked` fails. `--fix`
brings the stale ones up to date, changing no more than it has to. The Unreal plugin's can only
be checked where Ferreal is checked out beside Ruin.
"""
import os
import re
import subprocess
import sys

UNREAL = "examples/unreal/Plugins/RuinUnreal/Rust/Cargo.lock"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def read(manifest, *args):
    """What Cargo says when it can't read `manifest` with its lock file as it is, or None."""
    run = subprocess.run(["cargo", "metadata", "--format-version", "1", "--manifest-path", manifest, *args], cwd=ROOT,
                         stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, encoding="utf-8")
    return re.sub(r"(?s)^.*?(?=error:)|\nhelp:.*", "", run.stderr).strip() if run.returncode else None


def main():
    fix = "--fix" in sys.argv[1:]
    locks = subprocess.run(["git", "ls-files", "Cargo.lock", "*/Cargo.lock"], cwd=ROOT, check=True, capture_output=True,
                           text=True).stdout.split()
    if not os.path.isdir(os.path.join(ROOT, "../Ferreal")):
        locks.remove(UNREAL)
        print(f"{UNREAL}: not checked, as Ferreal isn't beside Ruin")
    stale = []
    for lock in locks:
        why = read(lock.replace("Cargo.lock", "Cargo.toml"), "--locked")
        if why and fix:
            why = read(lock.replace("Cargo.lock", "Cargo.toml"))
            print(f"{lock}: {'still fails' if why else 'brought up to date'}")
        if why:
            stale.append(lock)
            print(f"{lock}:\n{why}\n")
    print(f"{len(locks) - len(stale)} of {len(locks)} lock files fit.")
    if stale:
        say = "Run `python scripts/locks.py --fix` and commit what it changes."
        if os.environ.get("GITHUB_ACTIONS"):
            print(f"::error title=Stale Cargo.lock::{', '.join(stale)}. {say}")
        sys.exit(say)


if __name__ == "__main__":
    main()
