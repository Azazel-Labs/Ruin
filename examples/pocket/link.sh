#!/usr/bin/env bash
# The C compiler's part of build.sh, given the SDK's folder: compiles main.c and links it with Ruin's half and C's library,
# with the settings of the SDK's own src/sdk/sdk.mk.
set -euo pipefail
cd "$(dirname "$0")"
sdk=$1/src/sdk
chip="-march=rv32imafc -mabi=ilp32f"
${CROSS:-riscv64-unknown-elf-}gcc $chip -O2 -Wall -Wextra -Werror -ffunction-sections -fdata-sections \
  -nostdinc -isystem "$sdk/include" -isystem "$sdk/musl/include" -isystem "$(${CROSS:-riscv64-unknown-elf-}gcc -print-file-name=include)" \
  -nostdlib -static -T "$sdk/app.ld" -Wl,--gc-sections -Wl,--no-warn-rwx-segments \
  -o out/lantern-bay.elf "$sdk"/musl/lib/crt{1,i,n}.o os/main.c "$sdk/of_init.c" out/liblantern_glue.a \
  -L"$sdk/musl/lib" -Wl,--start-group -lc -lm -lgcc -Wl,--end-group
${CROSS:-riscv64-unknown-elf-}size out/lantern-bay.elf
