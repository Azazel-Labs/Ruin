#!/usr/bin/env python3
"""Writes each picture the bench left in a directory as a PNG beside it: python bench/history/png.py DIRECTORY."""

import struct
import sys
import zlib
from pathlib import Path


def png(bmp: bytes) -> bytes:
    """A PNG of a BMP of 24 bits a pixel with its rows from the bottom, as the bench's runners write them."""
    start, = struct.unpack_from("<I", bmp, 10)
    width, height = struct.unpack_from("<II", bmp, 18)
    row = (width * 3 + 3) & ~3
    rows = bytearray()
    for y in reversed(range(height)):
        line = bytearray(bmp[start + y * row:][:width * 3])
        line[0::3], line[2::3] = line[2::3], line[0::3]
        rows += b"\0" + line

    def chunk(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(bytes(rows), 9)) + chunk(b"IEND", b"")


if __name__ == "__main__":
    for path in Path(sys.argv[1]).glob("*.bmp"):
        path.with_suffix(".png").write_bytes(png(path.read_bytes()))
