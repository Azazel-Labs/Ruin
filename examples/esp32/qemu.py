#!/usr/bin/env python3
"""Runs the program for the chip in Espressif's QEMU (see c3.py), with a display and a touch panel of our own, taps + and
then Away, and compares each pixel with the pictures `cargo test` drew.

First `cargo test`, and `cargo build --release` in board/. It needs qemu-system-riscv32 from github.com/espressif/qemu and
espflash, on the PATH or named in QEMU_RISCV32 and ESPFLASH, which `cargo xtask sdks install esp-qemu-riscv32 espflash` gets.
It needs no account, and opens no window."""
import pathlib
import sys
import time

import c3

HERE = pathlib.Path(__file__).resolve().parent
PROGRAM = HERE / "target/riscv32imc-unknown-none-elf/release/board"
W, H = 320, 240
SELECT, DATA = 10, 3


class Display:
    """An ILI9341, on its side. It fails on what the real one wouldn't take, or would show another way."""

    LENGTHS = {0x01: 0, 0x11: 0, 0x29: 0, 0x2A: 4, 0x2B: 4, 0x36: 1, 0x3A: 1}

    def __init__(self):
        self.pixels = [0] * (W * H)
        self.chip, self.command, self.data = None, None, bytearray()
        self.reset_at = self.woke_at = None
        self.is_on = False
        self.settings, self.columns, self.rows, self.at = {}, (0, W - 1), (0, H - 1), 0

    def pin(self, pin, level):
        if pin == SELECT and level:
            self.finish()

    def levels(self):
        return {}

    def finish(self):
        """The end of a command, when the display is let go of."""
        command, data = self.command, bytes(self.data)
        self.command = None
        self.data.clear()
        if command is None:
            return
        if command == 0x2C:
            if data:
                raise c3.Failed("half a pixel")
            return
        if len(data) != self.LENGTHS[command]:
            raise c3.Failed(f"command {command:02x} with {len(data)} bytes")
        if command in (0x2A, 0x2B):
            first, last = data[0] << 8 | data[1], data[2] << 8 | data[3]
            most = W if command == 0x2A else H
            if not first <= last < most:
                raise c3.Failed(f"a window from {first} to {last} of {most}")
            if command == 0x2A:
                self.columns = first, last
            else:
                self.rows = first, last
        elif data:
            self.settings[command] = data[0]

    def send(self, data):
        if self.chip.level(SELECT):
            raise c3.Failed("data for no one: the display isn't selected")
        if not self.chip.level(DATA):
            for command in data:
                self.finish()
                self.begin(command)
            return
        if self.command is None:
            raise c3.Failed("data before a command")
        self.data += data
        if self.command == 0x2C:
            self.draw()

    def begin(self, command):
        now = self.chip.now
        if command != 0x2C and command not in self.LENGTHS:
            raise c3.Failed(f"a command it doesn't know: {command:02x}")
        if command == 0x01:
            self.reset_at, self.woke_at, self.is_on, self.settings = now, None, False, {}
        elif self.reset_at is None:
            raise c3.Failed("a command before a reset")
        # It takes 5 ms to load its settings, and 120 before it can wake. The program's clock is up to 1 ms behind.
        elif now - self.reset_at < (119_000 if command == 0x11 else 5_000):
            raise c3.Failed(f"command {command:02x} too soon after a reset")
        if command == 0x11:
            self.woke_at = now
        elif command != 0x01 and (self.woke_at is None or now - self.woke_at < 5_000):
            raise c3.Failed(f"command {command:02x} before it's awake")
        if command == 0x29:
            self.is_on = True
        if command == 0x2C:
            # On its side, counted from its top left, blue first in the panel, and two bytes a pixel.
            if self.settings.get(0x36) != 0x28 or self.settings.get(0x3A) != 0x55:
                raise c3.Failed("pixels for a display that's set up another way")
            self.at = 0
        self.command = command

    def draw(self):
        (left, right), (top, bottom) = self.columns, self.rows
        wide = right - left + 1
        count = len(self.data) // 2
        if self.at + count > wide * (bottom - top + 1):
            raise c3.Failed("more pixels than its window has room for")
        for i in range(count):
            y, x = divmod(self.at + i, wide)
            self.pixels[(top + y) * W + left + x] = self.data[i * 2] << 8 | self.data[i * 2 + 1]
        self.at += count
        del self.data[: count * 2]

    def picture(self):
        if not self.is_on:
            raise c3.Failed("the display is off")
        return list(self.pixels)


class Touch:
    """An FT6206, which counts from the display's bottom right when that's upright."""

    def __init__(self):
        self.finger, self.at, self.reads = None, 0, 0

    def write(self, data):
        self.at = data[0]
        if len(data) > 1:
            raise c3.Failed("something written to the touch panel")

    def read(self, count):
        registers = bytes(16)
        if self.finger:
            x, y = self.finger[1], W - 1 - self.finger[0]
            registers = bytes([0, 0, 1, 0x80 | x >> 8, x & 255, y >> 8, y & 255]) + bytes(9)
        got = registers[self.at : self.at + count]
        self.at += count
        self.reads += 1
        return got


def drawn(name):
    """A picture `cargo test` drew, in the display's colors."""
    data = (HERE / f"target/tmp/{name}.ppm").read_bytes()
    kind, w, h, most = data.split(maxsplit=4)[:4]
    assert (kind, int(w), int(h), most) == (b"P6", W, H, b"255"), f"{name}.ppm is something else"
    rgb = data[-W * H * 3 :]
    return [rgb[i] >> 3 << 11 | rgb[i + 1] >> 2 << 5 | rgb[i + 2] >> 3 for i in range(0, len(rgb), 3)]


def save(name, pixels):
    folder = HERE / "target/qemu"
    folder.mkdir(parents=True, exist_ok=True)
    out = bytearray(b"P6 %d %d 255\n" % (W, H))
    for p in pixels:
        r, g, b = p >> 11, p >> 5 & 63, p & 31
        out += bytes([r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2])
    (folder / f"{name}.ppm").write_bytes(out)


def main():
    began = time.monotonic()
    display, touch, shots = Display(), Touch(), {}

    def script():
        yield "frame 1:"
        yield 100
        shots["1-start"] = display.picture()
        touch.finger = 264, 112
        yield "frame 2:"
        yield 50
        shots["2-plus"] = display.picture()
        touch.finger = None
        yield 200
        touch.finger = 160, 205
        yield 100
        touch.finger = None
        yield 200
        shots["4-away"] = display.picture()

    wires = {6: c3.SPI_CLOCK, 7: c3.SPI_DATA, SELECT: c3.PLAIN, DATA: c3.PLAIN, 4: c3.I2C_DATA, 5: c3.I2C_CLOCK}
    with c3.Chip(PROGRAM, display, wires, c3.UART_FIFO, {0x38: touch}) as chip:
        display.chip = chip
        try:
            chip.play(script(), 5_000)
        except c3.Failed as error:
            print(chip.said)
            sys.exit(f"In QEMU: {error}")
        print(chip.said)
    same = True
    for name, pixels in shots.items():
        save(name, pixels)
        off = sum(a != b for a, b in zip(pixels, drawn(name)))
        print(f"{name}: {off} pixels differ from cargo test's")
        same &= off == 0
    print(f"In QEMU for {time.monotonic() - began:.0f} seconds; the touch panel was read {touch.reads} times")
    sys.exit(not same)


if __name__ == "__main__":
    main()
