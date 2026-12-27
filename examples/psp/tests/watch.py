"""Plays out/EBOOT.PBP in the emulator PPSSPP and compares what it shows with Ruin's own pictures, for ../play.sh:

    xvfb-run -s "-screen 0 480x272x24" python tests/watch.py tests/steps.txt out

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

SIZE = 480, 272
# How far a color may be from Ruin's own, of 255, on average, and how many of the pixels may be further than NEAR. The
# console shows Ruin's pixels as they are, so this only leaves out what still moves: a picture that grows, coins that count.
MEAN, NEAR, FAR = 0.02, 24, 0.0001
# The emulator's keys for the console's buttons.
KEYS = {"cross": "z", "up": "Up", "down": "Down", "l": "q", "r": "w"}

# Model 0 is the first PSP, which has half the memory of the later ones.
SETTINGS = """[General]
FirstRun = False
CheckForNewVersion = False
[Graphics]
GraphicsBackend = 3 (VULKAN)
InternalResolution = 1
FullScreen = False
WindowX = 0
WindowY = 0
WindowWidth = 480
WindowHeight = 272
[DisplayLayout.Landscape]
BufferFiltering = 2
[Sound]
Enable = False
[SystemParam]
PSPModel = 0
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
    """Presses what a step says, for as long as it says."""
    what, held = words[1], float(words[-1])
    xdotool("keydown", KEYS[what])
    time.sleep(held)
    xdotool("keyup", KEYS[what])


def start(out):
    # In a folder of its own, so that it leaves alone what somebody has set in theirs.
    home = out / "ppsspp"
    shutil.rmtree(home, ignore_errors=True)
    config = home / "config" / "ppsspp" / "PSP" / "SYSTEM" / "ppsspp.ini"
    config.parent.mkdir(parents=True)
    config.write_text(SETTINGS)
    # The emulator brings graphics drivers of its own, none of which draws on the CPU for a computer without a graphics
    # card. The SHARUN settings let it use the system's.
    env = os.environ | {"HOME": str(home), "XDG_CONFIG_HOME": str(home / "config"), "XDG_DATA_HOME": str(home / "data"),
                        "XDG_CACHE_HOME": str(home / "cache"), "APPIMAGE_EXTRACT_AND_RUN": "1", "SDL_AUDIODRIVER": "dummy",
                        "SDL_AUDIO_DRIVER": "dummy", "SHARUN_ALLOW_SYS_VKICD": "1",
                        "SHARUN_FALLBACK_LIBRARY_PATH": f"/usr/lib/{platform.machine()}-linux-gnu"}
    with open(out / "ppsspp.txt", "w") as log:
        return subprocess.Popen([os.environ.get("PPSSPP", "PPSSPPSDL"), out / "EBOOT.PBP"], env=env, stdout=log, stderr=log)


def give_keys():
    """Gives the emulator's window the keys, as no window manager is here to do it: it's the one under the mouse."""
    found = subprocess.run(["xdotool", "mousemove", "240", "271", "getmouselocation", "--shell"], check=True,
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
    """Saves the screen 30 times a second from a second before the first step to two after the last, for webp-anim.py."""
    to.mkdir(parents=True, exist_ok=True)
    begin = float(steps[0][0]) - 1
    length = float(steps[-1][0]) + 2 - begin
    camera = subprocess.Popen([*x11grab("-framerate", "30"), "-t", str(length), "-compression_level", "1", to / "%04d.png"])
    # The camera's first picture is its start.
    while not (to / "0001.png").exists():
        time.sleep(0.005)
    first = time.monotonic()
    for words in steps:
        time.sleep(max(0, first + float(words[0]) - begin - time.monotonic()))
        do(words)
    camera.wait()


if __name__ == "__main__":
    main(*sys.argv[1:])
