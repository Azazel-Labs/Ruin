#!/usr/bin/env bash
# Fetches the melonDS emulator's source and builds its core, with nothing to look at or listen to, in target/melonds, for
# play.sh. Takes git, CMake and a C++ compiler. Its BIOS and firmware are free ones that come with it, not Nintendo's.
set -euo pipefail
cd "$(dirname "$0")"
version=1.1
commit=b86390e4428bf38ce4c1ce0e9ca446d6d25955e8
to=${MELONDS:-$PWD/target/melonds}
if [ ! -d "$to/src" ]; then
  git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$version" https://github.com/melonDS-emu/melonDS.git "$to/src"
fi
if [ "$(git -C "$to/src" rev-parse HEAD)" != "$commit" ]; then
  echo "melonDS $version isn't the commit it was" >&2
  exit 1
fi
# play.sh compiles against its headers, which need these the same: only the plain parts are in.
cmake -S "$to/src" -B "$to/build" -DCMAKE_BUILD_TYPE=Release -DBUILD_QT_SDL=OFF -DENABLE_OGLRENDERER=OFF -DENABLE_JIT=OFF \
  -DENABLE_GDBSTUB=OFF -DENABLE_LTO_RELEASE=OFF
cmake --build "$to/build" --parallel "$(nproc)" --target core teakra
