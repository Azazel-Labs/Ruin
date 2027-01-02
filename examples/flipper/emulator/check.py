"""Plays the game in FlipperEmu, on the Flipper's own firmware, with no window: presses the buttons of tests/steps.txt and
compares each screen with the pictures `cargo test` drew, every pixel. It also says how much memory the firmware has left,
and checks that the game gives all of its own back.

    cargo test && (cd board && cargo build --release) && emulator/get.sh && python3 emulator/check.py

`--film` keeps every screen it shows in target/film too, 20 a second, for scripts/webp-anim.py. That needs Pillow.
"""

import os
import pathlib
import re
import subprocess
import sys
import time

HERE = pathlib.Path(__file__).resolve().parent.parent
EMULATOR = pathlib.Path(os.environ.get("FLIPPEREMU", HERE / "target" / "flipperemu"))
APP = HERE / "board" / "target" / "thumbv7em-none-eabihf" / "release" / "five-dice"
OUT = HERE / "target" / "emulator"
FILM = HERE / "target" / "film"
W, H = 128, 64
KEYS = ("up", "down", "left", "right", "ok")
# As in tests/run.rs: what the dice fall by.
CHANCE = "7"


def command(*args):
    return [EMULATOR / "flipperemu", "-d", "five-dice", *map(str, args)]


def flipper(*args, check=True):
    run = subprocess.run(command(*args), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8",
                         timeout=400)
    if check and run.returncode:
        sys.exit(f"flipperemu {' '.join(map(str, args))}:\n{run.stdout}")
    return run.stdout


def screen():
    """The rows of what it shows, True for each black pixel. As text, a character is two pixels, one above the other."""
    file = OUT / "screen.txt"
    flipper("shot", "--text", file)
    lines = [line.ljust(W) for line in file.read_text(encoding="utf-8").split("\n")[: H // 2]]
    return [[c in half for c in line] for line in lines for half in ("▀█", "▄█")]


def picture(name):
    data = (HERE / "target" / "tmp" / f"{name}.pgm").read_bytes()[-W * H :]
    return [[p == 0 for p in data[y * W :][:W]] for y in range(H)]


def expect(name):
    """Waits for the screen to be as the picture is, for as long as a slow computer could take."""
    want, until = picture(name), time.monotonic() + 20
    while True:
        off = sum(a != b for x, y in zip(screen(), want, strict=True) for a, b in zip(x, y, strict=True))
        if off == 0 or time.monotonic() > until:
            break
        time.sleep(0.2)
    flipper("shot", OUT / f"{name}.png")
    if off:
        sys.exit(f"{name}: {off} pixels aren't the picture's, see {OUT}")
    print(f"{name}: every pixel is the picture's")


def free():
    """How many bytes the firmware has left."""
    return int(re.search(r"Free heap size: (\d+)", flipper("cli", "free"))[1])


def leave():
    flipper("press", "back")
    time.sleep(1.5)


def film():
    from PIL import Image, ImageSequence

    FILM.mkdir(parents=True, exist_ok=True)
    for old in FILM.glob("*.png"):
        old.unlink()
    shown = n = 0
    for frame in ImageSequence.Iterator(Image.open(OUT / "film.gif")):
        shown += frame.info.get("duration", 0)
        still = frame.convert("RGB")
        while n * 50 < shown:
            still.save(FILM / f"{n:05}.png")
            n += 1
    print(f"{n} pictures in {FILM}")


def play(filming):
    before = free()
    flipper("app", OUT / "five_dice.fap", CHANCE)
    expect("1-start")
    print(f"{before} bytes free, {free()} with the game running")
    # Its thread's line has the least of its stack that was ever left.
    print(*(line for line in flipper("cli", "top 0").splitlines() if "Name" in line or "ice" in line), sep="\n")
    recorder = None
    if filming:
        recorder = subprocess.Popen(command("record", OUT / "film.gif", "--seconds", "28", "--scale", "1"))
        time.sleep(1.5)
    for step in (HERE / "tests" / "steps.txt").read_text().split("\n"):
        if step in KEYS:
            flipper("press", step)
            # For people who watch, and for the dice to come to rest.
            time.sleep(1.4 if filming else 0.9)
        elif step and step[0] != "#" and step != "1-start":
            expect(step)
    if recorder:
        recorder.wait(60)
        film()
    leave()
    # Twice more, as what the game kept each time would add up. The firmware's own menus come and go meanwhile, so `free`
    # doesn't tell: what it writes in its log as an app ends does.
    for _ in range(2):
        flipper("app", OUT / "five_dice.fap", CHANCE)
        expect("1-start")
        leave()
    left = [int(n) for n in re.findall(r"Application stopped\. Free heap: (\d+)", flipper("log", "-n", "400"))]
    print("bytes free as it ended, each time:", *left)
    if len(left) != 3 or left[1] - left[2] > 64:
        sys.exit("the game kept some of its memory")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "five_dice.fap").write_bytes(APP.read_bytes())
    [firmware] = EMULATOR.glob("firmware/official-*/flipper-z-f7-update-*.tgz")
    flipper("run", "--detach", "--headless", "--audio", "none", "-f", firmware)
    try:
        flipper("wait", "--timeout", "180")
        play("--film" in sys.argv[1:])
    finally:
        log = flipper("log", "-n", "200", check=False)
        (OUT / "log.txt").write_text(log, encoding="utf-8")
        if "[CRASH]" in log:
            print(log[log.index("[CRASH]") :])
        flipper("stop", check=False)


if __name__ == "__main__":
    main()
