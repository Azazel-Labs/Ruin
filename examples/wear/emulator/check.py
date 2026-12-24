#!/usr/bin/env python3
"""Runs the world clock on the Wear OS emulator that's connected, and checks what a watch does to it: it opens, the crown
and a finger scroll it, a tap pins a city, a still page isn't drawn, and the dimmed screen gets its dark look, keeps
time, and wakes again. The pictures go in a folder, to look at.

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
        raw = adb("exec-out", "screencap")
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
    """When the app's last frames reached the screen, in nanoseconds, from what draws the screen."""
    layers = [l for l in shell("dumpsys SurfaceFlinger --list").splitlines() if PACKAGE in l and "SurfaceView" not in l]
    found = set()
    for layer in layers:
        name = re.sub(r"^RequestedLayerState\{(.*?) parentId.*$", r"\1", layer)
        for line in shell(f"dumpsys SurfaceFlinger --latency '{name}'", check=False).splitlines()[1:]:
            times = line.split()
            if len(times) == 3 and 0 < int(times[1]) < 2**62:
                found.add(int(times[1]))
    return found


def drawn(during):
    """How many frames the app drew while `during` ran."""
    before = presents()
    during()
    return len(presents() - before)


def state():
    power = shell("dumpsys power | grep -E 'mWakefulness='", check=False)
    display = shell("dumpsys display | grep -E 'mGlobalDisplayState|mScreenState|mState='", check=False)
    focus = shell("dumpsys window | grep -E 'mCurrentFocus'", check=False)
    return " | ".join(" ".join(part.split()) for part in (power, display, focus))


def main():
    apk, folder = sys.argv[1:]
    os.makedirs(folder, exist_ok=True)
    print("Android", shell("getprop ro.build.version.release"), shell("getprop ro.build.fingerprint"))
    print(shell("wm size"), shell("wm density"))
    print(shell("input 2>&1 | head -60", check=False))
    adb("install", "-r", apk)
    adb("logcat", "-c", check=False)
    shell("input keyevent KEYCODE_WAKEUP")
    print(shell(f"am start -W -n {ACTIVITY}"))
    time.sleep(8)
    opened = Screen("1-opened", folder)
    print("opened: lit", round(opened.lit(), 3), state())
    print(shell("dumpsys SurfaceFlinger --list | grep -i ruin", check=False))
    print("still for 20 s: frames", drawn(lambda: time.sleep(20)))

    def crown(by):
        print(shell(f"input rotaryencoder scroll --axis SCROLL,{by} 2>&1", check=False))
        time.sleep(1.5)

    print("a crown step: frames", drawn(lambda: crown(-1)))
    one = Screen("2-crown-one-step", folder)
    print("one step moved", round(one.differs(opened), 3))
    for _ in range(5):
        crown(-1)
    list_ = Screen("3-crown-list", folder)
    print("six steps moved", round(list_.differs(one), 3))
    for _ in range(12):
        crown(-1)
    Screen("4-crown-end", folder)
    x, y = list_.width // 2, list_.height // 2
    print("a drag: frames", drawn(lambda: (shell(f"input swipe {x} {y // 2} {x} {y * 3 // 2} 400"), time.sleep(3))))
    Screen("5-dragged", folder)
    shell(f"input tap {x} {y}")
    time.sleep(1)
    Screen("6-tapped", folder)

    print(shell("settings list global | grep -iE 'ambient|always|doze'; settings list secure | grep -iE 'ambient|always|doze'", check=False))
    shell("settings put secure doze_always_on 1; settings put global ambient_enabled 1", check=False)
    shell("input keyevent KEYCODE_SLEEP")
    for wait in (1, 3, 6):
        time.sleep(wait)
        print("asleep:", state())
    dim = Screen("7-dimmed", folder)
    print("dimmed: lit", round(dim.lit(), 3))
    print("dimmed for 150 s: frames", drawn(lambda: time.sleep(150)))
    later = Screen("8-dimmed-later", folder)
    print("dimmed later: lit", round(later.lit(), 3), "moved", round(later.differs(dim), 4), state())
    shell("input keyevent KEYCODE_WAKEUP")
    time.sleep(3)
    woken = Screen("9-woken", folder)
    print("woken: lit", round(woken.lit(), 3), state())
    shell("input keyevent KEYCODE_BACK")
    time.sleep(2)
    print("after back:", state(), "process", shell(f"pidof {PACKAGE}", check=False))


try:
    main()
finally:
    print(adb("logcat", "-d", "-v", "time", check=False).decode(errors="replace")[-60000:], file=open(os.path.join(sys.argv[2], "logcat.txt"), "w", encoding="utf8"))
