"""Plays the menu in qsim, the Pocket emulator of openfpgaOS's SDK, after `cargo test` and `./build.sh`: every picture it
shows must be the one `cargo test` drew, pixel for pixel, and each must be ready for the screen's next turn.

    python3 emulator/check.py SDK [--film FOLDER]

SDK is the folder of openfpgaOS's SDK. With --film, it plays tests/film.txt instead, and saves its pictures. It runs on
Linux, and in WSL.
"""
import argparse
import array
import csv
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
W, H = 320, 240
MHZ = 95
# 60 pictures a second.
TURN_MS = 1000 / 60

args = argparse.ArgumentParser()
args.add_argument("sdk", type=Path)
args.add_argument("--film", type=Path)
args = args.parse_args()

# The emulator, as `emulator/qsim.patch` has it: that adds pictures in 16-bit color, the frames a program draws without
# the console's own graphics chip, and the timer.
work = Path(os.environ.get("QSIM_WORK", HERE / "out")).resolve()
qsim, run = work / "qsim", work / "run"
patch = (HERE / "emulator/qsim.patch").read_bytes()
stamp = qsim / "patched"
if not stamp.exists() or stamp.read_bytes() != patch:
    shutil.rmtree(qsim, ignore_errors=True)
    shutil.copytree(args.sdk / "tools/qsim", qsim)
    subprocess.run(["patch", "-p1", "--quiet"], cwd=qsim, input=patch, check=True)
    subprocess.run(["make", "-j3", "--silent"], cwd=qsim, check=True)
    stamp.write_bytes(patch)

script = (HERE / "tests" / ("film.txt" if args.film else "steps.txt")).read_text().strip()
shutil.rmtree(run, ignore_errors=True)
# `strict` keeps what the chip has cached apart from what's in memory, as the console does.
subprocess.run(
    [qsim / "qsim", HERE / "out/lantern-bay.elf", "--out", run, "--args", f"play {script}"]
    + ["--mem", "strict", "--profile", "--ppm-every", "1", "--quiet"],
    check=True,
)
summary = json.loads((run / "summary.json").read_text())
if summary["status"] != "exit":
    sys.exit(f"the program stopped: {summary['stop_reason']}")
if summary["memory_coherency"]["hazards"]:
    sys.exit(f"{summary['memory_coherency']['hazards']} reads or writes that memory and the cache don't agree on")
shown = sorted((run / "ppm").iterdir())

if args.film:
    args.film.mkdir(parents=True, exist_ok=True)
    # 30 a second.
    for at, picture in enumerate(shown[::2]):
        shutil.copy(picture, args.film / f"{at:04}.ppm")

with open(run / "frames.csv") as f:
    took = [int(row["est_cycles"]) / MHZ / 1000 for row in csv.DictReader(f)]
# The first has the start in it: the program's, and the whole page's.
start, took = took[0], took[1:]
print(f"{len(shown)} pictures; the first after {start:.1f} ms")
print(f"a frame takes {sum(took) / len(took):.2f} ms on average and {max(took):.2f} ms at most, of {TURN_MS:.2f}")
late = [f"{at + 1} ({ms:.1f} ms)" for at, ms in enumerate(took) if ms > TURN_MS]
if late:
    sys.exit(f"late: {', '.join(late[:20])}")

if not args.film:
    tmp = Path(os.environ.get("CARGO_TARGET_DIR", HERE / "target")) / "tmp"
    wanted = (tmp / "frames.565").read_bytes()
    size = W * H * 2
    if len(wanted) != size * len(shown):
        sys.exit(f"`cargo test` drew {len(wanted) // size} pictures")
    # Most frames change nothing: a picture that's been compared with the same one before needn't be again.
    same = set()
    for at, picture in enumerate(shown):
        got, want = picture.read_bytes(), wanted[at * size : (at + 1) * size]
        if (got, want) in same:
            continue
        pixels = got[-W * H * 3 :]
        colors = array.array("H", want)
        if any(
            (r, g, b) != ((c >> 11) * 255 // 31, (c >> 5 & 63) * 255 // 63, (c & 31) * 255 // 31)
            for r, g, b, c in zip(pixels[::3], pixels[1::3], pixels[2::3], colors)
        ):
            sys.exit(f"picture {at} isn't the one `cargo test` drew: see {picture}")
        same.add((got, want))
    print("each is the one `cargo test` drew")
