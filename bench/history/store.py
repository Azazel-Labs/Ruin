#!/usr/bin/env python3
"""Adds a release's records and clips to a checkout of the `bench-data` branch, and rewrites its index.

    python bench/history/store.py --data bench-data --record linux-x64.json --record windows-x64.json \
        [--clips clips/] [--keep-clips 12]

The branch keeps one JSON file per version and platform, `runs/<version>/<platform>.json`, and the version's clips
as `runs/<version>/clips.json`, which names each scene's and library's clip. The clips themselves are stored once
each, by content (`clips/<hash>.webp`), so a clip that didn't change from one release to the next (every other
library's, and Sprig's where its drawing didn't change) costs nothing. Measuring a version again replaces its
files. `index.json` lists every version, oldest first.

Numbers are kept for every version; clips only for the newest `--keep-clips` versions, so the branch stays small for
everyone who clones Sprig. The Bench workflow commits the branch as a single commit each time, so clips that were
dropped really go.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import shutil
from datetime import datetime, timezone
from pathlib import Path

SCHEMA = 1

README = """# Sprig performance history

Data for the [performance history page](https://azazel-labs.github.io/Sprig/history/), written by the Bench
workflow (`.github/workflows/bench.yml`) when a release is tagged. Nothing here is edited by hand.

- `index.json`: every version measured, oldest first.
- `runs/<version>/<platform>.json`: one runner's numbers for that version (see `bench/history/README.md` on `main`).
- `runs/<version>/clips.json`: the version's clips, by suite, scene and library.
- `clips/<hash>.webp`: the clips, stored once each by content, for the newest releases only.

The branch is a single commit, replaced each time a release is stored, so it stays small to clone.
"""


def version_key(version: str) -> tuple:
    """Orders X.Y.Z versions, a pre-release before its release."""
    core, _, pre = version.partition("-")
    numbers = tuple(int(n) for n in re.findall(r"\d+", core))
    return numbers + ((0, pre) if pre else (1, ""),)


def store_clips(data: Path, clips: Path, version: str) -> dict:
    """Copies `clips/<suite>/<scene>/<library>.webp` in by content; returns the map of what's where."""
    found: dict = {}
    for path in sorted(clips.rglob("*.webp")):
        suite, scene = path.parent.parent.name, path.parent.name
        digest = hashlib.sha256(path.read_bytes()).hexdigest()[:20]
        target = data / "clips" / f"{digest}.webp"
        if not target.exists():
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
        found.setdefault(suite, {}).setdefault(scene, {})[path.stem] = f"clips/{digest}.webp"
    if found:
        out = data / "runs" / version / "clips.json"
        out.write_text(json.dumps({"schema": SCHEMA, "version": version, "clips": found}, indent=1) + "\n")
    return found


def prune_clips(data: Path, keep: int) -> int:
    """Drops the clips of all but the newest `keep` versions that have them; returns how many files went."""
    runs = data / "runs"
    with_clips = sorted((d for d in runs.iterdir() if (d / "clips.json").exists()), key=lambda d: version_key(d.name))
    for directory in with_clips[: max(0, len(with_clips) - keep)]:
        (directory / "clips.json").unlink()
    used = set()
    for path in runs.glob("*/clips.json"):
        for scenes in json.loads(path.read_text())["clips"].values():
            for libraries in scenes.values():
                used.update(libraries.values())
    gone = 0
    for path in (data / "clips").glob("*.webp") if (data / "clips").exists() else []:
        if f"clips/{path.name}" not in used:
            path.unlink()
            gone += 1
    return gone


def index(data: Path) -> dict:
    versions = []
    for directory in (data / "runs").iterdir():
        if not directory.is_dir():
            continue
        platforms = {}
        for path in sorted(directory.glob("*.json")):
            if path.name == "clips.json":
                continue
            record = json.loads(path.read_text())
            platforms[record["platform"]] = {
                "file": f"runs/{directory.name}/{path.name}",
                "harness": record["harness"]["tree"],
                "cpu": record["machine"].get("cpu"),
            }
        if not platforms:
            continue
        first = json.loads((data / next(iter(platforms.values()))["file"]).read_text())
        versions.append(
            {
                "version": directory.name,
                "tag": first.get("tag"),
                "commit": first["commit"],
                "date": first["date"],
                "platforms": platforms,
                "clips": f"runs/{directory.name}/clips.json" if (directory / "clips.json").exists() else None,
            }
        )
    versions.sort(key=lambda v: version_key(v["version"]))
    return {
        "schema": SCHEMA,
        "updated": datetime.now(timezone.utc).replace(microsecond=0).isoformat(),
        "versions": versions,
    }


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--data", required=True, type=Path, help="the bench-data checkout")
    p.add_argument("--record", required=True, type=Path, action="append", help="a record.py record; repeat for each")
    p.add_argument("--clips", type=Path, help="the --clips output directory")
    p.add_argument("--keep-clips", type=int, default=12, help="how many of the newest versions keep their clips")
    args = p.parse_args()

    records = [json.loads(p.read_text()) for p in args.record]
    if any(r.get("schema") != SCHEMA for r in records):
        raise SystemExit(f"records must be of schema {SCHEMA}")
    versions = {r["version"] for r in records}
    if len(versions) != 1:
        raise SystemExit(f"records of more than one version: {sorted(versions)}")
    version = versions.pop()
    if not re.fullmatch(r"\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?", version):
        raise SystemExit(f"not a version: {version}")
    runs = args.data / "runs" / version
    runs.mkdir(parents=True, exist_ok=True)
    for record in records:
        (runs / f"{record['platform']}.json").write_text(json.dumps(record, indent=1) + "\n")
    if args.clips and args.clips.exists():
        found = store_clips(args.data, args.clips, version)
        print(f"{sum(len(l) for s in found.values() for l in s.values())} clips for {version}")
    gone = prune_clips(args.data, args.keep_clips)
    if gone:
        print(f"dropped {gone} clips of older versions")
    (args.data / "index.json").write_text(json.dumps(index(args.data), indent=1) + "\n")
    readme = args.data / "README.md"
    if not readme.exists():
        readme.write_text(README)
    print(f"stored {version}: {', '.join(r['platform'] for r in records)}")


if __name__ == "__main__":
    main()
