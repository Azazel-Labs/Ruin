#!/usr/bin/env python3
"""Adds a release's records to a checkout of the `bench-data` branch, with the scenes video if it's the newest
release, and same-machine batches of commits (batch.py), and rewrites its index.

    python bench/history/store.py --data bench-data --record v0.98.0-linux-x64.json --record v0.98.0-windows-x64.json \
        [--video video/ [--video-version 0.98.0]] [--batch batch.json ...]

Records of several versions can be stored at once (a back-fill).

Batches are kept apart from releases, in `batches/<id>/<platform>.json`: each is several refs (commits between
releases, and the release they're measured against, the anchor) measured in one job on one machine. Their times
are compared with the anchor's from the same batch, not with release records.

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
- `batches/<id>/<platform>.json`: commits measured back to back on one machine with the release they're compared
  with, for the commit points between releases.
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
        "batches": batches(data),
    }


def batches(data: Path) -> list:
    """Every batch stored, oldest first: where it is, its machine, its anchor and every ref it measured (or skipped),
    with where each sits among the releases."""
    out = []
    for path in sorted((data / "batches").glob("*/*.json")) if (data / "batches").is_dir() else []:
        batch = json.loads(path.read_text())
        out.append(
            {
                "id": batch["id"],
                "platform": batch["platform"],
                "file": f"batches/{path.parent.name}/{path.name}",
                "measured": batch["measured"],
                "cpu": batch["machine"].get("cpu"),
                "harness": (batch.get("harness") or {}).get("tree"),
                "anchor": batch["anchor"],
                "refs": [
                    {k: r.get(k) for k in ("ref", "commit", "version", "tag", "subject", "date", "after", "position",
                                            "before", "status")}
                    for r in batch["refs"]
                ],
            }
        )
    out.sort(key=lambda b: b["measured"])
    return out


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--data", required=True, type=Path, help="the bench-data checkout")
    p.add_argument("--record", type=Path, action="append", default=[], help="a record.py record; repeat for each")
    p.add_argument("--batch", type=Path, action="append", default=[], help="a batch.py batch; repeat for each")
    p.add_argument("--video", type=Path, help="the --video output directory: scenes.mp4 and scenes.json")
    p.add_argument("--video-version", help="the version the video shows; needed when the records are of several")
    args = p.parse_args()

    records = [json.loads(p.read_text()) for p in args.record]
    if any(r.get("schema") != SCHEMA for r in records):
        raise SystemExit(f"records must be of schema {SCHEMA}")
    by_version: dict = {}
    for record in records:
        by_version.setdefault(record["version"], []).append(record)
    for version, of_version in sorted(by_version.items(), key=lambda v: version_key(v[0])):
        if not re.fullmatch(r"\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?", version):
            raise SystemExit(f"not a version: {version}")
        runs = args.data / "runs" / version
        runs.mkdir(parents=True, exist_ok=True)
        for record in of_version:
            (runs / f"{record['platform']}.json").write_text(json.dumps(record, indent=1) + "\n")
        print(f"stored {version}: {', '.join(r['platform'] for r in of_version)}")
    for path in args.batch:
        batch = json.loads(path.read_text())
        if batch.get("schema") != SCHEMA or not re.fullmatch(r"[0-9A-Za-z._-]+", batch["id"]):
            raise SystemExit(f"not a batch of schema {SCHEMA}: {path}")
        directory = args.data / "batches" / batch["id"]
        directory.mkdir(parents=True, exist_ok=True)
        (directory / f"{batch['platform']}.json").write_text(json.dumps(batch, indent=1) + "\n")
        print(f"stored batch {batch['id']}: {', '.join(r['ref'] + ('' if r['status'] == 'measured' else ' (' + r['status'] + ')') for r in batch['refs'])}")
    if not records and not args.batch:
        raise SystemExit("nothing to store: give --record or --batch")
    if args.video and (args.video / "scenes.mp4").exists():
        version = args.video_version or (next(iter(by_version)) if len(by_version) == 1 else None)
        if not version:
            raise SystemExit("records of several versions: say which the video shows with --video-version")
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


if __name__ == "__main__":
    main()
