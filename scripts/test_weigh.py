"""Tests of scripts/weigh.py: python -m unittest discover -s scripts"""

import json
import os
import tempfile
import unittest

import weigh

SYMBOLS = """00001000 00000100 T <ruin::a::B<T> as core::fmt::Debug>::fmt::h0123456789abcdef
00001000 00000100 t ruin::the_same_place::h0123456789abcdef
00002000 00000040 t alloc::vec::Vec<u8>::push::h0123456789abcdef
00003000 00000040 t alloc::vec::Vec<u32>::push::h0123456789abcde0
00004000 00000030 r .Lanon.abc.3
00005000 T without_a_size
"""

HEAP = {
    "ftbl": ["[root]", "0x1: malloc (vg_replace_malloc.c:1)", "0x2: ruin::a (a.rs:10)", "0x3: ruin::b (b.rs:20)"],
    "pps": [{"tb": 30, "tbk": 3, "gb": 20, "gbk": 2, "fs": [1, 2, 3]}],
}


class Weigh(unittest.TestCase):
    def read(self, how, text):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "file")
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
            return how(path)

    def test_copies_of_a_generic_function_count_together(self):
        kinds, crates, names = self.read(weigh.symbols, SYMBOLS)
        self.assertEqual(kinds, {"code": 0x180, "constants": 0x30})
        self.assertEqual(crates["alloc code"], 0x80)
        self.assertEqual(names["code alloc::vec::Vec::push"], [0x80, 2])
        self.assertEqual(names["code <ruin::a::B as core::fmt::Debug>::fmt"], [0x100, 1])

    def test_memory_is_by_the_functions_of_ours_that_asked(self):
        kinds, _, names = self.read(weigh.heap, json.dumps(HEAP))
        self.assertEqual(kinds["held at most"], 20)
        self.assertEqual(names, {"ruin::a a.rs:10 < ruin::b b.rs:20": [20, 2]})


if __name__ == "__main__":
    unittest.main()
