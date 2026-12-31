#!/usr/bin/env python3
"""Runs the program for the chip in Wokwi's simulator, with a finger of its own as there's no panel, and checks that it ends
up with the picture `cargo test` drew. qemu.py does the same with no account.

First `cargo test`, and `cargo build --release` in board/ with PAPERS3_DEMO=1. It needs wokwi-cli
(github.com/wokwi/wokwi-cli), on the PATH or named in WOKWI_CLI, and a Wokwi account's token in WOKWI_CLI_TOKEN. The program
is uploaded to Wokwi to run there."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "esp32"))
from wokwi import wokwi  # noqa: E402

said = (HERE / "target/tmp/demo.txt").read_text().strip()
wokwi(HERE / "board", "--timeout", "30000", "--fail-text", "panicked", "--expect-text", said)
