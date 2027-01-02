#!/usr/bin/env bash
# Builds the game for the Playdate's chip as target/pdex.elf, which Panic's pdc packs, says how big it is, and checks
# that the Playdate can load it. Needs no SDK, only `rustup component add rust-src llvm-tools`.
set -euo pipefail
cd "$(dirname "$0")"
host=$(rustc -vV | sed -n 's/^host: //p')
bin=$(rustc --print sysroot | tr '\\' /)/lib/rustlib/$host/bin
# playdate.json is Rust's own thumbv7em-none-eabihf for a Cortex-M7 whose floating point is single only. pdc moves the
# program by its 32-bit addresses, so none may be split across two instructions; core and alloc are built here too, as
# the ones that come with Rust split theirs. A panic stops the program where it is, with no message. All of that, and
# crankstart, use features Rust hasn't finished.
export RUSTC_BOOTSTRAP=1
RUSTFLAGS="-Zunstable-options -Cpanic=immediate-abort" \
  cargo rustc --locked --release -p lantern_bay "$@" --crate-type staticlib --target playdate.json -Zjson-target-spec \
  -Zbuild-std=core,alloc -Zbuild-std-features=optimize_for_size,compiler-builtins-mem
elf=target/pdex.elf
"$bin/rust-lld" -flavor gnu -T device.ld --emit-relocs --gc-sections -o $elf target/playdate/release/liblantern_bay.a
"$bin/llvm-size" -A $elf | grep -E '^\.(text|bss)'
kinds=$("$bin/llvm-readobj" -r $elf | grep -oE 'R_ARM_\w+' | sort -u)
# Calls and branches are relative, so only whole addresses have to move.
if moved=$(grep -vE '^R_ARM_(ABS32|THM_CALL|THM_JUMP(24|19|11|8)|NONE|REL32|PREL31)$' <<<"$kinds"); then
  echo "pdc can't move these kinds of address:" $moved
  exit 1
fi
if "$bin/llvm-objdump" -d $elf | grep -E '\.f64'; then
  echo "the Playdate has no double-precision floating point"
  exit 1
fi
