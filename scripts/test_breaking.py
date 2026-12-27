"""Tests of scripts/breaking.py's reading of cargo-semver-checks and the changelog, as of cargo-semver-checks 0.52."""
import unittest

from breaking import findings, is_patch, mentioned, names

OUTPUT = """\
    Checking ruin-css v0.215.0 -> v0.216.0 (assume minor change)
     Checked [   0.494s] 208 checks: 206 pass, 2 fail, 0 warn, 71 skip

--- failure constructible_struct_adds_field: struct exhaustively constructible through public API adds field ---

Description:
A pub struct that could be exhaustively constructed with a literal has a new pub field.
        ref: https://doc.rust-lang.org/reference/expressions/struct-expr.html

Failed in:
  field Variables.text_scale in /home/runner/work/Ruin/Ruin/crates/ruin-css/src/style/media/env.rs:33
  field Anchored.pinned in D:\\Ruin\\crates\\ruin-layout\\src\\layout\\boxes\\anchored.rs:35

--- failure function_missing: pub fn removed or renamed ---

Failed in:
  function ruin_css::style::parse, previously in file /home/runner/ruin-css-0.215.0/src/style.rs:9

--- failure feature_missing: package feature removed or renamed ---

Failed in:
  feature window-software in the package's Cargo.toml

--- warning some_lint: only a warning ---

Failed in:
  struct ruin_css::Quiet in file /x/y.rs:1

     Summary semver requires new major version: 2 major and 0 minor checks failed
    Finished [  31.207s] ruin-css
"""


class Breaking(unittest.TestCase):
    def test_reads_each_failure(self):
        added = "struct exhaustively constructible through public API adds field"
        self.assertEqual(findings(OUTPUT), [
            (added, "field Variables.text_scale"),
            (added, "field Anchored.pinned"),
            ("pub fn removed or renamed", "function ruin_css::style::parse"),
            ("package feature removed or renamed", "feature window-software"),
        ])

    def test_names_an_item_and_its_type(self):
        for item, want in {
            "field Variables.text_scale": {"Variables", "text_scale"},
            "function ruin_css::style::parse": {"parse"},
            "struct ruin::window::Options": {"Options"},
            "ruin::window::Host::scroll now takes 3 parameters instead of 2": {"Host", "scroll"},
            "method scroll of trait Host": {"Host", "scroll"},
            "type Frame no longer derives Copy": {"Frame", "Copy"},
            "feature window-software": {"window-software"},
        }.items():
            self.assertEqual(names(item), want, item)

    def test_a_line_covers_what_it_names_in_backticks(self):
        line = "`Variables` gains a field, and the feature `window-software` and `Host::scroll()` are gone."
        self.assertTrue(mentioned("field Variables.text_scale", [line]))
        self.assertTrue(mentioned("method scroll of trait Other", [line]))
        self.assertTrue(mentioned("feature window-software", [line]))
        self.assertFalse(mentioned("field Anchored.pinned", [line]))
        # In plain words it could be anything.
        self.assertFalse(mentioned("function ruin::gains", [line]))

    def test_what_goes_out_as_a_patch(self):
        out = ["0.6.0", "0.6.1"]
        self.assertTrue(is_patch("0.6.2", "0.6.1", out, [], "main"))
        self.assertFalse(is_patch("0.7.0", "0.6.1", out, [], "main"))
        # Between releases Cargo.toml has the last one's version.
        self.assertFalse(is_patch("0.6.1", "0.6.1", out, [], "main"))
        # A breaking change that lands while 0.6.2 is on its way is for the one after.
        self.assertFalse(is_patch("0.6.2", "0.6.1", out, ["- Breaking: `A` is gone."], "main"))
        self.assertTrue(is_patch("0.6.2", "0.6.1", out, ["- Breaking: `A` is gone."], "stable/0.6"))


if __name__ == "__main__":
    unittest.main()
