#!/usr/bin/env python3
"""Uses the world clock on the Wear OS emulator that's connected, for the README's animation, which goes in film.webm in
a folder: the crown goes down to Tokyo, a tap pins it, the crown goes back up, a tap on the time picks 24 hours, and the
screen dims. The emulator records itself, and Android draws the circle where the finger is. It's for the emulator's
large round watch, 454 pixels across at 320 to the inch.

    python3 examples/wear/emulator/film.py path/to/app.apk folder

The clip is the part from a second before the crown turns to two seconds after the screen dims:

    ffmpeg -ss 2.1 -t 10.4 -i folder/film.webm -vf fps=30 folder/frames/%05d.png
    python3 scripts/webp-anim.py folder/frames examples/wear/clock.webp --quality 90 --steady 10 --round
"""

import datetime
import math
import pathlib
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / "android" / "film"))
from emulator import Emulator, adb  # noqa: E402

PACKAGE = "labs.azazel.ruin.wear"
MIDDLE = 227
# How far down the page the crown goes, in its steps, for the ninth city to be in the middle of the screen: a step is 64
# CSS pixels, and two of the watch's pixels are one.
TOKYO = (MIDDLE / 2 + 58 * 8 + 26) / 64


def crown(steps, turns=130):
    """Turns the crown, down the page by `steps` of it, slowly at first and at the end."""
    places = [steps * (1 - math.cos(math.pi * i / turns)) / 2 for i in range(turns + 1)]
    # One shell for all of them, as each takes a while to start.
    adb("shell", ";".join(
        f"input rotaryencoder scroll --axis SCROLL,{a - b:.4f}" for a, b in zip(places, places[1:])
    ))  # fmt: skip


def main():
    out = pathlib.Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    adb("install", "-r", sys.argv[1])
    # On its charger a watch shows how full it is, not the app.
    adb("shell", "dumpsys battery unplug; input keyevent KEYCODE_WAKEUP; settings put system show_touches 1")
    # Nine minutes past ten in the morning, and long enough before the minute turns.
    adb("shell", "settings put global auto_time 0")
    morning = datetime.datetime(2026, 12, 25, 10, 9, 2, tzinfo=datetime.timezone.utc)
    adb("shell", f"pm clear {PACKAGE}")
    adb("shell", f"am start -W -n {PACKAGE}/android.app.NativeActivity")
    time.sleep(10)
    # Once before the film, so that nothing is done for the first time in it.
    crown(TOKYO)
    crown(-TOKYO - 1)
    adb("shell", f"cmd alarm set-time {round(morning.timestamp() * 1000)}")
    time.sleep(3)
    (out / "start.png").write_bytes(adb("exec-out", "screencap", "-p"))

    watch = Emulator()
    film = out / "film.webm"
    film.unlink(missing_ok=True)
    watch.say(f"screenrecord start --bit-rate 25000000 --fps 30 --time-limit 60 {film}")
    time.sleep(3)
    crown(TOKYO)
    time.sleep(0.8)
    watch.tap((MIDDLE, MIDDLE))
    time.sleep(1)
    (out / "tokyo.png").write_bytes(adb("exec-out", "screencap", "-p"))
    crown(-TOKYO - 0.2)
    time.sleep(1)
    watch.tap((MIDDLE, MIDDLE))
    time.sleep(1.5)
    adb("shell", "input keyevent KEYCODE_SLEEP")
    time.sleep(3)
    watch.say("screenrecord stop")
    time.sleep(3)
    (out / "end.png").write_bytes(adb("exec-out", "screencap", "-p"))


main()
