#!/usr/bin/env bash
# Builds out/lantern-bay.elf, the menu as an openfpgaOS program, and out/card, what to copy to the Pocket's memory card.
# Needs `rustup target add riscv32imafc-unknown-none-elf`, openfpgaOS's SDK, whose folder OPENFPGA_SDK says, and
# riscv64-unknown-elf-gcc. Where that's in another system than Rust, as in WSL, LINK has the command that runs link.sh there.
set -euo pipefail
cd "$(dirname "$0")"
sdk=${OPENFPGA_SDK:?where openfpgaOS\'s SDK is: \`cargo xtask sdks install pocket\` gets it}
target=riscv32imafc-unknown-none-elf
cargo rustc --locked --release -p lantern-glue --crate-type staticlib --target $target
mkdir -p out
cp "${CARGO_TARGET_DIR:-target}/$target/release/liblantern_glue.a" out/
${LINK:-./link.sh} "$sdk"
./card.sh "$sdk"
