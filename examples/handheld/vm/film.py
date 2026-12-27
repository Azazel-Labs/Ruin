"""Films the launcher for its README, in the same virtual machine as test.py: a look around, and three of the games,
played by what's here from what the screen shows. `run.sh ../target/release/handheld film.py` runs it, and out/film has
the pictures."""
import os
import shutil
import time

from machine import SIZE, run, set_up, start

FPS = 30
HEAD, BODY, FOOD, BALL = (0xB8, 0xF5, 0xD6), (0x46, 0xC9, 0x8B), (0xFF, 0x6B, 0x57), (0xF4, 0xF1, 0xEA)
# The board of the snake and of the bricks on this screen: its corner, its squares, and from one to the next.
LEFT, TOP, ACROSS, DOWN, STEP = 47, 55, 16, 12, 34.3
WAYS = {"Left": (-1, 0), "Right": (1, 0), "Up": (0, -1), "Down": (0, 1)}


class Film:
    def __init__(self, vm):
        self.vm = vm
        self.shots = []
        shutil.rmtree("out/shots", ignore_errors=True)
        os.makedirs("out/shots")
        self.start = time.time()

    def shoot(self):
        """Waits for the next picture's time and takes it."""
        now = time.time() - self.start
        time.sleep((int(now * FPS) + 1) / FPS - now)
        path = os.path.abspath(f"out/shots/{len(self.shots):05d}.ppm")
        self.shots.append((time.time() - self.start, path))
        self.vm.ask("screendump", filename=path)

    def wait(self, seconds):
        end = time.time() + seconds
        while time.time() < end:
            self.shoot()

    def press(self, button, seconds):
        """Presses it, and looks at what it does for so long."""
        self.vm.hold(button, True)
        self.wait(0.07)
        self.vm.hold(button, False)
        self.wait(seconds - 0.07)

    def squares(self):
        """The board's squares by the color in their middle: a list of places for each color there is."""
        with open(self.shots[-1][1], "rb") as file:
            pixels = file.read()[-SIZE[0] * SIZE[1] * 3:]
        found = {}
        for y in range(DOWN):
            for x in range(ACROSS):
                at = (int(TOP + (y + 0.5) * STEP - 1.5) * SIZE[0] + int(LEFT + (x + 0.5) * STEP - 1.5)) * 3
                found.setdefault(tuple(pixels[at:at + 3]), []).append((x, y))
        return found

    def cut(self):
        """The pictures in out/film, one for each moment, whether or not the machine kept up."""
        shutil.rmtree("out/film", ignore_errors=True)
        os.makedirs("out/film")
        times = [at for at, _ in self.shots]
        print(len(times), "pictures in", round(times[-1], 1), "s, the longest wait",
              round(max(b - a for a, b in zip(times, times[1:])), 3), "s")
        shot = 0
        for n in range(int(times[-1] * FPS)):
            while shot + 1 < len(times) and times[shot + 1] <= (n + 1) / FPS:
                shot += 1
            os.link(self.shots[shot][1], f"out/film/{n:05d}.ppm")


def way(head, food, taken):
    """The first turn of the shortest way there, or of any that's open."""
    reached, line = {head: None}, [head]
    for at in line:
        for name, (dx, dy) in WAYS.items():
            to = (at[0] + dx, at[1] + dy)
            if 0 <= to[0] < ACROSS and 0 <= to[1] < DOWN and to not in taken and to not in reached:
                reached[to] = reached[at] or name
                line.append(to)
    return reached.get(food) or next((name for name in reached.values() if name), None)


def play_snake(film, bites):
    eaten, at = -1, None
    while eaten < bites:
        film.shoot()
        seen = film.squares()
        if not seen.get(HEAD) or not seen.get(FOOD):
            continue
        if seen[FOOD] != at:
            eaten, at = eaten + 1, seen[FOOD]
        turn = way(seen[HEAD][0], seen[FOOD][0], set(seen.get(BODY, [])))
        if turn:
            film.vm.hold(turn, True)
            film.vm.hold(turn, False)


def play_bricks(film, seconds):
    held, end, last = None, time.time() + seconds, None
    while time.time() < end:
        film.shoot()
        seen = film.squares()
        if not seen.get(BALL) or not seen.get(HEAD):
            continue
        ball, bat = seen[BALL][0], [x for x, y in seen[HEAD] if y == DOWN - 1]
        going = 0 if last is None else (ball[0] > last) - (ball[0] < last)
        last = ball[0]
        # Under where it's going, a little to the side, so that it doesn't come back the same way.
        off = ball[0] + going - (bat[0] + 1)
        want = "Left" if off < 0 else "Right" if off > 1 else None
        if want != held:
            if held:
                film.vm.hold(held, False)
            if want:
                film.vm.hold(want, True)
            held = want
    if held:
        film.vm.hold(held, False)


def film(vm):
    set_up()
    vm.plug("handheld")
    start("/root/launcher/handheld")
    time.sleep(3)
    film = Film(vm)
    film.wait(1.0)
    film.press("Right", 0.8)
    film.press("Left", 0.8)
    film.press("A", 0.3)
    play_snake(film, 5)
    film.press("B", 1.0)
    film.press("R", 0.9)
    film.press("A", 0.7)
    for button in ["Left", "Down"] * 5 + ["Right", "Left", "Down", "Left", "Down", "Left"]:
        film.press(button, 0.27)
    film.wait(0.4)
    film.press("B", 0.9)
    film.press("Right", 0.6)
    film.press("Right", 0.8)
    film.press("L", 0.8)
    film.press("Right", 0.7)
    film.press("A", 0.3)
    play_bricks(film, 7)
    film.press("B", 0.9)
    film.press("Left", 1.0)
    film.cut()


run(film)
