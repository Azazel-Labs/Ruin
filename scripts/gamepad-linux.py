#!/usr/bin/env python3
"""Checks that Ruin's window reads gamepads on Linux, with ones that aren't there: the kernel makes them (uinput).

    cargo build -p ruin --features window --example window_gamepads
    sudo modprobe uinput
    sudo -E xvfb-run -a python3 scripts/gamepad-linux.py target/debug/examples/window_gamepads

It looks at the window, which has drawn its page once and waits. Then it plugs one in, presses and lets go of a button,
pushes a stick, plugs in a second for player 2, unplugs the first, and checks what the window said of each. Last it leaves
the window alone and checks that it sleeps. It takes python3-evdev, xdotool and ImageMagick, and root for /dev/uinput.
"""

import os
import queue
import subprocess
import sys
import threading
import time

from evdev import AbsInfo, UInput, ecodes as e

STICK = AbsInfo(value=0, min=-32768, max=32767, fuzz=16, flat=128, resolution=0)
TRIGGER = AbsInfo(value=0, min=0, max=255, fuzz=0, flat=0, resolution=0)
HAT = AbsInfo(value=0, min=-1, max=1, fuzz=0, flat=0, resolution=0)
BUTTONS = [e.BTN_SOUTH, e.BTN_EAST, e.BTN_NORTH, e.BTN_WEST, e.BTN_TL, e.BTN_TR, e.BTN_SELECT, e.BTN_START,
           e.BTN_MODE, e.BTN_THUMBL, e.BTN_THUMBR]
AXES = [(e.ABS_X, STICK), (e.ABS_Y, STICK), (e.ABS_RX, STICK), (e.ABS_RY, STICK), (e.ABS_Z, TRIGGER),
        (e.ABS_RZ, TRIGGER), (e.ABS_HAT0X, HAT), (e.ABS_HAT0Y, HAT)]


def pad(name, vendor, product):
    return UInput({e.EV_KEY: BUTTONS, e.EV_ABS: AXES}, name=name, vendor=vendor, product=product, version=0x110)


def cpu(stat):
    """The name and the seconds of CPU time in a process's or a thread's `stat` file."""
    with open(stat) as f:
        name, fields = f.read().rsplit(")", 1)
    fields = fields.split()
    return name.split("(", 1)[1], (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def threads(pid):
    """What each of `pid`'s threads has used: its name and seconds."""
    used = {}
    for thread in os.listdir(f"/proc/{pid}/task"):
        try:
            used[thread] = cpu(f"/proc/{pid}/task/{thread}/stat")
        except (FileNotFoundError, ProcessLookupError):
            pass
    return used


def rest(pid, seconds):
    """Watches `pid` for so long: the seconds of CPU time it used, and which threads used it when, a line for each second.

    The nightly builds every feature, so Tracy is in it, whose threads look at the whole computer all the time: what they
    use is shown, and not counted."""
    before, first, lines = cpu(f"/proc/{pid}/stat")[1], threads(pid), []
    last = first
    for second in range(seconds):
        time.sleep(1)
        now = threads(pid)
        did = [(used - last.get(thread, (name, 0))[1], name) for thread, (name, used) in now.items()]
        did = [f"{name} {used * 1000:.0f} ms" for used, name in sorted(did, reverse=True) if used > 0]
        lines.append(f"  second {second + 1}: {', '.join(did) or 'nothing'}")
        last = now
    tracy = sum(used - first.get(t, (name, 0))[1] for t, (name, used) in last.items() if name.startswith("Tracy"))
    return cpu(f"/proc/{pid}/stat")[1] - before - tracy, lines


class Window:
    def __init__(self, program):
        env = dict(os.environ, RUST_BACKTRACE="1")
        self.process = subprocess.Popen(["stdbuf", "-oL", program], stdout=subprocess.PIPE, text=True, env=env)
        self.lines = queue.Queue()
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        for line in self.process.stdout:
            print("  window:", line.rstrip(), flush=True)
            self.lines.put(line.strip())

    def expect(self, want, seconds=20):
        end = time.monotonic() + seconds
        while (left := end - time.monotonic()) > 0:
            try:
                if self.lines.get(timeout=left) == want:
                    print("ok:", want, flush=True)
                    return
            except queue.Empty:
                break
        sys.exit(f"FAILED: the window never said \"{want}\"")


def main():
    window = Window(sys.argv[1])
    # Nothing gives a window the keyboard where there's no window manager, and gamepads play the active one.
    for _ in range(120):
        found = subprocess.run(["xdotool", "search", "--name", "^Gamepads$"], capture_output=True, text=True)
        if found.stdout.strip():
            break
        time.sleep(0.5)
    else:
        sys.exit("FAILED: no window opened")
    # Nothing has asked it for a second frame: the first has to be on the screen.
    time.sleep(5)
    look = ["import", "-window", "root", "-format", "%k", "info:"]
    colors = int(subprocess.run(look, capture_output=True, text=True, check=True).stdout)
    print(f"the screen shows {colors} colors", flush=True)
    if colors < 50:
        sys.exit("FAILED: the window is blank")
    subprocess.run(["xdotool", "windowfocus", found.stdout.split()[0]], check=True)
    window.expect("focused true")

    first = pad("Microsoft X-Box 360 pad", 0x045E, 0x028E)
    window.expect("player 1 has xbox")
    window.expect("player 1 plays with xbox")
    time.sleep(1)
    first.write(e.EV_KEY, e.BTN_SOUTH, 1)
    first.syn()
    window.expect("player 1 pressed South")
    first.write(e.EV_KEY, e.BTN_SOUTH, 0)
    first.syn()
    window.expect("player 1 let go of South")
    first.write(e.EV_ABS, e.ABS_Y, 32767)
    first.syn()
    window.expect("player 1 LeftY 1.00")
    first.write(e.EV_ABS, e.ABS_Y, 0)
    first.syn()
    window.expect("player 1 LeftY 0.00")
    first.write(e.EV_ABS, e.ABS_HAT0Y, 1)
    first.syn()
    window.expect("player 1 pressed Down")
    first.write(e.EV_ABS, e.ABS_HAT0Y, 0)
    first.syn()
    window.expect("player 1 let go of Down")

    second = pad("Sony Interactive Entertainment DualSense Wireless Controller", 0x054C, 0x0CE6)
    window.expect("player 2 has playstation")
    time.sleep(1)
    second.write(e.EV_KEY, e.BTN_SOUTH, 1)
    second.syn()
    window.expect("player 2 pressed South")
    second.write(e.EV_KEY, e.BTN_SOUTH, 0)
    second.syn()
    window.expect("player 2 let go of South")

    subprocess.run(["xdotool", "key", "a"], check=True)
    first.close()
    window.expect("player 1 has no gamepad")
    window.expect("player 1 plays with the keyboard")
    first = pad("Microsoft X-Box 360 pad", 0x045E, 0x028E)
    window.expect("player 1 has xbox")

    # At rest with two plugged in, neither the page nor the thread that reads them does anything.
    time.sleep(3)
    used, lines = rest(window.process.pid, 10)
    print(f"at rest: {used * 1000:.0f} ms of CPU time in 10 s", *lines, sep="\n", flush=True)
    if used > 0.2:
        sys.exit("FAILED: the window works while nothing happens")
    window.process.terminate()
    first.close()
    second.close()
    print("PASSED")


main()
