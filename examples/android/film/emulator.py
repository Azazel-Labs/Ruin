"""The Android emulator that's connected, as film.py and the watch's examples/wear/emulator/film.py use it."""

import os
import pathlib
import re
import socket
import subprocess
import sys
import time

ADB = os.environ.get("ADB", "adb")


def adb(*args):
    done = subprocess.run([ADB, *map(str, args)], capture_output=True, timeout=180)
    if done.returncode:
        sys.exit(f"adb {args}: {done.stderr.decode(errors='replace')}")
    return done.stdout


class Emulator:
    """The emulator's own console, which touches its screen as a finger does."""

    def __init__(self):
        serial = adb("get-serialno").decode().strip()
        self.file = socket.create_connection(("localhost", int(serial.split("-")[1]))).makefile("rw", newline="\r\n")
        self.answer()
        self.say("auth " + (pathlib.Path.home() / ".emulator_console_auth_token").read_text().strip())

    def answer(self):
        while not re.match("OK|KO", line := self.file.readline()):
            assert line, "the emulator hung up"
        assert line.startswith("OK"), line

    def say(self, line):
        self.file.write(line + "\n")
        self.file.flush()
        self.answer()

    def touch(self, x, y, down=1):
        self.say(f"event mouse {round(x)} {round(y)} 0 {down}")

    def tap(self, at):
        self.touch(*at)
        time.sleep(0.12)
        self.touch(*at, 0)

    def drag(self, y, *stops):
        """Goes from one place to the next, slowly at first and at the end of each."""
        self.touch(stops[0], y)
        time.sleep(0.15)
        for a, b in zip(stops, stops[1:]):
            steps = 24
            for i in range(1, steps + 1):
                t = i / steps
                self.touch(a + (b - a) * t * t * (3 - 2 * t), y)
                time.sleep(1 / 40)
        time.sleep(0.15)
        self.touch(stops[-1], y, 0)
