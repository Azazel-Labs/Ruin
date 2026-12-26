#!/usr/bin/env bash
# Fetches the mGBA emulator's source and builds its library, with nothing to look at or listen to, in target/mgba, for
# play.sh. Takes git, CMake and a C compiler.
set -euo pipefail
cd "$(dirname "$0")"
version=0.11.0
commit=d93e4449b8b2ed334e70bd1eb629d3a4484851cb
to=${MGBA:-$PWD/target/mgba}
if [ ! -d "$to/src" ]; then
  git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$version" https://github.com/mgba-emu/mgba.git "$to/src"
fi
if [ "$(git -C "$to/src" rev-parse HEAD)" != "$commit" ]; then
  echo "mGBA $version isn't the commit it was" >&2
  exit 1
fi
without=()
for part in ENABLE_DEBUGGERS ENABLE_SCRIPTING USE_ELF USE_JSON_C USE_LIBZIP USE_LUA USE_LZMA USE_MINIZIP USE_PNG \
  USE_SQLITE3 USE_ZLIB; do
  without+=("-D$part=OFF")
done
cmake -S "$to/src" -B "$to/build" -DCMAKE_BUILD_TYPE=Release -DLIBMGBA_ONLY=ON "${without[@]}"
cmake --build "$to/build" --parallel "$(nproc)"
