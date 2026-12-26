#!/usr/bin/env python3
"""Plays the car example on the Android Automotive emulator that's connected, for the README's animation, which goes in
film.webm in a folder: a finger turns over two tiles that don't match and then two that do, the control knob finds the
next pair, and it gets dark. The emulator records itself, and Android draws the circle where the finger is. It needs what
check.py needs, and Pillow.

    cargo xtask android --abi x86_64 examples/car
    python3 examples/car/film.py folder

The clip is the part from a second before the first touch to three seconds after dark:

    ffmpeg -ss 2.1 -t 17.6 -i folder/film.webm -vf fps=30,scale=1056:-2 folder/frames/%05d.png
    python3 scripts/webp-anim.py folder/frames examples/car/rest-stop.webp --steady 5
"""

import io
import pathlib
import sys
import time

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "android" / "film"))
from emulator import Emulator, adb  # noqa: E402

APP = "labs.azazel.ruin.car"
# The game it starts with, as the app keeps it: the tiles in the page's own order, a pair found in two turns, and none
# turned over.
GAME = "0 1 2 3 4 5 6 7 8 9 10 11\n3 8\n\n2 9\n"
# A tile face down, by day.
ROAD = (0x23, 0x40, 0x4D)
PRESS, UP, RIGHT = 23, 280, 283


def shell(command):
    return adb("shell", command).decode(errors="replace").strip()


def screen():
    return Image.open(io.BytesIO(adb("exec-out", "screencap -p 2>/dev/null"))).convert("RGB")


def board():
    """The middle of each tile, six to a row, once the page is there."""
    for _ in range(60):
        shown = screen()
        roads = [Image.eval(band, lambda v, want=want: 255 * (v == want)) for band, want in zip(shown.split(), ROAD)]
        both = Image.composite(roads[0], Image.new("L", shown.size), roads[1])
        left, top, right, bottom = Image.composite(both, Image.new("L", shown.size), roads[2]).getbbox() or (0,) * 4
        if right - left > shown.width // 3:
            wide, tall = (right - left) / 6, (bottom - top) / 2
            return [(left + wide * (i % 6 + 0.5), top + tall * (i // 6 + 0.5)) for i in range(12)]
        time.sleep(2)
    sys.exit("the board isn't on the screen")


def knob(*keys):
    for key in keys:
        shell("cmd car_service inject-rotary -c true" if key == "turn" else f"cmd car_service inject-key {key}")
        time.sleep(0.9)


def main():
    out = pathlib.Path(sys.argv[1]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    adb("root")
    adb("wait-for-device")
    user = shell("am get-current-user")
    adb("install", "--no-incremental", "-r", HERE / "target" / "apk" / "x86_64" / "app.apk")
    shell("cmd car_service emulate-driving-state park; cmd car_service day-night-mode day")
    shell(f"am force-stop {APP}; settings put system show_touches 1")
    files = f"/data/user/{user}/{APP}/files"
    kept = out / "game.txt"
    kept.write_text(GAME, newline="\n")
    adb("push", kept, "/data/local/tmp/game.txt")
    owner = shell(f"stat -c %u:%g /data/user/{user}/{APP}")
    shell(f"mkdir -p {files}; cp /data/local/tmp/game.txt {files}/; chown -R {owner} {files}; restorecon -R {files}")
    shell(f"am start -n {APP}/android.app.NativeActivity")
    tiles = board()
    time.sleep(15)
    screen().save(out / "start.png")

    car = Emulator()
    film = out / "film.webm"
    film.unlink(missing_ok=True)
    car.say(f"screenrecord start --bit-rate 25000000 --fps 30 --time-limit 90 {film}")
    time.sleep(3)
    for tile, wait in (1, 0.9), (6, 1.6), (1, 0.9), (7, 1.8):
        car.tap(tiles[tile])
        time.sleep(wait)
    screen().save(out / "finger.png")
    # The car keeps the first turn after a touch to itself, and the first press takes hold of the page, at the tile
    # after the one that was touched.
    knob("turn", PRESS, "turn", PRESS, UP, RIGHT, PRESS)
    time.sleep(1)
    screen().save(out / "knob.png")
    shell("cmd car_service day-night-mode night")
    time.sleep(5)
    car.say("screenrecord stop")
    time.sleep(3)
    screen().save(out / "end.png")
    game = shell(f"cat {files}/game.txt").splitlines()
    shell("cmd car_service day-night-mode day")
    if game[1] != "1 3 4 7 8 9":
        sys.exit(f"it didn't find both pairs: {game}")


main()
