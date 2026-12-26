#!/usr/bin/env python3
"""Makes the film in FOLDER, film.sh's, into clock.webp: the two turns of the crown, each followed by the picture of
what the tap after it did, with a circle where the finger is. The waits between them are shortened. Needs ffmpeg and Pillow.

    python3 examples/apple-watch/cut.py FOLDER
"""
import pathlib
import shutil
import subprocess
import sys

from PIL import Image, ImageChops

here, folder = pathlib.Path(__file__).resolve().parent, pathlib.Path(sys.argv[1])
FPS = 30
film, clip = folder / "frames", folder / "clip"
for made in (film, clip):
    shutil.rmtree(made, ignore_errors=True)
    made.mkdir()
subprocess.run(["ffmpeg", "-v", "error", "-i", folder / "film.mov", "-vf", f"fps={FPS}", film / "%05d.png"], check=True)
frames = sorted(film.iterdir())
images = [Image.open(f).convert("L") for f in frames]
# The stretches where the page moves.
turns = []
for i in range(1, len(images)):
    if ImageChops.difference(images[i], images[i - 1]).getextrema()[1] > 60:
        if turns and i - turns[-1][1] <= 6:
            turns[-1][1] = i
        else:
            turns.append([i, i])
turns = [t for t in turns if t[1] - t[0] > FPS]
# The first two are for warming up: only the last two are the film's.
(down, down_end), (up, up_end) = turns[-2:]
start, pinned, hours = (folder / f"{name}.png" for name in ("start", "pinned", "hours"))
middle = tuple(side // 2 for side in Image.open(pinned).size)

shots, fingers = [], []


def tap(before, after):
    """A finger goes down on `before` for a moment, and there's `after`."""
    fingers.extend(range(len(shots) + 15, len(shots) + 21))
    shots.extend([before] * 19 + [after] * 26)


shots += [start] * FPS + frames[down : down_end + 1]
tap(frames[down_end + FPS], pinned)
shots += frames[up : up_end + 1]
tap(frames[up_end + FPS], hours)
shots += [hours] * FPS
for i, shot in enumerate(shots):
    shutil.copy(shot, clip / f"{i:05d}.png")
(clip / "fingers.txt").write_text("".join(f"{i} {middle[0]} {middle[1]}\n" for i in fingers))
subprocess.run([sys.executable, here.parents[1] / "scripts" / "webp-anim.py", clip, here / "clock.webp",
                "--fps", str(FPS), "--quality", "90", "--finger", "20", "--steady", "10", "--round", "90"], check=True)  # fmt: skip
