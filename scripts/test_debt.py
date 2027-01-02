"""Tests of scripts/debt.py, which lists the shortcuts the code admits to."""
import json
import pathlib
import subprocess
import tempfile
import unittest
from unittest import mock

import debt


def found(name, text, section):
    return [(f.line, f.what, f.until) for f in debt.look(name, text) if f.section == section]


class Marks(unittest.TestCase):
    def test_a_mark_goes_on_until_its_comment_ends(self):
        text = "fn a() {}\n// Says something.\n// DEBT(until wgpu 31 (or 32) is out): one line\n// and another.\n//\n// Apart.\nfn b() {}\n"
        self.assertEqual(found("a.rs", text, "debt"), [(3, "one line and another.", "wgpu 31 (or 32) is out")])

    def test_each_language_has_its_comments(self):
        for name, text in [
            ("a.rs", "let x = 1; // DEBT(until x): y"),
            ("a.cs", "/* DEBT(until x): y */"),
            ("a.py", "x = 1  # DEBT(until x): y"),
            ("a.yml", "a: it's # DEBT(until x): y"),
            ("a.lua", "-- DEBT(until x): y"),
            ("a.css", "/* DEBT(until x): y */"),
            ("a.html", "<!-- DEBT(until x): y -->"),
        ]:
            self.assertEqual(found(name, text, "debt"), [(1, "y", "x")], name)

    def test_one_that_does_not_say_until_when_is_listed_too(self):
        self.assertEqual(found("a.rs", "// DEBT: y", "debt"), [(1, "DEBT: y", None)])
        self.assertEqual(found("a.rs", "// DEBT(soon): y", "debt"), [(1, "DEBT(soon): y", None)])

    def test_what_is_no_comment_is_no_mark(self):
        text = "const DEBT: u32 = 1;\nlet a = \"// DEBT(until x): y\";\nlet b = r#\"\" // TODO \"#;\nlet c: &'static str = '\"'; // fine\n"
        self.assertEqual(debt.look("a.rs", text), [])

    def test_old_notes(self):
        self.assertEqual(found("a.rs", "f(false, // TODO: baselines\n  1);\n// more", "old"), [(1, "TODO: baselines", None)])


class TheRest(unittest.TestCase):
    def test_unfinished_code_but_not_what_is_quoted_or_told_of(self):
        text = "/// Not `todo!()`.\nfn a() { todo!() }\nlet q = parse_quote! { fn b() { todo!() } };\nfn c() { unimplemented!(\"d\") }\n"
        self.assertEqual([line for line, _, _ in found("a.rs", text, "unfinished")], [2, 4])

    def test_skipped_tests(self):
        text = '#[test]\n#[ignore = "needs a screen"]\nfn a() {}\n#[ignore]\nfn b() {}\n#[cfg_attr(not(all(unix, x)), ignore = "Unix")]\nfn c() {}\n'
        self.assertEqual(found("a.rs", text, "skipped"), [(2, "needs a screen", None), (4, "no reason given", None), (6, "Unix", None)])

    def test_failures_let_through(self):
        text = "jobs:\n  orca:\n    continue-on-error: true\n    steps:\n      - name: Build\n        continue-on-error: true\n      - uses: a\n        continue-on-error: false\n"
        self.assertEqual(
            [(line, what) for line, what, _ in found(".github/workflows/a.yml", text, "skipped")],
            [(3, "the job orca: continue-on-error: true"), (6, "Build: continue-on-error: true")],
        )

    def test_silenced_warnings(self):
        text = '#[allow(\n    dead_code,\n    unused,\n    reason = "it\'s (nearly) used"\n)]\nfn a() {}\n#[cfg_attr(not(feature = "x"), expect(unused_mut))]\nfn b() {}\n'
        self.assertEqual(
            [(line, what) for line, what, _ in found("a.rs", text, "silenced")], [(1, "dead_code, unused: it's (nearly) used"), (7, "unused_mut")]
        )
        self.assertEqual(found("a.py", "import a  # noqa: E402", "silenced"), [(1, "noqa: E402", None)])
        self.assertEqual(found("a/Cargo.toml", '[lints.clippy]\nstyle = "allow"\n', "silenced"), [(2, 'style = "allow"', None)])


class History(unittest.TestCase):
    def test_only_this_commits_own_history_has_to_be_whole(self):
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
            folder = pathlib.Path(folder)

            def git(*args):
                who = ("-c", "user.name=a", "-c", "user.email=a@example.com", "-c", "commit.gpgsign=false")
                subprocess.run(["git", *who, *args], cwd=folder, check=True, capture_output=True)

            git("init", "--quiet", "-b", "main", "from")
            for branch in ("main", "main", "film", "film"):
                git("-C", "from", "checkout", "--quiet", "-B", branch)
                git("-C", "from", "commit", "--quiet", "--allow-empty", "-m", "a")
            git("-C", "from", "checkout", "--quiet", "main")
            address = (folder / "from").as_uri()
            git("clone", "--quiet", "--single-branch", address, "whole")
            git("clone", "--quiet", "--depth", "1", address, "cut")
            with mock.patch.object(debt, "ROOT", folder / "whole"):
                self.assertFalse(debt.cut_short())
                git("-C", "whole", "fetch", "--quiet", "--depth", "1", address, "film")
                self.assertEqual(debt.git("rev-parse", "--is-shallow-repository").strip(), "true")
                self.assertFalse(debt.cut_short())
            with mock.patch.object(debt, "ROOT", folder / "cut"):
                self.assertTrue(debt.cut_short())


class Told(unittest.TestCase):
    items = [
        {"file": "a.rs", "line": 3, "section": "debt", "what": "a <b>", "until": None, "written": 0},
        {"file": "a.rs", "line": 9, "section": "silenced", "what": "dead_code: why", "until": None, "written": None},
    ]

    def test_as_text(self):
        text = debt.told(self.items, 86400 * 2)
        self.assertIn("a.rs:3  2 days  a <b> (doesn't say until when)", text)
        self.assertIn("a.rs:9  not committed  dead_code: why", text)

    def test_as_a_page(self):
        page = debt.page(self.items, "0123456789abcdef", 86400 * 2)
        self.assertIn("a &lt;b&gt;", page)
        self.assertIn("/blob/0123456789abcdef/a.rs#L3", page)
        self.assertIn("<summary>dead_code <span>1</span></summary>", page)
        self.assertIn("January 3, 1970", page)

    def test_the_old_address_leads_to_the_page(self):
        with tempfile.TemporaryDirectory() as site:
            debt.write(site, self.items, "0123456789abcdef", 86400 * 2)
            self.assertIn("a &lt;b&gt;", pathlib.Path(site, "tech-debt/index.html").read_text(encoding="utf-8"))
            self.assertIn('"../tech-debt/" + location.search + location.hash', pathlib.Path(site, "debt/index.html").read_text(encoding="utf-8"))
            for folder in ["tech-debt", "debt"]:
                self.assertEqual(json.loads(pathlib.Path(site, folder, "debt.json").read_text(encoding="utf-8"))["items"], self.items)


if __name__ == "__main__":
    unittest.main()
