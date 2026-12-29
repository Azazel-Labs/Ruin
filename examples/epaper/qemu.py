#!/usr/bin/env python3
"""Runs the program for the chip in Espressif's QEMU (see ../esp32/c3.py), with a panel of our own, through a full refresh,
two deep sleeps and two quick refreshes, and compares each dot of the panel with the pages `cargo test` drew.

First `cargo test`, and `cargo build --release` in board/ with DASHBOARD_FAST=1. It needs qemu-system-riscv32 from
github.com/espressif/qemu and espflash, on the PATH or named in QEMU_RISCV32 and ESPFLASH, which
`cargo xtask sdks install esp-qemu-riscv32 espflash` gets. It needs no account, and opens no window."""
import pathlib
import sys
import time

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "esp32"))
import c3  # noqa: E402

PROGRAM = HERE / "target/riscv32imc-unknown-none-elf/release/board"
W, H, ROW = 800, 480, 100
CLOCK, WIRE, SELECT, DATA, RESET, BUSY = 8, 10, 3, 5, 2, 4
# Of 100, how much of what a dot was is left after a quick refresh.
GHOST = 8


class Panel:
    """The sheet of electronic paper and its UC8179, as board/chip has it for Wokwi and panel/ in Rust. It fails on whatever
    the real one wouldn't take."""

    PLAIN = {0x00, 0x01, 0x06, 0x07, 0x50, 0x60, 0x61, 0x90, 0xE0, 0xE5}

    def __init__(self):
        self.chip = None
        # From black to white. It shows neither until the first refresh.
        self.ink = bytearray([127]) * (W * H)
        # The picture it shows and the one it's to show, 1 for white.
        self.pictures = [bytearray(ROW * H), bytearray(ROW * H)]
        self.busy_until, self.refreshes = None, []
        self.reset()

    def reset(self):
        """It wakes knowing nothing, but the ink is where it was."""
        self.command, self.data = None, bytearray()
        self.is_asleep = self.is_on = self.is_set_up = self.is_windowed = self.is_refreshing = False
        self.is_quick, self.come, self.window = [False, False], [0, 0], (0, 0, W, H)
        self.busy_until = None

    def pin(self, pin, level):
        if pin == RESET and not level:
            self.reset()

    def levels(self):
        self.settle()
        return {BUSY: int(self.busy_until is None)}

    def send(self, data):
        if self.chip.level(SELECT):
            raise c3.Failed("data for no one: the panel isn't selected")
        for byte in data:
            if self.chip.level(DATA):
                self.take(byte)
            else:
                self.begin(byte)

    def wait(self, ms):
        self.busy_until = self.chip.now + ms * 1000

    def begin(self, command):
        self.settle()
        if self.is_asleep:
            raise c3.Failed("a command in deep sleep, which only a reset ends")
        if self.busy_until is not None:
            raise c3.Failed("a command while it's busy")
        self.command = command
        self.data.clear()
        if command == 0x02:
            self.is_on = False
            self.wait(40)
        elif command == 0x04:
            self.is_on = True
            self.wait(130)
        elif command in (0x10, 0x13):
            self.come[command == 0x13] = 0
        elif command == 0x12:
            self.refresh()
        elif command == 0x91:
            self.is_windowed = True
        elif command not in self.PLAIN:
            raise c3.Failed(f"a command it doesn't know: {command:02x}")

    def take(self, byte):
        if self.is_asleep:
            raise c3.Failed("data in deep sleep")
        command, data = self.command, self.data
        left, top, right, bottom = self.window
        if command in (0x10, 0x13):
            which, wide = command == 0x13, (right - left) // 8
            y, x = divmod(self.come[which], wide)
            if y >= bottom - top:
                raise c3.Failed("more of a picture than its window has room for")
            self.pictures[which][(top + y) * ROW + left // 8 + x] = byte
            self.come[which] += 1
            return
        if len(data) == 16:
            raise c3.Failed("too much data")
        data.append(byte)
        if command == 0x00 and byte != 0x1F:
            raise c3.Failed("a panel setting that isn't black and white")
        if command == 0x50 and len(data) == 1 and byte & 0x33 != 0x21:
            raise c3.Failed("1 isn't white in both pictures")
        if command == 0x61 and len(data) == 4:
            if (data[0] << 8 | data[1], data[2] << 8 | data[3]) != (W, H):
                raise c3.Failed("another size")
            self.is_set_up = True
        if command == 0xE0:
            self.is_quick[0] = byte == 0x02
        if command == 0xE5:
            self.is_quick[1] = byte == 110
        if command == 0x07:
            if byte != 0xA5 or self.is_on:
                raise c3.Failed("deep sleep without its word, or with its power on")
            self.is_asleep = True
        if command == 0x90 and len(data) == 9:
            left, right, top, bottom = (data[i] << 8 | data[i + 1] for i in range(0, 8, 2))
            is_whole = left % 8 == 0 and right % 8 == 7
            if not self.is_windowed or not is_whole or not left <= right < W or not top <= bottom < H:
                raise c3.Failed("a window that isn't whole bytes on the panel")
            self.window = left, top, right + 1, bottom + 1

    def refresh(self):
        if not self.is_on or not self.is_set_up:
            raise c3.Failed("a refresh before it's set up and its power on")
        left, top, right, bottom = self.window
        if self.come != [(right - left) // 8 * (bottom - top)] * 2:
            raise c3.Failed("a refresh with part of a picture missing")
        if not all(self.is_quick) and self.is_windowed:
            raise c3.Failed("a full refresh of only a part")
        self.is_refreshing = True
        self.wait(430 if all(self.is_quick) else 3500)

    def settle(self):
        """What it has done by now."""
        if self.busy_until is None or self.chip.now < self.busy_until:
            return
        self.busy_until = None
        if not self.is_refreshing:
            return
        self.is_refreshing, quick = False, all(self.is_quick)
        self.refreshes.append("quick" if quick else "full")
        left, top, right, bottom = self.window
        was, to = self.pictures
        for y in range(top, bottom):
            for x in range(left, right):
                byte, bit = y * ROW + x // 8, 0x80 >> x % 8
                white, at = bool(to[byte] & bit), y * W + x
                if not quick:
                    self.ink[at] = 255 * white
                elif bool(was[byte] & bit) != white:
                    self.ink[at] = 255 * white + (self.ink[at] - 255 * white) * GHOST // 100


def compare(minute, ink):
    folder = HERE / "target/qemu"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{minute}.pgm").write_bytes(b"P5 %d %d 255\n" % (W, H) + ink)
    data = (HERE / f"target/tmp/{minute}.ppm").read_bytes()
    assert data.split(maxsplit=4)[:4] == [b"P6", b"%d" % W, b"%d" % H, b"255"], f"{minute}.ppm is something else"
    drawn = data[-W * H * 3 :: 3]
    off = sum((a > 127) != (b > 127) for a, b in zip(ink, drawn))
    print(f"{minute}: {off} dots differ from cargo test's")
    return off == 0


def main():
    began = time.monotonic()
    panel, shots = Panel(), {}

    def script():
        for minute, said in ((500, "8:20 Full"), (505, "8:25 Part"), (510, "8:30 Part")):
            yield said
            shots[minute] = bytes(panel.ink)

    wires = {CLOCK: c3.SPI_CLOCK, WIRE: c3.SPI_DATA, SELECT: c3.PLAIN, DATA: c3.PLAIN, RESET: c3.PLAIN}
    with c3.Chip(PROGRAM, panel, wires, c3.USB_FIFO) as chip:
        panel.chip = chip
        try:
            chip.play(script(), 20_000)
        except c3.Failed as error:
            print(chip.said)
            sys.exit(f"In QEMU: {error}")
        print(chip.said)
        sleeps = chip.sleeps
    same = all([compare(minute, ink) for minute, ink in shots.items()])
    print("It slept for", " and ".join(f"{s:.2f} s" for s in sleeps), "and refreshed", ", ".join(panel.refreshes))
    print(f"In QEMU for {time.monotonic() - began:.0f} seconds")
    if len(sleeps) != 2 or not all(0.8 < s < 1.2 for s in sleeps) or panel.refreshes != ["full", "quick", "quick"]:
        sys.exit("That isn't a full refresh and two quick ones, a second's sleep apart")
    sys.exit(not same)


if __name__ == "__main__":
    main()
