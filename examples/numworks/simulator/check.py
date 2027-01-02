"""Uses the app in NumWorks' own simulator, with no window: presses the keys of tests/steps.txt and compares the screen
after each with the pictures `cargo test` drew, every pixel.

    cargo test && ./build.sh simulator && simulator/get.sh && python3 simulator/check.py

`--film` puts the screens in target/film too, 20 a second, for scripts/webp-anim.py. It needs Pillow.
"""

import os
import pathlib
import shutil
import subprocess
import sys

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent.parent
EPSILON = pathlib.Path(os.environ.get("EPSILON", HERE / "target" / "epsilon"))
OUT = HERE / "target" / "simulator"
FILM = HERE / "target" / "film"
SIZE = (320, 240)


def colors(file):
    """What the screen was given, 16 bits a pixel: a picture can write those as 24 in more than one way."""
    with Image.open(file) as image:
        assert image.size == SIZE, f"{file} is {image.size}"
        return [(r >> 3, g >> 2, b >> 3) for r, g, b in image.convert("RGB").getdata()]


def main():
    steps = [s for s in (HERE / "tests" / "steps.txt").read_text().splitlines() if not s.startswith("#")]
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    # The simulator's own format: who it's for, then the keys. Back closes the app.
    script = OUT / "keys.nwt"
    script.write_text("\n".join(["NWST", "**.**.**", "epsilon", "en", "light", *steps, "Back"]) + "\n", newline="\n")
    program = next(EPSILON.glob("epsilon/output/**/epsilon.bin"), None) or sys.exit("run simulator/get.sh first")
    run = subprocess.run(
        [program, "--headless", "--limit-stack-usage", "--load-state-file", script, "--take-all-screenshots", OUT,
         "--nwb", HERE / "target" / "numworks" / "grade.nwb"],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=300,
    )
    if run.returncode:
        sys.exit(f"the simulator ended with {run.returncode}:\n{run.stdout[-3000:]}")
    wrong = 0
    for i, step in enumerate(["the start", *steps]):
        screen, picture = OUT / f"img-{i:04}.png", HERE / "target" / "tmp" / f"step-{i:04}.ppm"
        off = sum(a != b for a, b in zip(colors(screen), colors(picture), strict=True))
        if off:
            print(f"{screen.name}, after {step}: {off} pixels aren't those of {picture.name}")
            wrong += 1
    if wrong:
        sys.exit(1)
    print(f"NumWorks' simulator: {len(steps)} keys, and every pixel of {len(steps) + 1} screens is as `cargo test` drew it.")
    if "--film" in sys.argv:
        # The keys after the last mark are only for the check.
        film(steps[: len(steps) - steps[::-1].index("Six")])


def film(steps):
    shutil.rmtree(FILM, ignore_errors=True)
    FILM.mkdir(parents=True)
    others = ("Up", "Down", "Left", "Right", "OK", "Plus", "Minus", "Backspace")
    n = 0
    for i, step in enumerate(["Down", *steps]):
        after = steps[i] if i < len(steps) else None
        # Two digits come quickly, and what the panel says then takes reading.
        if after is None:
            frames = 60
        elif step in others:
            frames = 16
        else:
            frames = 26 if after in others else 6
        for _ in range(frames):
            shutil.copy(OUT / f"img-{i:04}.png", FILM / f"{n:05}.png")
            n += 1


if __name__ == "__main__":
    main()
