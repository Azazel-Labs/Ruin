"""Tests of scripts/abi.py's reading of ruin.h."""
import unittest

from abi import broken

OLD = """
#define RUIN_ABI_VERSION 21u
// A size.
#define RUIN_STRIDE 32u
typedef struct RuinPoint {
    float x; // across
    float y;
} RuinPoint;
typedef void (*RuinCall)(void *user, RuinPoint at);
RuinStatus ruin_go(RuinDocument *doc, RuinPoint at);
static inline int ruin_inline(int a) { if (a) { return 1; } return 0; }
"""


class Abi(unittest.TestCase):
    def test_words_and_additions_break_nothing(self):
        new = OLD.replace("// A size.", "// How big one is, in bytes.").replace("return 1;", "return 2;").replace("21u", "22u")
        self.assertEqual(broken(OLD, new + "void ruin_more(void);\n#define RUIN_MORE 1u\n"), [])

    def test_what_a_program_was_built_with_does(self):
        for change, want in [
            (("32u", "64u"), ("RUIN_STRIDE", "is another")),
            (("float y;", "float y; float z;"), ("RuinPoint", "is another")),
            (("RuinStatus ruin_go(RuinDocument *doc, RuinPoint at);", ""), ("ruin_go", "is gone")),
            (("RuinDocument *doc, RuinPoint at", "RuinDocument *doc"), ("ruin_go", "is another")),
            (("void *user, RuinPoint at", "void *user"), ("RuinCall", "is another")),
        ]:
            self.assertEqual(broken(OLD, OLD.replace(*change)), [want])


if __name__ == "__main__":
    unittest.main()
