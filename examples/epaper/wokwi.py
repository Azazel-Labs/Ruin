#!/usr/bin/env python3
"""Runs the program in Wokwi's simulator of the chip, with a panel of our own (board/chip), through a full refresh, two deep
sleeps and two quick refreshes, and compares each dot of the panel with the pages `cargo test` drew.

First `cargo test`, and `cargo build --release` in board/ with DASHBOARD_FAST=1. It needs clang with wasm-ld (or name one
in CLANG), wokwi-cli (github.com/wokwi/wokwi-cli) on the PATH or named in WOKWI_CLI, and a Wokwi account's token in
WOKWI_CLI_TOKEN. The program and the panel are uploaded to Wokwi to run there, and take about half of one of the 50 minutes
that a free account has in any 30 days. qemu.py checks the same with no account."""
import os
import pathlib
import shutil
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "esp32"))
from wokwi import png, ppm, wokwi  # noqa: E402


def compare(minute):
    shot, drawn = HERE / f"target/wokwi/{minute}.png", HERE / f"target/tmp/{minute}.ppm"
    (w, h, a), (w2, h2, b) = png(shot), ppm(drawn)
    if (w, h) != (w2, h2):
        print(f"{shot.name} is {w} by {h}, and {drawn.name} is {w2} by {h2}")
        return False
    # The ink isn't quite black or white, and has ghosts. Red, which the panel turns when it's misused, is neither.
    off = 0
    for i in range(0, len(a), 3):
        is_ink = max(a[i : i + 3]) - min(a[i : i + 3]) < 16
        off += not is_ink or (a[i] > 137) != (b[i] > 127)
    print(f"{shot.name}: {off} dots differ from {drawn.name}")
    return off == 0


def main():
    out = HERE / "target/wokwi"
    # So that what's compared is from this run.
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    chip = HERE / "board/chip/uc8179.chip"
    flags = "--target=wasm32-unknown-unknown -O2 -Wall -Wextra -Werror -ffreestanding -nostdlib".split()
    link = "-Wl,--import-memory -Wl,--export-table -Wl,--no-entry".split()
    clang = os.environ.get("CLANG", "clang")
    subprocess.run([clang, *flags, *link, "-o", out / "uc8179.chip.wasm", f"{chip}.c"], check=True)
    shutil.copy(f"{chip}.json", out)
    wokwi(HERE / "board", "--scenario", "scenario.yaml", "--timeout", "12000")
    sys.exit(not all([compare(minute) for minute in (500, 505, 510)]))


main()
