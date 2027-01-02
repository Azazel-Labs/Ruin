#!/usr/bin/env bash
# The part of build.sh that's binutils' work: links the program, and assembles what starts it.
set -euo pipefail
cd "$(dirname "$0")"

for part in start.s "$1"/{table,builtins}.s; do
  m68k-linux-gnu-as -m68000 -o "$1/$(basename "$part" .s).o" "$part"
done
m68k-linux-gnu-ld -T table.ld --gc-sections --emit-relocs -o "$1/table.elf" "$1"/{start,table,builtins}.o
m68k-linux-gnu-as -m68000 --pcrel -o "$1/launch.o" launch.s
m68k-linux-gnu-ld -Ttext 0 -o "$1/launch.elf" -e 0 "$1/launch.o"
m68k-linux-gnu-objcopy -O binary -j .text "$1/launch.elf" "$1/launch.bin"
