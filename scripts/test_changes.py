"""Tests of scripts/changes.py: what notes become, and releases cut one after another in a repository made for it."""
import json, os, shutil, subprocess, tempfile, unittest

import changes
from changes import Repo, blocks, changelog, cut, next_version, problems, render, section, upgrades

# An engine integration's, which asks crates.io for Ruin.
ENGINE = """[dependencies]
ruin = { version = "0.5.0", features = ["bind"] }
other = { version = "0.5.0" }
[build-dependencies]
ruin = { version = "0.5.0" }
"""
CARGO = """\
[workspace.package]
# The version.
version = "0.5.0"
edition = "2024"

[workspace.dependencies]
ruin-css = { path = "crates/ruin-css", version = "0.5.0" }
png = "0.5.0"
"""
LOCK = """\
version = 4

[[package]]
name = "other"
version = "0.5.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "00"

[[package]]
name = "ruin"
version = "0.5.0"
dependencies = [
 "other",
 "ruin-css 0.5.0",
]

[[package]]
name = "ruin-css"
version = "0.0.0"

[[package]]
name = "ruin-css"
version = "0.5.0"
"""


class Notes(unittest.TestCase):
    def test_a_paragraph_becomes_a_wrapped_bullet(self):
        heads, items = render("fix", "word " * 40)
        self.assertEqual(heads, [])
        lines = items[0].split("\n")
        self.assertTrue(lines[0].startswith("- word") and lines[1].startswith("  word"))
        self.assertTrue(all(len(line) <= 120 for line in lines))

    def test_bullets_and_headlines_stay_as_written(self):
        heads, items = render("new", "**Pages glow.** Every\none of them.\n\n- One\n  more line\n- Two\n")
        self.assertEqual(heads, ["**Pages glow.** Every\none of them."])
        self.assertEqual(items, ["- One\n  more line", "- Two"])

    def test_a_breaking_paragraph_says_so(self):
        self.assertEqual(render("breaking", "The `x` option is gone.")[1], ["- Breaking: the `x` option is gone."])
        self.assertEqual(render("breaking", "`X` is gone.")[1], ["- Breaking: `X` is gone."])

    def test_problems(self):
        self.assertEqual(problems("a.fix.md", "Fine."), [])
        self.assertEqual(problems("a.breaking.md", "`X` is gone. <!-- upgrade: none, a compiler finds it -->"), [])
        self.assertEqual(problems("a.breaking.md", "`X` is gone.\n\n<!-- upgrade: code name ruin_x is ruin_y -->"), [])
        for line in ["", "<!-- upgrade: none -->"]:
            self.assertIn("`ruin upgrade`", problems("a.breaking.md", "`X` is gone. " + line)[0])
        for name, text in [("a.md", "x"), ("A b.fix.md", "x"), ("a.fix.md", "<!-- allow: speed -->"), ("a.fix.md", "# X"),
                           ("a.breaking.md", "X is gone."), ("a.breaking.md", "**Bold.** `X` only up here."),
                           ("a.fix.md", "- Breaking: `X` is gone.")]:
            self.assertTrue(problems(name, text), (name, text))

    def test_a_section_has_headlines_then_what_breaks(self):
        text = section({"b.fix.md": "Fixed.", "a.new.md": "**Big.**\n\nNew.", "z.breaking.md": "`X` is gone."})
        self.assertEqual(text, "**Big.**\n\n- Breaking: `X` is gone.\n- New.\n- Fixed.\n")
        self.assertEqual(section({"a.new.md": "**Big.**"}), "**Big.**\n")

    def test_what_a_type_gains_is_there(self):
        note = ("- Breaking: `StyleSheet` gains `scopes` and\n  `owner`, `Wide` gains `Revert`, `Part` and `Item` in `a::b` gain `Text`, and `Decl` the variants `X`.\n"
                "- Breaking: `paint::Mark` gains the field `ink`, its color (`None` keeps it).")
        self.assertEqual(changes.gained(note), {("StyleSheet", "scopes"), ("StyleSheet", "owner"), ("Wide", "Revert"), ("Part", "Text"), ("Item", "Text"), ("Mark", "ink")})
        code = "pub struct StyleSheet {\n    pub scopes: u8,\n    pub(crate) owner: u8,\n}\npub enum Wide {\n    Revert(u8),\n}\n"
        code += "pub enum Item {\n    Text,\n}\npub struct Mark<'a> {\n    // ink\n    pub style: &'a str,\n}\n"
        self.assertEqual([p.split(" (")[0] for p in changes.untrue({"a.breaking.md": note}, [code])], ["changes/a.breaking.md: `Mark` has no `ink`"])

    def test_what_a_note_allows_isnt_shown(self):
        self.assertEqual(changes.allowed({"a.fix.md": "Slower. <!-- allow: speed, web -->"}), {"speed", "web"})
        self.assertEqual(blocks("Slower. <!-- allow: speed -->"), ["Slower."])

    def test_what_a_note_tells_the_upgrade(self):
        note = "`-ruin-a` is `-ruin-b`.\n\n<!-- upgrade: css property\n  -ruin-a is -ruin-b -->\n<!-- upgrade: about files gd: see (a > b) -->\n"
        self.assertEqual(upgrades(note), (["css property -ruin-a is -ruin-b", "about files gd: see (a > b)"], []))
        self.assertEqual(upgrades("X. <!-- upgrade: none, it's a look -->"), ([], ["it's a look"]))
        self.assertEqual(blocks(note), ["`-ruin-a` is `-ruin-b`."])

    def test_versions(self):
        self.assertEqual(next_version("v0.5.3", ["fix"]), "0.5.4")
        self.assertEqual(next_version("v0.5.3", ["fix", "new"]), "0.6.0")
        self.assertEqual(next_version("0.5.3", ["breaking"]), "0.6.0")

    def test_a_stable_section_goes_where_its_version_does(self):
        old = "# Changelog\n\n## 0.5.0\n\n- Five.\n"
        new = changelog(old, "0.6.0", "- Six.\n", [("0.5.1", "\n- Patch.\n")])
        self.assertEqual(new, "# Changelog\n\n## 0.6.0\n\n- Six.\n\n## 0.5.1\n\n- Patch.\n\n## 0.5.0\n\n- Five.\n")


class Releases(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp()
        self.repo = Repo(self.root)
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.com")
        self.git("config", "core.autocrlf", "false")
        os.makedirs(os.path.join(self.root, "changes"))
        os.makedirs(os.path.join(self.root, "bench"))
        self.repo.write("changes/README.md", "How.\n")
        self.repo.write("Cargo.toml", CARGO)
        self.repo.write("Cargo.lock", LOCK)
        self.repo.write("bench/Cargo.lock", LOCK)
        self.repo.write("bench/Cargo.toml", ENGINE)
        self.repo.write("CHANGELOG.md", "# Changelog\n\n## 0.5.0\n\n- Five.\n")
        self.commit("Release 0.5.0")
        self.git("tag", "v0.5.0")

    def tearDown(self):
        shutil.rmtree(self.root, ignore_errors=True)

    def git(self, *args):
        return subprocess.run(["git", "-C", self.root, *args], check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, message):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)

    def note(self, name, text):
        self.repo.write(f"changes/{name}", text + "\n")
        self.commit(name)

    def release(self, tag=True):
        version = cut(self.repo)
        self.commit(f"Release {version}")
        if tag:
            self.git("tag", f"v{version}")
        return version

    def versions(self):
        return changes.SECTION.split(self.repo.read("CHANGELOG.md"))[1::2]

    def test_nothing_waits(self):
        self.assertIsNone(cut(self.repo))
        self.assertEqual(self.git("status", "--porcelain"), "")

    def test_a_release_moves_only_ruins_versions(self):
        self.note("a.fix.md", "Fixed.")
        self.assertEqual(self.release(), "0.5.1")
        self.assertEqual(self.repo.read("Cargo.toml"), CARGO.replace('0.5.0"\ned', '0.5.1"\ned').replace('0.5.0" }', '0.5.1" }'))
        self.assertEqual(self.repo.read("bench/Cargo.toml"), ENGINE.replace('ruin = { version = "0.5.0"', 'ruin = { version = "0.5.1"'))
        lock = self.repo.read("bench/Cargo.lock")
        self.assertEqual(lock, self.repo.read("Cargo.lock"))
        self.assertIn('name = "other"\nversion = "0.5.0"', lock)
        self.assertIn('name = "ruin"\nversion = "0.5.1"', lock)
        self.assertIn('"ruin-css 0.5.1"', lock)
        self.assertIn('name = "ruin-css"\nversion = "0.0.0"', lock)

    def test_a_shallow_checkout_tells_released_notes_by_the_versions_tag(self):
        self.note("a.fix.md", "Fixed.")
        self.release()
        self.note("b.fix.md", "Also fixed.")
        copy = os.path.join(self.root, "copy")
        self.git("clone", "--quiet", "--config", "core.autocrlf=false", "--depth=1", "--no-tags", f"file://{self.root}", copy)
        self.assertEqual(set(Repo(copy).waiting()), {"a.fix.md", "b.fix.md"})
        self.git("-C", copy, "fetch", "--quiet", "--depth=1", "origin", "refs/tags/v0.5.1:refs/tags/v0.5.1")
        self.assertEqual(set(Repo(copy).waiting()), {"b.fix.md"})

    def test_cutting_again_changes_nothing(self):
        self.note("a.fix.md", "Fixed.")
        self.release(tag=False)
        self.assertEqual(cut(self.repo), "0.5.1")
        self.assertEqual(self.git("status", "--porcelain"), "")

    def test_a_note_goes_away_after_its_release(self):
        self.note("a.fix.md", "Fixed.")
        self.release()
        self.assertIn("a.fix.md", self.repo.notes())
        self.assertIsNone(changes.plan(self.repo))
        self.note("b.new.md", "New.")
        self.assertEqual(self.release(), "0.6.0")
        self.assertEqual(list(self.repo.notes()), ["b.new.md"])
        self.assertIn("## 0.6.0\n\n- New.\n\n## 0.5.1\n\n- Fixed.\n\n## 0.5.0", self.repo.read("CHANGELOG.md"))

    def test_a_release_that_failed_is_cut_again_with_what_came_since(self):
        self.note("a.new.md", "New.")
        self.assertEqual(self.release(tag=False), "0.6.0")
        self.note("b.fix.md", "Fixed.")
        self.assertEqual(self.release(tag=False), "0.6.0")
        self.assertEqual(self.versions(), ["0.6.0", "0.5.0"])
        self.assertIn("- New.\n- Fixed.\n", self.repo.read("CHANGELOG.md"))

    def test_a_failed_patch_can_become_a_minor(self):
        self.note("a.fix.md", "Fixed.")
        self.assertEqual(self.release(tag=False), "0.5.1")
        self.note("b.new.md", "New.")
        self.assertEqual(self.release(tag=False), "0.6.0")
        self.assertEqual(self.versions(), ["0.6.0", "0.5.0"])

    def test_rules_go_with_their_release(self):
        head = "# Rules.\n"
        rule = "`{0}` is gone.\n\n<!-- upgrade: code name ruin_{0} is ruin_new_{0} -->"
        line = "code name ruin_{0} is ruin_new_{0}\n"
        os.makedirs(os.path.join(self.root, os.path.dirname(changes.RULES)))
        self.repo.write(changes.RULES, head + "## 0.4.0\nwith x\n")
        self.note("a.breaking.md", rule.format("a"))
        self.assertNotEqual(self.repo.rules(), self.repo.next_rules())
        self.repo.write(changes.RULES, self.repo.next_rules())
        self.assertEqual(self.repo.rules(), head + "## next\n" + line.format("a") + "## 0.4.0\nwith x\n")
        # A release that doesn't make it, and the one that does, with a change that came since.
        self.release(tag=False)
        self.assertEqual(self.repo.rules(), head + "## 0.6.0\n" + line.format("a") + "## 0.4.0\nwith x\n")
        self.note("b.breaking.md", rule.format("b"))
        self.assertIn("## next\n" + line.format("b") + "## 0.6.0\n", self.repo.next_rules())
        self.repo.write(changes.RULES, self.repo.next_rules())
        self.release()
        self.assertEqual(self.repo.rules(), head + "## 0.6.0\n" + line.format("a") + line.format("b") + "## 0.4.0\nwith x\n")
        self.assertEqual(self.repo.rules(), self.repo.next_rules())
        # The notes go, and the rules stay.
        self.note("c.fix.md", "Fixed.")
        self.assertEqual(self.release(), "0.6.1")
        self.assertEqual(self.repo.rules(), self.repo.next_rules())
        self.assertIn(line.format("b"), self.repo.rules())

    def test_a_release_keeps_the_rules_of_those_that_main_never_got(self):
        """Main has a release's notes, and its rules under `next`: what the release wrote stays on the release's commit."""
        head = "# Rules.\n"
        rule = "`{0}` is gone.\n\n<!-- upgrade: code name ruin_{0} is ruin_new_{0} -->"
        line = "code name ruin_{0} is ruin_new_{0}\n"
        os.makedirs(os.path.join(self.root, os.path.dirname(changes.RULES)))
        self.repo.write(changes.RULES, head + "## 0.4.0\nwith x\n")
        expected = "## 0.4.0\nwith x\n"
        for name, version in [("a", "0.6.0"), ("b", "0.7.0"), ("c", "0.8.0")]:
            self.note(f"{name}.breaking.md", rule.format(name))
            self.repo.write(changes.RULES, self.repo.next_rules())
            self.commit("Rules")
            main = self.git("rev-parse", "HEAD").strip()
            self.assertEqual(self.release(), version)
            expected = f"## {version}\n" + line.format(name) + expected
            self.assertEqual(self.repo.rules(), head + expected)
            self.git("reset", "-q", "--hard", main)

    def test_what_costs_more_is_listed_once(self):
        os.makedirs(os.path.join(self.root, "scripts/careful"))
        line = {"what": "web: ruin.wasm", "from": 1000, "to": 1050, "why": "Tables."}
        self.repo.write("scripts/careful/best.json", json.dumps({"raised": [line]}))
        self.note("a.new.md", "**Tables.**")
        self.release()
        said = "## 0.6.0\n\n**Tables.**\n\n- Costs more, on purpose: `ruin.wasm` (web) goes from 1,000 to 1,050, +5.0%. Tables.\n\n## 0.5.0"
        self.assertIn(said, self.repo.read("CHANGELOG.md"))
        line2 = {"what": "speed: hover (ruin)", "from": "0.5.0", "to": "0.6.0", "why": "It draws more."}
        self.repo.write("scripts/careful/best.json", json.dumps({"raised": [line, line2]}))
        self.note("b.fix.md", "Fixed.")
        self.release()
        said = "## 0.6.1\n\n- Fixed.\n- Costs more, on purpose: `hover (ruin)` may be slower than in 0.5.0. It draws more.\n\n## 0.6.0"
        self.assertIn(said, self.repo.read("CHANGELOG.md"))

    def test_an_urgent_fix_released_from_a_stable_branch(self):
        self.note("a.new.md", "New.")
        self.note("b.fix.md", "Urgent.")
        fix = self.git("rev-parse", "HEAD")
        self.git("switch", "-q", "-c", "stable/0.5", "v0.5.0")
        self.git("cherry-pick", fix)
        self.assertEqual(cut(self.repo, patch=True), "0.5.1")
        self.commit("Release 0.5.1")
        self.git("tag", "v0.5.1")
        self.git("switch", "-q", "main")
        # main's next release doesn't say it again, and its changelog has the patch's section.
        self.assertEqual(self.release(), "0.6.0")
        text = self.repo.read("CHANGELOG.md")
        self.assertIn("## 0.6.0\n\n- New.\n\n## 0.5.1\n\n- Urgent.\n\n## 0.5.0", text)


if __name__ == "__main__":
    unittest.main()
