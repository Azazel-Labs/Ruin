#!/usr/bin/env python3
"""Writes the table of Unicode's punctuation that `::first-letter` reads, from the Unicode data Python has.

    python scripts/punctuation.py > crates/ruin/src/document/generated/letters/punctuation.rs
"""

import sys
import unicodedata

LONGEST = 64


def main() -> None:
    # Runs of characters alike: where each starts, how many it has, and whether they open or are dashes.
    runs: list[list[int]] = []
    for c in range(0x80, 0x110000):
        category = unicodedata.category(chr(c))
        if not category.startswith("P"):
            continue
        opens = int(category in ("Ps", "Pd"))
        last = runs[-1] if runs else None
        if last and last[0] + last[1] == c and last[2] == opens and last[1] < LONGEST:
            last[1] += 1
        else:
            runs.append([c, 1, opens])
    cells = [f"0x{first << 8 | (count - 1) << 1 | opens:x}" for first, count, opens in runs]
    lines, line = [], "   "
    for cell in cells:
        if len(line) + len(cell) + 2 > 116:
            lines.append(line)
            line = "   "
        line += f" {cell},"
    lines.append(line)
    out = [
        f"//! Unicode {unicodedata.unidata_version}'s punctuation (its categories P), but for ASCII's. Made by scripts/punctuation.py.",
        "",
        "/// Runs of characters, in order: the first of each above its low 8 bits, then one less than how many there are, and",
        "/// in the lowest bit whether they open or are dashes (Ps and Pd).",
        "#[rustfmt::skip]",
        f"pub(super) const RUNS: [u32; {len(runs)}] = [",
        *lines,
        "];",
    ]
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    print("\n".join(out))


if __name__ == "__main__":
    main()
