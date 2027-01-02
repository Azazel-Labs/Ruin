"""Tests of scripts/menu.py: the menu on the site's pages, and the lists of release notes and films."""
import base64, contextlib, io, tempfile, unittest
from pathlib import Path

import menu

HEAD = '<title>{0}</title><meta name="description" content="{1}"><meta property="og:image" content="' + menu.SITE + '{2}">{3}</head>\n'


class Menu(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.site = Path(folder.name)
        for page in ["", "playground/", "history/", "press/", "tech-debt/", "credits/"]:
            self.write(page + "index.html", "<style></style></head>\n<body>\nhello")
        # As the report is written: with no <body>, and one in its script.
        self.write("conform/index.html", '<title>a</title>\n<style>\n</style>\n\n<p>hello<script>const a = "<body>"</script><style></style>')
        self.write("press/icon/favicon.ico", "")
        for name in ["film", "fireflies"]:
            self.note(name, "A film.")
        self.note("notes/0.219", "What's new in Ruin 0.219, in pictures: menus &amp; more.", after='<p class="when">Released December 26, 2026</p>')

    def write(self, name, text):
        file = self.site / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8", newline="\n")

    def read(self, name):
        return (self.site / name).read_text(encoding="utf-8")

    def note(self, folder, about, more="", after=""):
        self.write(f"{folder}/media/cover.jpg", "")
        self.write(f"{folder}/index.html", HEAD.format(folder, about, f"{folder}/media/cover.jpg", more) + f"<body>\n{after}")

    def dated(self, folder, first, last):
        self.note(folder, "Much.", f'<meta name="ruin:from" content="{first}"><meta name="ruin:to" content="{last}">')

    def run_it(self, *pages):
        with contextlib.redirect_stdout(io.StringIO()):
            menu.main(self.site, *pages)

    def fails(self):
        with self.assertRaises(SystemExit) as failed:
            self.run_it()
        return str(failed.exception)

    def test_lists_the_newest_first(self):
        self.dated("notes/0.1-0.17", "2026-11-30", "2026-12-05")
        self.dated("notes/0.99-0.149", "2026-12-14", "2026-12-17")
        self.dated("notes/0.19-0.37", "2026-12-31", "2027-01-02")
        self.run_it()
        page = self.read("notes/index.html")
        titles = ["Ruin 0.219<", "Ruin 0.99 to 0.149<", "Ruin 0.19 to 0.37<", "Ruin 0.1 to 0.17<"]
        self.assertEqual(sorted(titles, key=page.index), titles)
        for text in ["December 26, 2026", "November 30 to December 5, 2026", "December 14 to 17, 2026", "December 31, 2026 to January 2, 2027",
                     "<p>Menus &amp; more.</p>", 'href="../notes/0.1-0.17/"', 'src="../notes/0.219/media/cover.jpg"']:  # fmt: skip
            self.assertIn(text, page)

    def test_old_addresses_lead_to_the_page_they_became(self):
        self.dated("notes/0.1-0.98", "2026-12-10", "2026-12-10")
        self.run_it()
        self.run_it()
        self.assertIn('content="0; url=../0.1-0.98/"', self.read("notes/0.19-0.38/index.html"))
        self.assertNotIn("0.19", self.read("notes/index.html"))

    def test_the_readmes_cards_are_the_newest_releases(self):
        for version, day in [("0.220", 28), ("0.221", 29), ("0.218", 24)]:
            self.note(f"notes/{version}", "Much.", after=f'<p class="when">Released December {day}, 2026</p>')
        self.dated("notes/0.99-0.149", "2026-12-14", "2026-12-17")
        self.write("notes/0.221/media/cover.jpg", "the newest")
        self.run_it()
        self.run_it()
        for i, version in enumerate(["0.221", "0.220", "0.219"], 1):
            self.assertIn(f'content="0; url=../../{version}/"', self.read(f"notes/newest/{i}/index.html"))
            self.assertEqual(self.read(f"notes/newest/{i}.svg").count("<path"), len(version) + 1)
        self.assertIn(base64.b64encode(b"the newest").decode(), self.read("notes/newest/1.svg"))
        self.assertFalse((self.site / "notes/newest/4").exists())
        self.assertNotIn("newest/", self.read("notes/index.html"))

    def test_a_sections_title_in_the_notes_links_to_it(self):
        sections = """<p class="when">Released December 29, 2026</p>
            <section class="feature beside" id="css"><figure></figure><h2><b>New:</b> cards that\nline up</h2><p><a href="b">b</a></p></section>
            <section><h2>No name</h2></section>
            <section id="untitled"><h3>Small</h3></section>
            <section id="linked"><h2>See <a href="c">c</a></h2></section></body></html>"""
        self.note("notes/0.221", "Much.", after=sections)
        self.run_it()
        page = self.read("notes/0.221/index.html")
        self.assertIn('<h2><a class="here" href="#css"><b>New:</b> cards that\nline up</a></h2>', page)
        self.assertEqual(page.count('class="here"'), 1)
        for once in ["<h2>No name</h2>", '<h2>See <a href="c">c</a></h2>', menu.TITLE_STYLE, menu.TITLE_SCRIPT]:
            self.assertEqual(page.count(once), 1)
        self.run_it()
        self.assertEqual(self.read("notes/0.221/index.html"), page)
        self.assertNotIn("copied", self.read("notes/0.219/index.html"))

    def test_every_page_has_the_menu_once(self):
        self.run_it("index.html")
        self.run_it()
        self.run_it()
        for file in self.site.rglob("index.html"):
            page = file.read_text(encoding="utf-8")
            self.assertEqual(page.count('<nav id="site-menu"'), 1, file)
            self.assertEqual(page.count("aria-current="), 1, file)
            self.assertEqual(page.count(f'<a href="{menu.GITHUB}" '), 1, file)
            up = "../" * len(file.relative_to(self.site).parts[1:]) or "./"
            front, code, playground = (page.index(text) for text in [f'<a href="{up}" title=', ">Code <svg", ">Playground</a>"])
            self.assertTrue(front < code < playground, file)
        self.assertIn('href="../../films/"', self.read("notes/0.219/index.html"))
        self.assertIn('<a href="../../notes/" aria-current="true">', self.read("notes/0.219/index.html"))
        self.assertIn('<a href="../films/" aria-current="true">', self.read("fireflies/index.html"))
        self.assertIn('<a href="../playground/" aria-current="page">Playground</a>', self.read("playground/index.html"))
        self.assertIn('aria-label="Ruin’s front page" aria-current="page">', self.read("index.html"))
        report = self.read("conform/index.html")
        self.assertLess(report.index(menu.END), report.index("<p>hello"))
        self.assertIn('const a = "<body>"', report)

    def test_the_film_changes_to_the_other_player_where_there_are_two(self):
        self.write("film/version.txt", "0.222.0\n")
        self.run_it()
        self.assertNotIn("film-version", self.read("film/index.html"))
        self.write("film/main/index.html", "<style></style></head>\n<body>\n<div id=player></div>")
        self.write("film/main/version.txt", "6ded0b5a4\n")
        self.run_it()
        self.run_it()
        for page, ways in [("film/", ['"./" selected>Ruin 0.222.0<', '"main/">Ruin main<']), ("film/main/", ['"../">Ruin 0.222.0<', '"./" selected>Ruin main<'])]:
            text = self.read(page + "index.html")
            for way in ways:
                self.assertIn(f"<option value={way}", text)
            self.assertEqual(text.count("<select"), 1)
            self.assertEqual(text.count('aria-checked="true"'), 1)
            self.assertIn("at 6ded0b5a4<", text)
        self.assertNotIn("film-version", self.read("fireflies/index.html"))

    def test_a_script_in_the_head_stays_before_the_menu(self):
        self.write("index.html", '<head><script>const a = "<body>"</script><style></style></head>\n<body>\n<a href="playground/#hud.rs">hello</a>')
        self.run_it()
        page = self.read("index.html")
        self.assertTrue(page.index("</script>") < page.index("\n<body>") < page.index(menu.START) < page.index("hello"))
        self.write("index.html", page.replace("playground/#hud.rs", "gone/#hud.rs"))
        self.assertIn("index.html: its link to gone/ leads nowhere", self.fails())

    def test_links_to_the_docs_once_they_are_there(self):
        self.run_it()
        self.assertNotIn(">Docs</a>", self.read("press/index.html"))
        for page in ["docs/", "docs/start/", "docs/main/", "docs/main/start/", "docs/0.222.0/", "docs/0.222.0/start/"]:
            self.write(page + "index.html", "<style></style></head>\n<body>\nhello")
        self.run_it()
        self.assertIn('<a href="../docs/">Docs</a>', self.read("press/index.html"))
        self.assertIn('<a href="../../docs/" aria-current="true">Docs</a>', self.read("docs/start/index.html"))

        for version in ("main", "0.222.0"):
            self.assertIn(f'<a href="../../../docs/{version}/" aria-current="true">Docs</a>', self.read(f"docs/{version}/start/index.html"))

    def test_leaves_the_phones_app_alone(self):
        app = "<style></style></head>\n<body>\ntill"
        self.write("cloud-phone/index.html", app)
        self.run_it()
        self.assertEqual(self.read("cloud-phone/index.html"), app)

    def test_fails_when_a_link_leads_nowhere(self):
        (self.site / "history/index.html").unlink()
        self.assertIn("notes/0.219/index.html: its link to ../../history/ leads nowhere", self.fails())

    def test_history_links_check_the_page_without_its_settings(self):
        link = "history/?setup=linux-x64@*&amp;measure=median_us"
        self.write("index.html", self.read("index.html") + f'<a href="{link}#detail-title">Version</a>')
        self.run_it()
        (self.site / "history/index.html").unlink()
        self.assertIn(f"index.html: its link to {link} leads nowhere", self.fails())

    def test_fails_when_a_note_lacks_what_the_list_shows(self):
        self.dated("notes/0.220", "2026-12-28", "2026-12-28")
        (self.site / "notes/0.220/media/cover.jpg").unlink()
        self.assertIn("isn't on the site", self.fails())
        self.note("notes/0.220", "Much.")
        self.assertIn("doesn't say when", self.fails())


if __name__ == "__main__":
    unittest.main()
