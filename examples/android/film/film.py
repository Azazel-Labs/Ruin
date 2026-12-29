#!/usr/bin/env python3
"""Uses the sample on the Android emulator that's connected, for the README's animation, which goes in out/film.webm: it
flips two settings, drags the volume, and switches the phone to its dark theme and back. The emulator records itself, and
Android draws the circle where the finger is. It's for a screen of 720 by 1600 pixels, at 280 to the inch.

    python3 examples/android/film/film.py path/to/app.apk

The clip is the part from a second before the first touch to a second after the last change:

    ffmpeg -ss 2.2 -t 10.8 -i out/film.webm -vf fps=30,scale=540:-2:flags=lanczos out/frames/%05d.png
    python3 scripts/webp-anim.py out/frames examples/android/settings.webp --quality 90 --steady 10
"""

import pathlib
import struct
import sys
import time

from emulator import Emulator, adb

PACKAGE = "labs.azazel.ruin.sample"
OUT = pathlib.Path(__file__).resolve().parent / "out"
# The switches are this far across, and the settings under the first one this far below it.
SWITCHES, SKIP, VOLUME = 617, 108, 326


def first_switch():
    """How far down the screen the first switch is, which is on, by its purple left end."""
    raw = adb("exec-out", "screencap")
    width, height = struct.unpack_from("<II", raw)
    assert (width, height) == (720, 1600), f"the screen is {width} by {height}, not 720 by 1600"
    pixels = raw[len(raw) - width * height * 4 :]
    column = [tuple(pixels[(y * width + 585) * 4 :][:3]) for y in range(height)]
    found = [y for y, c in enumerate(column) if c == (0x67, 0x50, 0xA4)]
    end = next(i for i in range(len(found)) if i + 1 == len(found) or found[i + 1] != found[i] + 1)
    return (found[0] + found[end]) // 2


def main():
    OUT.mkdir(exist_ok=True)
    adb("install", "-r", sys.argv[1])
    adb("shell", "cmd uimode night no; input keyevent KEYCODE_WAKEUP; wm dismiss-keyguard")
    adb("shell", "settings put system show_touches 1")
    # A clean status bar.
    adb("shell", "settings put global sysui_demo_allowed 1")
    demo = "am broadcast -a com.android.systemui.demo -e command"
    for what in (
        "enter",
        "clock -e hhmm 0941",
        "battery -e level 100 -e plugged false",
        "network -e wifi show -e level 4 -e fully true",
        "notifications -e visible false",
    ):
        adb("shell", f"{demo} {what}")
    adb("shell", f"monkey -p {PACKAGE} 1")
    time.sleep(20)
    phone = Emulator()
    # Once before the film, so that nothing is done for the first time in it.
    for night in ("yes", "no"):
        adb("shell", f"cmd uimode night {night}")
        time.sleep(4)
    (OUT / "start.png").write_bytes(adb("exec-out", "screencap", "-p"))
    top = first_switch()
    wifi, skip = (SWITCHES, top), (SWITCHES, top + SKIP)
    print("the first switch is", top, "pixels down")

    film = OUT / "film.webm"
    film.unlink(missing_ok=True)
    phone.say(f"screenrecord start --bit-rate 25000000 --fps 30 --time-limit 60 {film}")
    time.sleep(3)
    phone.tap(skip)
    time.sleep(0.8)
    phone.tap(wifi)
    time.sleep(0.8)
    phone.drag(top + VOLUME, 497, 330, 600, 497)
    time.sleep(0.6)
    adb("shell", "cmd uimode night yes")
    time.sleep(1.8)
    phone.tap(wifi)
    time.sleep(0.8)
    phone.tap(skip)
    time.sleep(0.8)
    adb("shell", "cmd uimode night no")
    time.sleep(2)
    phone.say("screenrecord stop")
    time.sleep(3)
    (OUT / "end.png").write_bytes(adb("exec-out", "screencap", "-p"))


main()
