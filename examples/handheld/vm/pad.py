"""Runs in the machine: a gamepad the kernel makes (uinput), which presses what it's told to on its input, a line for
each: `A 1` for down, `A 0` for up. `handheld` gives it the name and the buttons of the ones in Anbernic's handhelds, and
`xbox` those of an Xbox controller. Python alone, as the machine needn't install anything then."""
import fcntl
import struct
import sys
import time

KEY, ABS = 1, 3
SET_EVENT, SET_KEY, SET_ABS, CREATE = 0x40045564, 0x40045565, 0x40045567, 0x5501
# A, B, Y, X, L1, R1, Select, Start, Menu, L2, R2, as they come from Anbernic's kernels.
ANBERNIC = dict(zip(["A", "B", "Y", "X", "L", "R", "Select", "Start", "Menu"], range(304, 313)), L2=314, R2=315)
XBOX = {"A": 304, "B": 305, "X": 307, "Y": 308, "L": 310, "R": 311, "Select": 314, "Start": 315}
KINDS = {
    "handheld": (b"ANBERNIC-keys", (0x19, 1, 1, 0x100), ANBERNIC),
    "xbox": (b"Microsoft X-Box 360 pad", (3, 0x45E, 0x28E, 0x110), XBOX),
}
PAD = {"Left": (16, -1), "Right": (16, 1), "Up": (17, -1), "Down": (17, 1)}

name, identity, keys = KINDS[sys.argv[1]]
device = open("/dev/uinput", "wb", buffering=0)
fcntl.ioctl(device, SET_EVENT, KEY)
fcntl.ioctl(device, SET_EVENT, ABS)
for key in keys.values():
    fcntl.ioctl(device, SET_KEY, key)
most, least = [0] * 64, [0] * 64
for axis, reach in ((0, 32767), (1, 32767), (16, 1), (17, 1)):
    fcntl.ioctl(device, SET_ABS, axis)
    most[axis], least[axis] = reach, -reach
device.write(struct.pack("80s4HI256i", name, *identity, 0, *most, *least, *[0] * 128))
fcntl.ioctl(device, CREATE)
time.sleep(1)
print("plugged in", flush=True)

for line in sys.stdin:
    button, down = line.split()
    kind, code, value = (ABS, *PAD[button]) if button in PAD else (KEY, keys[button], 1)
    event = struct.pack("qqHHi", 0, 0, kind, code, value * int(down))
    device.write(event + struct.pack("qqHHi", 0, 0, 0, 0, 0))
