#!/usr/bin/env python3
"""Finds which commits between two releases moved Sprig's times, with same-machine batches (compare.sh, batch.py).

First sample the span, every k-th first-parent commit and the later release, each batch measured against the
earlier release (the anchor):

    python bench/history/commits.py sample v0.98.0..v0.99.0 --every 10 [--dispatch]

Then, once those batches are stored on bench-data, narrow down: between each two neighbors measured where a scene
moved more than noise, the commits not measured yet (all of them if few, else every k-th again):

    python bench/history/commits.py narrow v0.98.0..v0.99.0 [--dispatch] [--threshold 0.05]

and repeat until each move sits on one commit; `narrow` prints those it pins down. Commits a batch skipped
(they don't build or run) aren't tried again, unless --retry-skipped (after a harness change that might build
them), and a move behind them is pinned to the span they make up. --dispatch starts the Bench
workflow (`gh workflow run`) with the refs; without it, it prints the command. Runs on any later span the same
way. Batches of different machines are comparable through their shared anchor: every number is relative to it.
"""

from __future__ import annotations

import argparse
import json
import statistics
import subprocess
import urllib.request
from pathlib import Path

DATA = "https://raw.githubusercontent.com/Azazel-Labs/Sprig/bench-data/"
# The libraries whose moves are looked for.
LIBRARIES = ("sprig", "sprig-im")


def git(*args: str) -> str:
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout.strip()


def span(text: str) -> tuple[str, str, list[str]]:
    """The span's ends and its first-parent commits after the start, oldest first (the end last)."""
    start, _, end = text.partition("..")
    commits = git("rev-list", "--first-parent", "--reverse", f"{start}..{end}").split()
    return start, end, commits


def every(commits: list[str], k: int) -> list[str]:
    """Every k-th commit, and the last."""
    picked = commits[k - 1 :: k]
    if commits and (not picked or picked[-1] != commits[-1]):
        picked.append(commits[-1])
    return picked


def load(source: str, path: str) -> dict:
    if source.startswith("http"):
        with urllib.request.urlopen(source + path, timeout=30) as response:
            return json.load(response)
    return json.loads((Path(source) / path).read_text())


def measured(source: str, anchor: str) -> tuple[dict, dict]:
    """Per commit measured against `anchor`: for each scene and library, the median over its batches of the
    relative time, and the lowest and highest of the rounds. Then the commits skipped and never measured, with
    why (such as "doesn't build")."""
    anchor_commit = git("rev-parse", f"{anchor}^{{commit}}")
    index = load(source, "index.json")
    per: dict = {}
    skipped: dict = {}
    for b in index.get("batches", []):
        if b["anchor"] != anchor_commit:
            continue
        batch = load(source, b["file"])
        for ref in batch["refs"][1:]:
            if ref["status"] != "measured" and ref.get("commit"):
                skipped[ref["commit"]] = ref["status"]
            if ref["status"] != "measured" or not ref.get("relative"):
                continue
            for scene, libraries in ref["relative"].items():
                for library, rel in libraries.items():
                    if library in LIBRARIES:
                        per.setdefault(ref["commit"], {}).setdefault((scene, library), []).append(rel)
    out: dict = {}
    for commit, cells in per.items():
        out[commit] = {
            key: {
                "ratio": statistics.median(r["ratio"] for r in rels),
                "lo": min(r["lo"] for r in rels),
                "hi": max(r["hi"] for r in rels),
            }
            for key, rels in cells.items()
        }
    return out, {c: why for c, why in skipped.items() if c not in out}


def moves(a: dict, b: dict, threshold: float) -> list[tuple]:
    """The scenes that moved between two measured commits beyond noise: by more than `threshold` and with their
    rounds' ranges apart."""
    out = []
    for key in sorted(set(a) & set(b)):
        x, y = a[key], b[key]
        change = y["ratio"] / x["ratio"] - 1
        if abs(change) > threshold and (y["lo"] > x["hi"] or y["hi"] < x["lo"]):
            out.append((key, change))
    return out


def dispatch(anchor: str, refs: list[str], go: bool, workflow_ref: str, batch: int) -> None:
    command = ["gh", "workflow", "run", "bench.yml", "--ref", workflow_ref, "-f", "compare=true", "-f",
               f"anchor={anchor}", "-f", f"ref={' '.join(refs)}", "-f", "windows=false", "-f", "store=true",
               "-f", f"batch={batch}", "-f", f"libraries={','.join(LIBRARIES)}"]
    if go:
        subprocess.run(command, check=True)
        print(f"dispatched {len(refs)} refs against {anchor}")
    else:
        print(" ".join(f"'{c}'" if " " in c or not c else c for c in command))


def short(commit: str) -> str:
    return f"{commit[:9]} {git('log', '-1', '--format=%s', commit)[:90]}"


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("mode", choices=["sample", "narrow"])
    p.add_argument("span", help="START..END, such as v0.98.0..v0.99.0; START is the anchor")
    p.add_argument("--every", type=int, default=10, help="sample every k-th commit (default 10)")
    p.add_argument("--threshold", type=float, default=0.05, help="a move smaller than this is noise (default 5%%)")
    p.add_argument("--data", default=DATA, help="bench-data: its raw URL (default) or a checkout")
    p.add_argument("--workflow-ref", default="main", help="the branch whose Bench workflow and harness measure")
    p.add_argument("--batch", type=int, default=8, help="refs per job besides the anchor (default 8)")
    p.add_argument("--dispatch", action="store_true", help="start the Bench workflow rather than print the command")
    p.add_argument("--retry-skipped", action="store_true", help="try commits again that a batch couldn't build")
    args = p.parse_args()

    start, end, commits = span(args.span)
    if not commits:
        raise SystemExit(f"no commits in {args.span}")
    if args.mode == "sample":
        refs = every(commits, args.every)
        print(f"{len(commits)} first-parent commits in {args.span}; measuring {len(refs)}:")
        for c in refs:
            print("  " + short(c))
        dispatch(start, refs, args.dispatch, args.workflow_ref, args.batch)
        return

    numbers, skipped = measured(args.data, start)
    if args.retry_skipped:
        skipped = {}
    zero = {"ratio": 1.0, "lo": 1.0, "hi": 1.0}
    # The anchor is exactly 1 against itself.
    points = [(start, None)] + [(c, numbers[c]) for c in commits if c in numbers]
    print(f"{len(points) - 1} of {len(commits)} commits in {args.span} measured against {start}"
          + (f", {len(skipped)} skipped" if skipped else ""))
    wanted: list[str] = []
    for (a, na), (b, nb) in zip(points, points[1:]):
        na = na or {key: zero for key in nb}
        found = moves(na, nb, args.threshold)
        if not found:
            continue
        between = commits[commits.index(a) + 1 if a in commits else 0 : commits.index(b)]
        what = ", ".join(f"{scene}/{library} {change * 100:+.1f}%" for (scene, library), change in found)
        broken = [c for c in between if c in skipped]
        between = [c for c in between if c not in skipped]
        if not between:
            if broken:
                # Commits that don't build hide which of them moved it: the move is somewhere in them or in b.
                print(f"pinned to {len(broken) + 1} commits, {len(broken)} of them skipped "
                      f"({', '.join(sorted(set(skipped[c] for c in broken)))}): {broken[0][:9]}..{short(b)}: {what}")
            else:
                print(f"pinned: {short(b)}: {what}")
            continue
        print(f"between {a[:9]} and {b[:9]} ({len(between)} unmeasured): {what}")
        k = max(1, len(between) // args.every) if len(between) > args.every else 1
        wanted += every(between, k) if k > 1 else between
    wanted = list(dict.fromkeys(wanted))
    if wanted:
        dispatch(start, wanted, args.dispatch, args.workflow_ref, args.batch)
    else:
        print("nothing left to narrow")


if __name__ == "__main__":
    main()
