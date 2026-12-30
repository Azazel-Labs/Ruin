"""The Python package's tests: `python -m unittest discover crates/ruin-app/bindings/python`, once build.py has run.

With RUIN_TEST_WINDOW=1 they open a window too.
"""

import dataclasses
import enum
import gc
import os
import subprocess
import sys
import threading
import unittest
import warnings
import weakref

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

import ruin  # noqa: E402

SHOP = """<p id="gold">{{money(gold)}}</p>
<div id="list"><button data-for="item, i in shop" data-attr-id="item.name"
  data-on-activated="buy(i)">{{item.name}} </button></div>
<input id="name" data-value="name"> <input id="size" type="range" min="0" max="10" data-value="size">"""


@dataclasses.dataclass
class Item:
    name: str
    price: float


def shop() -> ruin.Page:
    page = ruin.Page(SHOP)
    page["gold"] = 25
    page["name"] = "Ada"
    page["size"] = 2.0
    page["shop"] = [Item("lamp", 12), Item("map", 4)]

    @page.function
    def money(n):
        return f"{n:,} g"

    @page.handler
    def buy(i):
        page["gold"] -= page["shop"].pop(i).price

    page.update(400, 300)
    return page


def run(program: str) -> subprocess.CompletedProcess:
    """Runs a program of its own: each can open one window, and how it ends is its own too."""
    path = os.path.dirname(os.path.dirname(ruin.__file__))
    env = {**os.environ, "PYTHONPATH": path}
    return subprocess.run([sys.executable, "-c", program], env=env, capture_output=True, text=True, timeout=60)


class Pages(unittest.TestCase):
    def setUp(self):
        # What's wrong with a page fails its test.
        caught = warnings.catch_warnings()
        caught.__enter__()
        self.addCleanup(caught.__exit__, None, None, None)
        warnings.simplefilter("error", ruin.PageWarning)

    def test_values_changed_in_place_are_shown(self):
        page = shop()
        self.assertEqual((page.text("gold"), page.text("list")), ("25 g", "lamp map "))
        self.assertTrue(page.click("map"))
        self.assertTrue(page.update(400, 300))
        self.assertEqual((page.text("gold"), page.text("list")), ("21 g", "lamp "))
        self.assertFalse(page.update(400, 300))
        page["shop"][0].name = "torch"
        page["shop"].append({"name": "rope", "price": 1})
        page.update(400, 300)
        self.assertEqual(page.text("list"), "torch rope ")

    def test_what_the_user_types_is_the_value(self):
        page = shop()
        page.click("name")
        page.press("End")
        self.assertTrue(page.type(" L"))
        page.update(400, 300)
        self.assertEqual(page["name"], "Ada L")
        page.click("size")
        page.update(400, 300)
        self.assertEqual((page["size"], type(page["size"])), (5.0, float))

    def test_python_values_of_every_kind(self):
        class Color(enum.Enum):
            RED = "red"

        class Player:
            def __init__(self):
                self.health, self._secret = 0.5, 1

            @property
            def percent(self):
                return self.health * 100

        page = ruin.Page(
            "<p id='a'>{{who.percent}} {{color}} {{pair}} {{none}}</p><p id='b' data-if='on'>on</p>"
            "<p id='c'><i data-for='n in squares'>{{n}},</i></p>"
        )
        page["who"], page["color"], page["pair"], page["none"] = Player(), Color.RED, (1, 2), None
        page["on"], page["squares"] = True, [n * n for n in range(4)]
        page.update(300, 100)
        self.assertEqual(page.text("a"), "50 red 2 ")
        self.assertEqual((page.text("b"), page.text("c")), ("on", "0,1,4,9,"))
        self.assertIn("who", page)
        with self.assertRaisesRegex(TypeError, "can't show a object"):
            page["who"] = object()

    def test_an_element_can_be_kept(self):
        page = ruin.Page(
            """<ul id="shop"><li data-for="item in shop" data-key="item.id">{{item.name}}</li></ul>
            <p id="note">Closed</p><input id="name" value="Ada"><input id="gift" type="checkbox">"""
        )
        page["shop"] = [{"id": 1, "name": "lamp"}, {"id": 2, "name": "map"}]
        row = page.row("shop", 2)
        self.assertFalse(row.exists)
        page.update(400, 300)
        top = row.rect.y
        page["shop"].reverse()
        page.update(400, 300)
        self.assertEqual((row.text, page.row("shop", 1.0).text), ("map", "lamp"))
        self.assertLess(row.rect.y, top)
        del page["shop"][0]
        page.update(400, 300)
        with self.assertRaisesRegex(ruin.NoElement, "'shop' has no row with the key '2'"):
            row.text

        note = page.element("note")
        note.text = "Open"
        note.append_html("<b id=hours> till 9</b>")
        self.assertEqual((note.text, page.text("note")), ("Open till 9",) * 2)
        page.element("hours").remove()
        self.assertEqual(note.text, "Open")
        self.assertTrue(note.set_class("late", True))
        self.assertFalse(note.set_class("late", True))
        self.assertTrue(note.has_class("late"))
        note.set_attribute("title", "Hours")
        self.assertEqual(note.attribute("title"), "Hours")
        note.set_attribute("title", None)
        self.assertIsNone(note.attribute("title"))
        note.set_style("width", "50px")
        page.update(400, 300)
        self.assertEqual(note.rect.width, 50)
        with self.assertRaisesRegex(ruin.Error, "widht"):
            note.set_style("widht", "50px")

        name, gift = page.element("name"), page.element("gift")
        name.value = "Bo"
        name.focus()
        self.assertEqual((name.value, name.is_focused, gift.is_focused), ("Bo", True, False))
        self.assertTrue(gift.click())
        self.assertIs(gift.checked, True)
        gift.checked = False
        self.assertEqual((gift.checked, note.checked, note.value), (False, None, None))
        with self.assertRaisesRegex(ruin.Error, "note"):
            note.checked = True
        self.assertEqual(repr(note), "<ruin.Element 'note'>")
        gift.scroll_into_view()

    def test_an_element_keeps_its_page(self):
        text = ruin.Page("<p id=a>Hi</p>").element("a")
        gc.collect()
        self.assertEqual(text.text, "Hi")

    def test_exceptions_come_out_where_the_page_is_used(self):
        page = ruin.Page("<p>{{half(n)}}</p><button id='b' data-on-activated='fail()'>Fail</button>")
        page["n"] = 4
        page.function("half")(lambda n: 1 / n)

        @page.handler
        def fail():
            raise RuntimeError("no luck")

        page.update(200, 100)
        page.click("b")
        with self.assertRaisesRegex(RuntimeError, "no luck"):
            page.update(200, 100)
        page["n"] = 0
        with self.assertRaises(ZeroDivisionError):
            page.update(200, 100)
        page["n"] = 1
        page.update(200, 100)

    def test_mistakes_say_what_they_are(self):
        page = shop()
        with self.assertRaisesRegex(ruin.NoElement, "'nowhere'"):
            page.click("nowhere")
        with self.assertRaisesRegex(ruin.Error, "`late`"):
            page["late"] = 1
        with self.assertRaisesRegex(ruin.Error, "nowhere.html"):
            ruin.open("nowhere.html")
        with self.assertRaisesRegex(ruin.Error, "gold"):
            ruin.Page("<p>{{gold}}</p>").update(100, 100)
        with self.assertRaisesRegex(ruin.PageWarning, "colour"):
            ruin.Page("<p style='colour: red'>Red</p>").update(100, 100)

    def test_a_page_stays_on_its_thread_and_takes_work_from_others(self):
        page = shop()
        errors = []

        def work():
            try:
                page.text("gold")
            except ruin.Error as e:
                errors.append(str(e))
            page.after(0, page.__setitem__, "gold", 1234)

        thread = threading.Thread(target=work)
        thread.start()
        thread.join()
        self.assertIn("thread", errors[0])
        page.after(3600, self.fail)
        page.update(400, 300)
        self.assertEqual(page.text("gold"), "1,234 g")

    def test_a_drawn_page_is_an_image(self):
        page = ruin.Page("<html style='background: #f00'></html>")
        page.update(6, 4, scale=2)
        image = page.draw()
        self.assertEqual((image.width, image.height, image.pixels), (6, 4, b"\xff\x00\x00\xff" * 24))
        self.assertEqual(image.png()[:8], b"\x89PNG\r\n\x1a\n")

    def test_a_page_let_go_is_freed(self):
        page = shop()
        gone = weakref.ref(page)
        del page
        gc.collect()
        self.assertIsNone(gone())

    @unittest.skipUnless(os.environ.get("RUIN_TEST_WINDOW"), "opens a window")
    def test_a_window_runs_the_page_until_it_closes(self):
        page = shop()
        steps = []

        def buy():
            steps.append(page.click("map"))
            page.after(0.05, look)

        def look():
            steps.append(page.text("gold"))
            threading.Timer(0.05, lambda: page.after(0, page.close)).start()

        page.after(0.05, buy)
        page.run("Shop", (400, 300))
        self.assertEqual(steps, [True, "21 g"])
        self.assertEqual(page["gold"], 21)
        with self.assertRaisesRegex(ruin.Error, "went with its window"):
            page.update(400, 300)
        with self.assertRaisesRegex(ruin.Error, "one window"):
            shop().run("Another")

    def test_a_program_ends_well_with_a_page_still_there(self):
        # As docs/python.md writes one: Python went first, and giving `a` back to it crashed on Windows.
        shown = """import ruin
page = ruin.Page("<p id='it'>{{a()}}</p>")
@page.function
def a(): return 1
page.update(99, 99)
"""
        threaded = "import threading\ndef other():\n" + "".join(f"    {line}\n" for line in shown.splitlines())
        for then, code in {
            "": 0,
            "it = page.element('it')\npage.me = page\n": 0,
            "import atexit\natexit.register(lambda: globals().pop('page'))\n": 0,
            "raise SystemExit(3)\n": 3,
        }.items():
            with self.subTest(then=then):
                ran = run(shown + then)
                self.assertEqual((ran.returncode, ran.stderr), (code, ""))
        with self.subTest("a page of another thread's"):
            ran = run(threaded + "thread = threading.Thread(target=other)\nthread.start()\nthread.join()\n")
            self.assertEqual((ran.returncode, ran.stderr), (0, ""))

    @unittest.skipUnless(os.environ.get("RUIN_TEST_WINDOW"), "opens a window")
    def test_a_program_ends_well_after_its_window(self):
        ran = run("""import ruin
page = ruin.Page("<p>{{a()}}</p>")
@page.function
def a(): return 1
page.after(0.05, page.close)
page.run()
""")
        self.assertEqual(ran.returncode, 0, ran.stderr)

    @unittest.skipUnless(os.environ.get("RUIN_TEST_WINDOW"), "opens a window")
    def test_an_exception_closes_the_window(self):
        ran = run("import ruin; page = ruin.Page('<p>Hi</p>'); page.after(0.05, lambda: 1 / 0); page.run()")
        self.assertEqual(ran.returncode, 1, ran.stderr)
        self.assertIn("ZeroDivisionError", ran.stderr)


if __name__ == "__main__":
    unittest.main()
