"""Plays target/LanternBay.pdx in Panic's own simulator, on Linux, with no window to be seen: turns the crank, presses the
D-pad and A, and checks the screen against the pictures `cargo test` drew. Its window at each step is in
target/simulator. Needs what build.sh needs, and Xvfb, Openbox, xdotool, ImageMagick and libwebkit2gtk-4.1:

    cargo test && ./build.sh && xvfb-run -s "-screen 0 1280x1024x24" python3 simulator.py

`--film` plays it for the README's animation instead: the Playdate's screen goes in target/film, 30 pictures a second,
for scripts/webp-anim.py. That needs ffmpeg too.
"""

import math
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time

TARGET = pathlib.Path(__file__).resolve().parent / "target"
SDK = pathlib.Path(os.environ.get("PLAYDATE_SDK_PATH", pathlib.Path.home() / "PlaydateSDK"))
# The computer's screen, as xvfb-run makes it.
W, H = 1280, 1024
# Places in the simulator's window, from the corner of the Playdate's screen: its buttons, whether the crank is docked,
# the crank's angle, which can be typed in, and the middle of the dial that turns it.
UP, DOWN, LEFT, RIGHT, A = (79, 281), (79, 366), (36, 323), (122, 323), (354, 313)
DOCKED, ANGLE, DIAL = (243, 469), (335, 469), (331, 572)
# The simulator's own settings: none of the hints it starts with.
SETTINGS = "ShowPerfWarning=0\nShowElist=0\n"


def picture(name):
    """The rows of a picture, a byte for each point: 0 is black and 255 white."""
    data = (TARGET / "tmp" / f"{name}.pbm").read_bytes().split(b"\n", 1)[1]
    return [bytes(0 if data[y * 50 + x // 8] >> (7 - x % 8) & 1 else 255 for x in range(400)) for y in range(240)]


def grab():
    """What's on the computer's screen, in the same two colors."""
    grays = subprocess.run(["import", "-window", "root", "-depth", "8", "gray:-"], check=True, stdout=subprocess.PIPE)
    assert len(grays.stdout) == W * H, f"the screen isn't {W} by {H}"
    return grays.stdout.translate(bytes(0 if i < 128 else 255 for i in range(256)))


def wrong(screen, at, rows):
    """How many points of the Playdate's screen, which is at this place, aren't the picture's."""
    start = at[1] * W + at[0]
    return sum(a != b for y, row in enumerate(rows) for a, b in zip(screen[start + y * W :][:400], row))


def find(screen, rows):
    """Where the picture is on the computer's screen."""
    busiest = max(range(240), key=lambda y: sum(a != b for a, b in zip(rows[y], rows[y][1:])))
    at = screen.find(rows[busiest])
    while at >= 0:
        x, y = at % W, at // W - busiest
        if 0 <= y <= H - 240 and wrong(screen, (x, y), rows) == 0:
            return x, y
        at = screen.find(rows[busiest], at + 1)
    return None


def keep(name):
    """Keeps a picture of the computer's screen."""
    (TARGET / "simulator").mkdir(exist_ok=True)
    subprocess.run(["import", "-window", "root", TARGET / "simulator" / f"{name}.png"], check=True)


def play(simulator):
    # The first start takes a while on a new computer.
    start, end, at = picture("1-start"), time.monotonic() + 120, None
    while not at:
        if simulator.poll() is not None or time.monotonic() > end:
            keep("no-start")
            sys.exit("the simulator didn't show the menu")
        time.sleep(0.5)
        at = find(grab(), start)
    keep("1-start")
    print("1-start: as `cargo test` drew it", flush=True)

    def do(*words):
        subprocess.run(["xdotool", *map(str, words)], check=True)
        time.sleep(0.3)

    def press(place):
        # Longer than a frame, and shorter than what the menu takes for holding it.
        do("mousemove", at[0] + place[0], at[1] + place[1], "mousedown", 1, "sleep", 0.08, "mouseup", 1)

    def turn(angle):
        do("mousemove", at[0] + ANGLE[0], at[1] + ANGLE[1], "click", "--repeat", 3, "--delay", 60, 1)
        do("type", angle)
        do("key", "Return")

    def crank(begin, end, seconds):
        """Drags the dial's handle round, slowly at first and at the end."""
        steps = round(seconds * 60)
        began = time.monotonic()
        for i in range(steps + 1):
            angle = math.radians(begin + (end - begin) * (1 - math.cos(math.pi * i / steps)) / 2)
            x, y = DIAL[0] + 66 * math.sin(angle), DIAL[1] - 66 * math.cos(angle)
            hold = ["mousedown", "1"] if i == 0 else []
            subprocess.run(["xdotool", "mousemove", str(at[0] + round(x)), str(at[1] + round(y)), *hold], check=True)
            time.sleep(max(0, began + i / 60 - time.monotonic()))
        do("mouseup", 1)

    def film():
        """Cranks to the end, swaps black and white, and goes back to how it starts."""
        folder = TARGET / "film"
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir()
        place = f"{os.environ['DISPLAY']}+{at[0]},{at[1]}"
        grab = ["ffmpeg", "-loglevel", "error", "-f", "x11grab", "-framerate", "30", "-video_size", "400x240"]
        camera = subprocess.Popen([*grab, "-draw_mouse", "0", "-i", place, folder / "%04d.png"], stdin=subprocess.PIPE)
        time.sleep(1.5)
        crank(0, 500, 3.2)
        time.sleep(0.5)
        for button in (DOWN, DOWN):
            press(button)
        time.sleep(0.3)
        press(A)
        time.sleep(1)
        press(A)
        time.sleep(0.6)
        crank(500 % 360, 500 % 360 - 500, 2.6)
        time.sleep(0.4)
        for button in (UP, UP):
            press(button)
        time.sleep(0.6)
        camera.communicate(b"q")
        print(f"{len(list(folder.iterdir()))} pictures in {folder}")

    if "--film" in sys.argv:
        press(DOCKED)
        turn(0)
        return film()

    good = True

    def same(name):
        nonlocal good
        rows, end = picture(name), time.monotonic() + 10
        while (off := wrong(grab(), at, rows)) and time.monotonic() < end:
            time.sleep(0.3)
        keep(name)
        print(f"{name}: " + (f"{off} points differ" if off else "as `cargo test` drew it"), flush=True)
        good &= not off

    press(DOCKED)
    turn(120)
    same("2-cranked")
    for angle in (240, 0, 120, 240, 0):
        turn(angle)
    same("3-end")
    for button in (UP, LEFT, LEFT):
        press(button)
    same("4-music")
    for button in [UP] * 12 + [DOWN] * 3 + [A]:
        press(button)
    same("5-hard")
    if not good:
        sys.exit("the simulator's screen isn't what `cargo test` drew")


# Settings of its own, away from those of whoever runs this, and no sound.
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as home:
    settings = pathlib.Path(home) / "Playdate Simulator"
    settings.mkdir()
    (settings / "Playdate Simulator.ini").write_text(SETTINGS)
    env = {**os.environ, "HOME": home, "XDG_CONFIG_HOME": home, "SDL_AUDIODRIVER": "dummy"}
    windows = subprocess.Popen(["openbox"])
    simulator = subprocess.Popen([SDK / "bin" / "PlaydateSimulator", TARGET / "LanternBay.pdx"], env=env)
    try:
        play(simulator)
    finally:
        for program in (simulator, windows):
            program.kill()
            program.wait()
