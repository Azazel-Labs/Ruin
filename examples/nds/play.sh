#!/usr/bin/env bash
# Plays out/xylophone.nds in melonDS with no window, and checks every picture and what's heard. ./melonds.sh gets melonDS
# first; or MELONDS is a folder it made before. `./play.sh FILE` does what FILE says instead of tests/steps.txt,
# FILM=folder saves every other picture there, SOUND=file what's heard, and LOG=1 shows what the emulator says.
set -euo pipefail
cd "$(dirname "$0")"
melonds=${MELONDS:-$PWD/target/melonds}
case "$(uname -s)" in
  MINGW* | MSYS*) libs="-lws2_32 -static" ;;
  *) libs="-lpthread" ;;
esac
mkdir -p out ${FILM:+"$FILM"}
# shellcheck disable=SC2086
"${CXX:-c++}" -O2 -std=gnu++17 -fwrapv -Wno-invalid-offsetof -DARCHITECTURE_x86_64=1 -DNOMINMAX -I"$melonds/src/src" \
  tests/play.cpp "$melonds/build/src/libcore.a" "$melonds/build/src/teakra/src/libteakra.a" $libs -o out/play
cargo run --quiet --locked --example pictures -- "${1:-tests/steps.txt}" > out/pictures.txt
out/play out/xylophone.nds out/pictures.txt
