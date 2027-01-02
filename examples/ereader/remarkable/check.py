#!/usr/bin/env python3
"""Reads a book on an emulated reMarkable 2, by touch, and checks what the screen was told to do. It needs Docker,
Python's Pillow, the program built for it, and the emulator's image: the README has the commands.

    python3 examples/ereader/remarkable/check.py
"""
import emulator
from emulator import OUT, SIZE, sh

wrong = []


def check(what, true, said=""):
    print("ok  " if true else "FAIL", what, "" if true else f"\n     {said}", flush=True)
    if not true:
        wrong.append(what)


def ink(picture, box):
    """How many of a part's dots are dark, of 100."""
    part = picture.crop(tuple(round(b * s) for b, s in zip(box, SIZE * 2)))
    return 100 * sum(part.histogram()[:128]) / (part.width * part.height)


def main():
    sh("rm -f /home/root/ereader.kept")
    screen = emulator.Screen()
    app = emulator.open_app()

    def did(name, still=3.0):
        all_ = screen.refreshes(still)
        screen.image.save(OUT / f"{name}.png")
        return [how for how, _, _ in all_], all_

    how, _ = did("shelf", 6)
    check("the shelf comes with a flash", how[:1] == ["flash"], how)
    check("the covers are on it", 20 < ink(screen.image, (0.07, 0.12, 0.47, 0.44)) < 95)
    shelf = screen.image.copy()

    screen.tap(0.25 * SIZE[0], 0.3 * SIZE[1])
    how, _ = did("first")
    check("a book opens", how[-1:] in (["gray"], ["flash"]) and screen.image != shelf, how)
    check("with text on its page", 4 < ink(screen.image, (0.09, 0.3, 0.91, 0.9)) < 30)
    first = screen.image.copy()

    screen.tap(0.9 * SIZE[0], 0.5 * SIZE[1])
    how, refreshes = did("second")
    check("a tap turns the page", screen.image != first, how)
    check("in one refresh, with no flash", how == ["gray"], [r[:2] for r in refreshes])
    second = screen.image.copy()
    screen.swipe(0.3 * SIZE[0], 0.5 * SIZE[1], 0.7 * SIZE[0])
    did("first-again")
    check("a swipe turns it back", screen.image == first)
    screen.swipe(0.8 * SIZE[0], 0.5 * SIZE[1], 0.4 * SIZE[0])
    did("second-again")
    check("and another on again", screen.image == second)

    screen.tap(0.5 * SIZE[0], 0.5 * SIZE[1])
    how, _ = did("menu")
    check("a tap in the middle brings the menu", ink(screen.image, (0, 0.945, 1, 0.965)) != ink(second, (0, 0.945, 1, 0.965)))
    # A+, by the page's own layout, which the pretend screen of `cargo test` has too.
    larger = (0.72 * SIZE[0], 0.952 * SIZE[1])
    screen.finger("down", *larger)
    how, _ = did("pressed", 1.5)
    check("a pressed button answers in black and white first", how[:1] == ["quick"], how)
    screen.finger("up", *larger)
    how, _ = did("larger")
    check("and the letters are larger", screen.image != second and "gray" in how, how)

    turned = []
    screen.tap(0.9 * SIZE[0], 0.5 * SIZE[1])
    did("menu-gone")
    for _ in range(8):
        for x in (0.9, 0.1):
            screen.tap(x * SIZE[0], 0.5 * SIZE[1])
            turned += did("turned")[0]
    flashes = turned.count("flash")
    check("a flash clears the ghosts about every sixth page", 1 <= flashes <= 4, turned)

    screen.tap(0.5 * SIZE[0], 0.5 * SIZE[1])
    did("menu-again")
    screen.tap(0.15 * SIZE[0], 0.048 * SIZE[1])
    did("shelf-again")
    check("the shelf says how much was read", ink(screen.image, (0.07, 0.12, 0.47, 0.44)) > 20)
    screen.tap(0.87 * SIZE[0], 0.064 * SIZE[1])
    try:
        said, _ = app.communicate(timeout=20)
        check("Close ends it with nothing to say", app.returncode == 0 and not said.strip(), (app.returncode, said))
    except emulator.subprocess.TimeoutExpired:
        check("Close ends it", False, "it goes on")
        app.kill()
    kept = sh("cat /home/root/ereader.kept 2>&1 || true")
    check("and it kept the place", kept.splitlines()[:1] == ["3"], kept)
    if wrong:
        raise SystemExit(f"{len(wrong)} went wrong: " + "; ".join(wrong))


if __name__ == "__main__":
    emulator.start()
    try:
        main()
    finally:
        emulator.stop()
