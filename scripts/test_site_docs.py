"""Tests of scripts/site_docs.py: that every doc can be a page of the site, before a release has it."""
import html, json, posixpath, re, subprocess, tempfile, unittest
from pathlib import Path
from unittest.mock import patch

import site_docs
from site_markdown import Markdown, Wrong, subjects, whole


def here(path):
    return (site_docs.ROOT / path).read_bytes()


def written(text):
    """A document's HTML."""
    return "\n".join(whole(part) for part in Markdown("docs/a.md", text, lambda to: to, lambda src: src).parts)


class SiteDocs(unittest.TestCase):
    def build(self, site, files):
        """Makes the pages of a few documents of its own."""
        return site_docs.build(site, "v0.5.0", lambda path: files[path].encode(), files.__contains__)

    def test_the_docs_become_pages(self):
        with tempfile.TemporaryDirectory() as folder:
            site = Path(folder)
            self.assertEqual(site_docs.build(site, "v0.5.0", here, lambda path: (site_docs.ROOT / path).exists()), [])
            pages = {file.parent.relative_to(site).as_posix(): file.read_text(encoding="utf-8") for file in site.rglob("index.html")}
            files = {file.relative_to(site).as_posix() for file in site.rglob("*.*")}
            ids = {name: re.findall(r'\bid="([^"]+)"', page) for name, page in pages.items()}
            for name, page in pages.items():
                with self.subTest(name):
                    self.assertEqual(len(ids[name]), len(set(ids[name])), "an id is there twice")
                    self.assertIn("Ruin 0.5.0", page)
                    text = re.sub(r"(?s)<code>.*?</code>", "", page)
                    self.assertNotRegex(re.sub(r"<meta [^>]*>", "", text), r"\{\{|\*\*|\]\(|```|[\0-\2]")
                    # Those to the rest of the site are from the site's top, and its menu's own check has them.
                    for link in set(re.findall(r'(?:href|src)="([^"]*)"', text)):
                        to, _, part = html.unescape(link).split("?")[0].partition("#")
                        end = posixpath.normpath(f"{name}/{to}")
                        if ":" not in to and end.split("/")[0] == "docs" and end not in files:
                            self.assertIn(end, pages, link)
                            self.assertTrue(not part or part in ids[end], link)
            # What people copy is what the document has.
            programs = re.findall(r"(?ms)^```[^\n]*\n(.*?)^```$", here("docs/start.md").decode().replace("\r\n", "\n"))
            shown = re.findall(r"(?s)<pre tabindex=\"0\"><code>(.*?)</code></pre>", pages["docs/start"])
            self.assertEqual([html.unescape(re.sub(r"<[^>]+>", "", s)) for s in shown], programs)
            # A search leads to pages and headings that are there.
            found = json.loads((site / "docs/search.json").read_text(encoding="utf-8"))
            self.assertGreater(len(found), 40)
            for name, _, _, sections in found:
                self.assertLessEqual({part for part, _, _ in sections} - {""}, set(ids[name]), name)

    def test_a_release_without_them_adds_nothing(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertIsNone(self.build(Path(folder), {"docs/guide.md": "# Guide"}))
            self.assertEqual(list(Path(folder).iterdir()), [])

    def test_switching_releases_keeps_the_chapter_and_its_own_text(self):
        def docs(root, tag, text, extra="", chapter=""):
            files = {
                "docs/README.md": "# Docs\n\n## Pages\n\n- [Guide](guide.md)\n- [API](https://docs.rs/ruin)\n" + extra,
                "docs/guide.md": f"# Guide\n\n## Values\n\n{text}\n\n[Home](README.md)\n\n![Sample](sample.png)\n{chapter}",
                "docs/sample.png": text,
                "docs/only.md": "# Only on main\n\nPreview.",
            }
            return site_docs.Docs(tag, lambda p: files[p].encode(), files.__contains__, root)

        stable = docs("docs", "v0.10.0", "Released")
        preview = docs("docs/main", "main", "Preview", "- [Only](only.md)\n", "\n## New chapter\n\nNew.")
        pinned = docs("docs/0.10.0", "v0.10.0", "Released")
        old = docs("docs/0.9.0", "v0.9.0", "Legacy")
        editions = [stable, preview, pinned, old]
        with tempfile.TemporaryDirectory() as folder:
            site = Path(folder)

            def read(path):
                return (site / path / "index.html").read_text(encoding="utf-8")

            for docs in editions:
                self.assertEqual(site_docs.render(site, docs, editions), [])
            site_docs.history(site, editions, ["0.8.0"])
            self.assertIn("/tree/v0.8.0/docs", read("docs/versions"))
            self.assertIn("Latest stable", read("docs").split("</summary>")[0])
            self.assertIn("Unreleased", read("docs/main").split("</summary>")[0])
            self.assertNotIn("newest release", read("docs/main"))
            self.assertIn('href="../../../docs/main/guide/values/" data-section', read("docs/guide/values"))
            self.assertIn('href="../../../../docs/guide/values/" data-section', read("docs/main/guide/values"))
            self.assertIn('href="../../../../docs/guide/">Ruin 0.10.0<span>Latest stable · Parent page', read("docs/main/guide/new-chapter"))
            self.assertIn('href="../../../docs/">Ruin 0.10.0<span>Latest stable · Docs home', read("docs/main/only"))
            self.assertIn('href="../../../../docs/0.9.0/"', read("docs/0.9.0/guide/values"))
            self.assertIn("https://docs.rs/ruin/0.9.0/ruin/", read("docs/0.9.0"))
            for docs, text in zip(editions, ("Released", "Preview", "Released", "Legacy")):
                path = docs.root + "/guide/values"
                page = read(path)
                self.assertIn(f'data-root="{docs.root}"', page)
                self.assertIn(f'/blob/{docs.tag}/docs/guide.md#values', page)
                self.assertIn(f'/{docs.root}/sample.png"', page)
                self.assertIn(f'/{docs.root}/#pages"', page)
                self.assertIn(f'/{path}/" aria-current="page"', page)
                self.assertIn(text, (site / docs.root / "sample.png").read_text(encoding="utf-8"))
                index = json.loads((site / docs.root / "search.json").read_text(encoding="utf-8"))
                self.assertTrue(all(row[0].startswith(docs.root + "/") for row in index))
                self.assertIn(text, next(row for row in index if row[0] == path)[3][0][2])

    def test_links(self):
        files = {
            "docs/README.md": "# Docs\n\nHello.\n\n## Main\n\n- [Guide](guide.md)\n- [Other](other.md)\n",
            "docs/guide.md": "# Guide\n\nAll of it.\n\n## One `thing`\n\nText.\n\n## Two\n\n[a](#one-thing) [b](other.md#deep) [c](../LICENSE) [d](https://docs.rs/ruin) [e](#two)\n",
            "docs/other.md": "# Other\n\n## Deep\n\n[back](guide.md#two) [front](README.md)\n",
            "LICENSE": "",
        }
        with tempfile.TemporaryDirectory() as folder:
            site = Path(folder)
            self.assertEqual(self.build(site, files), [])
            two, other = ((site / "docs" / name / "index.html").read_text(encoding="utf-8") for name in ("guide/two", "other"))
            for link in ["../../../docs/guide/one-thing/", "../../../docs/other/#deep", f"{site_docs.menu.GITHUB}/blob/v0.5.0/LICENSE", "https://docs.rs/ruin"]:
                self.assertIn(f'<a href="{link}">', two)
            for link in ["../../docs/guide/two/", "../../docs/"]:
                self.assertIn(f'<a href="{link}">', other)
            files["docs/other.md"] += "\n[a](guide.md#gone) [b](gone.md)\n"
            self.assertEqual(len(self.build(site, files)), 2)

    def test_markdown(self):
        for text, made in [
            ("a *b* **c** `d<e>` <f>", "<p>a <em>b</em> <b>c</b> <code>d&lt;e&gt;</code> &lt;f&gt;</p>"),
            ("snake_case and 2 * 3 * 4", "<p>snake_case and 2 * 3 * 4</p>"),
            ("so `a\n* b` is code", "<p>so <code>a * b</code> is code</p>"),
            ("3. a\n4. b", '<ol start="3">\n<li>a</li>\n<li>b</li>\n</ol>'),
            ("- a\n  - b\n- c", "<ul>\n<li>a\n<ul>\n<li>b</li>\n</ul></li>\n<li>c</li>\n</ul>"),
            ("# Ruin from C#", '<h1 id="ruin-from-c"><a href="#ruin-from-c">Ruin from C#</a></h1>'),
            ("## A\n\n## A", '<h2 id="a"><a href="#a">A</a></h2>\n<h2 id="a-1"><a href="#a-1">A</a></h2>'),
        ]:
            with self.subTest(text):
                self.assertEqual(written(text), made)

    def test_stops_at_what_it_does_not_know(self):
        for text in ["```nim\na\n```", "```rust\na", "| a | b |\n|---|---|\n| c |", 'a <b onclick="c">d</b>', "![a](b.png \"c\")"]:
            with self.assertRaises(Wrong, msg=text):
                written(text)

    def test_long_text_by_subject_gets_titles(self):
        long = "words " * 200
        listed = Markdown("a.md", f"# A\n\n- **One:** {long}\n- **Two:** {long}\n- **Three:** {long}\n", str, str).parts
        self.assertEqual([title for title, _ in listed[1][1]], ["One", "Two", "Three"])
        paragraphs = Markdown("a.md", "# A\n\n" + "\n\n".join(f"**{n}.** {long}" for n in "abcd"), str, str).parts
        self.assertEqual([part[0] for part in subjects(paragraphs)], ["heading"] + ["topics"] * 4)
        # A few short ones are a list.
        self.assertEqual(Markdown("a.md", "# A\n\n- **One:** a\n- **Two:** b\n- **Three:** c\n", str, str).parts[1][0], "html")

    def test_the_newest_release(self):
        lines = [("0.9.0", False), ("0.10.1", False), ("0.10.2", True), ("0.11.0-rc.1", False)]
        index = "\n".join(json.dumps({"vers": v, "yanked": y}) for v, y in lines)
        self.assertEqual(site_docs.newest(index), "0.10.1")
        self.assertEqual(site_docs.releases(index), ["0.10.1", "0.9.0"])

    @patch("site_docs.git")
    def test_archive_includes_early_tags_and_waits_for_publication(self, git):
        def result(*args, data=None):
            if args[0] == "tag":
                out = b"v0.11.0-rc.1\nv0.10.2\nv0.10.1\nv0.9.0\nv0.8.0\nv0.7.0\n"
            else:
                self.assertNotIn(b"rc.1", data)
                self.assertEqual(len(data.splitlines()), 10)
                out = b"blob\ntree\n" * 3 + b"missing\ntree\nmissing\nmissing\n"
            return subprocess.CompletedProcess(args, 0, stdout=out)

        git.side_effect = result
        self.assertEqual(site_docs.available(["0.10.1", "0.9.0"]), (["0.10.1", "0.9.0"], ["0.8.0"]))
        with self.assertRaisesRegex(SystemExit, "Missing"):
            site_docs.available(["0.12.0", "0.10.1"])

    @patch("site_docs.time.sleep")
    @patch("site_docs.fetch.fetch")
    def test_release_waits_for_the_index(self, fetch, sleep):
        old = b'{"vers":"0.9.0","yanked":false}'
        both = old + b'\n{"vers":"0.10.0","yanked":false}'
        fetch.side_effect = [old, both, both, old]
        self.assertEqual(site_docs.newest(site_docs.published_index("v0.10.0")), "0.10.0")
        # Publishing a patch for an older release must not move the site backwards.
        self.assertEqual(site_docs.newest(site_docs.published_index("v0.9.0")), "0.10.0")
        self.assertEqual(site_docs.newest(site_docs.published_index("")), "0.9.0")
        sleep.assert_called_once()
        fetch.side_effect = None
        fetch.return_value = old
        with self.assertRaisesRegex(SystemExit, "still lacks v0.10.0"):
            site_docs.published_index("v0.10.0")


if __name__ == "__main__":
    unittest.main()
