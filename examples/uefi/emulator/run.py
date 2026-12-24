#!/usr/bin/env python3
"""Starts a PC with no window in QEMU, presses keys in the menu and keeps pictures of its screen.

usage: run.py disk.img out-folder [secure]
"""
import json, os, pathlib, shutil, socket, subprocess, sys, time

disk, out = sys.argv[1], pathlib.Path(sys.argv[2])
secure = "secure" in sys.argv[3:]
out.mkdir(parents=True, exist_ok=True)
code, vars_ = ("OVMF_CODE_4M.secboot.fd", "OVMF_VARS_4M.snakeoil.fd") if secure else ("OVMF_CODE_4M.fd", "OVMF_VARS_4M.fd")
shutil.copy(f"/usr/share/OVMF/{vars_}", out / "vars.fd")
serial, qmp = out / "serial.txt", out / "qmp"
serial.write_text("")
qmp.unlink(missing_ok=True)
kvm = os.access("/dev/kvm", os.W_OK)
print("KVM" if kvm else "no KVM: times mean nothing")
qemu = subprocess.Popen([
    "qemu-system-x86_64", "-machine", "q35,smm=on" + (",accel=kvm" if kvm else ""), "-cpu", "host" if kvm else "max", "-m", "1024",
    "-global", "driver=cfi.pflash01,property=secure,value=on",
    "-drive", f"if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/{code}",
    "-drive", f"if=pflash,format=raw,file={out}/vars.fd",
    "-drive", f"format=raw,file={disk}", "-nic", "none",
    "-vga", "none", "-device", "VGA,vgamem_mb=64", "-device", "qemu-xhci", "-device", "usb-tablet",
    "-display", "none", "-serial", f"file:{serial}", "-qmp", f"unix:{qmp},server=on,wait=off",
])


def text():
    return serial.read_text(errors="replace")


def wait(words, seconds=60, count=1):
    end = time.time() + seconds
    while text().count(words) < count:
        if time.time() > end or qemu.poll() is not None:
            print(text())
            sys.exit(f"never said: {words}")
        time.sleep(0.05)


try:
    while not qmp.exists():
        time.sleep(0.05)
    link = socket.socket(socket.AF_UNIX)
    link.connect(str(qmp))
    lines = link.makefile("rw")

    def ask(command, **arguments):
        lines.write(json.dumps({"execute": command, "arguments": arguments}) + "\n")
        lines.flush()
        while True:
            answer = json.loads(lines.readline())
            if "error" in answer:
                sys.exit(f"{command}: {answer}")
            if "return" in answer:
                return answer["return"]

    def press(key):
        ask("send-key", keys=[{"type": "qcode", "data": key}])
        time.sleep(0.6)

    def picture(name):
        ask("screendump", filename=str((out / f"{name}.png").resolve()), format="png")

    lines.readline()
    ask("qmp_capabilities")
    if secure and "unsigned" in sys.argv[3:]:
        time.sleep(20)
        picture("refused")
        sys.exit("an unsigned menu started" if "menu: started" in text() else 0)
    wait("menu: showing", 180)
    time.sleep(0.5)
    picture("1-menu")
    press("right")
    picture("2-right")
    # The mouse, if the firmware has a driver for it.
    for axis, value in (("x", 16384), ("y", 24700)):
        ask("input-send-event", events=[{"type": "abs", "data": {"axis": axis, "value": value}}])
    time.sleep(0.6)
    picture("3-mouse")
    press("left")
    press("ret")
    wait("menu: starting")
    wait("Hello from Linux", 60)
    time.sleep(1)
    picture("4-linux")
finally:
    qemu.kill()
    print(text())
