#!/usr/bin/env python3
"""Films the shopping list in Oniro's emulator of OpenHarmony, for the README's animation: two things go in the basket,
kiwis are typed on the system's keyboard, and the basket is emptied. What's on the emulator's screen comes over VNC, so
QEMU has to run with `-vnc 127.0.0.1:77`. It needs what check.py needs, with the app installed, and check.py run before
it: the keyboard is slow the first time it opens.

    python examples/harmony/emulator/film.py folder
    python scripts/webp-anim.py folder/frames examples/harmony/market.webp --fps 25 --size 360x720 --finger 16

The app is made to start with its own list again, so what it kept is lost.
"""

import shutil
import socket
import struct
import subprocess
import sys
import threading
import time
from pathlib import Path

from PIL import Image

from device import APP, HDC, KEPT, KEYS, OUT, WHERE, dark, open_app, shell, wake

FPS = 25
VNC = ("127.0.0.1", 5977)
# The emulator's screen is 720 by 1440 pixels.
BREAD, LEMONS, FIELD, CLEAR = (360, 216), (360, 272), (300, 1378), (667, 508)


class Film(threading.Thread):
    """Keeps a picture of the emulator's screen each time it changes, until it's told to stop."""

    def __init__(self, folder):
        super().__init__(daemon=True)
        self.folder, self.pictures, self.fingers, self.done = folder, [], [], False
        self.link = socket.create_connection(VNC, timeout=60)
        self.lines = self.link.makefile("rb")
        # RFB 3.8, with no password, sharing the screen with whoever else looks.
        self.lines.read(12)
        self.link.sendall(b"RFB 003.008\n")
        if 1 not in self.lines.read(self.lines.read(1)[0]):
            sys.exit("the emulator's VNC wants a password")
        self.link.sendall(b"\x01")
        self.lines.read(4)
        self.link.sendall(b"\x01")
        width, height = struct.unpack(">HH", self.lines.read(4))
        self.lines.read(16)
        self.lines.read(struct.unpack(">I", self.lines.read(4))[0])
        # Each pixel as blue, green, red and nothing, uncompressed.
        self.link.sendall(struct.pack(">B3xBBBBHHHBBB3x", 0, 32, 24, 0, 1, 255, 255, 255, 16, 8, 0))
        self.link.sendall(struct.pack(">BxHi", 2, 1, 0))
        self.screen = Image.new("RGB", (width, height))

    def run(self):
        while not self.done:
            # It looks for changes ever more seldom while there are none, and misses how the next one begins. So once it has
            # sent everything, it's asked for a corner, changed or not, along with what did change.
            corner = (16, 16)
            self.link.sendall(struct.pack(">BBHHHH", 3, 0, 0, 0, *(corner if self.pictures else self.screen.size)))
            # Anything else it says, such as a bell, is a byte or two that this film doesn't meet.
            _, parts = struct.unpack(">BxH", self.lines.read(4))
            changed = False
            for _ in range(parts):
                x, y, w, h, _ = struct.unpack(">HHHHi", self.lines.read(12))
                self.screen.paste(Image.frombytes("RGB", (w, h), self.lines.read(w * h * 4), "raw", "BGRX"), (x, y))
                changed |= (x, y, w, h) != (0, 0, *corner)
            if changed:
                file = self.folder / f"{len(self.pictures):05}.ppm"
                self.pictures.append((time.monotonic(), file))
                self.screen.save(file)

    def play(self, steps):
        """Does the steps on the device, in one go: this computer may be slow to start each on its own."""
        line = "; ".join(f"sleep {wait}; echo {step}; {step} > /dev/null" for wait, step in steps)
        device = subprocess.Popen([HDC, *WHERE, "shell", line], stdout=subprocess.PIPE, text=True)
        for said in device.stdout:
            words = said.split()
            # A key shows that it's pressed itself.
            if words[:3] == ["uinput", "-T", "-c"] and (at := (int(words[3]), int(words[4]))) not in KEYS.values():
                now = time.monotonic()
                self.fingers.append((now, now + 0.3, *at))

    def cut(self, to):
        """The film at a steady rate, and where the finger is in it."""
        to.mkdir(exist_ok=True)
        start, end = self.pictures[0][0], time.monotonic()
        fingers, now = [], 0
        for n in range(int((end - start) * FPS)):
            at = start + n / FPS
            while now + 1 < len(self.pictures) and self.pictures[now + 1][0] <= at:
                now += 1
            shutil.copyfile(self.pictures[now][1], to / f"{n:05}.ppm")
            fingers += [f"{n} {x} {y}" for began, over, x, y in self.fingers if began <= at < over]
        (to / "fingers.txt").write_text("\n".join(fingers) + "\n")
        print(f"{n + 1} frames at {FPS} a second, from {len(self.pictures)} pictures")


def tapped(at):
    return f"uinput -T -c {at[0]} {at[1]}"


def main():
    out = Path(sys.argv[1]).resolve()
    raw = out / "raw"
    raw.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(parents=True, exist_ok=True)
    wake()
    dark(False)
    shell(f"aa force-stop {APP}; rm -f {KEPT}")
    open_app()
    time.sleep(15)

    film = Film(raw)
    film.start()
    # What's under the bread moves up as it goes.
    steps = [(1.2, tapped(BREAD)), (1.2, tapped(LEMONS)), (1.4, tapped(FIELD)), (2.0, tapped(KEYS["k"]))]
    steps += [(0.15, tapped(KEYS[letter])) for letter in "iwis"]
    steps += [(0.5, tapped(KEYS["done"])), (1.2, "uinput -K -d 2 -u 2"), (1.6, tapped(CLEAR)), (2.2, "true")]
    film.play(steps)
    film.done = True
    film.cut(out / "frames")


main()
