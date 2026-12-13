#!/usr/bin/env python3
"""Turns one runner's bench output into a history record: a JSON file of the version measured, the harness that
measured it, the machine it ran on, every suite's numbers, and Sprig's ratios to the other libraries measured in the
same run. Run it on the runner that measured, so the machine it describes is the one that ran the numbers.

    python bench/history/record.py --out linux-x64.json --platform linux-x64 --version 0.99.0 --tag v0.99.0 \\
        --commit SHA --date ISO --harness-commit SHA --harness-tree SHA --lock bench/Cargo.lock \\
        [--prepare DIR] [--software DIR ...] [--rmlui DIR ...] [--run-url URL]

`--prepare DIR` holds the preparation suite's `round-N.json` files and `memory.json`; `--software` and `--rmlui`
take `SCALE=DIR` pairs (such as `1x=rendered/1x`), each holding a `results.json` and an `environment.txt`.
Prints a markdown summary of the ratios for the run's summary page.
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import statistics
import subprocess
import sys
import tomllib
from datetime import datetime, timezone
from pathlib import Path

SCHEMA = 1

# Sprig's libraries, and the libraries each suite compares them with, as the bench names them.
PREPARE_SPRIG = ["sprig", "sprig-im"]
PREPARE_OTHERS = ["dear-imgui", "egui"]
SOFTWARE_SPRIG = ["sprig-cpu", "sprig-gpu"]
SOFTWARE_OTHERS = ["imgui-wgpu", "egui-wgpu", "rmlui-gl3"]

# The bench's dependencies whose versions are worth keeping with the numbers.
LIBRARIES = ["egui", "egui-wgpu", "dear-imgui-rs", "dear-imgui-wgpu", "wgpu", "glyphux", "glyphux-gpu"]


def run(*args: str) -> str:
    try:
        return subprocess.run(args, capture_output=True, text=True, check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return ""


def machine() -> dict:
    """What the runner is: its processor matters most, since hosted runners of one label differ."""
    info: dict = {
        "os": platform.platform(),
        "arch": platform.machine(),
        "cores": os.cpu_count(),
        "image": " ".join(filter(None, [os.environ.get("ImageOS"), os.environ.get("ImageVersion")])) or None,
        "runner": os.environ.get("RUNNER_NAME"),
        "rustc": run("rustc", "-V"),
    }
    if sys.platform.startswith("linux"):
        cpuinfo = Path("/proc/cpuinfo").read_text(errors="replace")
        info["cpu"] = next((l.split(":", 1)[1].strip() for l in cpuinfo.splitlines() if l.startswith("model name")), None)
        mem = Path("/proc/meminfo").read_text()
        kb = next((int(l.split()[1]) for l in mem.splitlines() if l.startswith("MemTotal")), 0)
        info["memory_gb"] = round(kb / 1024 / 1024, 1)
        release = Path("/etc/os-release")
        if release.exists():
            fields = dict(l.split("=", 1) for l in release.read_text().splitlines() if "=" in l)
            info["os"] = fields.get("PRETTY_NAME", info["os"]).strip('"')
    elif sys.platform == "win32":
        ps = "powershell", "-NoProfile", "-Command"
        info["cpu"] = run(*ps, "(Get-CimInstance Win32_Processor | Select-Object -First 1).Name") or None
        total = run(*ps, "(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory")
        info["memory_gb"] = round(int(total) / 1024**3, 1) if total.isdigit() else None
        info["os"] = run(*ps, "(Get-CimInstance Win32_OperatingSystem).Caption") or info["os"]
    elif sys.platform == "darwin":
        info["cpu"] = run("sysctl", "-n", "machdep.cpu.brand_string") or None
    return info


def libraries(lock: Path) -> dict:
    """The versions of the compared libraries the bench was built with, from its lockfile."""
    if not lock.exists():
        return {}
    packages = tomllib.loads(lock.read_text()).get("package", [])
    return {p["name"]: p["version"] for p in packages if p["name"] in LIBRARIES}


def environment(path: Path) -> dict:
    """A completed-frame run's environment.txt, as fields."""
    if not path.exists():
        return {}
    return dict((k.strip(), v.strip()) for k, v in (l.split(":", 1) for l in path.read_text().splitlines() if ":" in l))


def ratio(a: float | None, b: float | None) -> float | None:
    return round(a / b, 4) if a and b else None


def ratios(rows: list[dict], key: str, sprig: list[str], others: list[str], field: str) -> dict:
    """Each Sprig library's `field` divided by each other library's, scene by scene: below 1 is faster than it."""
    by = {(r["scene"], r[key]): r for r in rows}
    out: dict = {}
    for scene in dict.fromkeys(r["scene"] for r in rows):
        for s in sprig:
            for o in others:
                value = ratio(by.get((scene, s), {}).get(field), by.get((scene, o), {}).get(field))
                if value is not None:
                    out.setdefault(scene, {})[f"{s}/{o}"] = value
    return out


def prepare(directory: Path) -> dict:
    """The preparation suite: the median of each round's median (and p99), and what was held."""
    files = sorted(directory.glob("round-*.json"), key=lambda p: int(p.stem.split("-")[1]))
    rounds = [json.loads(p.read_text()) for p in files]
    if not rounds:
        raise SystemExit(f"no round-*.json in {directory}")
    rows = []
    for row in rounds[0]:
        key = (row["scene"], row["library"])
        same = [r for rs in rounds for r in rs if (r["scene"], r["library"]) == key]
        rows.append(
            {
                "scene": row["scene"],
                "library": row["library"],
                "median_us": round(statistics.median(r["median_us"] for r in same), 3),
                "p99_us": round(statistics.median(r["p99_us"] for r in same), 3),
                "allocations": row["allocations"],
                "bytes": row["bytes"],
                "round_medians_us": [r["median_us"] for r in same],
            }
        )
    memory_file = directory / "memory.json"
    if memory_file.exists():
        held = {(m["scene"], m["library"]): m for m in json.loads(memory_file.read_text())}
        for row in rows:
            m = held.get((row["scene"], row["library"]))
            if m:
                row["held"], row["peak"] = m["held"], m["peak"]
    out = {
        "rounds": len(rounds),
        "results": rows,
        "ratios": ratios(rows, "library", PREPARE_SPRIG, PREPARE_OTHERS, "median_us"),
    }
    staged = stages(directory / "stages.json")
    if staged:
        out["stages"] = staged
    return out


def stages(path: Path) -> list[dict] | None:
    """A --stages run's rows (a separate run, as timing the stages costs a little): per scene and library, the mean
    time per frame of each stage in µs (`stages`, in the order they run), the thread each runs on in a threaded
    host (`threads`), and the GPU's time per frame (`gpu_us`, with `gpu_kind` saying what did the GPU's work) where
    it was measured. None when there's no such run, or its rows have no stages (a harness from before them)."""
    if not path.exists():
        return None
    rows = [r for r in json.loads(path.read_text()) if r.get("stages")]
    return rows or None


def completed(pairs: list[str]) -> dict:
    """Completed-frame results by scale (`1x`, `2x`), each with its adapter and ratios."""
    out = {}
    for pair in pairs:
        scale, _, directory = pair.partition("=")
        directory = Path(directory)
        results = directory / "results.json"
        if not results.exists():
            continue
        rows = json.loads(results.read_text())
        out[scale] = {"environment": environment(directory / "environment.txt"), "results": rows}
        staged = stages(directory.parent / f"stages-{scale}" / "results.json")
        if staged:
            out[scale]["stages"] = staged
            out[scale]["stages_environment"] = environment(directory.parent / f"stages-{scale}" / "environment.txt")
    return out


def merge(software: dict, rmlui: dict) -> dict:
    """RmlUi's results join the software suite's at the same scale, as one more library, for the ratios."""
    for scale, suite in rmlui.items():
        target = software.setdefault(scale, {"environment": {}, "results": []})
        target["results"] = target["results"] + suite["results"]
        target["rmlui_environment"] = suite["environment"]
    for suite in software.values():
        suite["ratios"] = ratios(suite["results"], "backend", SOFTWARE_SPRIG, SOFTWARE_OTHERS, "complete_us")
    return software


def summary(record: dict) -> str:
    lines = [f"## Sprig {record['version']} against the others ({record['platform']})", ""]
    lines.append(f"On {record['machine'].get('cpu')}, {record['machine'].get('cores')} cores. Ratios are Sprig's time "
                 "divided by the other library's in this run: below 1 is faster. They're steadier from runner to runner "
                 "than the times themselves.")
    if "prepare" in record:
        lines += ["", "| Scene | Sprig / Dear ImGui | Sprig / egui | Sprig im / Dear ImGui | Sprig im / egui |",
                  "|---|--:|--:|--:|--:|"]
        for scene, r in record["prepare"]["ratios"].items():
            cells = [r.get(k) for k in ("sprig/dear-imgui", "sprig/egui", "sprig-im/dear-imgui", "sprig-im/egui")]
            lines.append(f"| {scene} | " + " | ".join("" if c is None else f"{c:.2f}" for c in cells) + " |")
    for scale, suite in record.get("software", {}).items():
        lines += ["", f"Completed software frames at {scale}:", "",
                  "| Scene | sprig-cpu / imgui-wgpu | sprig-cpu / egui-wgpu | sprig-cpu / rmlui-gl3 |", "|---|--:|--:|--:|"]
        for scene, r in suite["ratios"].items():
            cells = [r.get(f"sprig-cpu/{o}") for o in ("imgui-wgpu", "egui-wgpu", "rmlui-gl3")]
            lines.append(f"| {scene} | " + " | ".join("" if c is None else f"{c:.2f}" for c in cells) + " |")
    return "\n".join(lines) + "\n"


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--out", required=True, type=Path)
    p.add_argument("--platform", required=True)
    p.add_argument("--version", required=True)
    p.add_argument("--tag", default="")
    p.add_argument("--commit", required=True)
    p.add_argument("--date", required=True, help="the measured commit's date")
    p.add_argument("--harness-commit", required=True)
    p.add_argument("--harness-tree", required=True, help="identity of the harness code that defines the scenes (overlay.sh)")
    p.add_argument("--lock", type=Path, default=Path("bench/Cargo.lock"))
    p.add_argument("--lock-adjusted", action="store_true", help="the harness's lockfile had to change to build")
    p.add_argument("--prepare", type=Path)
    p.add_argument("--software", action="append", default=[])
    p.add_argument("--rmlui", action="append", default=[])
    p.add_argument("--run-url", default="")
    args = p.parse_args()

    record: dict = {
        "schema": SCHEMA,
        "version": args.version,
        "tag": args.tag or None,
        "commit": args.commit,
        "date": args.date,
        "measured": datetime.now(timezone.utc).replace(microsecond=0).isoformat(),
        "platform": args.platform,
        "harness": {"commit": args.harness_commit, "tree": args.harness_tree, "lock_adjusted": args.lock_adjusted},
        "run": args.run_url or None,
        "machine": machine(),
        "libraries": libraries(args.lock),
    }
    if args.prepare:
        record["prepare"] = prepare(args.prepare)
    software = merge(completed(args.software), completed(args.rmlui))
    if software:
        record["software"] = software
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(record, indent=1) + "\n")
    print(summary(record))


if __name__ == "__main__":
    main()
