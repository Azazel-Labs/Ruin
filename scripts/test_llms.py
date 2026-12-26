"""Tests of llms.txt, and of scripts/llms.py, which checks it."""
import os, tempfile, unittest

import llms
from llms import RAW, SITE, pinned, problems, read


class Llms(unittest.TestCase):
    def test_llms_txt_is_right(self):
        self.assertEqual(problems(read()), [])

    def test_finds_what_went_stale(self):
        for text, why in [
            (f"[a]({RAW}docs/gone.md)", "the repository has no docs/gone.md"),
            (f"[a]({RAW}docs/guide.md#gone)", "no such heading"),
            (f"[a]({SITE}gone.json)", "pages.yml puts no gone.json"),
            ("[a](https://example.com/)", "nothing here checks"),
            ("`ruin gone page.html`", "the ruin command has no gone"),
            ("cargo add ruin --features window,gone", "ruin has no feature gone"),
            ("```rust\ngone();\n```", "its Rust isn't in the examples"),
        ]:
            found = problems(text)
            self.assertEqual(len(found), 1, text)
            self.assertIn(why, found[0])

    def test_checks_the_site_to_publish(self):
        with tempfile.TemporaryDirectory() as site:
            os.mkdir(os.path.join(site, "conform"))
            for name in ["index.html", "conform/index.html"]:
                open(os.path.join(site, name), "w").close()
            self.assertEqual(problems(f"[a]({SITE}) [b]({SITE}conform/)", site), [])
            self.assertEqual(len(problems(f"[a]({SITE}spec.json)", site)), 1)

    def test_the_crates_copy_links_to_its_version(self):
        copy = pinned(read(), "1.2.3")
        self.assertNotIn("/main/", copy)
        self.assertIn("/Ruin/v1.2.3/docs/guide.md", copy)
        self.assertIn("https://docs.rs/ruin/1.2.3/ruin/", copy)
        self.assertIn("This copy came with version 1.2.3", copy)
        self.assertEqual(len(llms.links(copy)), len(llms.links(read())) + 1)


if __name__ == "__main__":
    unittest.main()
