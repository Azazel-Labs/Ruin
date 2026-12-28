#!/usr/bin/env bash
# Plays out/lantern-bay.gba in mGBA with no window, and checks every picture and how long each frame takes. ./mgba.sh gets
# mGBA first; or MGBA is a folder it made before. `./play.sh FILE` presses the buttons in FILE instead of
# tests/steps.txt, and FILM=folder saves every other picture there. ROM=file plays another cartridge, and BIOS=file starts
# it through a BIOS, as a console does.
set -euo pipefail
cd "$(dirname "$0")"
mgba=${MGBA:-$PWD/target/mgba}
case "$(uname -s)" in
  MINGW* | MSYS*) libs="-lws2_32 -lshlwapi -lole32 -lshell32 -luuid -lm -static" ;;
  *) libs="-lm -lpthread" ;;
esac
steps=${1:-tests/steps.txt}
mkdir -p out ${FILM:+"$FILM"}
# shellcheck disable=SC2086
"${CC:-cc}" -O2 -Wall -DBUILD_STATIC -DENABLE_DIRECTORIES -include "$mgba/build/include/mgba/flags.h" -I"$mgba/src/include" \
  -I"$mgba/build/include" tests/play.c "$mgba/build/libmgba.a" $libs -o out/play
cargo run --quiet --locked --example frames -- "$steps" > out/frames.txt
out/play "${ROM:-out/lantern-bay.gba}" out/frames.txt "$steps"
