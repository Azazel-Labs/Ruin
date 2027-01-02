"""Tests of scripts/instructions.py: python -m unittest discover -s scripts"""

import unittest

import instructions

FILE = """version: 1
events: Ir
fl=(1) /home/runner/work/Ruin/Ruin/crates/ruin/src/a.rs
fn=(1) ruin::a
10 5
+1 3
cfn=(2) ruin::b
calls=2 20
11 100
fi=(2) /home/runner/work/_temp/base/crates/ruin/src/inlined.rs
* 7
fl=(1)
fn=(2)
20 100
"""


class Instructions(unittest.TestCase):
    def test_a_call_counts_for_the_function_called_alone(self):
        a = "/home/runner/work/Ruin/Ruin/crates/ruin/src/a.rs"
        inlined = "/home/runner/work/_temp/base/crates/ruin/src/inlined.rs"
        counts = instructions.read(FILE.splitlines(True))
        self.assertEqual(
            dict(counts), {("ruin::a", a): 8, ("ruin::a", inlined): 7, ("ruin::b", a): 100}
        )

    def test_names_are_the_same_from_build_to_build(self):
        self.assertEqual(instructions.tidy_file("/tmp/base/crates/ruin/src/a.rs"), "crates/ruin/src/a.rs")
        self.assertEqual(instructions.tidy_fn("ruin[0123456789abcdef]::a"), "ruin::a")
        self.assertEqual(instructions.tidy_fn("ruin::a::h0123456789abcdef"), "ruin::a")


if __name__ == "__main__":
    unittest.main()
