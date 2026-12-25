#!/usr/bin/env bash
# Builds the cartridge as out/lantern-bay.gba, or checks its code with `./build.sh clippy`. The console's chip has no
# standard library already built, so that's built here, from `rustup component add rust-src`; the variable is what lets a
# stable Rust do it.
set -euo pipefail
cd "$(dirname "$0")"
export RUSTC_BOOTSTRAP=1
# agb 0.25 uses a feature of the library that has a new name since.
export RUSTFLAGS="-Zunstable-options -Cpanic=immediate-abort -Zcrate-attr=feature(allocator_ext) -Aunused_features -Clink-arg=-Tgba.ld"
# ARM's own instructions, which are twice the size of the chip's other ones and draw a fifth quicker.
options=(--release --locked -p lantern-bay --target armv4t-none-eabi -Zbuild-std=core,alloc)
if [ "${1:-}" = clippy ]; then
  exec cargo clippy "${options[@]}" -- -D warnings
fi
cargo build "${options[@]}"
bin="$(rustc --print sysroot | tr '\\' /)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin"
elf=target/armv4t-none-eabi/release/lantern-bay
mkdir -p out
"$bin/llvm-objcopy" -O binary "$elf" out/lantern-bay.gba
"$bin/llvm-size" -A "$elf" | grep -E "iwram|ewram|bss|text"
wc -c < out/lantern-bay.gba | tr -d '\n' && echo " bytes"
