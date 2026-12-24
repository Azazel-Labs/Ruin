#!/usr/bin/env python3
"""Times the bench's scenes in the last release and in this one, by turns on one machine, and fails when one got slower.

    python3 scripts/careful/speed.py --old BENCH --new BENCH [--rounds N]

BENCH is a built ruin-bench; both have this commit's scenes. Machines and moments differ by more than most changes do,
so a scene counts as slower only when it's slower by LIMIT and every one of its rounds is slower than all of the last
release's. What seems slower is timed again on its own before it's believed. A note may say `<!-- allow: speed -->`.
"""
import argparse, json, os, statistics, subprocess, tempfile

import common

# How much slower than the last release a scene may be, and the time below which it's mostly noise.
LIMIT, FLOOR_US = 1.10, 1.0


def time(bench, scene=None):
    """{(scene, library): median µs} of one round."""
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "round.json")
        subprocess.run([bench, "--library", "ruin,ruin-im", "--json", path, *(["--scene", scene] if scene else [])],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env={**os.environ, "CI": "1"})
        with open(path, encoding="utf-8") as f:
            return {(r["scene"], r["library"]): r["median_us"] for r in json.load(f) if "median_us" in r}


def rounds(old, new, n, scene=None):
    """`n` rounds of each by turns, as ({key: [µs]} of the old, of the new)."""
    out = {}, {}
    for i in range(n):
        # The one that goes first swaps, so that neither always gets the machine as the other left it.
        for side in ((0, 1) if i % 2 == 0 else (1, 0)):
            for key, us in time((old, new)[side], scene).items():
                out[side].setdefault(key, []).append(us)
    return out


def slower(old, new):
    """How many times slower `new`'s rounds are than `old`'s, or None when that isn't clear."""
    ratio = statistics.median(new) / max(statistics.median(old), 1e-9)
    return ratio if ratio > LIMIT and min(new) > max(old) and statistics.median(new) > FLOOR_US else None


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--old", required=True)
    ap.add_argument("--new", required=True)
    ap.add_argument("--rounds", type=int, default=5)
    args = ap.parse_args()
    benches = os.path.abspath(args.old), os.path.abspath(args.new)
    report = common.Report("Speed, against the last release")
    old, new = rounds(*benches, args.rounds)
    rows, wrong = [], []
    for key in sorted(old.keys() & new.keys()):
        before, after, said = old[key], new[key], ""
        if slower(before, after):
            more_old, more_new = rounds(*benches, args.rounds, key[0])
            before, after = before + more_old.get(key, []), after + more_new.get(key, [])
            if ratio := slower(before, after):
                said = "slower"
                wrong.append(f"{key[0]} ({key[1]}) takes {ratio:.2f} times as long as in the last release")
        elif slower(after, before):
            said = "faster"
        a, b = statistics.median(before), statistics.median(after)
        rows.append((f"{key[0]} ({key[1]})", f"{a:.1f}", f"{b:.1f}", f"{b / max(a, 1e-9) - 1:+.0%}", said))
    report.table(["Scene", "Last release, µs", "Now, µs", "Change", ""], rows)
    for w in wrong:
        if common.allowed("speed"):
            report.say(f"- {w}. A note allows it")
        else:
            report.problem(w)
    report.end()


if __name__ == "__main__":
    main()
