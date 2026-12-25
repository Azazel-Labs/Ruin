"""The counter: the same program whichever way `ruin` was made."""
import pathlib, sys, timeit
import ruin

page = ruin.Page(pathlib.Path(__file__).parent.parent.joinpath("counter.html").read_text())
page["count"] = 0

@page.handler
def add(step):
    page["count"] += step

page.update(320, 200)
before = page.draw()
page.click("add")
page.update(320, 200)
page.click("add")
page.update(320, 200)
after = page.draw()
assert page["count"] == 2, page["count"]
assert (after.width, after.height, len(after.pixels)) == (320, 200, 320 * 200 * 4)
assert before.pixels != after.pixels
try:
    page.update(320, 200)
    page["later"] = 1
except ruin.Error as e:
    print("raises", type(e).__name__, "-", e)

def frame(draw, at=[0]):
    at[0] += 1
    page["count"] = at[0]
    page.update(320, 200)
    if draw:
        page.draw()

for what, n, f in [("smallest call", 100_000, page.event_count),
                   ("set a value", 100_000, lambda: page.__setitem__("count", 3)),
                   ("frame, a number changed", 2000, lambda: frame(False)),
                   ("frame, drawn", 200, lambda: frame(True))]:
    print(f"| Python, {sys.argv[1]} | {what} | {min(timeit.repeat(f, number=n, repeat=7)) / n * 1e6:.2f} |")
