#!/usr/bin/env python3
"""Films the reading app on the emulated reMarkable 2, for the README's animation: numbered pictures in a folder.

    python3 examples/ereader/remarkable/film.py frames
    python3 scripts/webp-anim.py frames examples/ereader/reading.webp --fps 15 --skip 13 --finger 14 --lossless

The pictures are what the screen was told to show. An emulator has no ink, though, so how it moves is made here: each
refresh takes as long as a reMarkable's is said to, and a flash goes through black. The first flash is left out, so that
the animation begins and ends with the shelf.
"""
import pathlib
import sys

import emulator
from emulator import SIZE, sh
from PIL import Image, ImageChops, ImageOps

FPS = 15
WIDE = 540
SECONDS = {"quick": 0.13, "gray": 0.45, "flash": 0.9}


def main(folder):
    folder.mkdir(parents=True, exist_ok=True)
    for old in folder.glob("*.png"):
        old.unlink()
    sh("rm -f /home/root/ereader.kept")
    screen = emulator.Screen()
    app = emulator.open_app()
    count = 0
    shown = Image.new("L", (WIDE, WIDE * SIZE[1] // SIZE[0]), 255)
    fingers = []

    def keep(picture, seconds):
        nonlocal count
        for _ in range(max(1, round(seconds * FPS))):
            picture.convert("RGB").save(folder / f"{count:05}.png")
            count += 1

    def look(seconds, still=3.0):
        """What the screen did, and then the time to read it."""
        nonlocal shown
        for how, _, picture in screen.refreshes(still):
            to = picture.resize(shown.size, Image.LANCZOS)
            # The 16 grays again, which the smaller picture mixed.
            to = to.point(lambda v: round(v / 17) * 17)
            steps = max(1, round(SECONDS.get(how, 0.45) * FPS))
            for i in range(1, steps):
                part = i / steps
                if how != "flash":
                    now = Image.blend(shown, to, part)
                elif part < 0.35:
                    now = ImageOps.invert(shown)
                elif part < 0.7:
                    now = Image.new("L", shown.size, 0)
                else:
                    now = ImageChops.multiply(to, Image.new("L", shown.size, 200))
                keep(now, 0)
            shown = to
            keep(shown, 0)
        keep(shown, seconds)

    def tap(x, y, seconds):
        fingers.append((count, x, y))
        screen.tap(x * SIZE[0], y * SIZE[1])
        look(seconds)

    look(1.6, 6)
    tap(0.25, 0.3, 1.8)
    tap(0.9, 0.6, 1.5)
    tap(0.9, 0.6, 1.2)
    tap(0.5, 0.5, 1.0)
    tap(0.72, 0.952, 0.8)
    tap(0.72, 0.952, 0.8)
    tap(0.9, 0.5, 1.2)
    for _ in range(3):
        tap(0.9, 0.6, 1.0)
    tap(0.5, 0.5, 0.8)
    tap(0.15, 0.048, 1.6)
    # Where the finger is, which webp-anim.py draws.
    lines = [f"{at + i} {x * WIDE:.0f} {y * shown.height:.0f}\n" for at, x, y in fingers for i in range(4)]
    (folder / "fingers.txt").write_text("".join(lines))
    app.kill()
    print(count, "pictures")


if __name__ == "__main__":
    emulator.start()
    try:
        main(pathlib.Path(sys.argv[1]))
    finally:
        emulator.stop()
