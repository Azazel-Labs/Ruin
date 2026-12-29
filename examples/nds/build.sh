#!/usr/bin/env bash
# Builds the game as out/xylophone.nds, or checks its code with `./build.sh clippy`. The console has two chips, and each has
# a program. Neither has a standard library already built, so that's built here, from `rustup component add rust-src`; the
# variable is what lets a stable Rust do it. `./build.sh times` makes one that says how long each frame takes.
set -euo pipefail
cd "$(dirname "$0")"
export RUSTC_BOOTSTRAP=1
export CARGO_TARGET_ARMV5TE_NONE_EABI_RUSTFLAGS="-Clink-arg=-Tds9.ld"
# The library asks for the second: some of its functions are for a DSi alone, and mustn't stand in for others like them.
export CARGO_TARGET_THUMBV4T_NONE_EABI_RUSTFLAGS="-Clink-arg=-Tds7.ld -Zmerge-functions=disabled"
features=()
if [ "${1:-}" = times ]; then
  features=(--features times)
fi
options=(--release --locked -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem)
arm9=("${options[@]}" -p xylophone-arm9 --target armv5te-none-eabi "${features[@]}")
# The second chip's memory only holds its program when that's small.
arm7=("${options[@]}" -p xylophone-arm7 --target thumbv4t-none-eabi --config "profile.release.opt-level='s'")
if [ "${1:-}" = clippy ]; then
  cargo clippy "${arm9[@]}" -- -D warnings
  exec cargo clippy "${arm7[@]}" -- -D warnings
fi
cargo build "${arm9[@]}"
cargo build "${arm7[@]}"
mkdir -p out
cargo run --quiet --locked --example pack -- target/armv5te-none-eabi/release/xylophone-arm9 \
  target/thumbv4t-none-eabi/release/xylophone-arm7 out/xylophone.nds
