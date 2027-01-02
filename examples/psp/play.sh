#!/usr/bin/env bash
# Plays out/EBOOT.PBP in the emulator PPSSPP, on a screen of no one's: presses what tests/steps.txt says, and compares the
# screen after each step with Ruin's own picture of it. PPSSPP is the emulator's program (`cargo xtask sdks install ppsspp`
# gets it). Takes Linux with Xvfb, xdotool, ffmpeg and a Vulkan driver (Mesa has one for computers without a graphics
# card, in mesa-vulkan-drivers), and Python with Pillow. `./play.sh FILE` does the steps in FILE instead, and FILM=FOLDER
# saves pictures of the screen for ../../scripts/webp-anim.py.
set -euo pipefail
cd "$(dirname "$0")"
steps=${1:-tests/steps.txt}
rm -rf out/should out/shown
mkdir -p out/should
cargo run --quiet --locked --example pictures -- "$steps" out/should
xvfb-run -a -s "-screen 0 480x272x24" python3 tests/watch.py "$steps" out
