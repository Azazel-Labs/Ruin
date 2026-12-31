"""Plays the launcher in a virtual machine as its owner would, with a handheld's buttons, and looks at what the screen
shows. run.sh starts it."""
import sys
import time

from PIL import ImageChops

from machine import run, set_up, sh, start, until

# What's behind each page: the menu has the color of the game that's picked.
SNAKE, BRICKS, MERGE, GAME = (0x0F, 0x22, 0x19), (0x2A, 0x1A, 0x10), (0x26, 0x12, 0x2B), (0x17, 0x15, 0x1F)
PAGE = "pgrep -f '^/root/launcher/handheld --page'"
FOOT = (0, 430, 640, 480)

failed = []


def check(what, right, saw=""):
    print("ok  " if right else "FAIL", what, "" if right else f"\n     {saw}", flush=True)
    if not right:
        failed.append(what)


def shows(vm, color, name):
    """Waits until the screen has that color behind the page."""
    def near():
        return all(abs(a - b) < 8 for a, b in zip(vm.look(name).getpixel((4, 300)), color, strict=True))

    right = until(near)
    return right, vm.look(name).getpixel((4, 300))


def differ(a, b, box=(0, 0, 640, 480)):
    return ImageChops.difference(a.crop(box), b.crop(box)).getbbox() is not None


def two_pictures():
    """Starts the screen's driver again with room for two pictures, as handhelds have."""
    sh("for c in /sys/class/vtconsole/vtcon*; do grep -q 'frame buffer' $c/name && echo 0 > $c/bind; done; "
       "modprobe -r virtio_gpu; modprobe -r drm_kms_helper; modprobe drm_kms_helper drm_fbdev_overalloc=200; "
       "modprobe virtio_gpu")
    until(lambda: sh("cat /sys/class/graphics/fb0/virtual_size") == "640,960")
    return sh("cat /sys/class/graphics/fb0/virtual_size")


def test(vm):
    set_up()
    sh("printf '#!/bin/sh\\necho played >> /root/played\\npgrep -fc -- --page >> /root/played\\nsleep 3\\n' "
       "> '/root/games/Ports/Night Train.sh'")
    print("the screen has room for", sh("cat /sys/class/graphics/fb0/virtual_size"), "with one picture")
    vm.plug("handheld")
    launcher = start("/root/launcher/handheld /root/games")
    check("the games come on the screen", *shows(vm, SNAKE, "one-picture"))
    vm.press("Start")
    check("Start ends it", until(lambda: launcher.poll() is not None), sh("ps aux | grep handheld"))
    check("without an error", launcher.returncode == 0, launcher.stdout.read())
    check("the console has the screen back", not shows_page(vm), "still the page")

    size = two_pictures()
    check("the screen has room for two pictures", size == "640,960", size + sh("dmesg | tail -20"))
    launcher = start("/root/launcher/handheld /root/games")
    check("the games come on that one", *shows(vm, SNAKE, "menu"))
    pans = {sh("cat /sys/class/graphics/fb0/pan")}
    menu = vm.look("menu", 1)

    ticks = f"cut -d' ' -f14,15 /proc/$({PAGE})/stat"
    before = sh(ticks)
    time.sleep(10)
    after = sh(ticks)
    # The kernel counts in hundredths of a second. What's left is gilrs, which looks for new gamepads.
    used = sum(map(int, after.split())) - sum(map(int, before.split()))
    check("it uses less than 1% of a processor while nothing happens", used < 10, f"{before} then {after}")
    print("the page has", sh(f"grep VmRSS /proc/$({PAGE})/status"))

    vm.press("Right")
    check("right goes to the next game", *shows(vm, BRICKS, "bricks"))
    pans.add(sh("cat /sys/class/graphics/fb0/pan"))
    vm.press("Left")
    check("and left goes back", *shows(vm, SNAKE, "snake"))
    check("to what was there", not differ(menu, vm.look("snake", 1)))
    for _ in range(3):
        vm.press("Right", "Left")
        pans.add(sh("cat /sys/class/graphics/fb0/pan"))
    check("the two pictures take turns", pans == {"0,0", "0,480"}, pans)

    vm.press("R")
    check("R goes to the puzzles", *shows(vm, MERGE, "puzzles"))
    vm.press("B")
    check("B starts nothing", *shows(vm, MERGE, "puzzles"))
    vm.press("A")
    check("A plays the game", *shows(vm, GAME, "merge"))
    check("which has the memory to itself", sh(PAGE) == "", sh("ps aux | grep handheld"))
    board = vm.look("merge", 1)
    vm.press("Left", "Down", "Left", "Down")
    check("and the buttons", differ(board, vm.look("merge-played", 1)))
    vm.press("B")
    check("B comes back to where it was", *shows(vm, MERGE, "back"))

    vm.press("R")
    ports = vm.look("ports", 1)
    vm.press("A")
    check("a game from the folder plays", until(lambda: sh("cat /root/played") == "played\n0"), sh("cat /root/played"))
    check("and comes back too", until(lambda: sh(PAGE) != ""))
    check("to the page", until(lambda: not differ(ports, vm.look("ports-back"))))

    vm.press("L", "L")
    shows(vm, SNAKE, "snake")
    vm.press("A")
    check("the snake", *shows(vm, GAME, "snake-played"))
    first = vm.look("snake-played")
    check("goes by itself", differ(first, vm.look("snake-played", 0.6)))
    vm.press("B")
    shows(vm, SNAKE, "snake")

    foot = vm.look("foot", 1)
    vm.plug("xbox")
    vm.press("Right", "Left")
    check("another gamepad has pictures of its own", differ(foot, vm.look("foot-xbox", 1), FOOT))
    vm.press("A")
    check("and its A says yes, where that one has it", *shows(vm, GAME, "snake-xbox"))
    vm.press("B")
    shows(vm, SNAKE, "snake")
    vm.press("Start")
    check("Start ends it", until(lambda: launcher.poll() is not None), sh("ps aux | grep handheld"))
    said = launcher.stdout.read()
    check("with nothing to say", (launcher.returncode, said) == (0, ""), said)
    if failed:
        sys.exit(f"{len(failed)} went wrong: " + "; ".join(failed))


def shows_page(vm):
    return max(vm.look("ended", 1).getpixel((4, 300))) > 12


run(test)
