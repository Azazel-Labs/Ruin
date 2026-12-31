"""Tests of scripts/site_docs.py: that the docs for people can be pages of the site, before a release has them."""
import json, re, tempfile, unittest
from pathlib import Path

import site_docs


class SiteDocs(unittest.TestCase):
    def page(self, text, path="docs/start.md"):
        return site_docs.Page(path, text, "v0.5.0", lambda p: "gone" not in p)

    def test_the_docs_become_pages(self):
        with tempfile.TemporaryDirectory() as folder:
            site = Path(folder)
            self.assertTrue(site_docs.build(site, "v0.5.0", site_docs.here))
            pages = {name: (site / name / "index.html").read_text(encoding="utf-8") for name in ["docs", "docs/start"]}
            for name, page in pages.items():
                self.assertNotRegex(re.sub(r"(?s)<code>.*?</code>", "", page), r"\{\{|\*\*|\]\(|```|\0", name)
                self.assertIn("This is about Ruin 0.5.0,", page)
                # Those to the rest of the site are from the site's top, and its menu's own check has them.
                for link in re.findall(r'(?:href|src)="(\.\./[^"#]*)"', page):
                    to = site / name / link
                    if "/press/" not in link and link not in ("../", "../../"):
                        self.assertTrue((to / "index.html" if link.endswith("/") else to).is_file(), f"{name}: {link}")
            # What people copy is what the document has.
            text = (site_docs.ROOT / "docs/start.md").read_text(encoding="utf-8")
            programs = re.findall(r"(?ms)^```[^\n]*\n(.*?)^```$", text)
            shown = re.findall(r"(?s)<pre tabindex=\"0\"><code>(.*?)</code></pre>", pages["docs/start"])
            self.assertEqual([site_docs.html.unescape(re.sub(r"<[^>]+>", "", s)) for s in shown], programs)

    def test_a_release_without_them_adds_nothing(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertFalse(site_docs.build(Path(folder), "v0.5.0", lambda path: b"# Docs" if path == "docs/README.md" else None))
            self.assertEqual(list(Path(folder).iterdir()), [])

    def test_links(self):
        for link, to in [("guide.md#a", f"{site_docs.menu.GITHUB}/blob/v0.5.0/docs/guide.md#a"), ("README.md#a", "../../docs/#a"),
                         ("../CHANGELOG.md", f"{site_docs.menu.GITHUB}/blob/v0.5.0/CHANGELOG.md"), ("#one-thing", "#one-thing"),
                         ("https://docs.rs/ruin", "https://docs.rs/ruin")]:  # fmt: skip
            self.assertIn(f'<a href="{to}">it</a>', self.page(f"# One `thing`\n\n[it]({link})").body)

    def test_stops_at_what_it_does_not_know(self):
        for text in ["> said", "1. one", "a <b>c</b>", "*so*", "![a](b.png)", "- a\n  - b", "#### Deep", "```py\na\n```", "[a](gone.md)", "[a](#gone)",
                     "| a | b |\n|---|---|\n| c |", '<img src="gone.png" width="1" alt="">', "_so_"]:  # fmt: skip
            with self.assertRaises(site_docs.Wrong, msg=text):
                self.page(text)

    def test_the_newest_release(self):
        lines = [("0.9.0", False), ("0.10.1", False), ("0.10.2", True), ("0.11.0-rc.1", False)]
        self.assertEqual(site_docs.newest("\n".join(json.dumps({"vers": v, "yanked": y}) for v, y in lines)), "0.10.1")


if __name__ == "__main__":
    unittest.main()
