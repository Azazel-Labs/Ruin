#!/usr/bin/env python3
"""Runs the world clock on the Wear OS emulator that's connected, and checks what a watch does to it: it opens, the crown
and a finger scroll it, a tap pins a city, a still page isn't drawn, and the dimmed screen gets its dark look, keeps
time, and wakes again, and other system colors don't stop it. The pictures go in a folder, to look at.

    python3 examples/wear/emulator/check.py path/to/app.apk pictures
"""

import os
import re
import struct
import subprocess
import sys
import time

PACKAGE = "labs.azazel.ruin.wear"
ACTIVITY = f"{PACKAGE}/android.app.NativeActivity"
# The colors that the watch makes of its face, laid over the system's own.
COLORS = "com.google.android.apps.wearable.systemui:accent"
ADB = [os.environ.get("ADB", "adb")]


def adb(*args, check=True):
    out = subprocess.run([*ADB, *args], capture_output=True, check=False, timeout=180)
    if check and out.returncode:
        sys.exit(f"adb {' '.join(args)}: {out.stderr.decode(errors='replace').strip()}")
    return out.stdout


def shell(line, check=True):
    return adb("shell", line, check=check).decode(errors="replace").strip()


class Screen:
    """What's on the screen: its size and its pixels, four bytes each."""

    def __init__(self, name, folder):
        # Nothing comes for a moment while the screen turns itself down.
        for _ in range(10):
            if raw := adb("exec-out", "screencap"):
                break
            time.sleep(1)
        else:
            sys.exit(f"The emulator gives no picture of its screen for {name}")
        self.width, self.height = struct.unpack_from("<II", raw)
        self.pixels = raw[len(raw) - self.width * self.height * 4 :]
        with open(os.path.join(folder, f"{name}.png"), "wb") as file:
            file.write(adb("exec-out", "screencap", "-p"))

    def lit(self):
        """How much of the screen isn't black, from 0 to 1."""
        n = self.width * self.height
        return sum(max(self.pixels[i * 4 : i * 4 + 3]) > 24 for i in range(n)) / n

    def differs(self, other):
        """How much of the screen isn't the same as in `other`, from 0 to 1."""
        n = self.width * self.height
        return sum(self.pixels[i * 4 : i * 4 + 3] != other.pixels[i * 4 : i * 4 + 3] for i in range(n)) / n


def presents():
    """When the app's last frames reached the screen, in nanoseconds: the system keeps 127."""
    found = set()
    for layer in set(re.findall(rf"{re.escape(ACTIVITY)}#\d+", shell("dumpsys SurfaceFlinger --list"))):
        for line in shell(f"dumpsys SurfaceFlinger --latency '{layer}'").splitlines()[1:]:
            times = [int(t) for t in line.split()]
            if len(times) == 3 and 0 < times[1] < 2**62:
                found.add(times[1])
    return found


def drawn(during):
    """How many frames the app drew while `during` ran."""
    before = presents()
    during()
    return len(presents() - before)


def crown(steps):
    """Turns the crown, down the page by whole steps of it."""
    for _ in range(abs(steps)):
        shell(f"input rotaryencoder scroll --axis SCROLL,{-1 if steps > 0 else 1}")
    time.sleep(1)


def until_the_minute(past):
    """Waits until the watch's clock is `past` seconds past a minute."""
    time.sleep((past - int(shell("date +%S"))) % 60)


def until_shown():
    """Waits until the app has had the screen to itself for ten seconds: a watch that has just started shows its welcome
    over whatever is open, and the app is drawn again when that goes."""
    since = None
    for _ in range(180):
        focus = shell("dumpsys window displays | grep mCurrentFocus", check=False)
        if f"{PACKAGE}/" not in focus:
            since = None
        elif since is None:
            since = time.monotonic()
        elif time.monotonic() - since > 10:
            return
        time.sleep(1)
    sys.exit(f"the app never got the screen to itself: {focus}")


failed = []


def expect(what, right, found):
    print("ok  " if right else "FAIL", what, f"({found})")
    if not right:
        failed.append(what)


def main():
    apk, folder = sys.argv[1:]
    os.makedirs(folder, exist_ok=True)
    print("Wear OS on Android", shell("getprop ro.build.version.release"), shell("wm size"), shell("wm density"))
    adb("install", "-r", apk)
    # On its charger a watch shows how full it is, not the app.
    shell("dumpsys battery unplug")
    shell("input keyevent KEYCODE_WAKEUP")
    shell(f"am force-stop {PACKAGE}")
    adb("logcat", "-c", check=False)
    shell(f"am start -W -n {ACTIVITY}")
    until_shown()

    # The face, past any minute's turn while it's looked at.
    until_the_minute(5)
    face = Screen("1-face", folder)
    expect("the face is drawn", 0.03 < face.lit() < 0.3, f"{face.lit():.1%} lit")
    n = drawn(lambda: time.sleep(20))
    expect("a still page isn't drawn", n == 0, f"{n} frames in 20 s")
    until_the_minute(50)
    n = drawn(lambda: time.sleep(20))
    expect("the minute's turn is drawn once", n == 1, f"{n} frames")

    n = drawn(lambda: crown(1))
    turned = Screen("2-a-step-of-the-crown", folder)
    expect("the crown scrolls", turned.differs(face) > 0.05, f"{turned.differs(face):.1%} changed, {n} frames")
    crown(5)
    cities = Screen("3-cities", folder)
    expect("it scrolls on to the cities", cities.lit() > 0.2, f"{cities.lit():.1%} lit")
    x, y = face.width // 2, face.height // 2
    shell(f"input swipe {x} {y * 3 // 2} {x} {y // 2} 300")
    time.sleep(3)
    dragged = Screen("4-dragged", folder)
    expect("a finger scrolls", dragged.differs(cities) > 0.1, f"{dragged.differs(cities):.1%} changed")
    shell(f"input tap {x} {y}")
    time.sleep(1)
    tapped = Screen("5-tapped", folder)
    expect("a tap picks a city", 0 < tapped.differs(dragged) < 0.2, f"{tapped.differs(dragged):.1%} changed")
    crown(-30)

    # The watch goes back to its own clock a minute after it dims.
    until_the_minute(40)
    lit = Screen("6-lit", folder)
    shell("input keyevent KEYCODE_SLEEP")
    time.sleep(3)
    dim = Screen("7-dimmed", folder)
    expect("the watch dimmed", "Dozing" in shell("dumpsys power | grep mWakefulness="), "asked it to sleep")
    expect("the dimmed screen is nearly black", dim.lit() < min(0.15, lit.lit()), f"{dim.lit():.1%} lit")
    n = drawn(lambda: until_the_minute(8))
    ticked = Screen("8-dimmed-a-minute-on", folder)
    expect("it keeps time there", 0 < ticked.differs(dim) < 0.1, f"{ticked.differs(dim):.1%} changed")
    expect("with one frame a minute", n == 1, f"{n} frames")
    shell("input keyevent KEYCODE_WAKEUP")
    time.sleep(3)
    woken = Screen("9-woken", folder)
    expect("it lights up again", woken.lit() > dim.lit(), f"{woken.lit():.1%} lit")

    # As when another watch face or wallpaper brings the system other colors. An app whose manifest doesn't list
    # `assetsPaths` is started over for them, which one of Ruin's can't be: it hangs, and the system closes it.
    was = shell(f"pidof {PACKAGE}", check=False)
    for change in ("disable", "enable"):
        shell(f"cmd overlay {change} --user current {COLORS}")
        time.sleep(4)
    before = Screen("10-other-colors", folder)
    crown(1)
    answered = Screen("11-a-step-after-them", folder)
    now = shell(f"pidof {PACKAGE}", check=False)
    changed = f"{answered.differs(before):.1%} changed, process {was} is {now or 'gone'}"
    expect("it goes on when the system's colors change", now == was and answered.differs(before) > 0.05, changed)

    shell("input keyevent KEYCODE_BACK")
    time.sleep(3)
    expect("going back closes it", not shell(f"pidof {PACKAGE}", check=False), "its process is gone")


try:
    main()
finally:
    with open(os.path.join(sys.argv[2], "logcat.txt"), "wb") as log:
        log.write(adb("logcat", "-d", "-v", "time", check=False))
if failed:
    sys.exit(f"{len(failed)} of the checks failed")
