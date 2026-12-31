"""Films the garden's diary for the README on the same virtual phones as test.py: a finger opens it from the phone's
apps, turns the beans on and writes a note on the phone's keyboard. For each phone:

    ./run.sh phosh ../target/release/plot14 film.py          # then plasma-mobile
    python3 ../../../scripts/webp-anim.py out/film ../diary.webp --fps 30

The first leaves pictures of it alone in out/film-PHONE; once both are there, out/film has them side by side, each step
at the same time on both."""
import glob
import os
import shutil
import time

from PIL import Image, ImageDraw

import test

FPS = 30
KEYS = ("qwertyuiop", "asdfghjkl", "zxcvbnm")
# The keyboard's rows, from the top: the middle of the first key, how far apart they are, and how high the row is. Then
# the space bar, and where the app's icon is.
PLACES = {
    "phosh": {"rows": ((36, 72, 1270), (72, 72, 1310), (142, 72, 1350)), "space": (330, 1390), "icon": (268, 1055)},
    "plasma-mobile": {"rows": ((40, 71, 995), (78, 71, 1100), (147, 71, 1206)), "space": (360, 1311), "icon": (102, 702)},
}[test.PHONE]


class Film:
    def __init__(self, phone):
        self.phone = phone
        self.finger = None
        self.shots = []  # when, where the finger was, and the picture
        self.marks = []  # when each step begins
        shutil.rmtree("out/shots", ignore_errors=True)
        os.makedirs("out/shots")
        self.start = time.time()

    def now(self):
        return time.time() - self.start

    def shoot(self):
        now = self.now()
        time.sleep((int(now * FPS) + 1) / FPS - now)
        path = os.path.abspath(f"out/shots/{len(self.shots):05d}.ppm")
        self.shots.append((self.now(), self.finger, path))
        self.phone.ask("screendump", filename=path)

    def wait(self, seconds):
        end = time.time() + seconds
        while time.time() < end:
            self.shoot()

    def settle(self, least=0.4, most=6):
        """Films until the phone has nothing new to show."""
        self.wait(least)
        end = time.time() + most
        while time.time() < end:
            self.wait(0.3)
            last = [Image.open(path) for _, _, path in self.shots[-8:]]
            if all(test.ImageChops.difference(last[0], other).getbbox() is None for other in last[1:]):
                return

    def last(self):
        return Image.open(self.shots[-1][2]).convert("RGB")

    def wait_for(self, true):
        """Films until it's so of the last picture, and what comes of it."""
        end = time.time() + 15
        while time.time() < end:
            self.wait(0.2)
            if true(self.last()):
                break
        self.wait(1)

    def tap(self, at):
        self.finger = at
        self.phone.touch("begin", at)
        self.wait(0.1)
        self.phone.touch("end")
        self.finger = None

    def step(self):
        self.marks.append(self.now())

    def type(self, text):
        for letter in text:
            if letter == " ":
                at = PLACES["space"]
            else:
                first, apart, y = next(row for row, keys in zip(PLACES["rows"], KEYS) if letter in keys)
                at = (first + apart * next(keys for keys in KEYS if letter in keys).index(letter), y)
            self.tap(at)
            self.wait(0.35)

    def cut(self):
        """Its pictures with the finger drawn on them, and when each step begins, in frames."""
        folder = f"out/film-{test.PHONE}"
        shutil.rmtree(folder, ignore_errors=True)
        os.makedirs(folder)
        shot = 0
        for n in range(int(self.now() * FPS)):
            while shot + 1 < len(self.shots) and self.shots[shot + 1][0] <= n / FPS:
                shot += 1
            _, finger, path = self.shots[shot]
            picture = Image.open(path).convert("RGB")
            if finger:
                x, y = finger
                spot = Image.new("L", picture.size)
                ImageDraw.Draw(spot).ellipse((x - 34, y - 34, x + 34, y + 34), fill=110)
                picture.paste((90, 90, 90), mask=spot)
            picture.resize((360, 720), Image.LANCZOS).save(f"{folder}/{n:05d}.png")
        with open(f"{folder}/steps.txt", "w") as file:
            file.write(" ".join(str(round(mark * FPS)) for mark in self.marks))


def side_by_side():
    folders = ["out/film-phosh", "out/film-plasma-mobile"]
    if not all(os.path.exists(f"{folder}/steps.txt") for folder in folders):
        return
    shutil.rmtree("out/film", ignore_errors=True)
    os.makedirs("out/film")
    films = [sorted(glob.glob(f"{folder}/*.png")) for folder in folders]
    steps = [[*map(int, open(f"{folder}/steps.txt").read().split()), len(film)] for folder, film in zip(folders, films)]
    frame = 0
    for ends in zip(*(zip(marks, marks[1:]) for marks in steps)):
        for n in range(max(end - begin for begin, end in ends)):
            both = Image.new("RGB", (740, 720), "white")
            for i, (begin, end) in enumerate(ends):
                both.paste(Image.open(films[i][min(begin + n, end - 1)]), (i * 380, 0))
            both.save(f"out/film/{frame:05d}.png")
            frame += 1
    print(frame / FPS, "s in out/film")


def film(phone):
    test.set_up(phone)
    places = test.PLACES
    # The first time the app and the keyboard take seconds to come up. By then the phone has started everything, too, and
    # taken its notices away.
    test.open_app()
    test.until(lambda: test.is_page(phone.look("warm")), 20)
    phone.tap(*places["note"])
    time.sleep(10)
    test.sh("pkill plot14")
    time.sleep(3)
    # Plasma's apps are a swipe away. Phosh draws its whole screen again for one, which leaves out what the virtual GPU
    # missed.
    ups = [range(1200, 500, -40)] if test.PHONE == "plasma-mobile" else [range(1200, 900, -20), range(700, 1300, 40)]
    for up in ups:
        phone.touch("begin", (360, up[0]))
        for y in up:
            phone.touch("update", (360, y))
            time.sleep(0.015)
        phone.touch("end")
        time.sleep(3)
    phone.look("apps")
    f = Film(phone)
    f.step()
    f.wait(0.6)
    f.tap(PLACES["icon"])
    f.wait_for(lambda picture: test.is_page(picture))
    f.step()
    f.tap(places["beans"])
    f.settle(0.8)
    f.step()
    before = f.last()
    f.tap(places["note"])
    f.wait_for(lambda picture: test.differ(before, picture, test.KEYBOARD))
    f.step()
    f.type("peas are up")
    f.wait(0.5)
    f.step()
    f.tap(test.higher(places["add"], test.scrolled(before, f.last())))
    f.settle(1.5)
    f.step()
    f.wait(1.5)
    f.cut()
    side_by_side()


test.run(film)
