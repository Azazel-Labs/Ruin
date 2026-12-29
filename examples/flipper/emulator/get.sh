#!/usr/bin/env bash
# Fetches FlipperEmu, an emulator of the Flipper Zero, and the Flipper's own firmware from its maker, and builds it, in
# target/flipperemu or where FLIPPEREMU says. For Linux and macOS. It takes git, gcc, ninja, Python and the headers of
# GLib, Pixman and GTK 3, and about 6 minutes.
set -euo pipefail
cd "$(dirname "$0")/.."
commit=e641edb824730869cb2c494fa1c8d831a11a5979
# The one that the flipperzero crate in board/Cargo.toml is for.
firmware=1.5.1
to=${FLIPPEREMU:-$PWD/target/flipperemu}
if [ ! -d "$to/.git" ]; then
  git init --quiet "$to"
fi
if [ "$(git -C "$to" rev-parse --verify --quiet HEAD || true)" != "$commit" ]; then
  git -C "$to" fetch --quiet --depth 1 https://github.com/KaraZajac/FlipperZeroEmu "$commit"
  git -C "$to" -c advice.detachedHead=false checkout --quiet "$commit"
fi
"$to/scripts/setup_qemu.sh"
"$to/scripts/fetch_firmware.py" --version "$firmware"
