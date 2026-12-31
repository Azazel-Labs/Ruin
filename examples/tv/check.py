#!/usr/bin/env python3
"""Uses the TV example on a Google TV emulator that's running, with the keys of a remote: goes along the rows, plays a
show, seeks, pauses it and goes back, leaves the app and opens it again. What's on the screen says what each did, and
screenshots of each step go to target/check. It needs Pillow.

    cargo xtask android --abi x86_64 examples/tv
    python3 examples/tv/check.py
"""

import io
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image, ImageChops

HERE = Path(__file__).resolve().parent
APP = "labs.azazel.ruin.tv"
OUT = HERE / "target" / "check"
SDK = os.environ.get("ANDROID_HOME") or os.path.expandvars(r"%LOCALAPPDATA%\Android\Sdk")
ADB = shutil.which("adb") or str(Path(SDK) / "platform-tools" / "adb")
# The page's own ground, and the lamp's color, which its bars have too.
GROUND, LAMP, WHITE = (0x0C, 0x0B, 0x10), (0xFF, 0xCF, 0x7A), (0xFF, 0xFF, 0xFF)


def adb(*args):
    done = subprocess.run([ADB, *map(str, args)], capture_output=True, timeout=300)
    if done.returncode:
        sys.exit(f"adb {' '.join(map(str, args))}: {(done.stderr or done.stdout).decode(errors='replace')}")
    return done.stdout


def shell(command):
    return adb("shell", command).decode(errors="replace").strip()


def press(*keys):
    for key in keys:
        shell(f"input keyevent {key}")
        time.sleep(0.7)


def screen():
    """What the TV shows, in the page's pixels: 960 by 540."""
    shown = Image.open(io.BytesIO(adb("exec-out", "screencap -p 2>/dev/null"))).convert("RGB")
    return shown.resize((960, 540), Image.Resampling.NEAREST)


def near(a, b):
    return all(abs(x - y) <= 6 for x, y in zip(a, b))


def focus(shown, x):
    """Whether the show whose left edge is at `x` has the white line around it that the one with the focus has."""
    left = [shown.getpixel((round(x + 96 - 106.5) + i, y)) for i in range(-2, 3) for y in (370, 384, 398)]
    return sum(near(p, WHITE) for p in left) >= 3


def bar(shown):
    """How many pixels of the player's bar are filled: none when its controls aren't there."""
    rows = [sum(near(shown.getpixel((x, y)), LAMP) for x in range(960)) for y in range(480, 516)]
    return max(rows)


def in_front():
    shown = re.search(r"topResumedActivity=\S+ \S+ (\S+)/", shell("dumpsys activity activities | grep topResumed || true"))
    return shown[1] if shown else ""


def wait(what, ready, seconds=60):
    end = time.monotonic() + seconds
    while True:
        shown = screen()
        if got := ready(shown):
            shown.save(OUT / f"{len(list(OUT.glob('*.png'))):02d}.png")
            print(f"ok: {what}")
            return got
        if time.monotonic() > end:
            shown.save(OUT / "failed.png")
            (OUT / "logcat.txt").write_text(shell("logcat -d -b main,crash -t 400"), encoding="utf-8")
            sys.exit(f"{what}: not after {seconds} s; {in_front()} is in front")
        time.sleep(0.5)


def open_app():
    # As the TV's home screen opens it.
    shell(f"monkey -p {APP} -c android.intent.category.LEANBACK_LAUNCHER 1")
    wait("it opens at the first show", lambda s: in_front() == APP and near(s.getpixel((8, 200)), GROUND) and focus(s, 48), 120)


def main():
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    adb("wait-for-device")
    adb("install", "--no-incremental", "-r", HERE / "target" / "apk" / "x86_64" / "app.apk")
    shell(f"am force-stop {APP}; pm clear {APP}")
    open_app()
    press("DPAD_RIGHT")
    wait("Right goes to the second show", lambda s: focus(s, 48 + 210) and not focus(s, 48))
    press("DPAD_DOWN")
    wait("Down goes to the next row's first", lambda s: focus(s, 48))
    press("DPAD_UP")
    wait("Up goes back to where that row was left", lambda s: focus(s, 48 + 210))
    press("DPAD_LEFT")
    wait("Left goes to the first", lambda s: focus(s, 48))

    press("DPAD_CENTER")
    began = wait("the middle button plays it", bar)
    before = screen()
    wait("the picture moves", lambda s: ImageChops.difference(s, before).getbbox())
    wait("the controls go away by themselves", lambda s: not bar(s))
    press(*["MEDIA_FAST_FORWARD"] * 5)
    wait("fast forward goes on in it", lambda s: bar(s) > began + 10)
    press("MEDIA_PLAY_PAUSE")
    time.sleep(1)
    still = screen()
    time.sleep(2)
    wait("play/pause stops it", lambda s: bar(s) and not ImageChops.difference(s, still).getbbox(), 5)
    assert shell("dumpsys window | grep -c KEEP_SCREEN_ON || true") == "0", "paused, it keeps the screen on"
    press("BACK")
    wait("Back goes back to the shows", lambda s: focus(s, 48))
    press("BACK")
    wait("and then out of the app", lambda s: in_front() != APP)

    open_app()
    press("DPAD_CENTER")
    wait("opened again, it goes on where it was", lambda s: bar(s) > began + 10)
    assert shell("dumpsys window | grep -c KEEP_SCREEN_ON || true") != "0", "the TV would sleep in the middle of a show"
    print("The TV example works in the emulator")


if __name__ == "__main__":
    main()
