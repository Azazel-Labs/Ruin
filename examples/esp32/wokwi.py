#!/usr/bin/env python3
"""Runs the program in Wokwi's simulator of the chip, its display and its touch panel, touches it as board/scenario.yaml
says, and compares the display with the pictures `cargo test` drew.

First `cargo test`, and `cargo build --release` in board/. It needs wokwi-cli (github.com/wokwi/wokwi-cli), on the PATH or
named in WOKWI_CLI, and a Wokwi account's token in WOKWI_CLI_TOKEN. The program is uploaded to Wokwi to run there, and a
free account has 50 minutes in any 30 days, of which a run takes most of one. qemu.py checks the same with no account.

The simulator turns the display's 16-bit colors back into 24-bit ones a little differently, so each color may be off by
a few. Anything more, on any pixel, fails.

`--film` compares nothing, and touches it for the README's animation: its screens go in target/film, 20 a second, with
where the finger was in fingers.txt, for scripts/webp-anim.py."""
import os
import pathlib
import shutil
import struct
import subprocess
import sys
import zlib

HERE = pathlib.Path(__file__).resolve().parent
MOST = 8


def png(path):
    """Width, height and the RGB bytes of an 8-bit RGB or RGBA PNG."""
    data = open(path, "rb").read()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", f"{path} isn't a PNG"
    at, packed = 8, b""
    while at < len(data):
        size, kind = struct.unpack(">I4s", data[at : at + 8])
        part = data[at + 8 : at + 8 + size]
        if kind == b"IHDR":
            w, h, depth, color, _, _, interlaced = struct.unpack(">IIBBBBB", part)
            assert depth == 8 and color in (2, 6) and not interlaced, f"{path}: a kind of PNG this doesn't read"
        elif kind == b"IDAT":
            packed += part
        at += size + 12
    n = 3 if color == 2 else 4
    raw, stride = zlib.decompress(packed), w * n
    out, above = bytearray(), bytearray(stride)
    for y in range(h):
        kind, row = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1 : (y + 1) * (stride + 1)])
        for i in range(stride):
            a, b = row[i - n] if i >= n else 0, above[i]
            c = above[i - n] if i >= n else 0
            if kind == 1:
                row[i] = (row[i] + a) & 255
            elif kind == 2:
                row[i] = (row[i] + b) & 255
            elif kind == 3:
                row[i] = (row[i] + (a + b) // 2) & 255
            elif kind == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                row[i] = (row[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        for x in range(w):
            out += row[x * n : x * n + 3]
        above = row
    return w, h, bytes(out)


def ppm(path):
    data = open(path, "rb").read()
    kind, w, h, most = data.split(maxsplit=4)[:4]
    assert kind == b"P6" and most == b"255", f"{path} isn't a PPM this reads"
    w, h = int(w), int(h)
    return w, h, data[-w * h * 3 :]


def compare(shot, drawn):
    (w, h, a), (w2, h2, b) = png(shot), ppm(drawn)
    if (w, h) != (w2, h2):
        print(f"{shot.name} is {w} by {h}, and {drawn.name} is {w2} by {h2}")
        return False
    off = [max(abs(p - q) for p, q in zip(a[i : i + 3], b[i : i + 3])) for i in range(0, len(a), 3)]
    far = sum(o > MOST for o in off)
    print(f"{shot.name}: {far} pixels differ from {drawn.name}, the furthest by {max(off)} of 255")
    return far == 0


def not_run(board, why):
    said = f"The program in examples/{board.parent.name} wasn't run in Wokwi's simulator: {why}"
    if os.environ.get("GITHUB_ACTIONS"):
        # The program isn't what's wrong, so it's no failure there.
        print(f"::warning::{said}")
        sys.exit(0)
    sys.exit(said)


def wokwi(board, *options):
    """Runs the program that the wokwi.toml in the folder `board` names, and ends all of this if that fails."""
    if os.environ.get("GITHUB_ACTIONS") and not os.environ.get("WOKWI_CLI_TOKEN"):
        not_run(board, "there's no WOKWI_CLI_TOKEN secret here")
    run, said = [os.environ.get("WOKWI_CLI", "wokwi-cli"), ".", *options], ""
    pipe = {"stdout": subprocess.PIPE, "stderr": subprocess.STDOUT, "encoding": "utf8", "errors": "replace"}
    with subprocess.Popen(run, cwd=board, **pipe) as process:
        for line in process.stdout:
            print(line, end="", flush=True)
            said += line
    if process.returncode and "CI minute quota" in said:
        not_run(board, "the account's free minutes are used up, and come back over the next 30 days")
    if process.returncode:
        sys.exit(f"Wokwi ended with {process.returncode}")


def film():
    """Turns it up, then goes through the buttons below and back to the first, which is how it starts."""
    plus, home, away, night = (264, 112), (62, 205), (160, 205), (258, 205)
    folder = HERE / "target/film"
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    steps, frames, fingers = ["name: A film", "version: 1", "steps:", "  - wait-serial: 'frame 1:'"], 0, []

    def show(seconds, at=None):
        nonlocal frames
        for _ in range(round(seconds * 20)):
            shot = f"../target/film/{frames:04}.png"
            steps.extend(["  - delay: 50ms", "  - take-screenshot:", "      part-id: lcd", f"      save-to: {shot}"])
            if at:
                fingers.append(f"{frames} {at[0]} {at[1]}\n")
            frames += 1

    def press(at, seconds=0.15):
        # The panel counts from the display's bottom right when it's upright.
        x, y = at[1], 319 - at[0]
        steps.extend(["  - touch-press:", "      part-id: lcd", f"      x: {x}", f"      y: {y}"])
        show(seconds, at)
        steps.extend(["  - touch-release:", "      part-id: lcd"])

    show(1)
    press(plus)
    show(0.4)
    press(plus)
    show(0.4)
    press(plus, 1.3)
    show(1)
    for button in (away, night, home):
        press(button)
        show(1.3)
    (HERE / "target/film.yaml").write_text("\n".join(steps) + "\n")
    wokwi(HERE / "board", "--scenario", "../target/film.yaml", "--timeout", "30000")
    (folder / "fingers.txt").write_text("".join(fingers))


def main():
    shots, drawn = HERE / "target/wokwi", HERE / "target/tmp"
    # So that what's compared is from this run.
    shutil.rmtree(shots, ignore_errors=True)
    shots.mkdir(parents=True)
    wokwi(HERE / "board", "--scenario", "scenario.yaml", "--timeout", "20000")
    same = [compare(shots / f"{name}.png", drawn / f"{name}.ppm") for name in ("1-start", "2-plus", "4-away")]
    sys.exit(not all(same))


if __name__ == "__main__":
    film() if "--film" in sys.argv else main()
