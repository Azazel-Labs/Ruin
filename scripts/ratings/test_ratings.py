import json
import re
import tempfile
import unittest
import xml.etree.ElementTree as ElementTree
from datetime import datetime, timedelta, timezone
from pathlib import Path

import ratings

ROOT = Path(__file__).resolve().parents[2]
NOW = datetime(2027, 6, 1, tzinfo=timezone.utc)


def body(place="Windows", stars="4 stars: good, with rough edges", bad="Nothing"):
    """What GitHub writes for the form's answers."""
    return (f"### Where did you use Ruin?\n\n{place}\n\n### How did it go?\n\n{stars}\n\n"
            f"### What felt bad, or could be better?\n\n{bad}\n\n### Which version of Ruin?\n\n_No response_")


def issue(number, text, user=1, days=1, **changes):
    return {"number": number, "body": text, "labels": [{"name": "rating"}], "state": "open", "state_reason": None,
            "user": {"id": user, "login": f"user{user}", "type": "User"},
            "created_at": (NOW - timedelta(days=days)).strftime("%Y-%m-%dT%H:%M:%SZ")} | changes


def total(issues, place="windows"):
    found = ratings.count(issues, NOW)[place]
    return found["people"], found["stars"]


class Agree(unittest.TestCase):
    """The form, the script and the README name the same places and stars."""

    def test_form(self):
        form = (ROOT / ".github/ISSUE_TEMPLATE/rating.yml").read_text("utf-8")
        options = [line.strip()[2:].strip('"') for line in form.splitlines() if line.startswith("        - ")]
        self.assertEqual(options, [*ratings.PLACES.values(), *ratings.STARS])
        labels = re.findall(r"^      label: (.*)$", form, re.M)
        self.assertEqual(["### " + label for label in labels[:2]], [ratings.PLACE_QUESTION, ratings.STARS_QUESTION])
        self.assertIn("\nlabels: [rating]\n", form)

    def test_readme(self):
        self.assertIn(ratings.table(), (ROOT / "README.md").read_text("utf-8"))

    def test_places(self):
        self.assertEqual(len(ratings.PLACES), sum(map(len, ratings.GROUPS.values())))
        self.assertEqual(len(ratings.OPTIONS), len(ratings.PLACES) + len(ratings.OLD_OPTIONS))
        self.assertLessEqual(ratings.UNTRIED | set(ratings.OLD_OPTIONS.values()), set(ratings.PLACES))


class Count(unittest.TestCase):
    def test_newest_of_each_account_in_each_place(self):
        issues = [issue(1, body(stars="1 star: it didn't really work")), issue(2, body(stars="5 stars: great")),
                  issue(3, body(), user=2), issue(4, body(place="Godot"))]
        self.assertEqual(total(issues), (2, 9))
        self.assertEqual(total(issues[::-1]), (2, 9))
        self.assertEqual(total(issues, "godot"), (1, 4))
        self.assertEqual(total(issues, "unity"), (0, 0))

    def test_old_ones_drop_out(self):
        self.assertEqual(total([issue(1, body(), days=183)]), (1, 4))
        self.assertEqual(total([issue(1, body(), days=184)]), (0, 0))

    def test_what_the_form_asked_before_still_counts(self):
        # The form's options on December 24, 2026, when it was new.
        for place, option in {
                "windows": "Windows", "macos": "macOS", "linux": "Linux", "web": "Web browser on a computer",
                "web-phone": "Web browser on a phone or tablet", "unreal": "Unreal Engine", "unity": "Unity",
                "godot": "Godot", "bevy": "Bevy", "lumina": "Lumina", "c-api": "A custom engine, through the C API",
                "embedded": "Embedded Linux device"}.items():
            with self.subTest(option):
                self.assertEqual(total([issue(1, body(place=option))], place), (1, 4))
        # One account's old and new names for a place are the same place.
        both = [issue(1, body(place="A custom engine, through the C API")), issue(2, body(place="Your own engine"))]
        self.assertEqual(total(both, "c-api"), (1, 4))

    def test_only_people_s_ratings(self):
        ghost, bot = ({"id": 9, "login": login, "type": kind} for login, kind in [("ghost", "User"), ("a[bot]", "Bot")])
        for changes in [{"labels": []}, {"labels": [{"name": "rating"}, {"name": "invalid"}]}, {"pull_request": {}},
                        {"user": None}, {"user": ghost}, {"user": bot}]:
            with self.subTest(changes):
                self.assertEqual(total([issue(1, body()) | changes]), (0, 0))

    def test_windows_line_ends(self):
        self.assertEqual(total([issue(1, body().replace("\n", "\r\n"))]), (1, 4))

    def test_text_that_is_not_the_form_s(self):
        for text in [None, "", "hello", body(place="Commodore 64"), body(place="$(id)"), body(stars="500 stars"),
                     body(stars="5"), body(stars="-5 stars: great"), body(place="Windows\n\nLinux"), "x\n\n" + body(),
                     body(place='Windows"><script>alert(1)</script>'), body(stars="`curl evil`"), "### " * 10000]:
            with self.subTest(text and text[:60]):
                self.assertIsNone(ratings.answer(text))

    def test_free_text_cannot_answer_for_the_form(self):
        text = body(stars="1 star: it didn't really work", bad=body(stars="5 stars: great") + "\n::set-output name=x::y")
        self.assertEqual(total([issue(1, text)]), (1, 1))

    def test_nothing_typed_comes_out(self):
        evil = "EVIL $(rm -rf /) `x` </svg><script>\n::error::EVIL\ntotals=EVIL"
        issues = [issue(1, body(bad=evil), title=evil), issue(2, evil + body())]
        out = json.dumps(ratings.count(issues, NOW))
        self.assertNotIn("EVIL", out)
        self.assertNotIn("\n", out)
        self.assertEqual(ratings.settled(issues), [1])


class Settled(unittest.TestCase):
    def test_good_ones_close_once(self):
        issues = [issue(1, body()), issue(2, body(stars="3 stars: OK")), issue(3, body(stars="2 stars: frustrating")),
                  issue(4, body(), state="closed", state_reason="completed"), issue(5, body(), state_reason="reopened"),
                  issue(6, "not a rating")]
        self.assertEqual(ratings.settled(issues), [1, 2])


class Draw(unittest.TestCase):
    def test_words(self):
        self.assertEqual(ratings.words("windows", 0, 0, 0), ("", "", "Be the first"))
        self.assertEqual(ratings.words("windows", 1, 4, 1), ("4.0", "1 person", ""))
        self.assertEqual(ratings.words("windows", 1200, 5400, 1300), ("4.5", "1.2k people", ""))

    def test_a_place_nobody_has_tried_until_somebody_does(self):
        def words(*issues):
            return ratings.words("playdate", *ratings.checked(ratings.count(issues, NOW))["playdate"])
        self.assertEqual(words(), ("", "Not on a real one yet", "Got one?"))
        self.assertEqual(words(issue(1, body(place="Playdate"))), ("4.0", "1 person", ""))
        self.assertEqual(words(issue(1, body(place="Playdate"), days=300)), ("", "", "Rate it again"))

    def test_only_possible_totals(self):
        good = ratings.count([], NOW)
        ratings.checked(good)
        for people, stars, ever in [(1, 0, 1), (1, 6, 1), (-1, -3, 1), (True, 3, 1), ("1", 3, 1), (1, 4.5, 1), (0, 1, 1),
                                    ("<b>", 3, 1), (2, 6, 1), (0, 0, -1), (0, 0, "<b>"), (0, 0, True)]:
            with self.subTest((people, stars, ever)), self.assertRaises(ValueError):
                ratings.checked(good | {"windows": {"people": people, "stars": stars, "ever": ever}})
        with self.assertRaises(ValueError):
            ratings.checked(good | {"../../x": {"people": 1, "stars": 3, "ever": 1}})

    def test_pictures(self):
        with tempfile.TemporaryDirectory() as out:
            ratings.draw(ratings.count([issue(1, body())], NOW), Path(out))
            self.assertEqual({path.name for path in Path(out).iterdir()},
                             {"README.md", *(f"{place}{theme}.svg" for place in ratings.PLACES for theme in ("", "-dark"))})
            for path in Path(out).glob("*.svg"):
                ElementTree.parse(path)
            page = (Path(out) / "README.md").read_text("utf-8")
            self.assertIn("| Windows | 4.0 | 1 person |", page)
            self.assertIn("| Playdate |  | Not on a real one yet |", page)


if __name__ == "__main__":
    unittest.main()
