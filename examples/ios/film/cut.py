#!/usr/bin/env python3
"""Makes out/film.mov, film.sh's, into ../settings.webp: from a second before the first touch to a second after the last
change, with a circle where the finger is, as the simulator's recorder leaves it out. Needs ffmpeg and Pillow."""
import pathlib
import shutil
import subprocess
import sys

from PIL import Image, ImageChops

here = pathlib.Path(__file__).parent
frames = here / "out" / "frames"
FPS, SCALE = 30, 1.5  # pixels of the clip to a point of the phone
ROWS = {"wifi": 320, "skip": 375, "volume": 479}  # Film.swift's, in points
SWITCH, MARGIN, UNTOUCHED = 338, 27, 427  # a switch, a row's empty left edge, and the row nobody presses
THUMB = 29  # from the end of the volume's blue to the middle of its thumb, in pixels

shutil.rmtree(frames, ignore_errors=True)
frames.mkdir(parents=True)
subprocess.run(["ffmpeg", "-v", "error", "-i", here / "out" / "film.mov", "-vf", f"fps={FPS},scale=603:-2:flags=lanczos",
                frames / "%05d.png"], check=True)  # fmt: skip
paths = sorted(frames.iterdir())
images = [Image.open(p).convert("RGB") for p in paths]


def px(image, x, y):
    return image.getpixel((round(x * SCALE), round(y * SCALE)))


def volume(image):
    y = round(ROWS["volume"] * SCALE)
    blue = [x for x in range(150, 560) for r, _, b in [image.getpixel((x, y))] if b > 200 and r < 90]
    return max(blue, default=0) + THUMB


def on(image, row):
    r, g, b = px(image, SWITCH - 14, ROWS[row])
    return g > r + 40 and g > b + 40


def finger(image, row):
    return volume(image) if row == "volume" else round(SWITCH * SCALE), round(ROWS[row] * SCALE)


# A finger is down on a row while the row is darker or lighter than the one nobody presses, and on the volume while it moves.
down = {}
for i, image in enumerate(images):
    plain = px(image, MARGIN, UNTOUCHED - 12)
    for row, y in ROWS.items():
        pressed = max(abs(a - b) for a, b in zip(px(image, MARGIN, y - 12), plain)) > 8
        if row == "volume":
            pressed = pressed or (i > 0 and abs(volume(image) - volume(images[i - 1])) > 2)
        elif i > 0 and on(image, row) != on(images[i - 1], row) and not any(j in down for j in range(i - 6, i)):
            for earlier in range(i - 4, i):  # a tap too quick for the recorder to catch the row's color
                down[earlier] = row
        if pressed:
            down[i] = row
changes = [
    i for i in range(1, len(images))
    if ImageChops.difference(images[i].convert("L").reduce(3), images[i - 1].convert("L").reduce(3)).getextrema()[1] > 40
]  # fmt: skip
if not down:
    sys.exit("no touch seen in the film")
# A tap can be over within a picture or two: its circle stays a moment longer.
for i, row in sorted(down.items()):
    for later in range(i + 1, i + 4):
        down.setdefault(later, row)
first, last = max(0, min(down) - FPS), max(changes) + FPS
for i, path in enumerate(paths):
    if not first <= i <= last:
        path.unlink()
for i in range(len(paths), last + 1):  # the recorder stops with the last change
    shutil.copy(paths[-1], frames / f"{i + 1:05d}.png")
(frames / "fingers.txt").write_text(
    "".join("{} {} {}\n".format(i - first, *finger(images[i], row)) for i, row in sorted(down.items()))
)
subprocess.run([sys.executable, here.parents[2] / "scripts" / "webp-anim.py", frames, here.parent / "settings.webp",
                "--fps", str(FPS), "--quality", "90", "--finger", "24", "--steady", "10"], check=True)  # fmt: skip
