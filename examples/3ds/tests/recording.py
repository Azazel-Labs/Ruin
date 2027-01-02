"""Turns steps like tests/steps.txt into a recording that the emulators Azahar and Citra play back:

    python tests/recording.py tests/steps.txt out/steps.ctm

The console asks for its buttons and its touch screen 234 times a second, and the recording has an answer for each. (A
"New" 3DS asks for its own buttons between those, so the emulator is to be an older one.) Two seconds after the last step it
presses Start, which ends the program."""

import struct
import sys

RATE = 234
KEYS = {"a": 0, "b": 1, "start": 3, "right": 4, "left": 5, "up": 6, "down": 7, "x": 10, "y": 11}


def read(steps):
    """The steps of a file, each as its words."""
    with open(steps, encoding="utf-8") as lines:
        return [words for line in lines if (words := line.split("#")[0].split())]


def main(steps, to):
    steps = read(steps)
    end = float(steps[-1][0]) + 2
    count = int((end + 5) * RATE)
    keys, touches = [0] * count, [None] * count
    for words in [*steps, [end, "start", 0.2]]:
        start, what, held = float(words[0]), words[1], float(words[-1])
        for i in range(int(start * RATE), min(count, int((start + held) * RATE))):
            if what == "touch":
                touches[i] = int(words[2]), int(words[3])
            else:
                keys[i] |= 1 << KEYS[what]
    # The clock starts at a time of its own, so that every run is the same.
    head = struct.pack("<4sQ20sQQ32sIQq", b"CTM\x1b", 0, b"", 1_700_000_000, 1, b"Ruin", 1, count, 0)
    with open(to, "wb") as f:
        f.write(head.ljust(256, b"\0"))
        for held, touch in zip(keys, touches):
            f.write(struct.pack("<BHhh", 0, held, 0, 0))
            x, y = touch or (0, 0)
            f.write(struct.pack("<BHHBx", 1, x, y, touch is not None))


if __name__ == "__main__":
    main(*sys.argv[1:])
