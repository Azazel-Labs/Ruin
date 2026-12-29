#!/usr/bin/env python3
"""Uses the shopping list in Oniro's emulator of OpenHarmony, which is running, as a person would: a tap, the system's
keyboard, dark mode, the phone on its side, and closing it. The list it keeps says what each did, and pictures of each
step go to target/check. It needs Pillow, and hdc from the SDK.

    cargo xtask harmony --abi x86_64
    python3 examples/harmony/emulator/check.py

It starts with the app's own list: it takes off an app that's there, with what it kept.
"""

import os
import sys
import time
from pathlib import Path

from device import (APP, OUT, back, booted, dark, hdc, in_front, kept, key, open_app, running, share, shell, shot, swipe, tap, turn,
                    wait, wake)

TARGET = Path(os.environ.get("CARGO_TARGET_DIR") or OUT.parent)
HAP = TARGET / "hap" / "x86_64" / "app.hap"
# The page's ground (market.html), and what's blue only while the field is typed into.
LIGHT, DARK, BLUE, WHITE = (0xF1, 0xF3, 0xF5), (0, 0, 0), (0x0A, 0x59, 0xF7), (255, 255, 255)
# The third thing on the list, and the field, on the emulator's 720 by 1440 pixels.
EGGS, FIELD = (360, 272), (330, 1378)


def drawn(ground, side=False):
    picture = shot()
    return (picture.width > picture.height) == side and share(picture, ground) > 0.2 and picture


OUT.mkdir(parents=True, exist_ok=True)
wait("the phone has started", booted, 600)
wake()
turn(False)
dark(False)
shell(f"aa force-stop {APP}; bm uninstall -n {APP}")
said = hdc("install", HAP)
if "successfully" not in said:
    sys.exit(f"it isn't installed: {said}")
open_app()
wait("it draws its page", lambda: drawn(LIGHT), 120)
time.sleep(2)
shot("open")

tap(*EGGS)
wait("a tap puts the eggs in the basket", lambda: "x Eggs, a dozen" in kept())
shot("tap")

tap(*FIELD)
# The keyboard takes the bottom of the screen, so the field, outlined in blue, is over it.
wait("the field stays over the keyboard", lambda: share(shot("keyboard").crop((0, 960, 720, 1040)), BLUE) > 0.01)
time.sleep(2)
for letter in "kiwis":
    key(letter)
    time.sleep(0.7)
shot("typed")
key("back")
time.sleep(0.7)
key("done")
wait("what's typed, less a letter, is on the list", lambda: (k := kept()) and k[0].lower() == "- kiwi")
shot("added")
before = kept()

turn(True)
wait("it turns with the phone", lambda: drawn(LIGHT, side=True))
time.sleep(3)
shot("side")
turn(False)
wait("and back", lambda: drawn(LIGHT))
# With the keyboard up, the field's bar isn't at the bottom of the screen.
back()
wait("Back puts the keyboard away", lambda: share(shot("away").crop((0, 1345, 720, 1410)), WHITE) > 0.3)
assert running(), "Back closed it"
back()
wait("and again leaves the app", lambda: not in_front())
open_app()
wait("it comes back", lambda: drawn(LIGHT))

dark(True)
open_app()
wait("it goes dark with the phone", lambda: drawn(DARK))
shot("dark")
swipe(360, 1100, 360, 500)

shell(f"aa force-stop {APP}")
open_app()
wait("it opens again", lambda: drawn(DARK), 120)
assert kept() == before, f"the list was {before}, and is {kept()}"
shot("again")
dark(False)
print("The shopping list works in the emulator")
