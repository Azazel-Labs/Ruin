#!/usr/bin/env bash
# Builds the program as out/satchel.3dsx, or checks its code with `./build.sh clippy`. It takes devkitPro's tools for the
# 3DS (https://devkitpro.org/wiki/Getting_Started, the group 3ds-dev), clang, and `rustup component add rust-src`: Rust's
# standard library for the console is built here, which the variable lets a stable Rust do.
set -euo pipefail
cd "$(dirname "$0")"
export DEVKITPRO=${DEVKITPRO:-/opt/devkitpro}
export DEVKITARM=${DEVKITARM:-$DEVKITPRO/devkitARM}
export PATH="$DEVKITARM/bin:$DEVKITPRO/tools/bin:$PATH"
export RUSTC_BOOTSTRAP=1
export RUSTFLAGS="-L$DEVKITPRO/libctru/lib -lctru"
options=(--release --locked --manifest-path game/Cargo.toml --target armv6k-nintendo-3ds -Zbuild-std=std,panic_abort)
if [ "${1:-}" = clippy ]; then
  exec cargo clippy "${options[@]}" -- -D warnings
fi
cargo build "${options[@]}"
mkdir -p out
smdhtool --create Satchel "Ruin on the Nintendo 3DS" "Azazel Labs" "$DEVKITPRO/libctru/default_icon.png" out/satchel.smdh
3dsxtool game/target/armv6k-nintendo-3ds/release/satchel-3ds.elf out/satchel.3dsx --smdh=out/satchel.smdh
wc -c < out/satchel.3dsx | tr -d '\n' && echo " bytes"
