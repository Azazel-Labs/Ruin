"""The emulator, or a device of OpenHarmony's, through hdc: what a person does to it, and what it shows."""

import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image

APP = "dev.ruin.market"
KEPT = f"/data/app/el2/100/base/{APP}/haps/entry/files/market.txt"
OUT = Path(__file__).resolve().parent.parent / "target" / "check"
SDK = os.environ.get("OHOS_NDK_HOME")
HDC = shutil.which("hdc", path=str(Path(SDK, "toolchains"))) if SDK else shutil.which("hdc")
# Which device, when there may be several.
WHERE = ["-t", os.environ["HDC"]] if os.environ.get("HDC") else []

# The emulator's keyboard, by place on its 720 by 1440 pixels: its keys aren't in what `words` finds.
KEYS = {"back": (661, 1272), "done": (661, 1365)}
for left, y, row in (38, 1083, "qwertyuiop"), (75, 1178, "asdfghjkl"), (146, 1272, "zxcvbnm"):
    KEYS |= {letter: (round(left + 71.3 * i), y) for i, letter in enumerate(row)}


def hdc(*args):
    if not HDC:
        sys.exit("set OHOS_NDK_HOME to OpenHarmony's SDK: `cargo xtask sdks env` says where it is")
    # It says what went wrong in words, and exits as if nothing had.
    done = subprocess.run([HDC, *WHERE, *map(str, args)], cwd=OUT, capture_output=True, timeout=120, check=False)
    return (done.stdout + done.stderr).decode(errors="replace").replace("\r", "").strip()


def shell(line):
    return hdc("shell", line)


def wait(what, ready, seconds=60):
    end = time.monotonic() + seconds
    while not (got := ready()):
        if time.monotonic() > end:
            shot("failed")
            (OUT / "hilog.txt").write_text(shell("hilog -x"), encoding="utf-8")
            sys.exit(f"{what}: not after {seconds} s")
        time.sleep(0.5)
    print(f"ok: {what}")
    return got


def shot(name="now"):
    """What's on the screen, which is also kept as a file."""
    there = "/data/local/tmp/shot.png"
    # It won't write over one.
    shell(f"rm -f {there}; snapshot_display -f {there} -t png")
    file = OUT / f"{name}.png"
    file.unlink(missing_ok=True)
    hdc("file", "recv", there, file.name)
    return Image.open(file).convert("RGB") if file.is_file() else Image.new("RGB", (1, 1))


def share(picture, color):
    """How much of the picture has just this color, from 0 to 1."""
    return sum(n for n, c in picture.getcolors(1 << 24) if c == color) / (picture.width * picture.height)


def tap(x, y):
    shell(f"uinput -T -c {int(x)} {int(y)}")


def key(letter):
    tap(*KEYS[letter])


def swipe(x, y, to_x, to_y, ms=250):
    shell(f"uinput -T -m {x} {y} {to_x} {to_y} {ms}")


def words():
    """The middle of each text the system's own apps show, but its keyboard. The page isn't there: it's drawn."""
    there = "/data/local/tmp/layout.json"
    shell(f"uitest dumpLayout -p {there}")
    hdc("file", "recv", there, "layout.json")
    found = {}

    def go(node):
        about = node["attributes"]
        edges = [int(n) for n in re.findall(r"-?\d+", about.get("bounds", ""))]
        if about.get("text") and len(edges) == 4:
            found.setdefault(about["text"], ((edges[0] + edges[2]) / 2, (edges[1] + edges[3]) / 2))
        for child in node.get("children", []):
            go(child)

    go(json.loads((OUT / "layout.json").read_text(encoding="utf-8")))
    return found


def word(text, seconds=60):
    """The middle of `text`, once it's shown."""
    return wait(f"{text!r} is there", lambda: words().get(text), seconds)


def kept():
    """The list, as the app keeps it."""
    lines = shell(f"cat {KEPT}").splitlines()
    return [] if any("No such file" in line for line in lines) else lines


def running():
    return shell(f"pidof {APP}").isdigit()


def in_front():
    """Whether the app is the one that's shown."""
    return bool(re.search(rf"bundle name \[{re.escape(APP)}\]\s+state #FOREGROUND", shell("aa dump -l")))


def back():
    shell("uinput -K -d 2 -u 2")


def booted():
    if WHERE:
        # It's a connection of the network's, which hdc has to be told of.
        subprocess.run([HDC, "tconn", WHERE[1]], capture_output=True, timeout=60, check=False)
    return "true" in shell("param get bootevent.boot.completed")


def wake():
    shell("power-shell wakeup; power-shell timeout -o 86400000")
    time.sleep(2)
    # The lock screen goes with a swipe up.
    swipe(360, 1300, 360, 300, 300)
    time.sleep(3)


def turn(on_its_side):
    shell(f"hidumper -s DisplayManagerService -a '-motion,{int(on_its_side)}'")


def dark(wanted):
    """Has the system's settings go dark or light, as a person would."""
    shell("aa start -b com.ohos.settings -a com.ohos.settings.MainAbility")
    if "View mode" not in words():
        tap(*word("Display & brightness"))
        word("View mode")
    tap(*word("Dark" if wanted else "Light"))
    time.sleep(3)


def open_app():
    shell(f"aa start -b {APP} -a EntryAbility")
