"""Uses the installer in a virtual machine as a person would: its keyboard, mouse and touch screen are QEMU's, and what
its screen shows is looked at. run.sh starts it."""
import json
import os
import socket
import subprocess
import sys
import time

from PIL import Image, ImageChops

OUT = "out"
SIZE = (1024, 520)
PAUSE = 0.04  # after each of what the mouse, the fingers and the keys do, in seconds
PROGRAMS = os.environ["PROGRAMS"]
SSH_OPTIONS = ["-q", "-i", f"{OUT}/key", "-o", "StrictHostKeyChecking=no", "-o", "UserKnownHostsFile=/dev/null",
               "-o", "ConnectTimeout=5"]
SERIAL = f"{OUT}/serial.log"
QMP = f"{OUT}/qmp.sock"
UEFI = ["-drive", "if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd"]


def sh(command, timeout=60):
    try:
        run = subprocess.run(["ssh", *SSH_OPTIONS, "-p", "2222", "root@127.0.0.1", command], capture_output=True, text=True,
                             timeout=timeout)
        return (run.stdout + run.stderr).strip()
    except subprocess.TimeoutExpired:
        return "(timed out)"


def copy(file, to):
    subprocess.run(["scp", *SSH_OPTIONS, "-P", "2222", file, f"root@127.0.0.1:{to}"], check=True)


def boot():
    """Starts the machine. On some of GitHub's, a guest given the host's whole CPU resets before its kernel prints a
    line, so there's more than one way to try. The tablet, whose wheel is one, comes after the touch screen: QEMU gives
    buttons to the last device that has any, and the touch screen's wheel is two buttons."""
    ways = [("kvm", "host", "virtio-vga", []), ("kvm", "host", "virtio-gpu-pci", UEFI), ("tcg", "max", "virtio-vga", [])]
    for accel, cpu, card, firmware in ways:
        for old in (QMP, SERIAL):
            if os.path.exists(old):
                os.remove(old)
        qemu = subprocess.Popen([
            "qemu-system-x86_64", "-no-reboot", "-machine", f"q35,vmport=off,accel={accel}", "-cpu", cpu, "-m", "2048",
            "-smp", "2", "-drive", f"file={OUT}/disk.qcow2,if=virtio", "-drive", f"file={OUT}/seed.img,if=virtio,format=raw",
            "-netdev", "user,id=n,hostfwd=tcp:127.0.0.1:2222-:22", "-device", "virtio-net-pci,netdev=n", "-vga", "none",
            "-device", f"{card},xres={SIZE[0]},yres={SIZE[1]}", *firmware, "-device", "virtio-multitouch-pci",
            "-device", "virtio-keyboard-pci", "-device", "virtio-tablet-pci", "-display", "none",
            "-serial", f"file:{SERIAL}", "-qmp", f"unix:{QMP},server=on,wait=off"])
        for _ in range(90):
            time.sleep(1)
            started = os.path.exists(SERIAL) and b"Linux version" in open(SERIAL, "rb").read()
            if started or qemu.poll() is not None:
                break
        if started and qemu.poll() is None:
            print("started with", accel, card, flush=True)
            return qemu
        print("no kernel with", accel, card, flush=True)
        qemu.kill()
        qemu.wait()
    sys.exit("the virtual machine doesn't start")


class Machine:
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

    def look(self, name, wait=1.0):
        """What's on the screen."""
        time.sleep(wait)
        path = os.path.abspath(f"{OUT}/{name}.png")
        self.ask("screendump", filename=path, format="png")
        return Image.open(path).convert("RGB")

    def events(self, *events):
        self.ask("input-send-event", events=list(events))
        time.sleep(PAUSE)

    def button(self, which):
        for down in (True, False):
            self.events({"type": "btn", "data": {"button": which, "down": down}})

    def move(self, x, y):
        self.events(*({"type": "abs", "data": {"axis": axis, "value": round(at * 32767 / size)}}
                      for axis, at, size in (("x", x, SIZE[0]), ("y", y, SIZE[1]))))

    def click(self, x, y):
        self.move(x, y)
        self.button("left")

    def tap(self, x, y):
        def touch(kind, axis="x", value=0):
            finger = -1 if kind == "end" else 1
            return {"type": "mtt", "data": {"type": kind, "slot": 0, "tracking-id": finger, "axis": axis, "value": value}}
        at = [touch("data", "x", round(x * 32767 / SIZE[0])), touch("data", "y", round(y * 32767 / SIZE[1]))]
        self.events(touch("begin"), *at)
        self.events(touch("end"))

    def key(self, *codes):
        for down, order in ((True, codes), (False, codes[::-1])):
            for code in order:
                self.events({"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": code}}})

    def type(self, codes):
        for code in codes.split():
            self.key(*code.split("+"))


failed = []


def check(what, right, saw=""):
    print("ok  " if right else "FAIL", what, "" if right else f"\n     {saw}", flush=True)
    if not right:
        failed.append(what)


def differ(a, b):
    """The box of what's different in two pictures, or None."""
    return ImageChops.difference(a, b).getbbox()


def is_page(picture):
    """Whether it's a step of the installer's with its blue button."""
    r, g, b = picture.getpixel((900, 465))
    return abs(r - 0x2B) < 24 and abs(g - 0x8F) < 24 and abs(b - 0xD6) < 24


def until(true, seconds=15):
    end = time.time() + seconds
    while time.time() < end:
        if true():
            return True
        time.sleep(0.3)
    return False


def console():
    return sh("cat /sys/class/tty/tty0/active")


def set_up():
    """Puts the programs in the machine once it's ready."""
    check("the machine is ready", until(lambda: "status: done" in sh("cloud-init status", 10), 300), sh("cloud-init status -l"))
    sh("mkdir -p /opt/installer")
    for program in ("installer", "installer-worker"):
        copy(f"{PROGRAMS}/{program}", "/opt/installer/")
        copy(f"../systemd/{program}.service", "/etc/systemd/system/")
    sh("systemctl daemon-reload")


def test(vm):
    set_up()
    sh("systemctl start installer")
    check("the page comes on the screen", until(lambda: is_page(vm.look("page", 0))), sh("journalctl -t installer -n 30"))
    page = vm.look("page")
    check("it's an ordinary user's", sh("ps -o user= -C installer") == "installer", sh("ps aux | grep install"))
    check("the worker is root's", sh("ps -o user= -C installer-worker") == "root")
    socket_open = "runuser -u {} -- test -w /run/installer/socket && echo yes || echo no"
    check("only the page may ask the worker", (sh(socket_open.format("installer")), sh(socket_open.format("nobody"))) == ("yes", "no"))
    ticks = "cut -d' ' -f14,15 /proc/$(pgrep -x installer)/stat"
    before = sh(ticks)
    time.sleep(5)
    check("it uses no CPU while nothing happens", sh(ticks) == before, f"{before} then {sh(ticks)}")

    vm.move(512, 250)
    pointed = vm.look("mouse")
    changed = differ(page, pointed)
    check("the mouse has an arrow", changed is not None and changed[0] <= 513 <= changed[2] and changed[1] <= 255 <= changed[3], changed)
    for _ in range(3):
        vm.button("wheel-down")
    scrolled = vm.look("wheel")
    check("the wheel scrolls", differ(pointed, scrolled) is not None)
    for _ in range(3):
        vm.button("wheel-up")
    check("and back, with nothing left behind", differ(pointed, vm.look("wheel-back")) is None)

    vm.key("ctrl", "alt", "f2")
    check("Ctrl+Alt+F2 shows another console", until(lambda: console() == "tty2"), console())
    check("which has the screen", not is_page(vm.look("console-2")))
    vm.key("ctrl", "alt", "f1")
    check("Ctrl+Alt+F1 comes back", until(lambda: console() == "tty1"), console())
    check("to the page as it was", differ(pointed, vm.look("page-again")) is None)

    status = sh("ls /sys/class/drm/card*-Virtual-1/status")
    sh(f"echo off > {status}")
    vm.move(520, 250)
    time.sleep(1)
    sh(f"echo detect > {status}")
    vm.move(512, 250)
    check("a screen unplugged and plugged in shows it again", until(lambda: is_page(vm.look("plugged-in", 0.5))),
          sh("journalctl -t installer -n 10"))

    first = sh("pgrep -x installer")
    sh("pkill -9 -x installer")
    check("killed, it starts again", until(lambda: sh("pgrep -x installer") not in ("", first)), sh("systemctl status installer"))
    check("and has the screen", until(lambda: is_page(vm.look("started-again", 0.5))), sh("journalctl -t installer -n 20"))

    # A finger picks the German keyboard, whose Z is an English one's Y, and whose accents come before their letters.
    vm.tap(374, 237)
    picked = vm.look("tapped")
    check("a tap picks a keyboard", differ(page, picked) is not None)
    vm.click(935, 465)
    vm.look("disk")
    vm.click(410, 237)
    vm.click(935, 465)
    vm.look("you")
    vm.type("shift+y o equal e spc")
    vm.key("ctrl", "alt", "f2")
    until(lambda: console() == "tty2")
    vm.type("a b c")
    vm.key("ctrl", "alt", "f1")
    until(lambda: console() == "tty1")
    time.sleep(1)
    vm.type("minus tab y o e tab h a r b o r 1 2")
    vm.look("typed")
    vm.key("ret")
    asked = vm.look("check").convert("L").crop((470, 140, 850, 290))
    check("the page says what was picked", asked.getextrema()[1] > 200, asked.getextrema())
    vm.click(890, 465)
    vm.look("installing")
    installed = "Harbor on pretend-disk, a de keyboard, for Zoé ß (zoe)"
    check("what was picked and typed is installed", until(lambda: sh("cat /run/installer/installed.txt") == installed),
          sh("cat /run/installer/installed.txt"))
    vm.look("done", 2)
    vm.key("ret")
    ended = "systemctl show installer -p ActiveState -p Result --value | paste -sd ' '"
    check("Finish ends it", until(lambda: "inactive" in sh(ended)), sh(ended))
    check("without an error", "success" in sh(ended), sh(ended))
    sh("systemctl start getty@tty1")
    before = vm.look("console-1", 2)
    check("the console has its keyboard back", "Unicode" in sh("kbd_mode -C /dev/tty1"), sh("kbd_mode -C /dev/tty1"))
    vm.type("a b c")
    check("and what's typed there shows", differ(before, vm.look("console-1-typed")) is not None)


def run(what):
    """Starts the machine and does `what` with it."""
    qemu = boot()
    try:
        until(lambda: os.path.exists(QMP))
        what(Machine())
    finally:
        for log, command in (("installer", "journalctl -u installer -u installer-worker + SYSLOG_IDENTIFIER=installer"), ("kernel", "dmesg")):
            with open(f"{OUT}/{log}.log", "w") as file:
                file.write(sh(command))
        qemu.kill()
    if failed:
        sys.exit(f"{len(failed)} went wrong: " + "; ".join(failed))


if __name__ == "__main__":
    run(test)
