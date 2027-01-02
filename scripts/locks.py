#!/usr/bin/env python3
"""Checks that every Cargo.lock in the repository still fits its Cargo.toml and the crates here that it uses.

The samples with a workspace of their own have a Cargo.lock of their own, which goes stale when Ruin's crates change
what they depend on: git merges that without a word, and only a build of the sample with `--locked` fails. `--fix`
brings the stale ones up to date, changing no more than it has to. Each is read from its own folder, whose
.cargo/config.toml gives the engine integrations this repository's Ruin in place of crates.io's.
"""
import concurrent.futures
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def read(folder, *args):
    """What Cargo says when it can't read the Cargo.toml in `folder` with its lock file as it is, or None."""
    run = subprocess.run(["cargo", "metadata", "--format-version", "1", *args], cwd=os.path.join(ROOT, folder),
                         stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, encoding="utf-8")
    return re.sub(r"(?s)^.*?(?=error:)|\nhelp:.*", "", run.stderr).strip() if run.returncode else None


def main():
    fix = "--fix" in sys.argv[1:]
    locks = subprocess.run(["git", "ls-files", "Cargo.lock", "*/Cargo.lock"], cwd=ROOT, check=True, capture_output=True,
                           text=True).stdout.split()
    stale = []
    with concurrent.futures.ThreadPoolExecutor(6) as pool:
        found = list(pool.map(lambda lock: read(os.path.dirname(lock), "--locked"), locks))
    for lock, why in zip(locks, found):
        if why and fix:
            why = read(os.path.dirname(lock))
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
