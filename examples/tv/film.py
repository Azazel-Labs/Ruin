#!/usr/bin/env python3
"""Uses the TV example on the Google TV emulator that's connected, for the README's animation, which goes in film.webm in
a folder: along the rows with a remote's keys, then a show that plays, is paused and goes on. The emulator records
itself. It needs what check.py needs.

    cargo xtask android --abi x86_64 examples/tv
    python3 examples/tv/film.py folder

The clip is the part from a second before the first key:

    ffmpeg -ss 2 -i folder/film.webm -vf fps=30,scale=960:-2 folder/frames/%05d.png
    python3 scripts/webp-anim.py folder/frames examples/tv/lamplight.webp
"""

import pathlib
import sys
import time

import check

sys.path.insert(0, str(check.HERE.parent / "android" / "film"))
from emulator import Emulator  # noqa: E402

# Each key, and how long to look at what it does.
KEYS = [
    ("DPAD_RIGHT", 1.3),
    ("DPAD_RIGHT", 1.3),
    ("DPAD_DOWN", 1.5),
    ("DPAD_RIGHT", 1.3),
    ("DPAD_CENTER", 5.5),
    ("MEDIA_FAST_FORWARD", 0.8),
    ("MEDIA_PLAY_PAUSE", 1.4),
    ("MEDIA_PLAY_PAUSE", 1.2),
    ("BACK", 1.2),
    ("DPAD_LEFT", 1.2),
    ("DPAD_UP", 1.0),
    ("DPAD_LEFT", 0.6),
    ("DPAD_LEFT", 1.5),
]


def main():
    out = pathlib.Path(sys.argv[1]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    check.OUT.mkdir(parents=True, exist_ok=True)
    check.adb("install", "--no-incremental", "-r", check.HERE / "target" / "apk" / "x86_64" / "app.apk")
    check.shell(f"am force-stop {check.APP}; pm clear {check.APP}")
    check.open_app()
    time.sleep(8)
    tv = Emulator()
    film = out / "film.webm"
    film.unlink(missing_ok=True)
    tv.say(f"screenrecord start --bit-rate 25000000 --fps 30 --time-limit 90 {film}")
    time.sleep(3)
    for key, look in KEYS:
        began = time.monotonic()
        check.shell(f"input keyevent {key}")
        time.sleep(max(0, look - (time.monotonic() - began)))
    tv.say("screenrecord stop")
    time.sleep(3)
    check.wait("it ends where it began", lambda s: check.focus(s, 48))


main()
