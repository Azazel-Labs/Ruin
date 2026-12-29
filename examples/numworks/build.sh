#!/usr/bin/env bash
# Builds the app with NumWorks' own `nwlink`, which it fetches with npx: target/numworks/grade.nwa for the calculator, or,
# with `./build.sh simulator`, target/numworks/grade.nwb for NumWorks' simulator on this computer. For Linux, macOS or WSL.
# The first needs `rustup target add thumbv7em-none-eabihf` and arm-none-eabi-gcc, the second gcc or clang.
set -euo pipefail
cd "$(dirname "$0")"
out=target/numworks
lib=${CARGO_TARGET_DIR:-target}
mkdir -p $out
nwlink() { npx --yes -- nwlink@1.0.0 "$@"; }
# Nwlink puts quotes around the folder of eadk.h.
flags() { nwlink "$1" | tr -d '"'; }

if [ "${1:-}" = simulator ]; then
  cargo rustc --locked --release -p final-grade-glue --crate-type staticlib
  undefined=
  if [ "$(uname)" = Darwin ]; then undefined=-Wl,-undefined,dynamic_lookup; fi
  # shellcheck disable=SC2046,SC2086
  cc -std=c11 -Wall -Wextra -O2 $(flags eadk-cflags-simulator) $(flags eadk-ldflags-simulator) $undefined app/main.c \
    "$lib/release/libfinal_grade_glue.a" -lpthread -ldl -lm -o $out/grade.nwb
  exit
fi

target=thumbv7em-none-eabihf
cargo rustc --locked --release -p final-grade-glue --crate-type staticlib --target $target
nwlink png-icon-o app/icon.png $out/icon.o
# The calculator, or `nwlink nwa-bin`, gives the app its place in memory, so this keeps what's needed for that. A panic
# stops the app where it is, so nothing reads the tables for unwinding.
# shellcheck disable=SC2046
arm-none-eabi-gcc -std=c11 -Wall -Wextra -Os -ffunction-sections -fdata-sections $(flags eadk-cflags-device) \
  $(flags eadk-ldflags-device) -nostdlib -Wl,-e,main -Wl,-u,eadk_app_name -Wl,-u,eadk_app_icon -Wl,-u,eadk_api_level \
  -Wl,--gc-sections app/main.c $out/icon.o "$lib/$target/release/libfinal_grade_glue.a" -o $out/grade.o
arm-none-eabi-objcopy --strip-debug --remove-section='.ARM.exidx*' --remove-section='.rel.ARM.exidx*' \
  $out/grade.o $out/grade.nwa
