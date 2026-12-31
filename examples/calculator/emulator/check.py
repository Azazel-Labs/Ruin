#!/usr/bin/env python3
"""Runs the TI-89's program in MAME and compares what it shows with what `cargo test` drew on this computer.

    python3 check.py BUILT TESTS PedroM-89.89u

BUILT is the folder that `build.sh` wrote to, and TESTS the one that the tests did, `target/tmp`. TI's own software can't be
passed on, so it runs PedroM, a free operating system for the calculator. It needs `mame` and `m68k-linux-gnu-as`.

With FILM=folder, it does less, slower, and saves pictures there for ../../scripts/webp-anim.py.
"""
import os
import re
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Where each key is: its port, and which bit of that.
KEYS = {
    "up": (":IN.0", 0x01), "left": (":IN.0", 0x02), "down": (":IN.0", 0x04), "right": (":IN.0", 0x08),
    "alpha": (":IN.0", 0x80), "start": (":IN.1", 0x01), "leave": (":IN.6", 0x01),
    "e": (":IN.1", 0x10), "l": (":IN.4", 0x04), "m": (":IN.3", 0x04), "n": (":IN.2", 0x04), "t": (":IN.2", 0x20),
    "s": (":IN.2", 0x02),
    "0": (":IN.4", 0x01), "1": (":IN.4", 0x02), "2": (":IN.3", 0x02), "3": (":IN.2", 0x02), "4": (":IN.4", 0x04),
    "5": (":IN.3", 0x04), "6": (":IN.2", 0x04), "7": (":IN.4", 0x08), "8": (":IN.3", 0x08), "9": (":IN.2", 0x08),
}  # fmt: skip


def rom(pedrom: bytes) -> bytes:
    """The calculator's flash memory with PedroM in it, as if it had been installed."""
    system = pedrom[78:]
    out = bytearray(b"\xff" * 0x20_0000)
    out[0x12000 : 0x12000 + len(system)] = system
    # What the chip starts from, then what kind of calculator it is: PedroM reads that from where TI's boot code keeps it.
    out[:8] = system[0x88:0x90]
    out[0x104:0x108] = struct.pack(">I", 0x20_0200)
    kind = struct.pack(">H11I", 46, 3, 0, 1, 1, 1, 2, 240, 128, 160, 100, 0)
    out[0x200 : 0x200 + len(kind)] = kind
    return bytes(out)


def variable(name: str, file: Path) -> bytes:
    """A file for the calculator as `ti89-load.s` takes it."""
    data = file.read_bytes()[0x56:-2]
    name = b"\0" + name.encode() + b"\0"
    out = struct.pack(">H", len(name)) + name + struct.pack(">I", len(data)) + data
    return out + bytes(len(out) % 2)


def install(work: Path, built: Path, pedrom: Path) -> list[str]:
    """Puts the program on PedroM as a cable would, and gives the steps for that."""
    (work / "roms/ti89").mkdir(parents=True)
    (work / "roms/ti89/ti89v209-2.rom").write_bytes(rom(pedrom.read_bytes()))
    assemble = ["m68k-linux-gnu-as", "-m68000", "--pcrel", "-o", "load.o", str(HERE / "ti89-load.s")]
    subprocess.run(assemble, cwd=work, check=True)
    subprocess.run(["m68k-linux-gnu-objcopy", "-O", "binary", "-j", ".text", "load.o", "load"], cwd=work, check=True)
    files = variable("elements", built / "elements.89z") + variable("elemdata", built / "elemdata.89y")
    (work / "files").write_bytes((work / "load").read_bytes() + files + b"\0\0")
    return ["wait 3", "put 0x90000 files", "call 0x90000", "wait 0.5"]


def main() -> None:
    built, tests, pedrom = Path(sys.argv[1]), Path(sys.argv[2]).resolve(), Path(sys.argv[3])
    pictures = tests / "all.raw"
    moves = [[int(to) for to in line.split()] for line in (tests / "moves.txt").read_text().splitlines()]
    count = len(moves)
    with tempfile.TemporaryDirectory() as work:
        work = Path(work)
        steps = install(work, built, pedrom)
        start = [key for letter in "elements" for key in ("alpha", letter)] + ["start"]

        def press(*names: str) -> None:
            steps.extend("key {} {}".format(*KEYS[name]) for name in names)

        def expect(element: int) -> None:
            steps.append(f"expect {pictures} {element - 1} 30")

        press(*start)
        expect(1)
        if film := os.environ.get("FILM"):
            Path(film).mkdir(parents=True, exist_ok=True)
            steps.append(f"film {Path(film).resolve()}")
            for key in "wait right right down down wait 7 9 wait up wait 9 2 wait right right right wait 1 wait".split():
                steps.append("wait 1.2") if key == "wait" else press(key)
                steps.append("wait 1.3")
        else:
            for element in range(2, count + 1):
                press("right")
                expect(element)
            # Up and down from a few, each reached by typing its number.
            for element in range(1, count + 1, 13):
                for key, to in zip(("up", "down"), moves[element - 1]):
                    for digits in range(1, len(str(element)) + 1):
                        press(str(element)[digits - 1])
                        expect(int(str(element)[:digits]))
                    press(key)
                    expect(to)
            # Faster than it draws.
            press(*"118")
            expect(118)
            press("right")
            expect(1)
            press("left")
            expect(118)
            # And again, after leaving: it has to have given back what memory it took.
            press("leave")
            steps.append("wait 3")
            press(*start)
            expect(1)
        steps.append("done")
        (work / "steps").write_text("\n".join(steps) + "\n")

        mame = ["mame", "ti89", "-bios", "v209-2", "-rompath", "roms", "-video", "none"]
        # Without a folder of its own, it goes on with the memory that the last run left.
        mame += ["-nvram_directory", "nvram", "-sound", "none", "-nothrottle", "-skip_gameinfo"]
        mame += ["-seconds_to_run", "3000", "-autoboot_delay", "0"]
        mame += ["-autoboot_script", str(HERE / "play.lua")]
        env = os.environ | {"PLAY": "steps", "SDL_VIDEODRIVER": "dummy"}
        # It can ignore being asked to stop, so `run` kills it.
        ran = subprocess.run(mame, cwd=work, env=env, stdout=subprocess.PIPE, stdin=subprocess.DEVNULL, timeout=900)
        said = ran.stdout.decode(errors="replace")
        if "done" not in said.split():
            if (work / "wrong.raw").exists():
                Path("wrong.raw").write_bytes((work / "wrong.raw").read_bytes())
            sys.exit(said[-2000:] + "\nThat isn't what the tests drew. wrong.raw is what it shows.")
        if film:
            return
        took = [float(t) for t in re.findall(r"shown \d+ ([\d.]+)", said)]
        presses = sorted(took[1:count])
        print(f"All {count} pictures are the same. It starts in {took[0]:.2f} seconds, and {took[-1]:.2f} the second time.")
        print(f"A key takes {presses[len(presses) // 2]:.2f} seconds, and {presses[-1]:.2f} at most.")


main()
