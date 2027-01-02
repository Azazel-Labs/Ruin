#!/usr/bin/env python3
"""Adds a release's records to a checkout of the `bench-data` branch, with the scenes video if it's the newest
release, and same-machine batches of commits (batch.py), and rebuilds its index and the README charts.

    python bench/history/store.py --data bench-data --record v0.98.0-linux-x64.json --record v0.98.0-windows-x64.json \
        [--video video/ [--video-version 0.98.0]] [--batch batch.json ...]

Records of several versions can be stored at once (a back-fill).

Batches are kept apart from releases, in `batches/<id>/<platform>.json`: each is several refs (commits between
releases, and the release they're measured against, the anchor) measured in one job on one machine. Their times
are compared with the anchor's from the same batch, not with release records.

The branch keeps one JSON file per version, platform and hardware setup, `runs/<version>/<platform>@<hardware>.json`,
where the setup is the runner's CPU model and the graphics device it drew through, normalized (record.py's `hardware`, such as
`amd-epyc-9v74+llvmpipe`). Measuring a version again on a setup it has replaces that file; on another setup it adds
one, so a release can have a point in several setups' histories. Files of the older layout, `<platform>.json`, are
moved to the new one whenever this runs. `index.json` lists every version, oldest first, the records of each, and
every setup with how many versions it has.

A record that the bench got wrong (`mismeasured`) goes to `replaced/<version>/` when its version is measured again on that
platform, whichever setup the new one is on: kept, but in no chart.

`--main RECORD` stores a commit of main instead, as the one point that says where main is between releases: it
replaces `main/<platform>.json`, apart from every release, unless what's there is of a later commit. The index lists it
as `main` until a release is later than it.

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
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import record as recorder  # noqa: E402

SCHEMA = 1

README = """# Ruin performance history

Data for the [performance history page](https://azazel-labs.github.io/Ruin/history/), written by the Bench
workflow (`.github/workflows/bench.yml`) when a release is tagged, and once a day for main. Nothing here is edited by
hand.

- `index.json`: every version measured, oldest first, with its records; every hardware setup measured, with how
  many versions each has; where main is, once it's past the newest release; and which version the video shows.
- `completed.svg` compares four libraries in CPU mode. `gpu.svg` shows the profiling PC plan until its
  hardware results arrive. `frames.svg` shows frame preparation in the bench guide. All three have dark
  versions and use Linux x64 releases from 0.219.0 onward. Choose
  **All releases** in the performance history to include the earlier records.
- `drawing.svg` and `drawing-dark.svg` compare drawing alone in Ruin and ThorVG, and `drawing/` has what each drew when it
  was last measured: Ruin's picture, ThorVG's, and where they differ.
- `runs/<version>/<platform>@<hardware>.json`: one runner's numbers for that version, on one hardware setup: its
  CPU model and graphics device, such as `amd-epyc-9v74+llvmpipe` (see `bench/history/README.md` on `main`).
- `main/<platform>.json`: main as last measured, in the same form. Each day's run replaces it.
- `batches/<id>/<platform>.json`: commits measured back to back on one machine with the release they're compared
  with, for the commit points between releases.
- `video/scenes.mp4`: what every scene draws, in the newest release stored; `video/scenes.json` says where each
  scene starts in it.
- `replaced/<version>/`: records the bench got wrong, kept as they were; the page charts the ones measured since.

The branch is a single commit, replaced each time something is stored, so it stays small to clone.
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
    segments = json.loads((video / "scenes.json").read_text(encoding="utf-8"))
    out = data / "video"
    out.mkdir(exist_ok=True)
    shutil.copyfile(video / "scenes.mp4", out / "scenes.mp4")
    segments = {"schema": SCHEMA, "version": version, **segments}
    (out / "scenes.json").write_text(json.dumps(segments, indent=1) + "\n", encoding="utf-8")
    return True


def hardware(record: dict) -> dict:
    """A record's hardware setup: its own, or worked out from its machine and devices if it predates them."""
    own = record.get("hardware")
    return own if own and {"key", "cpu_key", "gpu"} <= own.keys() else recorder.hardware_of(record)


def file_name(record: dict) -> str:
    return f"{record['platform']}@{hardware(record)['key']}.json"


def mismeasured(record: dict) -> bool:
    """Whether the bench timed something else than what the release does. From 0.214.0 to 0.218.1 it didn't find the CPU
    renderer, which had moved to a crate of its own, and timed the stand-in that releases before 0.32 need, which draws
    every frame whole: such a record says so in `adapted`, for a release that never needed it."""
    return version_key(record["version"]) >= version_key("0.32.0") and any(
        row["backend"] == "ruin-cpu" and row.get("adapted", "").startswith("the CPU renderer draws the whole list")
        for suite in (record.get("software") or {}).values() for row in suite.get("results", []))


def set_aside(data: Path, record: dict) -> None:
    """Moves the records of `record`'s version and platform that the bench got wrong out of the charts, now that there's
    `record`."""
    if mismeasured(record):
        return
    for path in sorted((data / "runs" / record["version"]).glob(f"{record['platform']}@*.json")):
        if mismeasured(json.loads(path.read_text(encoding="utf-8"))):
            kept = data / "replaced" / record["version"]
            kept.mkdir(parents=True, exist_ok=True)
            path.replace(kept / path.name)
            print(f"set aside {path.relative_to(data).as_posix()}, which the bench got wrong")


def migrate(data: Path) -> None:
    """Moves records of the older layout, `runs/<version>/<platform>.json`, to their setup's file. Such a file is
    the newer if both exist (an older store.py wrote it), so it replaces the other."""
    for path in sorted((data / "runs").glob("*/*.json")):
        if "@" in path.name:
            continue
        record = json.loads(path.read_text(encoding="utf-8"))
        record.setdefault("hardware", hardware(record))
        target = path.with_name(file_name(record))
        target.write_text(json.dumps(record, indent=1) + "\n", encoding="utf-8")
        path.unlink()
        print(f"moved {path.relative_to(data).as_posix()} to {target.name}")


# Ruin's libraries as records from before the rename (0.181 and earlier) name them.
SPRIG_LIBRARIES = {"sprig": "ruin", "sprig-im": "ruin-im", "sprig-cpu": "ruin-cpu", "sprig-gpu": "ruin-gpu"}


def relabel(value):
    """`value` with Sprig's library names, and ratios between them (`sprig/egui`), named as Ruin's."""
    def name(text: str) -> str:
        return "/".join(SPRIG_LIBRARIES.get(part, part) for part in text.split("/"))

    if isinstance(value, dict):
        return {name(k): relabel(v) for k, v in value.items()}
    if isinstance(value, list):
        return [relabel(v) for v in value]
    return name(value) if isinstance(value, str) else value


def migrate_names(data: Path) -> None:
    """Renames Sprig's libraries in the records and batches stored before the rename, so a library's history is one
    line across it."""
    for path in sorted(data.glob("runs/*/*.json")) + sorted(data.glob("batches/*/*.json")):
        text = path.read_text(encoding="utf-8")
        record = json.loads(text)
        renamed = relabel(record)
        if renamed != record:
            path.write_text(json.dumps(renamed, indent=1) + "\n", encoding="utf-8")
            print(f"renamed Sprig's libraries in {path.relative_to(data).as_posix()}")


def moment(date: str) -> datetime:
    """A commit's date, to compare with others'."""
    parsed = datetime.fromisoformat(date)
    return parsed if parsed.tzinfo else parsed.replace(tzinfo=timezone.utc)


def store_main(data: Path, record: dict) -> bool:
    """Moves main's point on `record`'s platform to it, unless it's at a later commit; returns whether it did."""
    path = data / "main" / f"{record['platform']}.json"
    if path.exists():
        stored = json.loads(path.read_text(encoding="utf-8"))
        if moment(stored["date"]) > moment(record["date"]):
            return False
    record.setdefault("hardware", hardware(record))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(record, indent=1) + "\n", encoding="utf-8")
    return True


def main_point(data: Path, released: str | None) -> dict | None:
    """Where main is, by platform, as the index lists it: what's later than the commit of the newest release, whose date is
    `released`. An earlier one says nothing about main any more, so it waits there for the next day's run."""
    platforms = {}
    for path in sorted((data / "main").glob("*.json")):
        record = json.loads(path.read_text(encoding="utf-8"))
        if released and moment(record["date"]) <= moment(released):
            continue
        setup = hardware(record)
        platforms[record["platform"]] = {
            "file": f"main/{path.name}",
            "harness": record["harness"]["tree"],
            "cpu": record["machine"].get("cpu"),
            "hardware": setup["key"],
            "measured": record.get("measured"),
            "date": record["date"],
            "commit": record["commit"],
        }
    return {"platforms": platforms} if platforms else None


def index(data: Path) -> dict:
    versions = []
    setups: dict = {}
    for directory in (data / "runs").iterdir():
        if not directory.is_dir():
            continue
        records = []
        for path in sorted(directory.glob("*.json")):
            record = json.loads(path.read_text(encoding="utf-8"))
            setup = hardware(record)
            records.append(
                {
                    "platform": record["platform"],
                    "hardware": setup["key"],
                    "file": f"runs/{directory.name}/{path.name}",
                    "harness": record["harness"]["tree"],
                    "cpu": record["machine"].get("cpu"),
                    "gpu": (setup["gpu"] or {}).get("label"),
                    "gpu_type": (setup["gpu"] or {}).get("device_type"),
                    "runner_environment": record["machine"].get("runner_environment"),
                    "measured": record.get("measured"),
                    "date": record["date"],
                    "tag": record.get("tag"),
                    "commit": record["commit"],
                }
            )
            entry = setups.setdefault((record["platform"], setup["key"]), {
                "platform": record["platform"], "hardware": setup["key"], "cpu_key": setup["cpu_key"],
                "cpu": setup["cpu"], "gpu": (setup["gpu"] or {}).get("label"),
                "gpu_type": (setup["gpu"] or {}).get("device_type"), "versions": [], "batches": 0})
            entry["versions"].append(directory.name)
        if not records:
            continue
        records.sort(key=lambda r: r["measured"] or "")
        # Each platform's first record of the version on a GitHub-hosted runner, the one measured when it was
        # released (or a self-hosted one's, if that's all there is): what a chart of every setup together shows, and
        # what pages from before setups read.
        platforms: dict = {}
        for r in sorted(records, key=lambda r: r["runner_environment"] == "self-hosted"):
            platforms.setdefault(r["platform"], {k: r[k] for k in ("file", "harness", "cpu", "hardware")})
        first = records[0]
        versions.append(
            {
                "version": directory.name,
                "tag": first["tag"],
                "commit": first["commit"],
                "date": first["date"],
                "platforms": platforms,
                "records": [{k: v for k, v in r.items() if k not in ("tag", "commit", "date")} for r in records],
            }
        )
    versions.sort(key=lambda v: version_key(v["version"]))
    stored_batches = batches(data)
    for batch in stored_batches:
        for entry in setups.values():
            if entry["platform"] == batch["platform"] and entry["cpu_key"] == batch["hardware"]["cpu_key"]:
                entry["batches"] += 1
    for entry in setups.values():
        entry["versions"].sort(key=version_key)
    # The setup with the most versions first: the longest history on one machine.
    ordered = sorted(setups.values(), key=lambda e: (-len(e["versions"]), [-n for n in version_key(e["versions"][-1])[:3]],
                                                     e["platform"], e["hardware"]))
    video = None
    if (data / "video" / "scenes.json").exists():
        segments = json.loads((data / "video" / "scenes.json").read_text(encoding="utf-8"))
        video = {"version": segments["version"], "file": "video/scenes.mp4", "segments": "video/scenes.json"}
    return {
        "schema": SCHEMA,
        "updated": datetime.now(timezone.utc).replace(microsecond=0).isoformat(),
        "versions": versions,
        "main": main_point(data, versions[-1]["date"] if versions else None),
        "video": video,
        "setups": ordered,
        "batches": stored_batches,
    }


def batches(data: Path) -> list:
    """Every batch stored, oldest first: where it is, its machine, its anchor and every ref it measured (or skipped),
    with where each sits among the releases."""
    out = []
    for path in sorted((data / "batches").glob("*/*.json")) if (data / "batches").is_dir() else []:
        batch = json.loads(path.read_text(encoding="utf-8"))
        setup = batch.get("hardware") or recorder.hardware(batch["machine"])
        out.append(
            {
                "id": batch["id"],
                "platform": batch["platform"],
                "file": f"batches/{path.parent.name}/{path.name}",
                "measured": batch["measured"],
                "cpu": batch["machine"].get("cpu"),
                "hardware": {k: setup[k] for k in ("key", "cpu_key", "cpu")},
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
    p.add_argument("--charts", type=Path, help="prebuilt ruin-charts executable (otherwise run it with Cargo)")
    p.add_argument("--record", type=Path, action="append", default=[], help="a record.py record; repeat for each")
    p.add_argument("--main", type=Path, action="append", default=[],
                   help="a record.py record of a commit of main, which replaces main's point; repeat for each platform")
    p.add_argument("--batch", type=Path, action="append", default=[], help="a batch.py batch; repeat for each")
    p.add_argument("--video", type=Path, help="the --video output directory: scenes.mp4 and scenes.json")
    p.add_argument("--video-version", help="the version the video shows; needed when the records are of several")
    p.add_argument("--drawing", type=Path, help="what Ruin and ThorVG each drew, side by side (drawing.sh's 1x/pictures)")
    p.add_argument("--migrate", action="store_true", help="only move records to this layout and rewrite the index")
    args = p.parse_args()

    # First, so a record of the older layout can't replace one stored now.
    if (args.data / "runs").is_dir():
        migrate(args.data)
        migrate_names(args.data)
    records = [json.loads(p.read_text(encoding="utf-8")) for p in args.record]
    of_main = [json.loads(p.read_text(encoding="utf-8")) for p in args.main]
    if any(r.get("schema") != SCHEMA for r in records + of_main):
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
            record.setdefault("hardware", hardware(record))
            set_aside(args.data, record)
            path = runs / file_name(record)
            replaced = path.exists()
            path.write_text(json.dumps(record, indent=1) + "\n", encoding="utf-8")
            print(f"stored {version} {record['platform']} on {record['hardware']['key']}"
                  + (" (replacing that setup's earlier record)" if replaced else ""))
    for record in of_main:
        moved = store_main(args.data, record)
        print(f"main on {record['platform']} " + (f"is now at {record['commit']}" if moved else "stays at its later commit"))
    for path in args.batch:
        batch = json.loads(path.read_text(encoding="utf-8"))
        if batch.get("schema") != SCHEMA or not re.fullmatch(r"[0-9A-Za-z._-]+", batch["id"]):
            raise SystemExit(f"not a batch of schema {SCHEMA}: {path}")
        directory = args.data / "batches" / batch["id"]
        directory.mkdir(parents=True, exist_ok=True)
        (directory / f"{batch['platform']}.json").write_text(json.dumps(batch, indent=1) + "\n", encoding="utf-8")
        print(f"stored batch {batch['id']}: {', '.join(r['ref'] + ('' if r['status'] == 'measured' else ' (' + r['status'] + ')') for r in batch['refs'])}")
    if not records and not of_main and not args.batch and not args.migrate:
        raise SystemExit("nothing to store: give --record, --main or --batch (or --migrate)")
    if args.video and (args.video / "scenes.mp4").exists():
        version = args.video_version or (next(iter(by_version)) if len(by_version) == 1 else None)
        if not version:
            raise SystemExit("records of several versions: say which the video shows with --video-version")
        if store_video(args.data, args.video, version):
            print(f"the video now shows {version}")
        else:
            print(f"the video stays as it is: a later version than {version} is stored")
    # An earlier release measured again leaves the newest one's pictures.
    newest = max((d.name for d in (args.data / "runs").iterdir() if d.is_dir()), key=version_key, default=None)
    if args.drawing and (of_main or newest in by_version):
        out = args.data / "drawing"
        out.mkdir(exist_ok=True)
        for picture in sorted(args.drawing.glob("*.png")):
            shutil.copyfile(picture, out / picture.name)
    # What earlier versions of this script kept: a clip per scene and library, for each version.
    for old in [args.data / "clips", *(args.data / "runs").glob("*/clips.json")]:
        if old.is_dir():
            shutil.rmtree(old)
        elif old.exists():
            old.unlink()
    history = index(args.data)
    (args.data / "index.json").write_text(json.dumps(history, indent=1) + "\n", encoding="utf-8")
    if args.charts:
        subprocess.run([args.charts, args.data], check=True)
    else:
        subprocess.run(["cargo", "run", "--quiet", "--locked", "-p", "ruin-charts", "--", args.data.resolve()],
                       cwd=Path(__file__).resolve().parents[2], check=True)
    (args.data / "README.md").write_text(README, encoding="utf-8")


if __name__ == "__main__":
    main()
