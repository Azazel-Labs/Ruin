#!/bin/sh
# Builds Ruin's C library for the watch or the simulator Xcode is building for: a build phase of the app.
set -eu
case "$PLATFORM_NAME" in
  watchos) target=aarch64-apple-watchos ;;
  watchsimulator) target=aarch64-apple-watchos-sim ;;
  *) echo "error: no Ruin for $PLATFORM_NAME" >&2; exit 1 ;;
esac
# Xcode sets these for the watch, and Cargo builds programs for the Mac too.
unset SDKROOT LIBRARY_PATH CPATH || true
export PATH="$HOME/.cargo/bin:$PATH"
cd "$SRCROOT/../.."
# Without formulas, whose font is 400 KB, and with only the functions the app calls (docs/wrappers.md).
cargo rustc -p ruin-capi --release --locked --no-default-features --features threads --target "$target" --crate-type staticlib
mkdir -p "$BUILT_PRODUCTS_DIR"
cp "${CARGO_TARGET_DIR:-target}/$target/release/libruin_capi.a" "$BUILT_PRODUCTS_DIR/"
