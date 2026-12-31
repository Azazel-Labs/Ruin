#!/usr/bin/env python3
"""Runs the program for the chip in Espressif's QEMU, with a finger of its own as there's no panel, and checks that it ends up
with the picture `cargo test` drew. That tries the chip's two cores and the memory beside it, and not how fast it is.

First `cargo test`, and in board/, with PAPERS3_DEMO=1, `cargo build --release --no-default-features --features uart`, as
QEMU has nothing on the USB port. It needs qemu-system-xtensa from github.com/espressif/qemu and espflash, on the PATH or
named in QEMU_XTENSA and ESPFLASH, which `cargo xtask sdks install esp-qemu-xtensa espflash` gets."""
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time

HERE = pathlib.Path(__file__).resolve().parent
PROGRAM = HERE / "target/xtensa-esp32s3-none-elf/release/board"
# Real seconds, of which it takes a few.
MOST = 120


def main():
    want = (HERE / "target/tmp/demo.txt").read_text().strip()
    with tempfile.TemporaryDirectory(prefix="ruin-s3-") as folder:
        flash = pathlib.Path(folder) / "flash.bin"
        image = [os.environ.get("ESPFLASH", "espflash"), "save-image", "--chip", "esp32s3", "--merge"]
        subprocess.run([*image, "--flash-size", "16mb", "--skip-update-check", PROGRAM, flash], check=True)
        run = [os.environ.get("QEMU_XTENSA", "qemu-system-xtensa"), "-machine", "esp32s3", "-display", "none"]
        run += ["-m", "8M", "-global", "driver=ssi_psram,property=is_octal,value=true"]
        # To a file, as on Linux it says nothing to `stdio` when there's nobody to type.
        serial = pathlib.Path(folder) / "serial.txt"
        run += ["-drive", f"file={flash},if=mtd,format=raw", "-monitor", "none", "-serial", f"file:{serial}"]
        began, said = time.monotonic(), ""
        qemu = subprocess.Popen(run, stdin=subprocess.DEVNULL)
        try:
            while qemu.poll() is None and time.monotonic() - began < MOST:
                time.sleep(0.2)
                said = serial.read_text(errors="replace") if serial.exists() else ""
                # Whole lines only.
                if re.search(r"(panicked|the demo ends).*\n", said):
                    break
        finally:
            qemu.kill()
            qemu.wait()
    print(said)
    if want not in said:
        sys.exit(f"In QEMU: it hasn't said {want!r} in {time.monotonic() - began:.0f} seconds")
    print(f"In QEMU it ends with the picture that cargo test drew, after {time.monotonic() - began:.0f} seconds")


if __name__ == "__main__":
    main()
