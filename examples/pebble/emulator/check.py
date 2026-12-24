# /// script
# requires-python = ">=3.10"
# dependencies = ["pillow"]
# ///
"""Runs the app in Pebble's emulator, with no window, and uses it as tests/run.rs does: with a finger on its screen and
its buttons. Its screen must be the same, pixel for pixel, as the pictures `cargo test` drew. It then checks the memory
and time the app says it took. On Linux (or WSL), with Pebble's SDK installed:

    cargo test && ./build.sh && uv run emulator/check.py

`--quick` leaves out the four minutes of tea. The emulator's screens go in target/emulator.
"""

import atexit
import datetime
import json
import os
import pathlib
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time

from PIL import Image, ImageChops

HERE = pathlib.Path(__file__).resolve().parent.parent
WANT, GOT = HERE / "target/tmp", HERE / "target/emulator"
APP = HERE / "watch/build/watch.pbw"
QMP = 4455

work = pathlib.Path(tempfile.mkdtemp())
atexit.register(shutil.rmtree, work, ignore_errors=True)
# QEMU, with a port that takes touches, and a clock that counts instructions, 4 ns each: how long the app takes doesn't
# depend on how busy this computer is.
qemu = work / "qemu"
qemu.write_text(
    f"""#!/bin/sh
[ "$1" = --version ] && exec qemu-pebble --version
exec qemu-pebble "$@" -icount shift=2 -qmp tcp:localhost:{QMP},server=on,wait=off
"""
)
qemu.chmod(0o755)
os.environ.update(
    PEBBLE_QEMU_PATH=str(qemu), SDL_VIDEODRIVER="dummy", SDL_AUDIODRIVER="dummy", PYTHONWARNINGS="ignore", TZ="UTC"
)


def pebble(command, *args, check=True):
    """Runs one of Pebble's commands, again if it fails: the first ones can come before the watch has started."""
    for _ in range(5):
        try:
            run = subprocess.run(
                ["pebble", command, "--emulator", "emery", *map(str, args)],
                stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=90,
            )  # fmt: skip
            if run.returncode == 0:
                return
            why = run.stdout + run.stderr
        except subprocess.TimeoutExpired:
            why = "it took more than 90 seconds"
        if not check:
            return
        time.sleep(2)
    sys.exit(f"pebble {command} failed: {why}")


class Finger:
    """Touches the emulator's own screen. No real mouse is involved."""

    def __init__(self):
        self.file = socket.create_connection(("localhost", QMP)).makefile("rw")
        self.file.readline()
        self.send("qmp_capabilities")

    def send(self, command, **arguments):
        self.file.write(json.dumps({"execute": command, "arguments": arguments}) + "\n")
        self.file.flush()
        while True:
            answer = json.loads(self.file.readline())
            assert "error" not in answer, answer
            if "return" in answer:
                return

    def move(self, y, *more):
        at = [("x", 100, 200), ("y", y, 228)]
        events = [{"type": "abs", "data": {"axis": a, "value": int((v + 0.5) * 32768 / n)}} for a, v, n in at]
        self.send("input-send-event", events=events + list(more))
        time.sleep(0.1)

    def down(self, y):
        self.move(y, {"type": "btn", "data": {"button": "left", "down": True}})

    def up(self):
        self.send("input-send-event", events=[{"type": "btn", "data": {"button": "left", "down": False}}])
        time.sleep(0.3)

    def tap(self, y):
        self.down(y)
        self.up()

    def drag(self, start, end, step):
        self.down(start)
        while start != end:
            start += max(-step, min(step, end - start))
            self.move(start)


def set_time(day=24):
    pebble("emu-set-time", int(datetime.datetime(2026, 12, day, 10, 24, 5, tzinfo=datetime.timezone.utc).timestamp()))


def same(name, *names, wait=20, nudge=set_time):
    """Waits for the screen to be one of the pictures. `nudge` is done before each look."""
    want = [Image.open(WANT / f"{n}.ppm").convert("RGB") for n in names or [name]]
    shot, end = GOT / f"{name}.png", time.time() + wait
    while True:
        nudge()
        time.sleep(0.5)
        shot.unlink(missing_ok=True)
        pebble("screenshot", "--no-correction", "--no-open", shot)
        got = Image.open(shot).convert("RGB")
        if any(got.size == w.size and not ImageChops.difference(got, w).getbbox() for w in want):
            print(f"{name}: as `cargo test` drew it", flush=True)
            return
        if time.time() > end:
            want[0].save(GOT / f"{name}-wanted.png")
            print("".join(line for line in open(work / "log.txt") if "PHONESIM" not in line))
            sys.exit(f"the emulator's screen isn't {name}: compare {shot} with {name}-wanted.png beside it")


def press(*buttons):
    for button in buttons:
        pebble("emu-button", "click", button)


def open_app():
    pebble("install", APP)
    time.sleep(2)


def close_app():
    press("back")
    time.sleep(2)


GOT.mkdir(parents=True, exist_ok=True)
subprocess.run(["pebble", "kill"], stdin=subprocess.DEVNULL, capture_output=True)
atexit.register(subprocess.run, ["pebble", "kill"], stdin=subprocess.DEVNULL, capture_output=True)
# The first command starts it.
pebble("emu-time-format", "--format", "12h")
log = open(work / "log.txt", "w+")
logs = subprocess.Popen(
    ["pebble", "logs", "--emulator", "emery", "--no-color"], stdin=subprocess.DEVNULL, stdout=log, stderr=log
)
atexit.register(logs.kill)
finger = Finger()

# The day before: today starts with no water, whatever an earlier run drank.
set_time(day=23)
open_app()
close_app()
set_time()
pebble("emu-steps", 6240)
pebble("emu-heart-rate", 72)
open_app()
# The heart's first reading takes a few seconds.
same("1-start", wait=60)

press("down", "down", "select", "select")
same("2-water")

finger.drag(100, 200, 25)
time.sleep(1.5)
finger.up()
same("3-top")
finger.drag(200, 130, 10)
time.sleep(1.5)
same("4-dragged")
finger.up()

finger.drag(210, 90, 40)
finger.up()
time.sleep(2)
finger.tap(100)
same("5-tapped")

finger.tap(180)
same("6-tea", *[f"6-tea-{second:02}" for second in range(1, 31)], nudge=lambda: None)
press("select")
same("7-stopped")
if "--quick" not in sys.argv:
    press("select")
    time.sleep(243)
    same("8-ready")

# The water is still there after the app has been closed.
close_app()
open_app()
same("9-again")
close_app()

time.sleep(1)
logs.terminate()
logs.wait()
log.seek(0)
said = "\n".join(re.findall(r"main\.c:\d+> (.*)", log.read()))
print(said)


def most(pattern):
    found = [int(n) for n in re.findall(pattern, said)]
    assert found, f"the app didn't say {pattern}"
    return max(found)


used = most(r"heap (\d+) used")
report = {
    "Memory it allocates, of what's free": (used, 48_000, "bytes"),
    "Layout's stack, of 12 KB": (most(r"layout stack (\d+)"), 10_240, "bytes"),
    "First layout": (most(r"first layout: (\d+)"), 40, "ms"),
    "Drawing the screen, at most": (most(r"(\d+) ms at most; a second"), 12, "ms"),
    "A second of tea, at most": (most(r"tea, (\d+) ms"), 8, "ms"),
}
lines = ["| In the emulator | | Allowed |", "|---|---|---|"]
lines += [f"| {what} | {n:,} {unit} | {limit:,} |" for what, (n, limit, unit) in report.items()]
print("\n".join(lines))
if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
    with open(summary, "a") as f:
        f.write("\n".join(lines) + "\n")
over = [what for what, (n, limit, _) in report.items() if n > limit]
sys.exit(f"over what's allowed: {', '.join(over)}" if over else 0)
