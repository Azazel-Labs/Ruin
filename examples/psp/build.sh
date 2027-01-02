#!/usr/bin/env bash
# Builds the program as out/EBOOT.PBP. It takes `cargo psp` (`cargo xtask sdks install cargo-psp` gets it) and the Rust
# that game/rust-toolchain.toml names, with its `rust-src`: Rust's standard library for the console is built here.
set -euo pipefail
cd "$(dirname "$0")"
(cd game && cargo psp --release --locked)
mkdir -p out
cp game/target/mipsel-sony-psp-std/release/EBOOT.PBP out/EBOOT.PBP
wc -c < out/EBOOT.PBP | tr -d '\n' && echo " bytes"
