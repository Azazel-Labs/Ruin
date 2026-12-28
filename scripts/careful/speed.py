#!/usr/bin/env python3
"""Times each of the bench's scenes in this release and in the one that did it fastest, by turns on one machine, and fails
when one got slower.

    python3 scripts/careful/speed.py --new BENCH --old VERSION=BENCH... [--rounds N] [--found FOUND.json] [--keep ROUNDS.json]

BENCH is a built ruin-bench; all have this commit's scenes. best.json says which release each scene is held to; one with
no mark yet is timed against the last VERSION given. Machines and moments differ by more than most changes do, so a scene
counts as slower only when it's slower by LIMIT and every one of its rounds is slower than all of the other release's.
What seems slower is timed again on its own before it's believed. LIMIT is over all releases together, as the release a
scene is held to stays the same until one is faster. Only the maintainer's OK lets a slower one through (best.py).

FOUND.json gets what's clearly faster, whose mark becomes this release. ROUNDS.json gets every round's time.
"""
import argparse, json, os, statistics, subprocess, tempfile

import best, common

# How much slower than the fastest release a scene may be, and the time below which it's mostly noise.
LIMIT, FLOOR_US = 1.10, 1.0
# How much faster one has to be for its mark to move: a small gain could be the machine's, and would hold the next
# release to a time that was luck.
GAIN = 0.95
# Short scenes with rounds that take 1.4 to 2 times as long as others of the same build, in every release: when the bench
# and the software renderer's own thread get the two halves of one core. How many of those a build gets is luck, so their
# fastest rounds are compared, and not the middle ones.
# DEBT(until the bench waits for its copies before it times the next frame): then the middle ones are right here too.
UNEVEN = {"idle", "hover", "scrolling", "long-list", "feed"}


def time(bench, scene=None):
    """{(scene, library): median µs} of one round."""
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "round.json")
        subprocess.run([bench, "--library", "ruin,ruin-im", "--json", path, *(["--scene", scene] if scene else [])],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env={**os.environ, "CI": "1"})
        with open(path, encoding="utf-8") as f:
            return {(r["scene"], r["library"]): r["median_us"] for r in json.load(f) if "median_us" in r}


def rounds(benches, n, scene=None):
    """`n` rounds of each by turns: {key: [µs]} for each of `benches`."""
    out = [{} for _ in benches]
    for i in range(n):
        # The order turns around each time, so that none always gets the machine as the same one left it.
        for side in range(len(benches)) if i % 2 == 0 else reversed(range(len(benches))):
            for key, us in time(benches[side], scene).items():
                out[side].setdefault(key, []).append(us)
    return out


def typical(scene, times):
    """The round that stands for all of a scene's."""
    return min(times) if scene in UNEVEN else statistics.median(times)


def slower(scene, old, new, limit=LIMIT):
    """How many times slower `new`'s rounds are than `old`'s, or None when that isn't clear."""
    before, after = typical(scene, old), typical(scene, new)
    ratio = after / max(before, 1e-9)
    return ratio if ratio > limit and (scene in UNEVEN or min(new) > max(old)) and after > FLOOR_US else None


def compare(old, new, held, last, again):
    """What the rounds say, as (the table's rows, what's too slow, {scene: how many times as long as its mark, or None for
    a new mark}). `old` is {version: {key: [µs]}}, `held` {scene: version}, and `again(version, key)` times one more."""
    rows, wrong, found = [], [], {}
    for key in sorted(new):
        name = f"{key[0]} ({key[1]})"
        version = held.get(name, last)
        before, after, said = old.get(version, {}).get(key), new[key], ""
        if before is None:
            if name in held:
                wrong.append(f"{name} is held to {version}, which couldn't be timed")
            continue
        if slower(key[0], before, after) or slower(key[0], after, before, 1 / GAIN):
            more_old, more_new = again(version, key)
            before, after = before + more_old, after + more_new
            if ratio := slower(key[0], before, after):
                said = "slower"
                wrong.append(f"{name} takes {ratio:.2f} times as long as in {version}, the fastest it has been")
            elif ratio := slower(key[0], after, before, 1 / GAIN):
                said = "faster"
                found[name] = round(1 / ratio, 3)
        if name not in held and name not in found:
            # This one is as good a start as the last release.
            found[name] = None
        a, b = typical(key[0], before), typical(key[0], after)
        rows.append((name, version, f"{a:.1f}", f"{b:.1f}", f"{b / max(a, 1e-9) - 1:+.0%}", said))
    return rows, wrong, found


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--new", required=True)
    ap.add_argument("--old", required=True, nargs="+", metavar="VERSION=BENCH")
    ap.add_argument("--rounds", type=int, default=5)
    ap.add_argument("--found")
    ap.add_argument("--keep")
    args = ap.parse_args()
    new, old = os.path.abspath(args.new), dict(o.split("=", 1) for o in args.old)
    old = {v: os.path.abspath(p) for v, p in old.items()}
    report = common.Report("Speed, against the fastest release of each scene")
    versions = list(old)
    *timed, now = rounds([*old.values(), new], args.rounds)
    kept = [{"version": version, "scene": f"{s} ({library})", "us": times} for version, side in zip([*versions, "new"], [*timed, now])
            for (s, library), times in side.items()]

    def again(version, key):
        a, b = (side.get(key, []) for side in rounds([old[version], new], args.rounds, key[0]))
        kept.extend({"version": v, "scene": f"{key[0]} ({key[1]})", "us": times, "again": True} for v, times in ((version, a), ("new", b)))
        return a, b

    held = {scene: mark["release"] for scene, mark in best.load()["speed"].items()}
    rows, wrong, found = compare(dict(zip(versions, timed)), now, held, versions[-1], again)
    report.table(["Scene", "Fastest in", "Then, µs", "Now, µs", "Change", ""], rows)
    for scene in sorted(held.keys() - {f"{s} ({library})" for s, library in now}):
        report.problem(f"{scene} has a mark, and isn't timed any more")
    for w in wrong:
        report.problem(f"{w}. Win it back, or ask the maintainer whether its mark may be raised (RELEASING.md, What may cost more)")
    if args.found:
        with open(args.found, "w", encoding="utf-8") as f:
            json.dump({"speed": found}, f)
    if args.keep:
        with open(args.keep, "w", encoding="utf-8") as f:
            json.dump(kept, f, indent=1)
    report.end()


if __name__ == "__main__":
    main()
