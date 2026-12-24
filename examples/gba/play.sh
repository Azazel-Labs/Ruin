#!/usr/bin/env bash
# Plays out/lantern-bay.gba in mGBA with no window, and checks every picture and how long each frame takes. ./mgba.sh gets
# mGBA first; or MGBA is a folder it made before.
set -euo pipefail
cd "$(dirname "$0")"
mgba=${MGBA:-$PWD/target/mgba}
case "$(uname -s)" in
  MINGW* | MSYS*) libs="-lws2_32 -lshlwapi -lole32 -lshell32 -luuid -lm -static" ;;
  *) libs="-lm -lpthread" ;;
esac
mkdir -p out
# shellcheck disable=SC2086
"${CC:-cc}" -O2 -Wall -DBUILD_STATIC -DENABLE_DIRECTORIES -include "$mgba/build/include/mgba/flags.h" -I"$mgba/src/include" \
  -I"$mgba/build/include" tests/play.c "$mgba/build/libmgba.a" $libs -o out/play
cargo run --quiet --locked --example frames > out/frames.txt
out/play out/lantern-bay.gba out/frames.txt tests/steps.txt
