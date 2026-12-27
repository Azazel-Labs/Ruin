#!/usr/bin/env bash
# Builds the program as out/voyages.vpk, or checks its code with `./build.sh clippy`. It takes VitaSDK
# (https://vitasdk.org) with VITASDK set to its folder, `cargo install cargo-vita`, and the Rust that
# game/rust-toolchain.toml names, which rustup gets by itself.
set -euo pipefail
cd "$(dirname "$0")"
export VITASDK=${VITASDK:-/usr/local/vitasdk}
export PATH="$VITASDK/bin:$PATH"
if [ "${1:-}" = clippy ]; then
  export PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_LIBDIR="$VITASDK/arm-vita-eabi/lib/pkgconfig" PKG_CONFIG_SYSROOT_DIR="$VITASDK"
  cd game
  exec cargo clippy --release --locked --target armv7-sony-vita-newlibeabihf \
    -Zbuild-std=std,panic_abort -- -D warnings
fi
# Room between the program's code and its data, where the packing tool puts what the console asks of a program.
export RUSTFLAGS="-Clink-arg=-Wl,--defsym=__sce_headroom=0x10000"
(cd game && cargo vita build vpk -- --release --locked)
mkdir -p out
cp game/target/armv7-sony-vita-newlibeabihf/release/voyages-vita.vpk out/voyages.vpk
wc -c < out/voyages.vpk | tr -d '\n' && echo " bytes"
