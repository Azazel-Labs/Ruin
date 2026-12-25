#!/usr/bin/env python3
"""Opens the sample in the newest iPhone simulator of this Mac and checks that it draws and stays open.

It takes a picture in the phone's light appearance and one in its dark one, into `target/check`. The page follows the
appearance, so the pictures differ when it draws. When the app closed, what it said and its crash report are printed.
"""
import glob
import json
import os
import re
import struct
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "target", "check")
APP = "labs.azazel.ruin.sample"


def simctl(*args, check=True):
    return subprocess.run(["xcrun", "simctl", *args], check=check, capture_output=True, text=True).stdout


def newest_phone():
    """The first iPhone of the newest iOS here, as (system, name, id)."""
    found = json.loads(simctl("list", "devices", "available", "-j"))["devices"]
    phones = [([int(n) for n in re.findall(r"\d+", system)], phone) for system, devices in found.items() if "iOS" in system
              for phone in devices if phone["name"].startswith("iPhone")]
    system, phone = max(phones, key=lambda p: p[0])
    return ".".join(map(str, system)), phone["name"], phone["udid"]


def running():
    """Whether the app has a process."""
    return any(APP in line and line.split()[0].isdigit() for line in simctl("spawn", "booted", "launchctl", "list").splitlines())


def picture(name):
    """What the phone shows: its pixels, 4 bytes each, without the status bar and the bar at the bottom."""
    path = os.path.join(OUT, name)
    simctl("io", "booted", "screenshot", path + ".png")
    simctl("io", "booted", "screenshot", "--type=bmp", path + ".bmp")
    data = open(path + ".bmp", "rb").read()
    os.remove(path + ".bmp")
    start, wide, high, bits = struct.unpack_from("<I", data, 10)[0], *struct.unpack_from("<ii", data, 18), data[28]
    size, high = bits // 8, abs(high)
    row = (wide * size + 3) // 4 * 4
    lines = [data[start + y * row:start + y * row + wide * size] for y in range(high // 10, high * 9 // 10, 4)]
    return [line[x:x + 3] for line in lines for x in range(0, wide * size, size * 4)]


def closed(say):
    """Ends the check, with what's known of the app that closed."""
    print(f"::error::{say}")
    for report in glob.glob(os.path.expanduser("~/Library/Logs/DiagnosticReports/ruin-ios*")):
        text = open(report, encoding="utf-8", errors="replace").read()
        body = json.loads(text.split("\n", 1)[1])
        print(report, json.dumps({k: body.get(k) for k in ("exception", "termination", "asi")}, indent=1))
        thread = body["threads"][body.get("faultingThread", 0)]
        print("\n".join(f"  {f.get('symbol', '?')}" for f in thread["frames"][:40]))
    log = simctl("spawn", "booted", "log", "show", "--last", "3m", "--style", "compact", "--predicate",
                 'process == "ruin-ios"', check=False)
    print("\n".join(log.splitlines()[-40:]))
    sys.exit(1)


def main():
    os.makedirs(OUT, exist_ok=True)
    system, name, phone = newest_phone()
    print(f"{name}, iOS {system}", flush=True)
    subprocess.run(["xcrun", "simctl", "boot", phone], check=True)
    simctl("bootstatus", phone, "-b")
    simctl("ui", "booted", "appearance", "light")
    subprocess.run(["cargo", "xtask", "ios", "--run"], check=True, cwd=os.path.join(HERE, "..", ".."))
    time.sleep(20)
    if not running():
        closed("The iPhone sample closed as it opened")
    light = picture("light")
    simctl("ui", "booted", "appearance", "dark")
    time.sleep(8)
    dark = picture("dark")
    if not running():
        closed("The iPhone sample closed when the phone turned dark")
    changed = sum(a != b for a, b in zip(light, dark)) / len(light)
    colors = len(set(light))
    print(f"{colors} colors in the light picture, and {changed:.0%} of it changed in the dark one")
    if changed < 0.5 or colors < 50:
        closed("The iPhone sample doesn't draw its page, or doesn't follow the phone's appearance")


if __name__ == "__main__":
    main()
