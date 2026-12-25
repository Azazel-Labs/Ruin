"""A shop in a window, its values in Python: docs/python.md explains it.

    python crates/ruin-app/bindings/python/build.py
    PYTHONPATH=crates/ruin-app/bindings/python python examples/python/shop.py

With --check it buys the lamp by itself, checks what the page says and closes, as CI runs it.
"""

import sys
from dataclasses import dataclass
from pathlib import Path

import ruin


@dataclass
class Item:
    name: str
    price: int


page = ruin.open(Path(__file__).parents[1] / "binding" / "shop.html")
page["name"] = "Ada"
page["gold"] = 25
page["shop"] = [Item("Lamp", 12), Item("Map", 40)]


@page.function
def money(gold):  # {{money(gold)}} shows what this returns.
    return f"{gold} g"


@page.handler
def buy(i):  # data-on-activated="buy(i)" calls this.
    item = page["shop"].pop(i)
    page["gold"] -= item.price


def press_buy():
    page.press("Tab")
    page.press("Enter")
    page.after(0.5, bought)


def bought():
    assert page.text("gold") == "You have 13 g", page.text("gold")
    assert "Lamp" not in page.text("shop"), page.text("shop")
    page.draw().save("shop.png")
    page.close()


if "--check" in sys.argv:
    page.after(0.5, press_buy)
page.run("Shop", size=(400, 300))
