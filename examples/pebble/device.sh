#!/usr/bin/env bash
# Builds the app's Rust half for the watch's chip, as watch/lib/libtoday.a, which Pebble's SDK links with the C half.
# Needs `rustup component add rust-src llvm-tools`, and clang or Arm's gcc for a few lines of assembly in the `psm`
# crate, but no SDK.
set -euo pipefail
cd "$(dirname "$0")"
target=thumbv8m.main-none-eabi
host=$(rustc -vV | sed -n 's/^host: //p')
bin=$(rustc --print sysroot | tr '\\' /)/lib/rustlib/$host/bin
if command -v arm-none-eabi-gcc >/dev/null; then cc=arm-none-eabi-gcc; else cc=clang; fi
export CC_thumbv8m_main_none_eabi=${CC_thumbv8m_main_none_eabi:-$cc} AR_thumbv8m_main_none_eabi=$bin/llvm-ar
# With no floating point unit, as the watch's system has it off for apps. An app can be loaded anywhere, so its code
# finds addresses through a table; core and alloc are built here too, to do the same. A panic stops the app where it is,
# with no message. All of that uses features Rust hasn't finished.
export RUSTC_BOOTSTRAP=1
RUSTFLAGS="-Crelocation-model=pic -Cforce-unwind-tables=no -Zunstable-options -Cpanic=immediate-abort" \
  cargo rustc --locked --release -p today-glue --crate-type staticlib --target $target \
  -Zbuild-std=core,alloc -Zbuild-std-features=optimize_for_size
mkdir -p watch/lib
# The `libc_alloc` crate takes its memory from C's `memalign`, which Pebble's library doesn't have. These two are in main.c.
"$bin/llvm-objcopy" --redefine-sym memalign=rust_alloc --redefine-sym free=rust_free \
  target/$target/release/libtoday_glue.a watch/lib/libtoday.a
