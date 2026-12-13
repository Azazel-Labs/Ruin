#!/usr/bin/env python3
"""Turns one same-machine comparison (compare.sh's output) into a batch record: every ref measured in one job on
one machine, each with its numbers and, for Sprig's libraries, its time relative to the batch's anchor round by
round. Relative times are what's comparable between batches: two batches on different machines that share an
anchor (a release tag) can be laid side by side.

    python bench/history/batch.py --dir OUT --out batch.json --platform linux-x64 --id ID --git HARNESS \\
        [--run-url URL]

The first ref in OUT is the anchor. Prints a markdown summary of each ref's change from the anchor, with its spread,
for the run's summary page.
"""

from __future__ import annotations

import argparse
import json
import shlex
import statistics
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fixes  # noqa: E402
import record  # noqa: E402

SCHEMA = 1


def git(repo: Path, *args: str) -> str:
    try:
        return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, check=True).stdout.strip()
    except subprocess.CalledProcessError:
        return ""


def place(repo: Path, commit: str) -> dict:
    """Where a commit is in the history of releases: the release it follows on the first-parent line (`after`; a
    tagged commit follows itself), how many first-parent commits past it (`position`), the next release that
    contains it (`before`), its subject and date."""
    after = git(repo, "describe", "--tags", "--abbrev=0", "--first-parent", "--match", "v[0-9]*", commit)
    position = int(git(repo, "rev-list", "--first-parent", "--count", f"{after}..{commit}") or 0) if after else None
    later = [t for t in git(repo, "tag", "--contains", commit, "--sort=version:refname", "--list", "v[0-9]*").split()
             if t != after]
    return {
        "subject": git(repo, "log", "-1", "--format=%s", commit),
        "after": after or None,
        "position": position,
        "before": later[0] if later else None,
    }


# record.py arguments overlay.sh may give more than once.
REPEATED = {"build_fix"}


def source(path: Path) -> dict:
    """overlay.sh's record.py arguments, as fields: a repeated one (`--build-fix`) as a list."""
    words = shlex.split(path.read_text())
    fields: dict = {}
    for flag, value in zip(words[::2], words[1::2]):
        name = flag.lstrip("-").replace("-", "_")
        if name in REPEATED:
            fields.setdefault(name, []).append(value)
        else:
            fields[name] = value
    return fields


def relative(entry: dict, anchor: dict) -> dict:
    """Each scene's and library's median of the per-round ratios to the anchor (rounds paired by number, as they
    ran next to each other), with the lowest and highest of them: below 1 is faster than the anchor."""
    out: dict = {}
    base = {(r["scene"], r["library"]): r for r in anchor["prepare"]["results"]}
    for row in entry["prepare"]["results"]:
        a = base.get((row["scene"], row["library"]))
        if not a:
            continue
        pairs = [x / y for x, y in zip(row["round_medians_us"], a["round_medians_us"]) if x and y]
        if not pairs:
            continue
        out.setdefault(row["scene"], {})[row["library"]] = {
            "ratio": round(statistics.median(pairs), 4),
            "lo": round(min(pairs), 4),
            "hi": round(max(pairs), 4),
        }
    return out


def summary(batch: dict) -> str:
    refs = batch["refs"]
    anchor = refs[0]
    measured = [r for r in refs[1:] if r["status"] == "measured"]
    lines = [f"## Same-machine comparison ({batch['platform']})", "",
             f"On {batch['machine'].get('cpu')}, {batch['machine'].get('cores')} cores, {batch['rounds']} interleaved "
             f"rounds. Each cell is the ref's time relative to {anchor['ref']}: the median of the rounds' ratios "
             "(rounds paired as they ran), then the lowest and highest. Below 0% is faster."]
    if anchor["status"] != "measured":
        return "\n".join(lines + ["", f"The anchor {anchor['ref']} didn't measure: {anchor['status']}."]) + "\n"
    lines += ["", "| Scene | Library | " + " | ".join([f"{anchor['ref']} µs"] + [r["ref"] for r in measured]) + " |",
              "|---|---|" + "--:|" * (len(measured) + 1)]
    for row in anchor["prepare"]["results"]:
        scene, library = row["scene"], row["library"]
        cells = [f"{row['median_us']:.1f}"]
        for r in measured:
            rel = r["relative"].get(scene, {}).get(library)
            cells.append(f"{(rel['ratio'] - 1) * 100:+.1f}% ({(rel['lo'] - 1) * 100:+.1f}..{(rel['hi'] - 1) * 100:+.1f})"
                         if rel else "")
        lines.append(f"| {scene} | {library} | " + " | ".join(cells) + " |")
    skipped = [r for r in refs if r["status"] != "measured"]
    if skipped:
        lines += ["", "Skipped: " + ", ".join(f"{r['ref']} ({r['status']})" for r in skipped) + "."]
    return "\n".join(lines) + "\n"


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--dir", required=True, type=Path, help="compare.sh's OUT")
    p.add_argument("--out", required=True, type=Path)
    p.add_argument("--platform", required=True)
    p.add_argument("--id", required=True, help="the batch's name, unique on bench-data")
    p.add_argument("--git", required=True, type=Path, help="a clone with every commit and tag")
    p.add_argument("--run-url", default="")
    args = p.parse_args()

    dirs = sorted(args.dir.glob("ref-*"), key=lambda d: int(d.name.split("-")[1]))
    refs = []
    rounds = 0
    harness = None
    for d in dirs:
        ref = (d / "ref").read_text().strip()
        status = (d / "status").read_text().strip() if (d / "status").exists() else "not measured"
        commit = git(args.git, "rev-parse", f"{ref}^{{commit}}")
        entry: dict = {"ref": ref, "commit": commit or None, "status": status}
        if commit:
            entry.update(place(args.git, commit))
            entry["date"] = git(args.git, "log", "-1", "--format=%cI", commit)
        if (d / "source").exists():
            fields = source(d / "source")
            entry["version"] = fields.get("version")
            entry["tag"] = fields.get("tag")
            harness = harness or {"commit": fields.get("harness_commit"), "tree": fields.get("harness_tree")}
            if fields.get("build_fix"):
                entry["build_fixes"] = [fixes.describe(name) for name in fields["build_fix"]]
        entry["lock_adjusted"] = (d / "lock").exists()
        # A batch from before fixes.py says which Glyphux crates it raised (compare.sh's `assist`).
        if (d / "assist").exists():
            entry["build_assist"] = (d / "assist").read_text().split("\n")[:-1]
        entry["libraries"] = record.libraries(d / "Cargo.lock")
        if status == "measured":
            entry["prepare"] = record.prepare(d / "prepare")
            rounds = max(rounds, entry["prepare"]["rounds"])
        refs.append(entry)
    if not refs:
        raise SystemExit(f"nothing in {args.dir}")
    anchor = refs[0]
    for entry in refs[1:]:
        if entry["status"] == "measured" and anchor["status"] == "measured":
            entry["relative"] = relative(entry, anchor)
    batch = {
        "schema": SCHEMA,
        "id": args.id,
        "platform": args.platform,
        "measured": datetime.now(timezone.utc).replace(microsecond=0).isoformat(),
        "run": args.run_url or None,
        "machine": record.machine(),
        "harness": harness,
        "rounds": rounds,
        "order": "interleaved, alternating direction",
        "anchor": anchor["commit"],
        "refs": refs,
    }
    # The preparation suite draws through no adapter, so a batch's setup is its CPU alone.
    batch["hardware"] = record.hardware(batch["machine"])
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(batch, indent=1) + "\n")
    print(summary(batch))


if __name__ == "__main__":
    main()
