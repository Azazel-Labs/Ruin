# /// script
# requires-python = ">=3.10"
# dependencies = ["pillow"]
# ///
"""Runs the app in Pebble's emulator, with no window, and uses it as tests/run.rs does: with a finger on its screen and
its buttons. Its screen must be the same, pixel for pixel, as the pictures `cargo test` drew. It then checks the memory
and time the app says it took. On Linux (or WSL), with Pebble's SDK installed:

    cargo test && ./build.sh && uv run emulator/check.py

`--quick` leaves out the four minutes of tea. The emulator's screens go in target/emulator. `--film` checks only the
first screen, and then uses the app for the README's animation: its screens go in target/film, 30 a second, with where
the finger was in fingers.txt, for scripts/webp-anim.py.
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
# depend on how busy this computer is. For a film, that clock doesn't run ahead of the real one.
FILM = "--film" in sys.argv
clock = "-icount shift=2,align=on" if FILM else "-icount shift=2"
qemu = work / "qemu"
qemu.write_text(
    f"""#!/bin/sh
[ "$1" = --version ] && exec qemu-pebble --version
exec qemu-pebble "$@" {clock} -qmp tcp:localhost:{QMP},server=on,wait=off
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

    def move(self, y, *more, wait=0.1):
        at = [("x", 100, 200), ("y", y, 228)]
        events = [{"type": "abs", "data": {"axis": a, "value": int((v + 0.5) * 32768 / n)}} for a, v, n in at]
        self.send("input-send-event", events=events + list(more))
        time.sleep(wait)

    def down(self, y, wait=0.1):
        self.move(y, {"type": "btn", "data": {"button": "left", "down": True}}, wait=wait)

    def up(self, wait=0.3):
        self.send("input-send-event", events=[{"type": "btn", "data": {"button": "left", "down": False}}])
        time.sleep(wait)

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


def film():
    """Uses the app for the README's animation, and ends where it starts."""
    folder = HERE / "target/film"
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    # Turns the light on, and does nothing else: the first card has the focus.
    press("up")
    shot = work / "shot.ppm"
    start, frames, screens, fingers = time.time(), 0, [], []

    def show(seconds, y=None):
        """Lets time go by, and keeps every screen that differs from the last, with the frame it's in."""
        nonlocal frames
        for _ in range(round(seconds * 30)):
            if y is not None:
                fingers.append(f"{frames} 100 {y}\n")
            frames += 1
            while True:
                finger.send("screendump", filename=str(shot))
                now = shot.read_bytes()
                if not screens or screens[-1][1] != now:
                    screens.append((frames - 1, now))
                if time.time() > start + frames / 30:
                    break
                time.sleep(0.001)

    def tap(y):
        finger.down(y, wait=0)
        show(0.14, y)
        finger.up(wait=0)

    def flick(begin, end, seconds):
        finger.down(begin, wait=0)
        show(0.1, begin)
        steps = round(seconds * 30)
        for i in range(1, steps + 1):
            # Slow at first, as a finger is.
            y = begin + round((end - begin) * (i / steps) ** 1.5)
            finger.move(y, wait=0)
            show(1 / 30, y)
        finger.up(wait=0)

    show(0.9)
    flick(215, 70, 0.45)
    show(1.3)
    for _ in range(3):
        tap(100)
        show(0.5)
    show(0.3)
    tap(180)
    show(2.5)
    for _ in range(3):
        finger.send("send-key", keys=[{"type": "qcode", "data": "up"}])
        show(0.6)
    show(0.9)
    took = time.time() - start

    # The watch sends its screen a row at a time, from the top, and an eye never sees one that's half sent. That one is
    # the next screen down to some row, and the last whole one below it.
    def rows(screen):
        return [screen[len(screen) - (228 - y) * 600 :][:600] for y in range(228)]

    whole = [(0, screens[0][1])]
    for (frame, now), (_, after) in zip(screens[1:], screens[2:] + [(0, b"")]):
        a, b, c = rows(whole[-1][1]), rows(now), rows(after) if after else []
        sent = next((y for y in range(228) if c and b[y] != c[y]), 228)
        if sent == 228 or b[sent:] != a[sent:]:
            whole.append((frame, now))
    for frame in range(frames):
        while len(whole) > 1 and whole[1][0] <= frame:
            whole.pop(0)
        (folder / f"{frame:04}.ppm").write_bytes(whole[0][1])
    (folder / "fingers.txt").write_text("".join(fingers))
    print(f"{frames} frames of {len(screens)} screens in {folder}: {frames / 30:.1f} seconds, filmed in {took:.1f}")


GOT.mkdir(parents=True, exist_ok=True)
subprocess.run(["pebble", "kill"], stdin=subprocess.DEVNULL, capture_output=True)
atexit.register(subprocess.run, ["pebble", "kill"], stdin=subprocess.DEVNULL, capture_output=True)
# The first command starts it.
pebble("emu-time-format", "--format", "12h")
log = open(work / "log.txt", "w+")
logs = None


def listen():
    """Has what the app says written to the log."""
    global logs
    if logs:
        logs.kill()
    logs = subprocess.Popen(
        ["pebble", "logs", "--emulator", "emery", "--no-color"], stdin=subprocess.DEVNULL, stdout=log, stderr=log
    )


listen()
atexit.register(lambda: logs.kill())
finger = Finger()

# The day before: today starts with no water, whatever an earlier run drank.
set_time(day=23)
for _ in range(4):
    open_app()
    close_app()
    if "main.c:" in (work / "log.txt").read_text(errors="replace"):
        break
    # Now and then Pebble's tool connects and hears nothing.
    print("nothing heard from the app: listening again", flush=True)
    listen()
    time.sleep(3)
set_time()
pebble("emu-steps", 6240)
pebble("emu-heart-rate", 72)
open_app()
# The heart's first reading takes a few seconds.
same("1-start", wait=60)
if FILM:
    sys.exit(film())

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


def steps_again():
    """The time, and today's steps: the emulator goes back to the real day between commands, and a new day has none yet."""
    set_time()
    pebble("emu-steps", 6240)


# The water is still there after the app has been closed.
close_app()
open_app()
same("9-again", nudge=steps_again)
close_app()

time.sleep(1)
logs.terminate()
logs.wait()
log.seek(0)
said = "\n".join(re.findall(r"main\.c:\d+> (.*)", log.read()))
print(said)


def said_of(pattern):
    """What the app said each time it was open."""
    found = [int(n) for n in re.findall(pattern, said)]
    assert found, f"the app didn't say {pattern}"
    return found


def most(pattern):
    return max(said_of(pattern))


def least(pattern):
    """For times: the computer that runs the emulator pauses it now and then, and a slow app is slow each time."""
    return min(said_of(pattern))


used = most(r"heap (\d+) used")
report = {
    "Memory it allocates, of what's free": (used, 48_000, "bytes"),
    "Layout's stack, of 12 KB": (most(r"layout stack (\d+)"), 10_240, "bytes"),
    "First layout": (least(r"first layout: (\d+)"), 40, "ms"),
    "Drawing the screen, on average": (least(r"(\d+) ms on average"), 10, "ms"),
    "A second of tea, at most": (least(r"tea, (\d+) ms"), 8, "ms"),
}
lines = ["| In the emulator | | Allowed |", "|---|---|---|"]
lines += [f"| {what} | {n:,} {unit} | {limit:,} |" for what, (n, limit, unit) in report.items()]
print("\n".join(lines))
if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
    with open(summary, "a") as f:
        f.write("\n".join(lines) + "\n")
over = [what for what, (n, limit, _) in report.items() if n > limit]
sys.exit(f"over what's allowed: {', '.join(over)}" if over else 0)
