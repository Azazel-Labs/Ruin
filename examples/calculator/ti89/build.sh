#!/usr/bin/env bash
# Builds elements.89z and elemdata.89y, to send to the TI-89. It needs Rust with its own source code (`rustup component
# add rust-src llvm-tools`) and GNU binutils for the 68000 (`apt install binutils-m68k-linux-gnu`).
set -euo pipefail
cd "$(dirname "$0")"
out=${CARGO_TARGET_DIR:-$PWD/target}
mkdir -p "$out"
# The chip isn't one that Rust comes ready for: this builds its `core` and `alloc` too, which stable Rust doesn't let on.
# LLVM's last step is run apart, as it makes mistakes for this chip that `pack` works around (see its `hidden.rs` and
# `older.rs`): so this wants the program as LLVM's own text, and the arithmetic that the chip can't do itself
# (`compiler_builtins`).
RUSTC_BOOTSTRAP=1 RUSTFLAGS="-Ctarget-cpu=M68000 --emit=llvm-ir" CARGO_TARGET_DIR=$out \
  cargo build -q --locked --release -Zbuild-std=core,alloc --target m68k-unknown-none-elf
# DEBT(until it's known what goes wrong in it): `-disable-cgp` leaves out a step of LLVM's (CodeGenPrepare) after which the
# page's text isn't laid out right. The checks in `emulator` are what say that nothing else is.
llc=$(find "$(rustc --print sysroot)" -name 'llc*' -path '*/bin/*' | head -1)
pack() { CARGO_TARGET_DIR=$out cargo run -q --locked --manifest-path ../pack/Cargo.toml -- "$@"; }
part() {
  # The newest, as there's one for each way it was ever built.
  found=$(find "$out/m68k-unknown-none-elf/release" -name "$1-*.ll" -printf '%T@ %p\n' | sort -n | tail -1)
  pack hide "${found#* }" "$out/$2.ll"
  "$llc" -O2 -disable-cgp -function-sections -data-sections "$out/$2.ll" -o "$out/$2.llc"
  pack older "$out/$2.llc" "$out/$2.s"
}
part elements_ti89 table
part compiler_builtins builtins
${BINUTILS:-./link.sh} "$out"
pack ti89 "$out/launch.bin" "$out/table.elf" "$out"
