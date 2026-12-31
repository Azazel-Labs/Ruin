"""Tests of scripts/long-files.py, which keeps files and functions short."""
import importlib.util
import pathlib
import unittest

spec = importlib.util.spec_from_file_location("long_files", pathlib.Path(__file__).with_name("long-files.py"))
long_files = importlib.util.module_from_spec(spec)
spec.loader.exec_module(long_files)

A, F = "crates/a/src/a.rs", "crates/a/src/a.rs f"


class LongFiles(unittest.TestCase):
    def test_a_function_is_as_long_as_its_braces_say(self):
        text = """trait T {
    fn declared(&self);
    fn wrapped(
        &self,
    ) -> u32;
    pub(crate) fn inner(&self) {
        if true {
            f();
        }
    }
}
const fn one() {}
fn outer(
    a: u32,
) {
    fn inner() {
    }
}"""
        self.assertEqual(long_files.functions(text.splitlines()), {"inner": 5, "one": 1, "outer": 6})

    def test_a_new_one_is_held_to_the_limit(self):
        self.assertEqual(long_files.check({A: 1500, F: 200}, {}, set()), [])
        self.assertEqual(len(long_files.check({A: 1501, F: 201}, {}, set())), 2)
        self.assertEqual(long_files.check({A: 1501, F: 201}, {}, {A, F}), [])

    def test_an_old_one_may_only_shrink(self):
        for n, problems in [(300, 0), (299, 0), (301, 1), (200, 1)]:
            self.assertEqual(len(long_files.check({F: n}, {F: 300}, set())), problems, n)

    def test_the_list_names_only_what_is_there(self):
        self.assertEqual(len(long_files.check({}, {F: 300}, {A})), 2)


if __name__ == "__main__":
    unittest.main()
