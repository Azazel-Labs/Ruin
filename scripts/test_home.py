"""Tests of scripts/home.py and home/index.html: the site's front page, and the playground's old addresses."""
import contextlib, io, json, re, tempfile, unittest
from pathlib import Path

import home, menu

PAGE = (home.ROOT / "home/index.html").read_text(encoding="utf-8")
SAMPLES = re.search(r"^pub const SAMPLES.*?^\];", (home.ROOT / "crates/ruin/src/bin/ruin/samples.rs").read_text(encoding="utf-8"), re.M | re.S)[0]
SAMPLES = re.findall(r'^    (?:    |\()"([^"]+)",', SAMPLES, re.M)


class Home(unittest.TestCase):
    def test_makes_the_page(self):
        with tempfile.TemporaryDirectory() as folder:
            site = Path(folder)
            for version in ["0.9", "0.10", "0.11", "0.12", "0.1-0.8"]:
                (site / "notes" / version / "media").mkdir(parents=True)
                (site / "notes" / version / "media/a.jpg").touch()
                (site / "notes" / version / "index.html").write_text(
                    f'<title>a</title><meta name="description" content="What\'s new in Ruin {version}, in pictures: menus &amp; more.">'
                    f'<meta property="og:image" content="{menu.SITE}notes/{version}/media/a.jpg"></head>', encoding="utf-8")  # fmt: skip
            (site / "conform").mkdir()
            (site / "conform/badge.json").write_text(json.dumps({"message": "14,273 of 21,317 pass"}), encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()):
                home.main(site)
            page = (site / "index.html").read_text(encoding="utf-8")
            self.assertNotIn("{{", page)
            self.assertEqual(re.findall(r'href="notes/([\d.]+)/"', page), ["0.12", "0.11", "0.10"])
            for text in ["<p>Menus &amp; more.</p>", 'src="notes/0.12/media/a.jpg"', "14,273<span>of 21,317", "bench-data/completed.svg",
                         "CPU mode", "suite=software-1x&amp;measure=complete_us#detail-title",
                         "GPU mode", "bench-data/gpu.svg", f'href="{home.CODE}/bench/README.md#gpu-mode"',
                         f'href="{home.CODE}/docs/start.md"']:  # fmt: skip
                self.assertIn(text, page)
            self.assertIn('"playground/vr.html" + location.search', (site / "vr.html").read_text(encoding="utf-8"))
            (site / "docs/start").mkdir(parents=True)
            (site / "docs/start/index.html").touch()
            self.assertIn('href="docs/start/"', home.page(site, PAGE))

    def test_old_links_to_the_playground_go_there(self):
        self.assertGreater(len(SAMPLES), 60)
        pattern = re.search(r"/(\^#.*)/i\.test\(location\.hash\)", PAGE)[1].replace("\\/", "/")
        for name in SAMPLES:
            self.assertRegex("#" + name, pattern)
            self.assertRegex(f"#{name}/hud.css", pattern)
        self.assertNotRegex("#fast", pattern)

    def test_links_to_samples_and_files_that_there_are(self):
        for name in re.findall(r'"playground/#([^"]+)"', PAGE):
            self.assertIn(name, SAMPLES)
        for path in re.findall(r'"\{\{CODE\}\}/([^"#]+)', PAGE):
            self.assertTrue((home.ROOT / path).is_file(), path)


if __name__ == "__main__":
    unittest.main()
