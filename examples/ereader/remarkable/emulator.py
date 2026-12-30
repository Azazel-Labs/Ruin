"""A reMarkable 2 that's emulated: its maker's own system in QEMU, by https://github.com/timower/rM-docker, with rm2fb
from https://github.com/timower/rM2-stuff, which sends each refresh of its screen to who asks, and takes fingers."""
import pathlib
import select
import shlex
import socket
import struct
import subprocess
import sys
import time

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
PROGRAM = HERE.parent / "target/armv7-unknown-linux-gnueabihf/release/ereader"
OUT = HERE / "out"
SIZE = (1404, 1872)
# What libremarkable asks the screen for, as the kernel of the first reMarkable numbers it. rm2fb adds 0xf000.
WAVES = {1: "quick", 2: "flash", 3: "gray"}
RM2FB = "https://github.com/timower/rM2-stuff/releases/download/v0.1.2/rm2display.ipk"
NAME = "ruin-remarkable"
SSH = ["ssh", "-q", "-o", "StrictHostKeyChecking=no", "-o", "UserKnownHostsFile=/dev/null", "-o", "ConnectTimeout=5",
       "-p", "2222", "root@127.0.0.1"]


def sh(command):
    """Runs a command on the reMarkable, in a login shell, which finds the newer programs that Toltec put there."""
    return subprocess.run([*SSH, "/bin/sh -l -c " + shlex.quote(command)], check=True, text=True,
                          capture_output=True).stdout.strip()


def until(true, seconds, what):
    end, wrong = time.time() + seconds, ""
    while time.time() < end:
        try:
            if true():
                return
        except subprocess.CalledProcessError as e:
            wrong = f": {e.stdout}{e.stderr}"
        time.sleep(1)
    raise SystemExit(f"waited {seconds} seconds for {what}{wrong}")


def start():
    """Starts it, with the program on it. The image is `docker build --target qemu-toltec` of rM-docker."""
    OUT.mkdir(exist_ok=True)
    subprocess.run(["docker", "rm", "-f", NAME], capture_output=True)
    subprocess.run(["docker", "run", "-d", "--name", NAME, "-p", "127.0.0.1:2222:22", "-p", "127.0.0.1:8888:8888",
                    "rm-docker", "run_vm", "-nographic"], check=True)
    until(lambda: sh("echo here") == "here", 300, "the reMarkable to start")
    try:
        print("machine:", sh("cat /sys/devices/soc0/machine; uname -rm"), flush=True)
        # `opkg` checks nothing of a package that it's given as a file, so its place in a release has to do.
        print(sh(f"test -e /opt/lib/librm2fb_client.so.1 || (cd /tmp && wget -q {RM2FB} 2>&1 && "
                 "opkg install rm2display.ipk 2>&1)"), flush=True)
        sh("systemctl start rm2fb.socket rm2fb.service")
    except subprocess.CalledProcessError as e:
        sys.exit(f"{e.cmd[-1]}:\n{e.stdout}{e.stderr}")
    # It makes the touch panel, which the app looks for as it starts.
    until(lambda: "pt_mt" in sh("cat /proc/bus/input/devices"), 60, "rm2fb")
    with open(PROGRAM, "rb") as program:
        subprocess.run([*SSH, "cat > /home/root/ereader && chmod +x /home/root/ereader"], stdin=program, check=True)


def stop():
    subprocess.run(["docker", "rm", "-f", NAME], capture_output=True)


class Screen:
    """What the screen shows, and the fingers on it."""

    def __init__(self):
        self.to = socket.create_connection(("127.0.0.1", 8888), timeout=60)
        self.image = Image.new("L", SIZE, 255)

    def _read(self, size):
        data = b""
        while len(data) < size:
            part = self.to.recv(min(1 << 20, size - len(data)))
            if not part:
                raise SystemExit("rm2fb closed the connection")
            data += part
        return data

    def refreshes(self, still=3.0, most=60.0):
        """The refreshes until there's none for `still` seconds: how, where, and the picture after it."""
        done, end = [], time.time() + most
        while time.time() < end and select.select([self.to], [], [], still if done else most)[0]:
            top, left, bottom, right, _, wave = struct.unpack("<6i", self._read(24))
            size = (right - left + 1, bottom - top + 1)
            # Five bits of red, six of green, five of blue, of which green says it best.
            dots = Image.frombytes("RGB", size, self._read(size[0] * size[1] * 2), "raw", "BGR;16")
            self.image.paste(dots.getchannel("G"), (left, top))
            done.append((WAVES.get(wave & 0xFFF, str(wave)), (left, top, *size), self.image.copy()))
        return done

    def finger(self, what, x, y):
        kind = {"move": 0, "down": 1, "up": 2}[what]
        self.to.sendall(struct.pack("<iiiii", 0, round(x), round(y), kind, 1))

    def tap(self, x, y, hold=0.15):
        self.finger("down", x, y)
        time.sleep(hold)
        self.finger("up", x, y)

    def swipe(self, x, y, to):
        self.finger("down", x, y)
        for i in range(1, 5):
            time.sleep(0.03)
            self.finger("move", x + (to - x) * i / 4, y)
        self.finger("up", to, y)


def open_app():
    """Starts the app, as over a cable: `ssh` stays with it and says what it says."""
    return subprocess.Popen([*SSH, "LD_PRELOAD=/opt/lib/librm2fb_client.so.1 /home/root/ereader"],
                            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
