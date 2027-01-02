#!/usr/bin/env python3
"""Build the Thai compound-word supplement for ruin-layout.

Run python scripts/thai-words.py <icu_segmenter_data-2.4.0> with the directory
of Unicode's crate. No network access or third-party Python modules needed.
The data is distributed under crates/ruin-layout/LICENSE-UNICODE.
"""

import ast
import sys
from pathlib import Path


def keys(t, word=b""):
    """Read ICU4X's ZeroTrieSimpleAscii. Thai's alphabet maps U+0E01 to byte zero."""
    while t:
        h, t = t[0], t[1:]
        if h < 128:
            word += bytes([h + 1])
        elif h == 128:
            yield word
        else:
            # A branch. This particular dictionary has only zero-valued leaves
            # and only one- or two-byte counts. The high offset bytes come first.
            assert h >= 192
            head = h & 31
            if h & 32:
                assert t[0] < 128
                head = 32 + head * 128 + t[0]
                t = t[1:]
            n, width = head % 256, head // 256 + 1
            base = n + (n - 1) * width
            offsets = [0] + [int.from_bytes(t[i:base:n - 1], "big") for i in range(n, 2 * n - 1)]
            offsets.append(len(t) - base)
            for i, k in enumerate(t[:n]):
                child = t[base + offsets[i]:base + offsets[i + 1]]
                yield from keys(child, word + bytes([k + 1]))
            return


def build(src):
    data = (src / "data/segmenter_dictionary_extended_v2.rs.data").read_text(encoding="utf-8")
    thai = data.split(r'from_bytes_unchecked(b"\x01\x0E\0M\x0E\0")')[1]
    trie = thai.split("from_bytes_unchecked(", 1)[1].splitlines()[0].rsplit(")", 1)[0]
    words = set(keys(ast.literal_eval(trie)))
    assert len(words) == 26383
    # Only keep whole dictionary words the model can split into two other
    # dictionary words. A Thai word in the dictionary has at least two letters.
    compounds = sorted(w for w in words if any(
        w[:i] in words and w[i:] in words for i in range(2, len(w) - 1)
    ))
    assert max(map(len, compounds)) == 19
    header, body = bytearray(), bytearray()
    for length in range(4, 21):
        header.extend(len(body).to_bytes(4, "little"))
        body.extend(b"".join(w for w in compounds if len(w) == length))
    out = Path(__file__).resolve().parents[1] / "crates/ruin-layout"
    (out / "src/text/thai.bin").write_bytes(header + body)
    (out / "LICENSE-UNICODE").write_bytes((src / "LICENSE").read_bytes())


if __name__ == "__main__":
    build(Path(sys.argv[1]))
