#!/usr/bin/env python3
"""Adds a release's records to a checkout of the `bench-data` branch, with the scenes video if it's the newest
release, and rewrites its index.

    python bench/history/store.py --data bench-data --record linux-x64.json --record windows-x64.json \
        [--video video/]

The branch keeps one JSON file per version and platform, `runs/<version>/<platform>.json`, for every version
measured; measuring a version again replaces its files. `index.json` lists every version, oldest first.

It keeps one video, `video/scenes.mp4`, of what every scene draws in the newest release stored, and
`video/scenes.json`, where each scene starts in it. The video explains the numbers; it isn't for comparing releases,
so storing an earlier release (back-filling) leaves it as it is. The Bench workflow commits the branch as a single
commit each time, so a replaced video really goes.
"""

from __future__ import annotations

import argparse
import json
import re
import shutil
from datetime import datetime, timezone
from pathlib import Path

SCHEMA = 1

README = """# Sprig performance history

Data for the [performance history page](https://azazel-labs.github.io/Sprig/history/), written by the Bench
workflow (`.github/workflows/bench.yml`) when a release is tagged. Nothing here is edited by hand.

- `index.json`: every version measured, oldest first, and which version the video shows.
- `runs/<version>/<platform>.json`: one runner's numbers for that version (see `bench/history/README.md` on `main`).
- `video/scenes.mp4`: what every scene draws, in the newest release stored; `video/scenes.json` says where each
  scene starts in it.

The branch is a single commit, replaced each time a release is stored, so it stays small to clone.
"""


def version_key(version: str) -> tuple:
    """Orders X.Y.Z versions, a pre-release before its release."""
    core, _, pre = version.partition("-")
    numbers = tuple(int(n) for n in re.findall(r"\d+", core))
    return numbers + ((0, pre) if pre else (1, ""),)


def store_video(data: Path, video: Path, version: str) -> bool:
    """Puts the scenes video of `version` in if no later version is stored; returns whether it did."""
    stored = [d.name for d in (data / "runs").iterdir() if d.is_dir()]
    if any(version_key(v) > version_key(version) for v in stored):
        return False
    segments = json.loads((video / "scenes.json").read_text())
    out = data / "video"
    out.mkdir(exist_ok=True)
    shutil.copyfile(video / "scenes.mp4", out / "scenes.mp4")
    segments = {"schema": SCHEMA, "version": version, **segments}
    (out / "scenes.json").write_text(json.dumps(segments, indent=1) + "\n")
    return True


def index(data: Path) -> dict:
    versions = []
    for directory in (data / "runs").iterdir():
        if not directory.is_dir():
            continue
        platforms = {}
        for path in sorted(directory.glob("*.json")):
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
            }
        )
    versions.sort(key=lambda v: version_key(v["version"]))
    video = None
    if (data / "video" / "scenes.json").exists():
        segments = json.loads((data / "video" / "scenes.json").read_text())
        video = {"version": segments["version"], "file": "video/scenes.mp4", "segments": "video/scenes.json"}
    return {
        "schema": SCHEMA,
        "updated": datetime.now(timezone.utc).replace(microsecond=0).isoformat(),
        "versions": versions,
        "video": video,
    }


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--data", required=True, type=Path, help="the bench-data checkout")
    p.add_argument("--record", required=True, type=Path, action="append", help="a record.py record; repeat for each")
    p.add_argument("--video", type=Path, help="the --video output directory: scenes.mp4 and scenes.json")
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
    if args.video and (args.video / "scenes.mp4").exists():
        if store_video(args.data, args.video, version):
            print(f"the video now shows {version}")
        else:
            print(f"the video stays as it is: a later version than {version} is stored")
    # What earlier versions of this script kept: a clip per scene and library, for each version.
    for old in [args.data / "clips", *(args.data / "runs").glob("*/clips.json")]:
        if old.is_dir():
            shutil.rmtree(old)
        elif old.exists():
            old.unlink()
    (args.data / "index.json").write_text(json.dumps(index(args.data), indent=1) + "\n")
    (args.data / "README.md").write_text(README)
    print(f"stored {version}: {', '.join(r['platform'] for r in records)}")


if __name__ == "__main__":
    main()
