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
<div id="list">{{for item, i in shop}}<button id="{{item.name}}"
  on:activated="{{buy(i)}}">{{item.name}} </button>{{/for}}</div>
<input id="name" value="{{name}}"> <input id="size" type="range" min="0" max="10" value="{{size}}">"""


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


BOOKS = """<ul id="list">{{for book, i in books}}<li><button id="{{'b' + i}}" on:activated="{{finish(book)}}">
{{label(book)}}</button><button id="{{'n' + i}}" on:activated="{{number(i, book.title)}}">N</button><button
id="{{'w' + i}}" on:activated="{{finish(book.writer)}}">W</button></li>{{/for}}</ul>"""


def books(*shown) -> tuple[ruin.Page, list]:
    """A page of these books, and what its handlers were given."""
    page, given = ruin.Page(BOOKS), []
    page["books"] = list(shown)
    page.function("label")(lambda book: book["title"] if isinstance(book, dict) else book.title)
    page.handler("finish")(given.append)
    page.handler("number")(lambda i, title: given.append((i, title)))
    page.update(600, 400)
    return page, given


@dataclasses.dataclass
class Book:
    title: str
    writer: object = None
    status: str = "to read"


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

    def test_one_place_in_a_list(self):
        page = ruin.Page(
            """<p id="all">{{bag.length}} {{bag[1].name}} {{bag[2].name ?? 'none'}} {{hero.bag[0]}}</p>
            <input id="n" value="{{bag[1].name}}"><button id="b" on:activated="{{take(bag[1])}}">Take</button>"""
        )
        lamp, rope, taken = {"name": "lamp"}, {"name": "rope"}, []
        page["bag"], page["hero"] = [lamp, rope], {"bag": ["map"]}

        @page.handler
        def take(item):
            taken.append(item)

        page.update(600, 400)
        self.assertEqual(page.text("all"), "2 rope none map")
        page.click("b")
        page.update(600, 400)
        self.assertIs(taken[0], rope)
        page.click("n")
        page.press("End")
        self.assertTrue(page.type("s"))
        page.update(600, 400)
        self.assertEqual((lamp["name"], rope["name"], page.text("all")), ("lamp", "ropes", "2 ropes none map"))

    def test_one_place_in_a_list_is_the_item_that_was_shown_there(self):
        for place in ("bag[0]", "hero.bag[0]"):
            for how in ("same", "reversed", "gone", "emptied"):
                with self.subTest(place=place, how=how):
                    page = ruin.Page(
                        f"""<input id="n" type="number" value="{{{{{place}.count}}}}">
                        <button id="b" on:activated="{{{{take({place})}}}}">Take</button>"""
                    )
                    axe, bow, taken = {"name": "axe", "count": 1}, {"name": "bow", "count": 2}, []
                    bag = [axe, bow]
                    page["bag"], page["hero"] = bag, {"bag": bag}
                    page.handler("take")(taken.append)
                    page.update(600, 400)
                    page.click("b")
                    page.click("n")
                    page.press("End")
                    self.assertTrue(page.type("8"))
                    if how == "reversed":
                        bag.reverse()
                    elif how == "gone":
                        bag.remove(axe)
                    elif how == "emptied":
                        bag.clear()
                    page.update(600, 400)
                    there = how in ("same", "reversed")
                    self.assertEqual((axe["count"], bow["count"]), (18 if there else 1, 2))
                    self.assertEqual([item["name"] for item in taken], ["axe"] if there else [])

    def test_what_the_user_types_in_an_item_is_in_your_own_object(self):
        class Kind(enum.Enum):
            TOOL = "tool"
            GIFT = "gift"

        @dataclasses.dataclass
        class Item:
            name: str
            weight: float
            kind: Kind = Kind.TOOL

        page = ruin.Page(
            """{{for it, i in bag key it.name}}<p><input id="{{'n' + i}}" value="{{it.name}}">
            <input id="{{'w' + i}}" type="number" step="any" value="{{it.weight}}"><input id="{{'k' + i}}" value="{{it.kind}}"></p>{{/for}}
            {{for n, i in numbers}}<input id="{{'m' + i}}" type="number" value="{{n}}">{{/for}}
            <input id="hero" value="{{hero.maker.name}}">{{for b in hero.bag}}<input id="second" value="{{b}}">{{/for}}
            <p id="all">{{for it in bag}}{{it.name}} {{it.weight}};{{/for}}</p>"""
        )
        lamp, rope = Item("lamp", 1.0), {"name": "rope", "weight": 3, "kind": "tool"}
        bag, numbers, hero = [lamp, rope], [7, 8], {"maker": Item("Bo", 0), "bag": ["map"]}
        page["bag"], page["numbers"], page["hero"] = bag, numbers, hero
        page.update(600, 400)

        def type_in(id, text):
            page.click(id)
            page.press("End")
            self.assertTrue(page.type(text))

        type_in("w0", "2")
        # Two letters, in what its key reads.
        type_in("n1", "e")
        type_in("n1", "s")
        type_in("m1", "0")
        type_in("hero", "b")
        type_in("second", "s")
        # It's the item that was drawn, wherever it is by now.
        bag.reverse()
        page.update(600, 400)
        self.assertEqual((lamp.weight, type(lamp.weight), rope["name"], numbers), (12.0, float, "ropees", [7, 80]))
        self.assertEqual((hero["maker"].name, hero["bag"]), ("Bob", ["maps"]))
        self.assertIs(page["bag"], bag)
        self.assertEqual(page.text("all"), "ropees 3;lamp 12;")
        # What you make of it is what's shown.
        type_in("w0", "1")
        page.update(600, 400)
        self.assertEqual((rope["weight"], type(rope["weight"])), (31, int))
        rope["weight"] = 30
        page.update(600, 400)
        self.assertEqual(page.text("all"), "ropees 30;lamp 12;")
        # An item that's gone isn't there to change, and the one in its place is another.
        type_in("w1", "9")
        bag[1] = Item("bell", 1.0)
        page.update(600, 400)
        self.assertEqual((lamp.weight, bag[1].weight), (12.0, 1.0))
        # An enum's value is its member.
        lamp.kind = Kind.TOOL
        page.element("k1").focus()
        page.press("a", ctrl=True)
        page.type("gift")
        page.update(600, 400)
        self.assertIs(bag[1].kind, Kind.GIFT)

    def test_a_list_in_a_list_is_your_own_too(self):
        markup = """{{for h in heroes%s}}<div>{{for i, row in h.bag%s}}<input id="{{h.name + '-' + i.name}}" type="number"
            value="{{i.count}}"><button id="{{'drop-' + h.name + '-' + i.name}}" on:activated="{{drop(i, row)}}"></button>{{/for}}
            {{for n, row in h.luck}}<input id="{{h.name + '-luck-' + row}}" type="number" value="{{n}}">{{/for}}</div>{{/for}}"""

        def change(how, heroes, bag, axe):
            if how == "reversed":
                bag.reverse()
            elif how == "both reversed":
                bag.reverse()
                heroes.reverse()
            elif how == "gone":
                bag.remove(axe)
            elif how == "emptied":
                bag.clear()

        for keys in ("", ""), (" key h.name", " key i.name"):
            for how in "as it was", "reversed", "both reversed", "gone", "emptied":
                with self.subTest(how=how, keys=keys), warnings.catch_warnings():
                    warnings.simplefilter("error")
                    page, dropped = ruin.Page(markup % keys), []
                    mine, others = ([{"name": n, "count": c} for n, c in (("axe", 1), ("bow", 2), ("cup", 3))] for _ in range(2))
                    ada = {"name": "Ada", "bag": mine, "luck": [4, 5]}
                    heroes, axe = [ada, {"name": "Bo", "bag": others, "luck": [6]}], mine[0]
                    page["heroes"] = heroes

                    @page.handler
                    def drop(item, row):
                        dropped.append((item, row))

                    page.update(600, 400)
                    page.click("drop-Ada-axe")
                    for id, text in ("Ada-axe", "7"), ("Ada-luck-1", "9"):
                        page.click(id)
                        page.press("End")
                        self.assertTrue(page.type(text))
                    change(how, heroes, mine, axe)
                    page.update(600, 400)
                    gone = how in ("gone", "emptied")
                    self.assertEqual(axe["count"], 1 if gone else 17)
                    self.assertEqual([i["count"] for i in mine if i is not axe], {"emptied": [], "gone": [2, 3], "as it was": [2, 3]}.get(how, [3, 2]))
                    self.assertEqual([i["count"] for i in others], [1, 2, 3])
                    self.assertEqual(ada["luck"], [4, 59])
                    self.assertEqual([row for _, row in dropped], [] if gone else [0 if how == "as it was" else 2])
                    self.assertTrue(all(item is axe for item, _ in dropped))

    def test_what_cant_be_typed_in_says_so(self):
        frozen = dataclasses.make_dataclass("Item", ["name"], frozen=True)("lamp")
        for bag in [frozen], ("lamp",):
            with self.subTest(type(bag[0]).__name__):
                shown = "it.name" if bag[0] is frozen else "it"
                page = ruin.Page(f"{{{{for it in bag}}}}<input id='n' value='{{{{{shown}}}}}'>{{{{/for}}}}")
                page["bag"] = bag
                page.update(300, 200)
                page.click("n")
                page.press("End")
                page.type("s")
                with self.assertRaisesRegex(ruin.PageWarning, "what's typed in `bag.*` can't be kept: "):
                    page.update(300, 200)
                page.update(300, 200)
                self.assertEqual(page.element("n").value, "lamp")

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
            "<p id='a'>{{who.percent}} {{color}} {{pair}} {{none}}</p>{{if on}}<p id='b'>on</p>{{/if}}"
            "<p id='c'>{{for n in squares}}<i>{{n}},</i>{{/for}}</p>"
        )
        page["who"], page["color"], page["pair"], page["none"] = Player(), Color.RED, (1, 2), None
        page["on"], page["squares"] = True, [n * n for n in range(4)]
        page.update(300, 100)
        self.assertEqual(page.text("a"), "50 red 2 ")
        self.assertEqual((page.text("b"), page.text("c")), ("on", "0,1,4,9,"))
        self.assertIn("who", page)
        with self.assertRaisesRegex(TypeError, "can't show a object"):
            page["who"] = object()

    def test_a_handler_is_given_your_own_object(self):
        class Plain:
            def __init__(self, title):
                self.title, self.writer, self._pages = title, {"name": "Ada"}, 300

        kinds = Book("Emma", Plain("Ada")), {"title": "Emma", "writer": Plain("Ada")}, Plain("Emma")
        for book in kinds:
            with self.subTest(type(book).__name__):
                page, given = books(Book("Ulysses"), book)
                page.click("b1")
                page.click("w1")
                page.update(600, 400)
                self.assertIs(given[0], book)
                self.assertIs(given[1], book["writer"] if isinstance(book, dict) else book.writer)

    def test_what_a_handler_changes_in_an_item_is_shown(self):
        for book in Book("Emma"), {"title": "Emma"}:
            with self.subTest(type(book).__name__):
                page = ruin.Page("{{for b in books}}<button id='it' on:activated='{{rename(b)}}'>{{b.title}}</button>{{/for}}")
                page["books"] = [book]

                @page.handler
                def rename(book):
                    if isinstance(book, dict):
                        book["title"] = "Persuasion"
                    else:
                        book.title = "Persuasion"

                page.update(300, 200)
                page.click("it")
                self.assertTrue(page.update(300, 200))
                self.assertEqual(page.text("it"), "Persuasion")

    def test_a_press_is_for_what_was_drawn(self):
        # Two that are equal stay two.
        one, twin, other = Book("Emma"), Book("Emma"), Book("Ulysses")
        page, given = books(one, twin, other)
        page.click("b1")
        page["books"].reverse()
        page.update(600, 400)
        self.assertIs(given.pop(), twin)
        # The rows are other, twin, one now. The list changes after the press: the row is where the book is by then.
        page.click("n2")
        page.click("b0")
        page["books"] = [one, twin]
        page.update(600, 400)
        self.assertEqual(given, [(0, "Emma")])  # Nothing is called for `other`, which is gone.
        given.clear()
        # A twin isn't the one that's gone.
        page.click("b0")
        del page["books"][0]
        page.update(600, 400)
        self.assertEqual(given, [])

    def test_a_handler_before_may_have_taken_the_item(self):
        page = shop()
        page.click("lamp")
        page.click("lamp")
        page.click("map")
        page.update(400, 300)
        self.assertEqual((page["gold"], page["shop"]), (25 - 12 - 4, []))

    def test_an_item_of_a_list_made_anew_is_the_new_one(self):
        page, given = books(Book("Emma"), Book("Ulysses"))
        page.click("b1")
        page.click("n1")
        anew = page["books"] = [Book("Dune"), Book("Emma"), Book("Ulysses")]
        page.update(600, 400)
        self.assertIs(given[0], anew[2])
        self.assertEqual(given[1], (2, "Ulysses"))
        # The page looks the same, and is of other objects.
        again = page["books"] = [Book("Dune"), Book("Emma"), Book("Ulysses")]
        self.assertFalse(page.update(600, 400))
        page.click("b0")
        page["books"].pop()
        page.update(600, 400)
        self.assertIs(given[2], again[0])
        # It isn't made anew while it has some of its own books, so what looks like one that's gone is another.
        for anew in [Book("Dune"), again[1]], [again[1], Book("Dune")]:
            page["books"] = again
            page.update(600, 400)
            page.click("b0")
            page.click("n0")
            page["books"] = anew
            page.update(600, 400)
        self.assertEqual(len(given), 3)

    def test_a_key_says_which_item_was_pressed(self):
        @dataclasses.dataclass
        class Item:
            id: int
            name: str
            price: int
            kind: str = "tool"

        def got(key, change, shown, kind):
            """What the handlers get for the item drawn last, when the list changes after the press."""
            page, given = ruin.Page(
                f"""{{{{for item, i in shop{key}}}}}<p><button id="{{{{'b' + i}}}}" on:activated="{{{{buy(item)}}}}">B</button>
                <button id="{{{{'n' + i}}}}" on:activated="{{{{number(i)}}}}">N</button></p>{{{{/for}}}}"""
            ), []
            page["shop"] = [kind(item) for item in (Item(1, "Lamp", 12), Item(2, "Rope", 5))[-shown:]]
            page.handler("buy")(given.append)
            page.handler("number")(given.append)
            page.function("slug")(lambda item: (item["name"] if isinstance(item, dict) else item.name).lower())
            page.update(400, 300)
            page.click(f"b{shown - 1}")
            page.click(f"n{shown - 1}")
            page["shop"] = change(page["shop"], lambda *of: kind(Item(*of)))
            page.update(400, 300)
            if not given:
                return None
            item, i = given
            self.assertIs(item, page["shop"][i])
            return item["name"] if isinstance(item, dict) else item.name

        def changed(**to):
            def change(shop, item):
                (shop[-1] if isinstance(shop[-1], dict) else vars(shop[-1])).update(to)
                return shop

            return change

        changes = [
            # What changes, of how many items, and what the handlers get with a key, without one, and with one
            # that a function makes of the whole item: that goes by the object, or by one that's the same in all.
            (lambda shop, item: [*shop[:-1], item(9, "Poison", 5)], 2, None, None, None),
            (lambda shop, item: [*shop[:-1], item(2, "Rope", 4)], 2, "Rope", None, None),
            (lambda shop, item: [item(2, "Cord", 9, "gift"), *shop[:-1]], 2, "Cord", None, None),
            (lambda shop, item: [item(1, "Lamp", 11), item(2, "Rope", 4)], 2, "Rope", "Rope", None),
            (lambda shop, item: [item(1, "Lamp", 12), item(2, "Rope", 5)], 2, "Rope", "Rope", "Rope"),
            (lambda shop, item: shop[:-1], 2, None, None, None),
            (changed(price=4, kind="gift"), 2, "Rope", "Rope", "Rope"),
            # All of it is new, so without a key one that's like it can only be taken for it.
            (lambda shop, item: [item(9, "Poison", 5)], 1, None, "Poison", None),
            (lambda shop, item: [item(2, "Rope", 4)], 1, "Rope", "Rope", None),
            (lambda shop, item: [item(2, "Cord", 9, "gift")], 1, "Cord", None, None),
            # An object that's used again for another item.
            (changed(id=9, name="Poison"), 2, None, "Poison", "Poison"),
        ]
        for i, (change, shown, *expected) in enumerate(changes):
            for kind in (lambda item: item), (lambda item: dict(vars(item))):
                for key, name in zip((' key item.id', "", ' key slug(item)'), expected):
                    with self.subTest(change=i, key=key, kind=type(kind(Item(1, "", 0))).__name__):
                        self.assertEqual(got(key, change, shown, kind), name)

    def test_a_key_that_a_function_makes_keeps_what_was_pressed(self):
        def got(key, change, assigned):
            page, given = ruin.Page(
                f"""{{{{for item, i in shop{key}}}}}<p><button id="{{{{'b' + i}}}}" on:activated="{{{{buy(item.id)}}}}">B</button>
                <button id="{{{{'n' + i}}}}" on:activated="{{{{buy(item)}}}}">N</button></p>{{{{/for}}}}"""
            ), []
            shop = page["shop"] = [{"id": i, "name": name} for i, name in enumerate(("Lamp", "Rope", "Map"), 1)]
            page.handler("buy")(given.append)
            page.function("slug")(lambda item: item["name"].lower())
            page.update(400, 300)
            page.click("b1")
            page.click("n1")
            change(shop)
            if assigned:
                page["shop"] = list(shop)
            page.update(400, 300)
            return [item["id"] if isinstance(item, dict) else item for item in given]

        changes = [
            (lambda shop: None, [2, 2]),
            (lambda shop: shop.pop(0), [2, 2]),
            (lambda shop: shop.insert(1, shop.pop()), [2, 2]),
            (lambda shop: shop.insert(0, {"id": 4, "name": "Bell"}), [2, 2]),
            (lambda shop: shop[1].update(name="Cord"), [2, 2]),
            # What has gone is still what was pressed, for a handler that's given its number alone.
            (lambda shop: shop.pop(1), [2]),
        ]
        for i, (change, expected) in enumerate(changes):
            for key in ' key slug(item)', ' key item.id', "":
                for assigned in False, True:
                    with self.subTest(change=i, key=key, assigned=assigned):
                        self.assertEqual(got(key, change, assigned), expected)

    def test_whole_values_and_plain_ones(self):
        class Color(enum.Enum):
            RED = "red"

        page, given = ruin.Page(
            """<button id="a" on:activated="{{tell(list, hero, hero.bag, hero.name, gold)}}">A</button>
            {{for n, i in list}}<button id="{{'n' + i}}" on:activated="{{tell(n, i)}}">N</button>{{/for}}
            {{for c in colors}}<button id="c" on:activated="{{tell(c, 1.5, gold * 2, 'x', pick(hero), none)}}">C</button>{{/for}}"""
        ), []
        page["list"], page["gold"], page["colors"], page["none"] = [10, 20.0, 30], 4, (Color.RED,), None
        page["hero"] = {"name": "Ada", "bag": ["rope"]}
        seen = []
        page.function("pick")(lambda hero: seen.append(hero) or "it")
        page.handler("tell")(lambda *all: given.append(all))
        page.update(300, 200)
        page.click("a")
        page.update(300, 200)
        self.assertIs(given[0][0], page["list"])
        self.assertIs(given[0][1], page["hero"])
        self.assertIs(given[0][2], page["hero"]["bag"])
        self.assertEqual(given[0][3:], ("Ada", 4))
        page.click("n2")
        page["list"].pop(0)
        page.click("c")
        page.update(300, 200)
        self.assertEqual(given[1:], [(30, 1), ("red", 1.5, 8, "x", "it", None)])
        self.assertIs(seen[-1], page["hero"])

    def test_what_is_used_up_as_it_is_shown_is_given_as_a_list(self):
        class Tagged:
            tags = property(lambda self: (t for t in ("a", "b")))

        page, given = ruin.Page("<button id='a' on:activated='{{tell(it.tags)}}'>{{count(it.tags)}}</button>"), []
        page["it"] = Tagged()
        page.function("count")(len)
        page.handler("tell")(given.append)
        page.update(300, 200)
        page.click("a")
        page.update(300, 200)
        self.assertEqual((page.text("a"), given), ("2", [["a", "b"]]))

    def test_an_element_can_be_kept(self):
        page = ruin.Page(
            """<ul id="shop">{{for item in shop key item.id}}<li>{{item.name}}</li>{{/for}}</ul>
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
        page = ruin.Page("<p>{{half(n)}}</p><button id='b' on:activated='{{fail()}}'>Fail</button>")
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
        # As a function that Ruin has must not be what keeps it.
        page["shop"][0]._page = page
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
