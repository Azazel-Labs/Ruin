#!/usr/bin/env python3
"""Makes a take of film.sh's into ../vision.webp: python cut.py out/1.mov. It shows the app's window and some of the room,
and shortens each stretch in which nothing moves, as a busy Mac's simulator can take seconds to show what a pinch did.
Needs ffmpeg and Pillow."""
import pathlib
import shutil
import subprocess
import sys

from PIL import Image, ImageChops

here = pathlib.Path(__file__).parent
frames = here / "out" / "frames"
FPS = 30
CROP, SIZE = "crop=2360:1480:740:430", "scale=1180:-2:flags=lanczos"
STILL = 14  # the most pictures in a row that show nothing new, half a second's
NEW = 5  # how far a pixel of a quarter-size picture must be from the last kept one's to be new, of 255

shutil.rmtree(frames, ignore_errors=True)
frames.mkdir(parents=True)
subprocess.run(["ffmpeg", "-v", "error", "-i", sys.argv[1], "-vf", f"fps={FPS},{CROP},{SIZE}", frames / "%05d.png"], check=True)
paths = sorted(frames.iterdir())
kept, still, last = [], 0, None
for path in paths:
    small = Image.open(path).convert("L").reduce(4)
    moves = last is None or ImageChops.difference(small, last).getextrema()[1] > NEW
    still = 0 if moves else still + 1
    if moves:
        last = small
    if still <= STILL:
        kept.append(path)
    else:
        path.unlink()
print(f"{len(paths)} pictures, {len(kept)} kept")
for i, path in enumerate(kept):
    path.rename(frames / f"{i:05d}.png")
subprocess.run([sys.executable, here.parents[2] / "scripts" / "webp-anim.py", frames, here.parent / "vision.webp",
                "--fps", str(FPS), "--quality", "90", "--steady", "2"], check=True)  # fmt: skip
