#!/usr/bin/env bash
# Plays out/satchel.3dsx in the emulator Azahar, on a screen of no one's: presses and touches what tests/steps.txt says,
# films both of the console's screens, and compares them after each step with Ruin's own pictures of the pages. AZAHAR is
# the emulator's program (`cargo xtask sdks install azahar` gets it). Takes Linux with Xvfb and ffmpeg, and Python with
# Pillow. `./play.sh FILE` does the steps in FILE instead. The film stays in out/film.mkv, and with DEPTH=1 it has what
# each eye sees, side by side. FILM=FOLDER saves its pictures for ../../scripts/webp-anim.py.
set -euo pipefail
cd "$(dirname "$0")"
steps=${1:-tests/steps.txt}
rm -rf out/should out/shown
mkdir -p out/should
cargo run --quiet --locked --example pictures -- "$steps" out/should
python3 tests/recording.py "$steps" out/steps.ctm
python3 tests/watch.py "$steps" out
