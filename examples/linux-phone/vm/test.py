"""Uses Plot 14 on a virtual Linux phone as a person would: with a finger, on the phone's own keyboard, and what its
screen shows is looked at. run.sh starts it."""
import json
import os
import socket
import subprocess
import sys
import time

from PIL import Image, ImageChops

OUT = "out"
SIZE = (720, 1440)
PHONE = os.environ["PHONE"]
PROGRAM = os.environ["PROGRAM"]
APP = "org.example.Plot14"
SSH_OPTIONS = ["-q", "-i", f"{OUT}/key", "-o", "StrictHostKeyChecking=no", "-o", "UserKnownHostsFile=/dev/null",
               "-o", "ConnectTimeout=5"]
SERIAL = f"{OUT}/serial.log"
QMP = f"{OUT}/qmp.sock"
UEFI = ["-drive", "if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd",
        "-drive", f"if=pflash,format=raw,file={OUT}/uefi.fd"]
# Where things are on the screen, whose pixels are half a CSS pixel, before the page has scrolled. "typing" is the diary's
# field, "keys" the first letter's middle, and how far the next is. The boxes are in the picture as the phone lies.
PLACES = {
    "phosh": {"beans": (626, 306), "note": (260, 1036), "add": (604, 1036), "code": (560, 776), "typing": (40, 1010, 460, 1062),
              "keys": (36, 1270, 72), "sideways": ((322, 1330), (324, 480, 360, 690))},
    "plasma-mobile": {"beans": (618, 310), "note": (260, 992), "add": (628, 992), "code": (540, 769),
                      "typing": (46, 968, 540, 1018), "keys": (40, 995, 71),
                      "sideways": ((410, 102), (478, 750, 508, 875))},
}[PHONE]
KEYBOARD = (0, 1240, 720, 1360)


def sh(command, timeout=60):
    try:
        run = subprocess.run(["ssh", *SSH_OPTIONS, "-p", "2222", "root@127.0.0.1", command], capture_output=True, text=True,
                             timeout=timeout)
        return (run.stdout + run.stderr).strip()
    except subprocess.TimeoutExpired:
        return "(timed out)"


def user(command, timeout=60):
    """Runs it as the phone's user, in their session."""
    return sh(f"as-user '{command}'", timeout)


def copy(file, to):
    subprocess.run(["scp", *SSH_OPTIONS, "-P", "2222", file, f"root@127.0.0.1:{to}"], check=True)


def boot():
    """Starts the phone. It has no keyboard, or it wouldn't show the one on its screen."""
    for accel, cpu in (("kvm", "host"), ("tcg", "max")):
        for old in (QMP, SERIAL):
            if os.path.exists(old):
                os.remove(old)
        qemu = subprocess.Popen([
            "qemu-system-x86_64", "-machine", f"q35,i8042=off,accel={accel}", "-cpu", cpu, "-m", "3072", "-smp", "4", *UEFI,
            "-drive", f"file={OUT}/disk.qcow2,if=none,id=disk", "-device", "virtio-blk-pci,drive=disk,bootindex=1",
            "-netdev", "user,id=n,hostfwd=tcp:127.0.0.1:2222-:22", "-device", "virtio-net-pci,netdev=n,romfile=",
            "-vga", "none", "-device", f"virtio-gpu-pci,xres={SIZE[0]},yres={SIZE[1]}", "-device", "virtio-multitouch-pci",
            "-display", "none", "-serial", f"file:{SERIAL}", "-qmp", f"unix:{QMP},server=on,wait=off"])
        for _ in range(90):
            time.sleep(1)
            started = os.path.exists(SERIAL) and b"Linux version" in open(SERIAL, "rb").read()
            if started or qemu.poll() is not None:
                break
        if started and qemu.poll() is None:
            print("started with", accel, flush=True)
            return qemu
        print("no kernel with", accel, flush=True)
        qemu.kill()
        qemu.wait()
    sys.exit("the virtual phone doesn't start")


class Phone:
    def __init__(self):
        self.socket = socket.socket(socket.AF_UNIX)
        self.socket.connect(QMP)
        self.file = self.socket.makefile("rw")
        self.file.readline()
        self.ask("qmp_capabilities")

    def ask(self, command, **arguments):
        self.file.write(json.dumps({"execute": command, "arguments": arguments}) + "\n")
        self.file.flush()
        while True:
            answer = json.loads(self.file.readline())
            if "error" in answer:
                raise RuntimeError(f"{command}: {answer['error']}")
            if "return" in answer:
                return

    def look(self, name, wait=0.0):
        """What's on the screen."""
        time.sleep(wait)
        path = os.path.abspath(f"{OUT}/{name}.png")
        self.ask("screendump", filename=path, format="png")
        return Image.open(path).convert("RGB")

    def touch(self, kind, at=None):
        """A finger comes down ("begin"), moves ("update") or goes up ("end")."""
        def event(kind, axis="x", value=0):
            finger = -1 if kind == "end" else 1
            return {"type": "mtt", "data": {"type": kind, "slot": 0, "tracking-id": finger, "axis": axis, "value": value}}
        places = [event("data", axis, round(v * 32767 / size)) for axis, v, size in zip("xy", at, SIZE)] if at else []
        self.ask("input-send-event", events=[event(kind), *places])

    def tap(self, x, y):
        self.touch("begin", (x, y))
        time.sleep(0.06)
        self.touch("end")
        time.sleep(0.3)

    def type(self, letters):
        """On the keyboard's first row."""
        x, y, apart = PLACES["keys"]
        for letter in letters:
            self.tap(x + apart * "qwertyuiop".index(letter), y)


failed = []


def check(what, right, saw=""):
    print("ok  " if right else "FAIL", what, "" if right else f"\n     {saw}", flush=True)
    if not right:
        failed.append(what)


def differ(a, b, box):
    """Whether two pictures aren't the same in `box`."""
    return ImageChops.difference(a.crop(box), b.crop(box)).getbbox() is not None


def scrolled(before, after):
    """How far up the page is in `after`, in pixels, from where it was in `before`. As the keyboard comes up the page scrolls
    to keep the field in sight, and not always as far: a phone may make the window shorter in more than one step."""
    left, top, right, bottom = 20, 560, 700, 800
    rows = before.crop((left, top, right, bottom))
    same = lambda up: ImageChops.difference(rows, after.crop((left, top - up, right, bottom - up))).getbbox() is None
    return next((up for up in range(400) if same(up)), 0)


def higher(place, up):
    """A point or a box, `up` pixels further up."""
    return tuple(v - up if i % 2 else v for i, v in enumerate(place))


def around(at, by=24):
    return (at[0] - by, at[1] - by, at[0] + by, at[1] + by)


def colors(picture, box):
    return len(picture.crop(box).getcolors(1 << 20))


def is_page(picture):
    """Whether the app fills the screen: its page is light."""
    return sum(picture.convert("L").histogram()[225:]) > 0.5 * SIZE[0] * SIZE[1]


def until(true, seconds=15):
    end = time.time() + seconds
    while time.time() < end:
        if true():
            return True
        time.sleep(0.3)
    return False


def set_up(phone):
    """Puts the app on the phone and unlocks it."""
    shell = "phosh" if PHONE == "phosh" else "plasmashell"
    check("the phone has started", until(lambda: sh(f"pidof {shell}", 10).isdigit(), 240), sh("journalctl -b -n 30 --no-pager"))
    copy(PROGRAM, "/usr/bin/plot14")
    sh("mkdir -p /usr/share/icons/hicolor/scalable/apps")
    copy(f"../{APP}.svg", "/usr/share/icons/hicolor/scalable/apps/")
    sh("gtk4-update-icon-cache -q /usr/share/icons/hicolor")
    # The phone looks for the icon once, when it finds the app.
    copy(f"../{APP}.desktop", "/usr/share/applications/")
    with open(f"{OUT}/as-user", "w", newline="\n") as file:
        file.write(f"""#!/bin/sh
cd /run/user/10000
exec su user -c "export XDG_RUNTIME_DIR=/run/user/10000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/10000/bus \\
WAYLAND_DISPLAY=$(ls -d wayland-? | tail -n 1) QT_QUICK_CONTROLS_MOBILE=true \\
XDG_CURRENT_DESKTOP={'Phosh:GNOME' if PHONE == 'phosh' else 'KDE'}; $*"
""")
    copy(f"{OUT}/as-user", "/usr/bin/as-user")
    sh("chmod 755 /usr/bin/as-user /usr/bin/plot14")
    if PHONE == "phosh":
        user("gsettings set org.gnome.desktop.session idle-delay 0")
    else:
        # The size a phone's screen this sharp has. The keyboard keeps the old one until the phone starts again.
        boot_id = "cat /proc/sys/kernel/random/boot_id"
        first = sh(boot_id)
        until(lambda: "error" not in user("kscreen-doctor output.1.scale.2").lower(), 30)
        time.sleep(3)
        sh("sync; reboot")
        again = lambda: len(sh(boot_id, 10)) == len(first) and sh(boot_id, 10) != first and sh(f"pidof {shell}", 10).isdigit()
        check("it starts again, with its screen's scale", until(again, 240))

    def unlocked():
        """Its home screen's picture is there. It locks itself while it starts, and welcomes a new phone's owner, so it's
        asked more than once."""
        sh("loginctl unlock-sessions; pkill phosh-tour; pkill plasma-mobile-i")
        looks = [colors(phone.look("home", 2), (0, 300, 720, 1200)) for _ in range(2)]
        return min(looks) > 2000 and "yes" not in sh("loginctl list-sessions --no-legend | awk '{print $1}' | "
                                                     "xargs -n 1 loginctl show-session -p LockedHint --value")
    check("it's unlocked", until(unlocked, 90))


def open_app():
    sh("(as-user plot14 > /tmp/plot14.log 2>&1 &)")


def turn():
    """Turns the phone on its side."""
    if PHONE == "phosh":
        sh("which wlr-randr || apk add -q wlr-randr")
        return user("wlr-randr --output $(wlr-randr | head -n 1 | cut -d\" \" -f1) --transform 90")
    return user("kscreen-doctor output.1.rotation.right")


def test(phone):
    set_up(phone)
    open_app()
    check("the page fills the screen", until(lambda: is_page(phone.look("page")), 20), sh("cat /tmp/plot14.log"))
    until(lambda: not differ(phone.look("page", 1), phone.look("page", 1), (0, 0, *SIZE)), 20)
    page = phone.look("page")
    row, next_row = page.getpixel((400, PLACES["beans"][1])), page.getpixel((400, PLACES["beans"][1] + 100))
    check("no row lights up for a mouse that isn't there", row == next_row, f"{row} and {next_row}")
    ticks = "cut -d' ' -f14,15 /proc/$(pidof plot14)/stat"
    used = []

    def still():
        before = sh(ticks)
        time.sleep(5)
        used.append(f"{before} then {sh(ticks)}")
        return sh(ticks) == before
    # A slow phone may still be opening it.
    check("it uses no CPU while nothing happens", until(still, 25), "; ".join(used))

    phone.tap(*PLACES["beans"])
    check("a tap turns a switch on", until(lambda: differ(page, phone.look("switch"), around(PLACES["beans"], 40)), 5))

    before = phone.look("before-typing", 1)
    phone.tap(*PLACES["note"])
    opened = lambda name: until(lambda: differ(before, phone.look(name), KEYBOARD), 10)
    check("the phone's keyboard comes up", opened("keyboard"))
    empty = phone.look("keyboard", 3)
    up = scrolled(before, empty)
    print(f"     the page scrolled {up} pixels", flush=True)
    typing, first_note = higher(PLACES["typing"], up), (60, 1100, 600, 1200)
    phone.type("wet")
    check("it types in the field, which it doesn't cover", until(lambda: differ(empty, phone.look("typed"), typing), 5))
    phone.tap(*higher(PLACES["add"], up))
    noted = lambda now: ImageChops.difference(before.crop(first_note), now.crop(higher(first_note, up))).getbbox() is not None
    # By then the keyboard is away, which covers where the note goes.
    check("a tap adds the note", until(lambda: noted(phone.look("added", 3)), 10))

    before = phone.look("before-code", 1)
    code = higher(PLACES["code"], up)
    phone.tap(*code)
    check("it comes up for a password, too", opened("code"))
    time.sleep(2)
    if PHONE == "phosh":
        user("gdbus call --session --dest sm.puri.OSK0 --object-path /sm/puri/OSK0 --method sm.puri.OSK0.SetVisible false")
    else:
        phone.tap(573, 1310)
    check("the keyboard is put away", until(lambda: not differ(before, phone.look("away"), KEYBOARD), 8))
    phone.tap(*code)
    check("a tap on the same field brings it back", opened("back"))

    sh("pkill plot14")
    time.sleep(1)
    turned = turn()
    time.sleep(4)
    open_app()
    bed, beside = PLACES["sideways"]
    def two_columns():
        lying = phone.look("sideways")
        r, g, b = lying.getpixel(bed)
        return is_page(lying) and g > r + 20 and g > b + 20 and colors(lying, beside) > 8
    check("on its side the page has two columns", until(two_columns, 20), turned)
    check("it's still running", sh("pidof plot14").isdigit(), sh("cat /tmp/plot14.log"))


def run(what):
    qemu = boot()
    try:
        what(Phone())
    finally:
        qemu.kill()
        qemu.wait()
    if failed:
        sys.exit(f"{len(failed)} failed")


if __name__ == "__main__":
    run(test)
