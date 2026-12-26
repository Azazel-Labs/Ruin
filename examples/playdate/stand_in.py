"""Loads the simulator's library into a stand-in for the Playdate, with a few of its functions at their places in Panic's
C API, turns the crank and presses buttons, and checks the screen against the pictures `cargo test` drew. Needs no SDK:

    cargo test && RUSTC_BOOTSTRAP=1 cargo build --release -p lantern_bay && python3 stand_in.py

With `--inspect`, and the library built with `--features inspect`, it also asks for the screen as ruin-small-inspect does
over the USB cable.
"""

import base64

import ctypes as c
import os
import pathlib
import sys

TARGET = pathlib.Path(__file__).parent / "target"

CALLS = {}
keep = []


def missing(i):
    print(f"the game called function {i} of a table, which isn't in the stand-in", file=sys.stderr, flush=True)
    # An exception wouldn't leave a function called from C.
    os._exit(1)


def table(size, functions):
    """A table of functions, where the ones that aren't given say so and stop."""
    slots = (c.c_void_p * size)()
    for i in range(size):
        kind, f = functions.get(i, (c.CFUNCTYPE(None), lambda i=i: missing(i)))
        f = kind(f)
        keep.append(f)
        slots[i] = c.cast(f, c.c_void_p)
    keep.append(slots)
    return slots


screen = (c.c_uint8 * (52 * 240))()
state = dict(pushed=0, crank=0.0, marked=None, inverted=0, rate=0.0)
P = c.POINTER(c.c_uint32)


def buttons(held, pushed, released):
    held[0] = pushed[0] = state["pushed"]
    released[0] = 0


def put(**kw):
    state.update(kw)


MESSAGE = c.CFUNCTYPE(None, c.c_char_p)
console = []
UPDATE = c.CFUNCTYPE(c.c_int, c.c_void_p)
system = table(54, {
    8: (c.CFUNCTYPE(None, c.c_void_p, c.c_void_p), lambda f, data: put(update=UPDATE(f), data=data)),
    9: (c.CFUNCTYPE(None, P, P, P), buttons),
    12: (c.CFUNCTYPE(c.c_float), lambda: state["crank"]),
    31: (c.CFUNCTYPE(c.c_float), lambda: 0.00123),
    32: (c.CFUNCTYPE(None), lambda: None),
    # logToConsole, and setSerialMessageCallback, which crankstart always calls.
    2: (c.CFUNCTYPE(None, c.c_char_p), lambda text: console.append(text.decode())),
    41: (c.CFUNCTYPE(None, c.c_void_p), lambda f: put(message=MESSAGE(f))),
})
graphics = table(71, {
    41: (c.CFUNCTYPE(c.c_void_p), lambda: c.addressof(screen)),
    45: (c.CFUNCTYPE(None, c.c_int, c.c_int), lambda a, b: put(marked=(a, b))),
})
display = table(10, {
    2: (c.CFUNCTYPE(None, c.c_float), lambda rate: put(rate=rate)),
    3: (c.CFUNCTYPE(None, c.c_int), lambda on: put(inverted=on)),
})

# Sound's tables are looked up at the start: its effects' (7) have tables of their own.
effects = (c.c_void_p * 16)(*[c.addressof(table(24, {}))] * 16)
sound = (c.c_void_p * 32)(*[c.addressof(table(40, {}))] * 32)
api = (c.c_void_p * 16)(*[c.addressof(table(80, {}))] * 16)
api[0], api[2], api[4], api[5] = (c.addressof(t) for t in (system, graphics, display, sound))

name = {"win32": "lantern_bay.dll", "darwin": "liblantern_bay.dylib"}.get(sys.platform, "liblantern_bay.so")
game = c.CDLL(str(TARGET / "release" / name))
game.eventHandler.argtypes = [c.c_void_p, c.c_int, c.c_uint32]
assert game.eventHandler(api, 0, 0) == 0
assert state["rate"] == 50.0


def frame(pushed=0, crank=0.0):
    put(pushed=pushed, crank=crank, marked=None)
    state["update"](state["data"])
    return state["marked"]


def same(name):
    want = (TARGET / "tmp" / f"{name}.pbm").read_bytes().split(b"\n", 1)[1]
    got = bytes(b ^ 0xFF for y in range(240) for b in screen[y * 52 : y * 52 + 50])
    assert got == want, f"the screen isn't {name}"
    print(f"{name}: as `cargo test` drew it")


assert frame() == (0, 239)
same("1-start")
assert frame() is None, "nothing changed, so nothing is drawn"
for _ in range(20):
    frame(crank=6.0)
same("2-cranked")
for _ in range(60):
    frame(crank=9.0)
same("3-end")
for button in (4, 1, 1):
    frame(pushed=button)
    for _ in range(30):
        frame()
same("4-music")
# Down to "White on black", and A.
for button in (8, 8, 8, 32):
    frame(pushed=button)
assert state["inverted"] == 1
print("White on black swaps the screen's colors")

if "--inspect" in sys.argv:
    for _ in range(3):
        frame()
    assert not console, "it says nothing until it's asked"
    state["message"](b"screen")
    for _ in range(40):
        frame()
    pieces = [line[1:] for line in console if line.startswith("~")]
    pieces = [base64.b64decode(p + "=" * (-len(p) % 4)) for p in pieces]
    count = int.from_bytes(pieces[0][3:5], "little")
    assert [int.from_bytes(p[1:3], "little") for p in pieces] == list(range(count))
    # Less each piece's number, place and count, and its checksum. The screen comes last.
    said = b"".join(p[5:-2] for p in pieces)
    assert said[-len(screen) :] == bytes(screen), "that isn't the screen"
    print(f"it says what's on the screen in {count} lines")
