"""Films the installer for the README, in the same virtual machine as test.py: from the console's sign-in prompt through
an installation and back to it. `run.sh ../target/release film.py` runs it, and out/film has the pictures."""
import os
import shutil
import subprocess
import time

import test

FPS = 30
test.SIZE = (1024, 640)
test.PAUSE = 0  # the pictures are the pauses
NEXT = (935, 585)


class Film:
    def __init__(self, vm):
        self.vm = vm
        self.at = (700, 330)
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

    def until(self, true, seconds=20):
        end = time.time() + seconds
        while not true():
            if time.time() > end:
                raise SystemExit("the page isn't what the film expects")
            self.shoot()

    def pixel(self, x, y):
        with open(self.shots[-1][1], "rb") as file:
            header = b"P6\n%d %d\n255\n" % test.SIZE
            assert file.read(len(header)) == header
            file.seek(len(header) + (y * test.SIZE[0] + x) * 3)
            return tuple(file.read(3))

    def go(self, x, y, seconds=0.7):
        """The mouse goes there as a hand moves it: slow, fast, slow."""
        (from_x, from_y), begin, part = self.at, time.time(), 0
        while part < 1:
            part = min(1, (time.time() - begin) / seconds)
            eased = part * part * (3 - 2 * part)
            self.vm.move(from_x + (x - from_x) * eased, from_y + (y - from_y) * eased)
            self.shoot()
        self.at = (x, y)

    def click(self, x, y, seconds=0.7):
        self.go(x, y, seconds)
        self.wait(0.15)
        for down in (True, False):
            self.vm.events({"type": "btn", "data": {"button": "left", "down": down}})
            self.wait(0.12)

    def type(self, codes):
        for code in codes.split():
            self.vm.key(*code.split("+"))
            self.wait(0.09)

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


def meanwhile(command):
    subprocess.Popen(["ssh", *test.SSH_OPTIONS, "-p", "2222", "root@127.0.0.1", command])


def film(vm):
    test.set_up()
    # The console as it is once the machine has started, with nothing more to say.
    test.sh("dmesg -n 1; systemctl start installer-worker; systemctl restart getty@tty1")
    time.sleep(3)
    vm.move(700, 330)
    f = Film(vm)
    f.wait(1.2)
    meanwhile("systemctl start installer")

    def blue():
        r, g, b = f.pixel(900, NEXT[1])
        return abs(r - 0x2B) < 24 and abs(g - 0x8F) < 24 and abs(b - 0xD6) < 24

    f.until(blue)
    f.wait(1)
    f.click(420, 237)
    f.wait(0.4)
    f.click(560, 428)
    f.type("shift+g r bracket_left minus e")
    f.wait(0.6)
    f.click(*NEXT)
    f.wait(0.5)
    f.click(410, 237)
    f.wait(0.3)
    f.click(*NEXT)
    f.wait(0.5)
    f.type("shift+y o equal e tab")
    f.wait(0.2)
    f.type("y o e tab")
    f.wait(0.2)
    f.type("h a r b o r 1 2")
    f.wait(0.4)
    f.click(935, 584, 0.1)
    f.wait(1.2)
    f.click(890, NEXT[1], 0.4)
    f.go(700, 420)
    f.until(blue)
    f.wait(0.8)
    # The console's sign-in prompt, which the installer had taken the place of.
    meanwhile("while pgrep -x installer; do sleep 0.05; done; systemctl start getty@tty1")
    f.click(*NEXT)
    f.wait(2.2)
    f.cut()


test.run(film)
