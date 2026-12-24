"""Compares two PPMs and writes both and their difference side by side: `compare.py ruin.ppm tiny.ppm out.png`."""

import struct
import sys
import zlib


def read(path):
    data = open(path, "rb").read()
    head, rest = data.split(b"\n", 1)
    _, w, h, _ = head.split()
    w, h = int(w), int(h)
    return w, h, rest[: w * h * 3]


w, h, a = read(sys.argv[1])
w2, h2, b = read(sys.argv[2])
assert (w, h) == (w2, h2) and len(a) == len(b), (w, h, w2, h2, len(a), len(b))
diffs = [abs(x - y) for x, y in zip(a, b)]
pixels = [max(diffs[i : i + 3]) for i in range(0, len(diffs), 3)]
print(
    f"{sys.argv[2]}: {sum(d > 0 for d in pixels)} of {w * h} pixels differ at all, "
    f"{sum(d > 8 for d in pixels)} by more than 8 of 255, {sum(d > 40 for d in pixels)} by more than 40, most {max(pixels)}"
)
rows = b""
for y in range(h):
    s = slice(y * w * 3, (y + 1) * w * 3)
    rows += b"\0" + a[s] + b[s] + bytes(min(255, d * 4) for d in diffs[s])


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


open(sys.argv[3], "wb").write(
    b"\x89PNG\r\n\x1a\n"
    + chunk(b"IHDR", struct.pack(">IIBBBBB", w * 3, h, 8, 2, 0, 0, 0))
    + chunk(b"IDAT", zlib.compress(rows, 9))
    + chunk(b"IEND", b"")
)
