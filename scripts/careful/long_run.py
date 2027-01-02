#!/usr/bin/env python3
"""Leaves `ruin view` open for a while, as someone's app would be, and watches that it keeps running in the memory it had.

    xvfb-run -a python3 scripts/careful/long_run.py --new RUIN [--minutes N]

Linux only (it reads /proc). Each window does something for the whole time: an animated page on the GPU and on the CPU, a
HUD whose numbers change, and a page saved again several times a second, which `view` reads again each time. A leak
grows for as long as it runs, so what a window holds in the last fifth of the time is compared with what it held
after the first fifth, when it has warmed up.
"""
import argparse, os, shutil, subprocess, tempfile, threading, time

import common

# What a window may grow by after it has warmed up: a share of what it held then, and at least this much.
SHARE, LEAST = 0.10, 8


def held(pid):
    """What the process holds, in MB, or None once it's gone. Memory it shares with others doesn't count."""
    try:
        with open(f"/proc/{pid}/smaps_rollup") as f:
            fields = dict(line.split(":", 1) for line in f if ":" in line)
        return sum(int(fields[k].split()[0]) for k in ("Private_Dirty", "Private_Clean", "Swap")) / 1024
    except (OSError, KeyError, ValueError):
        return None


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--new", required=True)
    ap.add_argument("--minutes", type=float, default=12)
    args = ap.parse_args()
    ruin = os.path.abspath(args.new)
    report = common.Report(f"Left open for {args.minutes:g} minutes")
    folder = tempfile.mkdtemp(prefix="ruin-long-run-")
    shutil.copytree(os.path.join(common.ROOT, "examples"), f"{folder}/examples")
    saved = f"{folder}/examples/menu.html"
    done = threading.Event()

    def save_again():
        with open(saved, encoding="utf-8") as f:
            text = f.read()
        n = 0
        while not done.wait(0.3):
            n += 1
            # Another text and another rule each time, so that nothing kept by its content is found again.
            with open(f"{saved}.new", "w", encoding="utf-8") as f:
                f.write(text + f"<style>.saved-{n} {{ width: {n}px }}</style><p class=\"saved-{n}\">Saved {n} times</p>")
            os.replace(f"{saved}.new", saved)

    windows = []
    for name, args_of in [
        ("An animated page on the GPU", ["examples/animation.html", "--renderer", "gpu"]),
        ("An animated page on the CPU", ["examples/animation.html", "--renderer", "software"]),
        ("A HUD whose numbers change", ["hud.rs", "--renderer", "software"]),
        ("A page saved three times a second", ["examples/menu.html", "--renderer", "software"]),
    ]:
        log = open(f"{folder}/{len(windows)}.txt", "w+", encoding="utf-8")
        windows.append((name, subprocess.Popen([ruin, "view", *args_of, "--size", "640x480"], cwd=folder, stdout=log, stderr=log), log, []))
    threading.Thread(target=save_again, daemon=True).start()
    end = time.monotonic() + args.minutes * 60
    while time.monotonic() < end:
        time.sleep(2)
        for _, process, _, seen in windows:
            if process.poll() is None:
                seen.append(held(process.pid) or 0)
    done.set()

    rows, wrong = [], []
    for name, process, log, seen in windows:
        ended = process.poll()
        if ended is None:
            process.terminate()
            process.wait(30)
        else:
            log.seek(0)
            wrong.append(f"{name} ended by itself with {ended}: {log.read().strip()[-400:]}")
        if len(seen) < 10:
            continue
        fifth = len(seen) // 5
        first, last = (sorted(part)[len(part) // 2] for part in (seen[fifth:2 * fifth], seen[-fifth:]))
        rows.append((name, f"{first:.1f} MB", f"{last:.1f} MB", f"{last - first:+.1f} MB"))
        if ended is None and last - first > max(LEAST, first * SHARE):
            wrong.append(f"{name} holds {last:.0f} MB in the end and held {first:.0f} MB once warmed up: it grows for as long as it's open")
    report.table(["Window", "Warmed up", "In the end", "Grew"], rows)
    for w in wrong:
        report.problem(w)
    report.end()


if __name__ == "__main__":
    main()
