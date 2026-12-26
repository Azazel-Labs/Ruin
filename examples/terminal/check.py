#!/usr/bin/env python3
"""Uses the sample in real terminals, as a person would, and checks what they show.

    cargo build && xvfb-run -a -s "-screen 0 1280x900x24" python3 check.py target/debug/noodles

It needs Linux with kitty, xterm, xdotool, ImageMagick's `import`, Pillow, and an SSH server on this machine that lets
this user in without a password. Each terminal shows the page in characters and in pixels: Kitty by its own graphics, and
xterm by Sixel. In each, the mouse picks a broth and the keys leave, and the shell must be back as it was. The pictures
go to target/check.
"""
import os
import subprocess
import sys
import time

from PIL import Image

OUT = "target/check"
MISO, NOODLES, NIGHT = (180, 112, 58), (255, 122, 89), (20, 18, 31)


def run(*command):
    return subprocess.run(command, check=True, capture_output=True, text=True).stdout.strip()


def near(a, b):
    return all(abs(x - y) < 14 for x, y in zip(a, b))


class Terminal:
    def __init__(self, name, command, program):
        self.name = name
        self.log = open(f"{OUT}/{name}.log", "w", encoding="utf-8")
        # The shell says how the terminal was before and after.
        shell = f"stty -a > {OUT}/before; {program}; stty -a > {OUT}/after; echo left; exec cat"
        self.process = subprocess.Popen([*command, "sh", "-c", shell], stdout=self.log, stderr=self.log)
        for _ in range(100):
            found = subprocess.run(["xdotool", "search", "--onlyvisible", "--name", "."], capture_output=True, text=True)
            if found.stdout.split():
                self.window = found.stdout.split()[-1]
                break
            time.sleep(0.1)
        else:
            raise AssertionError("no window")
        run("xdotool", "windowfocus", "--sync", self.window)

    def picture(self, what):
        path = f"{OUT}/{self.name}-{what}.png"
        run("import", "-window", self.window, path)
        return Image.open(path).convert("RGB")

    def until(self, what, right):
        """Looks until it's `right`, for as long as a busy machine may take."""
        for _ in range(60):
            picture = self.picture(what)
            if right(picture):
                print(f"{self.name}: {what}")
                return picture
            time.sleep(0.5)
        raise AssertionError(f"not {what}: see {OUT}/{self.name}-{what}.png")

    def close(self):
        self.process.terminate()
        self.process.wait()


def count(picture, color):
    return sum(n for n, c in picture.getcolors(1 << 24) if near(c, color))


def whole(picture):
    """Whether the page fills the window, its title at the top: a terminal that scrolled to show a picture's end has
    neither."""
    title = [y for y in range(picture.height) if any(near(picture.getpixel((x, y)), NOODLES) for x in range(0, 200, 3))]
    bottom = [picture.getpixel((x, picture.height - 4)) for x in (4, picture.width // 2, picture.width - 5)]
    return title and title[0] < picture.height * 0.08 and all(near(c, NIGHT) for c in bottom)


def use(t):
    page = t.until("open", whole)
    assert count(page, MISO) < 500, "it's Shoyu's soup at first"
    run("xdotool", "key", "--window", t.window, "Tab", "Right")
    t.until("miso", lambda p: count(p, MISO) > 2000 and whole(p))
    if t.name.endswith("cells"):
        # The first broth again: its row and column are the page's, and the window has nothing around them.
        columns, rows = 100, 32
        x, y = (54.5 / columns) * page.width, (7.5 / rows) * page.height
        run("xdotool", "mousemove", "--window", t.window, str(int(x)), str(int(y)), "click", "1")
        t.until("clicked", lambda p: count(p, MISO) < 500)
    run("xdotool", "key", "--window", t.window, "ctrl+c")
    t.until("left", lambda p: count(p, NOODLES) == 0 and count(p, NIGHT) < 2000)
    with open(f"{OUT}/before", encoding="utf-8") as before, open(f"{OUT}/after", encoding="utf-8") as after:
        assert before.read() == after.read(), "the shell has the terminal as it was"


def main():
    noodles = os.path.abspath(sys.argv[1])
    os.makedirs(OUT, exist_ok=True)
    kitty = ["kitty", "--config", "NONE", "-o", "remember_window_size=no", "-o", "initial_window_width=100c",
             "-o", "initial_window_height=32c", "-o", "window_padding_width=0", "-o", "font_size=10"]
    xterm = ["xterm", "-ti", "vt340", "-geometry", "100x32", "-b", "0", "-bw", "0", "-fa", "DejaVu Sans Mono", "-fs", "9",
             "-xrm", "XTerm*decTerminalID: vt340", "-xrm", "XTerm*numColorRegisters: 256",
             "-xrm", "XTerm*allowWindowOps: true", "+sb", "-e"]
    ssh = f"ssh -t -o StrictHostKeyChecking=no localhost {noodles}"
    failed = False
    for name, command, program in [
        ("kitty-cells", kitty, noodles),
        ("kitty-pixels", kitty, f"{noodles} --pixels"),
        ("kitty-ssh-cells", kitty, ssh),
        ("xterm-cells", xterm, noodles),
        ("xterm-pixels", xterm, f"{noodles} --pixels"),
    ]:
        terminal = Terminal(name, command, program)
        try:
            use(terminal)
        except AssertionError as e:
            print(f"{name}: {e}")
            failed = True
        terminal.close()
    sys.exit(failed)


main()
