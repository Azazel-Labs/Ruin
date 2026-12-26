#!/usr/bin/env python3
"""Plays the car example on an Android Automotive emulator that's running, as a driver would: with a finger, with the
control knob, at night, and driving off and parking again. What the game kept says what each did, and screenshots of
each step go to target/check.

    cargo xtask android --abi x86_64 examples/car
    python3 examples/car/check.py [the emulator's serial]

It needs an image of Google's without Google Play, which gives adb root.
"""

import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
APP = "labs.azazel.ruin.car"
OUT = HERE / "target" / "check"
SDK = os.environ.get("ANDROID_HOME") or os.path.expandvars(r"%LOCALAPPDATA%\Android\Sdk")
ADB = shutil.which("adb") or str(Path(SDK) / "platform-tools" / "adb")
SERIAL = sys.argv[1:2]


def adb(*args, binary=False):
    where = ["-s", SERIAL[0]] if SERIAL else []
    done = subprocess.run([ADB, *where, *args], capture_output=True, timeout=300)
    if done.returncode:
        sys.exit(f"adb {' '.join(args)}: {(done.stderr or done.stdout).decode(errors='replace')}")
    return done.stdout if binary else done.stdout.decode(errors="replace").strip()


def shell(command):
    return adb("shell", command)


def car(command):
    return shell(f"cmd car_service {command}")


def wait(what, ready, seconds=60):
    end = time.monotonic() + seconds
    while not (got := ready()):
        if time.monotonic() > end:
            shot("failed")
            log = shell("logcat -d -b main,crash -t 300")
            (OUT / "logcat.txt").write_text(log, encoding="utf-8")
            sys.exit(f"{what}: not after {seconds} s")
        time.sleep(0.5)
    print(f"ok: {what}")
    return got


def kept():
    """The game as the app kept it: the tiles found, those turned over in this turn, and the turns taken."""
    lines = shell(f"cat {files}/game.txt 2>/dev/null || true").splitlines()
    if len(lines) != 4:
        return None
    return lines[1].split(), lines[2].split(), int(lines[3].split()[0])


def shot(name):
    """A screenshot, from the car's main screen: it may have others."""
    display = re.search(r"Display (\d+)", shell("dumpsys SurfaceFlinger --display-id"))
    where = f"-d {display[1]}" if display else ""
    # To a file, as what screencap prints would end up in the picture.
    shell(f"screencap -p {where} /data/local/tmp/ruin.png")
    (OUT / f"{name}.png").write_bytes(adb("exec-out", "cat /data/local/tmp/ruin.png", binary=True))


def in_front():
    shown = re.search(r"topResumedActivity=\S+ \S+ (\S+)/", shell("dumpsys activity activities | grep topResumed || true"))
    return shown[1] if shown else ""


def drawn(dark):
    """Whether the page is what most of the screen shows, in its light or its dark ground (rest-stop.html)."""
    raw = adb("exec-out", "screencap 2>/dev/null", binary=True)
    ground = bytes((0x0D, 0x14, 0x17, 255) if dark else (0xE9, 0xEE, 0xF0, 255))
    return raw.count(ground) > len(raw) // 4 // 20


def open_app():
    shell(f"am start -n {APP}/android.app.NativeActivity")
    wait("the app is in front", lambda: in_front() == APP)


OUT.mkdir(parents=True, exist_ok=True)
adb("root")
adb("wait-for-device")
wait("the car's service runs", lambda: "not found" not in shell("service check car_service"), 120)
user = shell("am get-current-user")
files = f"/data/user/{user}/{APP}/files"
adb("install", "--no-incremental", "-r", str(HERE / "target" / "apk" / "x86_64" / "app.apk"))
shell(f"am force-stop {APP}; rm -f {files}/game.txt")
car("emulate-driving-state park")
car("day-night-mode day")
open_app()
wait("it draws the page by day", lambda: drawn(False), 120)
shot("day")

# The knob. A finger was on the page last (on its heading), so the car keeps the first turn to itself, and the first
# press takes hold of the page and goes to New game. Then a turn goes to the first tile.
shell("input tap 100 130")
time.sleep(1)
for command in ("inject-rotary -c true", "inject-key 23", "inject-rotary -c true", "inject-key 23"):
    car(command)
    time.sleep(1)
wait("the knob takes hold of the page and turns over the first tile", lambda: (k := kept()) and k[1] == ["0"])
shot("knob")
car("inject-key 283")
time.sleep(1)
car("inject-key 23")
wait("pushed right and pressed, it turns over the second", lambda: (k := kept()) and (k[1] == ["0", "1"] or k[0]))
turns = kept()[2]
assert turns == 1, f"{turns} turns"

# Back lets go of the page, and doesn't close it.
shell("input keyevent BACK")
time.sleep(2)
assert in_front() == APP, "Back with the knob on the page closed the app"
shot("back")

car("day-night-mode night")
wait("it goes dark at night", lambda: drawn(True))
shot("night")

car("emulate-driving-state drive")
wait("the car covers it when it drives", lambda: in_front() != APP)
shot("driving")
before = kept()
car("emulate-driving-state park")
wait("it's back when the car parks", lambda: in_front() == APP and drawn(True))
assert kept() == before, "the game changed on the way"

shell("input keyevent BACK")
wait("Back closes it", lambda: in_front() != APP)
open_app()
wait("it opens again", lambda: drawn(True), 120)
assert kept() == before, "the game wasn't kept"
shot("again")
car("day-night-mode day")
print("The car example works in the emulator")
