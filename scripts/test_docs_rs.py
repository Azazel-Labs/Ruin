"""Tests of what docs.rs is asked to build (scripts/docs_rs.py)."""
import unittest

import docs_rs


def crate(features, named):
    return {"package": {"metadata": {"docs": {"rs": {"features": named}}}}, "features": dict.fromkeys(["default", *features], [])}


class DocsRs(unittest.TestCase):
    def test_every_feature_is_named_or_left_out(self):
        self.assertEqual(docs_rs.problems(docs_rs.crates()["ruin"]), [])

    def test_a_new_feature_has_to_be_named(self):
        self.assertIn("`b` is new", docs_rs.problems(crate(["a", "b"], ["a"]), {})[0])
        self.assertEqual(docs_rs.problems(crate(["a", "b"], ["a"]), {"b": "a library"}), [])

    def test_what_it_cant_build_and_what_is_gone_stay_out(self):
        self.assertIn("a library", docs_rs.problems(crate(["a"], ["a"]), {"a": "a library"})[0])
        self.assertIn("isn't a feature", docs_rs.problems(crate([], ["a"]), {})[0])

    def test_no_crate_asks_for_all_features_unless_it_has_none_left_out(self):
        for name, manifest in docs_rs.crates().items():
            if docs_rs.asked(manifest).get("all-features"):
                self.assertFalse(set(manifest.get("features", {})) & set(docs_rs.LEFT_OUT), name)


if __name__ == "__main__":
    unittest.main()
