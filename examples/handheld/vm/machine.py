"""The virtual machine: a handheld's screen, its buttons, and a way in."""
import json
import os
import platform
import socket
import subprocess
import sys
import time

from PIL import Image

OUT = "out"
SIZE = (640, 480)
SSH = ["-q", "-i", f"{OUT}/key", "-o", "StrictHostKeyChecking=no", "-o", "UserKnownHostsFile=/dev/null",
       "-o", "ConnectTimeout=5"]
SERIAL, QMP = f"{OUT}/serial.log", f"{OUT}/qmp.sock"
UEFI = ["-drive", "if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd"]
# On some of GitHub's computers, a guest given the whole of their processor resets before its kernel prints a line, so
# there's more than one way to try.
WAYS = [("qemu-system-x86_64", "q35,vmport=off,accel=kvm", "host", []),
        ("qemu-system-x86_64", "q35,vmport=off,accel=kvm", "host", UEFI),
        ("qemu-system-x86_64", "q35,vmport=off,accel=tcg", "max", [])]
if platform.machine() == "aarch64":
    WAYS = [("qemu-system-aarch64", "virt,accel=tcg", "cortex-a53", ["-bios", "/usr/share/qemu-efi-aarch64/QEMU_EFI.fd"])]


def sh(command, timeout=60):
    try:
        run = subprocess.run(["ssh", *SSH, "-p", "2222", "root@127.0.0.1", command], capture_output=True, text=True,
                             timeout=timeout)
        return (run.stdout + run.stderr).strip()
    except subprocess.TimeoutExpired:
        return "(timed out)"


def start(command):
    """Starts a command in the machine, which goes on by itself, with pipes to it."""
    return subprocess.Popen(["ssh", *SSH, "-p", "2222", "root@127.0.0.1", command], stdin=subprocess.PIPE,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1)


def copy(file, to):
    subprocess.run(["scp", *SSH, "-P", "2222", file, f"root@127.0.0.1:{to}"], check=True)


def until(true, seconds=30):
    end = time.time() + seconds
    while time.time() < end:
        if true():
            return True
        time.sleep(0.3)
    return False


def begun():
    """Whether the kernel has said its first line."""
    if not os.path.exists(SERIAL):
        return False
    with open(SERIAL, "rb") as said:
        return b"Linux version" in said.read()


def boot():
    for program, machine, processor, firmware in WAYS:
        for old in (QMP, SERIAL):
            if os.path.exists(old):
                os.remove(old)
        qemu = subprocess.Popen([
            program, "-no-reboot", "-machine", machine, "-cpu", processor, *firmware, "-m", "1024", "-smp", "4",
            "-drive", f"file={OUT}/disk.qcow2,if=virtio", "-drive", f"file={OUT}/seed.img,if=virtio,format=raw",
            "-netdev", "user,id=n,hostfwd=tcp:127.0.0.1:2222-:22", "-device", "virtio-net-pci,netdev=n", "-vga", "none",
            "-device", f"virtio-gpu-pci,xres={SIZE[0]},yres={SIZE[1]}", "-display", "none", "-serial", f"file:{SERIAL}",
            "-qmp", f"unix:{QMP},server=on,wait=off"])
        started = until(lambda: qemu.poll() is not None or begun(), 120)
        if started and qemu.poll() is None:
            print("started with", program, machine, processor, flush=True)
            return qemu
        print("no kernel with", program, machine, processor, flush=True)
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
        self.pad = None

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

    def plug(self, kind):
        """Plugs in a gamepad, in place of the one there was."""
        if self.pad:
            self.pad.stdin.close()
            self.pad.wait()
        self.pad = start(f"python3 /root/pad.py {kind}")
        said = self.pad.stdout.readline()
        assert said == "plugged in\n", said

    def hold(self, button, down):
        self.pad.stdin.write(f"{button} {int(down)}\n")
        self.pad.stdin.flush()

    def press(self, *buttons):
        for button in buttons:
            self.hold(button, True)
            time.sleep(0.08)
            self.hold(button, False)
            time.sleep(0.25)


def set_up():
    """Puts the launcher in the machine once it's ready, with some games of its owner's."""
    if not until(lambda: "status: done" in sh("cloud-init status", 20), 600):
        sys.exit("the machine never got ready: " + sh("cloud-init status -l"))
    sh("mkdir -p /root/launcher /root/games/Ports; dmesg -n 1; systemctl stop getty@tty1; modprobe uinput")
    copy(os.environ["PROGRAM"], "/root/launcher/")
    copy("pad.py", "/root/")


def run(what):
    """Starts the machine and does `what` with it."""
    qemu = boot()
    try:
        until(lambda: os.path.exists(QMP))
        what(Machine())
    finally:
        with open(f"{OUT}/kernel.log", "w") as file:
            file.write(sh("dmesg"))
        qemu.kill()
