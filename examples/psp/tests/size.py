"""How much memory out/EBOOT.PBP takes once it's loaded, against the most it may:

    python tests/size.py out/EBOOT.PBP

The first PSP has 24 MB for a program and all it uses, of which its library sets 8 MB aside and the console's own parts
take some. With 11.95 MB the game had nothing left to start with, so the limit keeps clear of that."""

import struct
import sys

MOST = 11_850_000


def takes(pbp):
    """The bytes of the program's segments in memory. It's an ELF file inside the PBP, whose header says where."""
    magic, _, *starts = struct.unpack_from("<4s9I", pbp)
    assert magic == b"\0PBP", "not a PBP"
    elf = pbp[starts[6] : starts[7]]
    assert elf[:4] == b"\x7fELF", "the program in it isn't an ELF file"
    (headers,), (size, count) = struct.unpack_from("<I", elf, 28), struct.unpack_from("<HH", elf, 42)
    segments = [struct.unpack_from("<8I", elf, headers + i * size) for i in range(count)]
    return sum(in_memory for kind, _, _, _, _, in_memory, _, _ in segments if kind == 1)


def main(path):
    with open(path, "rb") as f:
        n = takes(f.read())
    print(f"The program takes {n:,} bytes of memory, and may take {MOST:,}")
    if n > MOST:
        sys.exit("::error::The PSP example is too large to start on the first PSP: see what grew in Ruin, by symbol")


if __name__ == "__main__":
    main(*sys.argv[1:])
