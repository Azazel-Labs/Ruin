"""Plays out/voyages.vpk in the emulator Vita3K and compares what it shows with Ruin's own pictures, for ../play.sh:

    xvfb-run -s "-screen 0 960x544x24" python tests/watch.py tests/steps.txt out

`out` has the pictures (should/0.png, before the first step, and one after each); what the emulator showed goes beside
them in shown/. With FILM=FOLDER it does the steps when the file says instead, and saves its screen 30 times a second."""

import os
import pathlib
import platform
import shutil
import subprocess
import sys
import time

from PIL import Image, ImageChops, ImageStat

SIZE = 960, 544
# How far a color may be from Ruin's own, of 255, on average, and how many of the pixels may be further than NEAR: the
# chip scales the postcards beside the picked one with a filter of its own.
MEAN, NEAR, FAR = 1.0, 24, 0.01
# How many places a swipe goes through, and how long it rests at the last.
MOVES, REST = 20, 0.2
# The emulator's keys for the console's buttons.
KEYS = {"cross": "x", "left": "Left", "right": "Right", "start": "Return"}

SETTINGS = """---
initial-setup: true
show-welcome: false
warn-missing-firmware: false
check-for-updates: false
discord-rich-presence: false
user-auto-connect: true
show-compile-shaders: false
pref-path: {files}
...
"""


def read(steps):
    """The steps of a file, each as its words."""
    with open(steps, encoding="utf-8") as lines:
        return [words for line in lines if (words := line.split("#")[0].split())]


def x11grab(*more):
    return ["ffmpeg", "-v", "error", "-y", "-f", "x11grab", "-draw_mouse", "0", "-video_size", f"{SIZE[0]}x{SIZE[1]}",
            *more, "-i", os.environ["DISPLAY"]]


def screen():
    raw = subprocess.run([*x11grab(), "-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
                         check=True, stdout=subprocess.PIPE).stdout
    return Image.frombytes("RGB", SIZE, raw)


def apart(seen, should):
    """How far the colors are apart on average, and how much of the picture is further than NEAR."""
    difference = ImageChops.difference(seen, should)
    far = difference.convert("L").point(lambda v: 255 if v > NEAR else 0)
    return max(ImageStat.Stat(difference).mean), ImageStat.Stat(far).mean[0] / 255


def xdotool(*words):
    subprocess.run(["xdotool", *map(str, words)], check=True, stdout=subprocess.DEVNULL)


def do(words):
    """Presses or taps what a step says, for as long as it says."""
    what, held = words[1], float(words[-1])
    if what == "swipe":
        x, y, to_x, to_y = map(float, words[2:6])
        xdotool("mousemove", round(x), round(y))
        xdotool("mousedown", 1)
        for i in range(1, MOVES + 1):
            time.sleep(held / MOVES)
            xdotool("mousemove", round(x + (to_x - x) * i / MOVES), round(y + (to_y - y) * i / MOVES))
        # A finger that rests before it lifts throws nothing.
        time.sleep(REST)
        xdotool("mouseup", 1)
        return
    if what == "tap":
        xdotool("mousemove", words[2], words[3])
        down, up = ("mousedown", 1), ("mouseup", 1)
    else:
        down, up = ("keydown", KEYS[what]), ("keyup", KEYS[what])
    xdotool(*down)
    time.sleep(held)
    xdotool(*up)


def start(out):
    # In a folder of its own, so that it leaves alone what somebody has set in theirs.
    home = out / "vita3k"
    shutil.rmtree(home, ignore_errors=True)
    config = home / "config" / "config.yml"
    config.parent.mkdir(parents=True)
    (home / "files").mkdir()
    config.write_text(SETTINGS.format(files=home / "files"))
    # The emulator brings graphics drivers of its own, none of which draws on the CPU for a computer without a graphics
    # card. The SHARUN settings let it use the system's.
    env = os.environ | {"HOME": str(home), "XDG_CONFIG_HOME": str(home / "config"), "XDG_DATA_HOME": str(home / "data"),
                        "XDG_CACHE_HOME": str(home / "cache"), "APPIMAGE_EXTRACT_AND_RUN": "1", "SDL_AUDIODRIVER": "dummy",
                        "SHARUN_ALLOW_SYS_VKICD": "1",
                        "SHARUN_FALLBACK_LIBRARY_PATH": f"/usr/lib/{platform.machine()}-linux-gnu"}
    command = [os.environ.get("VITA3K", "Vita3K"), "--frontend", "sdl", "--backend-renderer", "Vulkan", "--load-config",
               "--config-location", config, out / "voyages.vpk"]
    with open(out / "vita3k.txt", "w") as log:
        return subprocess.Popen(command, env=env, stdout=log, stderr=log)


def give_keys():
    """Gives the emulator's window the keys, as no window manager is here to do it: it's the one under the mouse."""
    found = subprocess.run(["xdotool", "mousemove", "480", "530", "getmouselocation", "--shell"], check=True,
                           capture_output=True, text=True)
    window = dict(line.split("=") for line in found.stdout.split())["WINDOW"]
    xdotool("windowfocus", window)


def wait_for(emulator, should, seconds):
    """Waits until the screen shows `should`, and returns what it shows then and how far apart they are."""
    end = time.monotonic() + seconds
    while True:
        if emulator.poll() is not None:
            sys.exit(f"The emulator ended by itself, with {emulator.returncode}")
        seen = screen()
        mean, far = apart(seen, should)
        if (mean <= MEAN and far <= FAR) or time.monotonic() > end:
            return seen, mean, far
        time.sleep(0.2)


def main(steps, out):
    out = pathlib.Path(out).resolve()
    steps = read(steps)
    shown = out / "shown"
    shown.mkdir(exist_ok=True)
    emulator = start(out)
    wrong = 0
    try:
        for i, words in enumerate([None, *steps]):
            if words and not os.environ.get("FILM"):
                do(words)
            # The first is when the emulator has started and the program has drawn its screen.
            should = Image.open(out / "should" / f"{i}.png").convert("RGB")
            seen, mean, far = wait_for(emulator, should, 10 if words else 180)
            seen.save(shown / f"{i}.png")
            good = mean <= MEAN and far <= FAR
            wrong += not good
            print(f"{'✓' if good else '✗'} step {i}: colors {mean:.2f} of 255 apart on average, {far:.2%} of the pixels "
                  f"by more than {NEAR}", flush=True)
            if words is None and good:
                give_keys()
            if words is None and (not good or os.environ.get("FILM")):
                break
        if os.environ.get("FILM") and not wrong:
            film(steps, pathlib.Path(os.environ["FILM"]))
    finally:
        emulator.terminate()
        try:
            emulator.wait(20)
        except subprocess.TimeoutExpired:
            emulator.kill()
    if wrong:
        sys.exit(f"{wrong} pictures aren't what Ruin draws: see {shown} and {out / 'should'}")


def film(steps, to):
    """Saves the screen 30 times a second from a second before the first step to two after the last, and where a finger
    is, for webp-anim.py."""
    to.mkdir(parents=True, exist_ok=True)
    begin = float(steps[0][0]) - 1
    length = float(steps[-1][0]) + 2 - begin
    camera = subprocess.Popen([*x11grab("-framerate", "30"), "-t", str(length), "-compression_level", "1", to / "%04d.png"])
    # The camera's first picture is its start.
    while not (to / "0001.png").exists():
        time.sleep(0.005)
    first, fingers = time.monotonic(), []
    for words in steps:
        at = float(words[0]) - begin
        time.sleep(max(0, first + at - time.monotonic()))
        if words[1] == "tap":
            # Longer than it's down, to be seen.
            fingers += [f"{i} {words[2]} {words[3]}\n" for i in range(round(at * 30), round(at * 30) + 10)]
        if words[1] == "swipe":
            x, y, to_x, to_y, held = map(float, words[2:7])
            count = round((held + REST) * 30)
            for i in range(count):
                part = min(1, i / 30 / held)
                fingers.append(f"{round(at * 30) + i} {x + (to_x - x) * part:.0f} {y + (to_y - y) * part:.0f}\n")
        do(words)
    camera.wait()
    (to / "fingers.txt").write_text("".join(fingers))


if __name__ == "__main__":
    main(*sys.argv[1:])
