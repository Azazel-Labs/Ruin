#!/usr/bin/env python3
"""Turns one runner's bench output into a history record: a JSON file of the version measured, the harness that
measured it, the machine it ran on, every suite's numbers, and Ruin's ratios to the other libraries measured in the
same run. Run it on the runner that measured, so the machine it describes is the one that ran the numbers.

    python bench/history/record.py --out linux-x64.json --platform linux-x64 --version 0.99.0 --tag v0.99.0 \\
        --commit SHA --date ISO --harness-commit SHA --harness-tree SHA --lock bench/Cargo.lock \\
        [--prepare DIR] [--software DIR ...] [--rmlui DIR ...] [--thorvg DIR ...] [--drawing DIR] [--run-url URL] [--build-fix NAME ...]

`--drawing DIR` holds drawing alone, Ruin against ThorVG, as drawing.sh leaves it: a directory for each scale.

`--prepare DIR` holds the preparation suite's `round-N.json` files and `memory.json`; `--software`, `--rmlui` and
`--thorvg` take `SCALE=DIR` pairs (such as `1x=rendered/1x`), each holding a `results.json` and an `environment.txt`.
Prints a markdown summary of the ratios for the run's summary page.

A release older than the harness may lack what a scene needs: the bench writes a row saying why instead of its
numbers (`{"scene", "library" or "backend", "unavailable": why}`), which the record keeps apart, in each suite's
`unavailable` list. A scene it ran another way, costing Ruin more, has an `adapted` field saying how. The build
fixes the release needed (fixes.py) are the harness's `build_fixes`.
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import re
import statistics
import subprocess
import sys
import tomllib
from datetime import datetime, timezone
from pathlib import Path

import fixes

SCHEMA = 1

# Ruin's libraries, and the libraries each suite compares them with, as the bench names them.
PREPARE_RUIN = ["ruin", "ruin-im"]
PREPARE_OTHERS = ["dear-imgui", "egui"]
SOFTWARE_RUIN = ["ruin-cpu", "ruin-gpu", "ruin-gpu-each"]
SOFTWARE_OTHERS = ["imgui-wgpu", "egui-wgpu", "rmlui-gl3", "thorvg-sw"]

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
        # github-hosted or self-hosted: a self-hosted machine is a setup of its own like any other.
        "runner_environment": os.environ.get("RUNNER_ENVIRONMENT"),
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


def slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def cpu_name(cpu: str | None) -> str:
    """A processor's model, without the parts that differ between reports of one model: trademarks, its base clock,
    its core count, and case (`INTEL(R) XEON(R) PLATINUM 8573C` and `Intel(R) Xeon(R) Platinum 8573C` are one)."""
    name = re.sub(r"\((r|tm)\)", " ", cpu or "", flags=re.I)
    name = re.sub(r"\bcpu\b|@\s*[\d.]+\s*ghz|\b\d+-core\b|\bprocessor\b", " ", name, flags=re.I)
    words = name.split()
    if name.isupper():
        # Some report the name in capitals: written as others report it, for showing.
        words = [w.capitalize() if w in ("INTEL", "XEON", "PLATINUM", "GOLD", "SILVER", "CORE") else w for w in words]
    return " ".join(words) or "unknown"


def device(environment: dict) -> dict | None:
    """The graphics device a completed-frame run drew through, from its environment.txt: its name, device type
    (`Cpu` for a software rasterizer, `DiscreteGpu`, `IntegratedGpu`...), backend (Vulkan, Dx12, Metal, Gl) and
    driver. Runs from before the bench wrote those fields have them in one `adapter` line (`name / backend / type /
    driver / info`), or RmlUi's GL `renderer`."""
    if environment.get("device"):
        fields = {k: environment.get(f) for k, f in (("name", "device"), ("device_type", "device type"),
                                                      ("backend", "backend"), ("driver", "driver"),
                                                      ("driver_info", "driver info"))}
    elif " / " in (environment.get("adapter") or ""):
        parts = [p.strip().rstrip("/").strip() for p in environment["adapter"].split(" / ")] + [""] * 5
        fields = dict(zip(("name", "backend", "device_type", "driver", "driver_info"), parts))
    elif environment.get("renderer"):
        name = environment["renderer"]
        fields = {"name": name, "device_type": "Cpu" if re.search(r"llvmpipe|softpipe", name) else "Other",
                  "backend": "Gl", "driver": None, "driver_info": environment.get("GL")}
    else:
        return None
    return {k: v or None for k, v in fields.items()}


def device_name(found: dict) -> str:
    """A device's name without its driver's details: `llvmpipe (LLVM 22.1.2, 256 bits)` is llvmpipe, and
    Microsoft's Basic Render Driver is WARP."""
    name = re.sub(r"\s*\(.*?\)", "", found.get("name") or "").strip() or "unknown"
    return "WARP" if name.lower() == "microsoft basic render driver" else name


def hardware(machine: dict, software: dict | None = None) -> dict:
    """The hardware setup a record was measured on, as the history groups records: the CPU model, plus the graphics
    device the completed-frame suites drew through. `key` is both, normalized, such as `amd-epyc-9v74+llvmpipe` or,
    on a machine with a graphics card, `amd-ryzen-9-7950x+nvidia-geforce-rtx-4090`; `+none` when nothing drew
    through a device. `cpu_key` is the CPU alone, all the preparation suite (no device) depends on. A software
    rasterizer's `label` says it runs on the CPU: `llvmpipe (on AMD EPYC 9V74)`."""
    cpu = cpu_name(machine.get("cpu"))
    found = next((d for s in (software or {}).values() if (d := device(s.get("environment") or {}))), None)
    gpu = None
    if found:
        name = device_name(found)
        software_device = found.get("device_type") == "Cpu"
        gpu = {**found, "key": slug(name), "label": f"{name} (on {cpu})" if software_device else name}
    return {"key": f"{slug(cpu)}+{gpu['key'] if gpu else 'none'}", "cpu_key": slug(cpu), "cpu": cpu, "gpu": gpu}


def hardware_of(record: dict) -> dict:
    """A record's hardware setup: a hardware adapter's run (`rendered`) names the device if there is one."""
    suites = {**{f"rendered-{k}": v for k, v in (record.get("rendered") or {}).items()}, **(record.get("software") or {})}
    return hardware(record.get("machine") or {}, suites)


def devices(suite: dict) -> list[dict]:
    """Which device each library of a completed-frame suite drew through: Ruin's CPU renderer none, the wgpu
    renderers the suite's adapter, RmlUi its GL renderer, ThorVG none (its CPU engine)."""
    libraries = list(dict.fromkeys(r["backend"] for r in suite.get("results", [])))
    out = []
    if "ruin-cpu" in libraries:
        out.append({"libraries": ["ruin-cpu"], "name": "none: Ruin's CPU renderer draws on the CPU"})
    wgpu = [lib for lib in libraries if lib not in ("ruin-cpu", "rmlui-gl3", "thorvg-sw")]
    if wgpu and (found := device(suite.get("environment") or {})):
        out.append({"libraries": wgpu, **found})
    if "rmlui-gl3" in libraries and (found := device(suite.get("rmlui_environment") or {})):
        out.append({"libraries": ["rmlui-gl3"], **found})
    if "thorvg-sw" in libraries:
        out.append({"libraries": ["thorvg-sw"], "name": "none: ThorVG's CPU engine draws on the CPU"})
    return out


def environment(path: Path) -> dict:
    """A completed-frame run's environment.txt, as fields."""
    if not path.exists():
        return {}
    return dict((k.strip(), v.strip()) for k, v in (l.split(":", 1) for l in path.read_text().splitlines() if ":" in l))


def ratio(a: float | None, b: float | None) -> float | None:
    return round(a / b, 4) if a and b else None


def ratios(rows: list[dict], key: str, ruin: list[str], others: list[str], field: str) -> dict:
    """Each Ruin library's `field` divided by each other library's, scene by scene: below 1 is faster than it."""
    by = {(r["scene"], r[key]): r for r in rows}
    out: dict = {}
    for scene in dict.fromkeys(r["scene"] for r in rows):
        for s in ruin:
            for o in others:
                value = ratio(by.get((scene, s), {}).get(field), by.get((scene, o), {}).get(field))
                if value is not None:
                    out.setdefault(scene, {})[f"{s}/{o}"] = value
    return out


def unavailable(rows: list[dict], key: str) -> list[dict]:
    """The scenes a run couldn't run in the release it measured, and why."""
    return [{"scene": r["scene"], key: r[key], "why": r["unavailable"]} for r in rows if "unavailable" in r]


def measured(rows: list[dict]) -> list[dict]:
    """A run's rows with numbers."""
    return [r for r in rows if "unavailable" not in r]


def prepare(directory: Path) -> dict:
    """The preparation suite: the median of each round's median (and p99), and what was held."""
    files = sorted(directory.glob("round-*.json"), key=lambda p: int(p.stem.split("-")[1]))
    rounds = [json.loads(p.read_text()) for p in files]
    if not rounds:
        raise SystemExit(f"no round-*.json in {directory}")
    missing = unavailable(rounds[0], "library")
    rounds = [measured(rs) for rs in rounds]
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
        if row.get("adapted"):
            rows[-1]["adapted"] = row["adapted"]
    memory_file = directory / "memory.json"
    if memory_file.exists():
        held = {(m["scene"], m["library"]): m for m in measured(json.loads(memory_file.read_text()))}
        for row in rows:
            m = held.get((row["scene"], row["library"]))
            if m:
                row["held"], row["peak"] = m["held"], m["peak"]
                # Earlier harnesses counted only the overall peak.
                for phase in ("starting", "running"):
                    if phase in m:
                        row[phase] = m[phase]
    out = {
        "rounds": len(rounds),
        "results": rows,
        "ratios": ratios(rows, "library", PREPARE_RUIN, PREPARE_OTHERS, "median_us"),
    }
    if missing:
        out["unavailable"] = missing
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
        out[scale] = {"environment": environment(directory / "environment.txt"), "results": measured(rows)}
        if missing := unavailable(rows, "backend"):
            out[scale]["unavailable"] = missing
        staged = stages(directory.parent / f"stages-{scale}" / "results.json")
        if staged:
            out[scale]["stages"] = staged
            out[scale]["stages_environment"] = environment(directory.parent / f"stages-{scale}" / "environment.txt")
    return out


def merge(software: dict, rmlui: dict, thorvg: dict | None = None) -> dict:
    """RmlUi's and ThorVG's results join the software suite's at the same scale, each as one more library, for the
    ratios."""
    for name, runs in (("rmlui", rmlui), ("thorvg", thorvg or {})):
        for scale, suite in runs.items():
            target = software.setdefault(scale, {"environment": {}, "results": []})
            target["results"] = target["results"] + suite["results"]
            target[f"{name}_environment"] = suite["environment"]
    for suite in software.values():
        suite["ratios"] = ratios(suite["results"], "backend", SOFTWARE_RUIN, SOFTWARE_OTHERS, "complete_us")
        suite["devices"] = devices(suite)
    return software


def drawing(directory: Path) -> dict:
    """Drawing alone by scale: each library's time in each scene, the median of its rounds, on the number of threads it's
    faster with (`each` has both), and how far apart the two libraries' pictures were."""
    out = {}
    for scale in sorted(p for p in directory.iterdir() if p.is_dir()) if directory.is_dir() else []:
        times: dict = {}
        for path in sorted(scale.glob("*/results.json")):
            for row in json.loads(path.read_text(encoding="utf-8")):
                by = times.setdefault((row["scene"], row["backend"]), {})
                by.setdefault(row["threads"], []).append(row["complete_us"])
        pictures = scale / "pictures" / "pictures.json"
        # Times of pictures that nobody compared say nothing.
        if not times or not pictures.exists():
            continue
        rows = []
        for (scene, backend), by in times.items():
            each = {threads: round(statistics.median(us), 3) for threads, us in by.items()}
            threads = min(each, key=each.get)
            rows.append({"scene": scene, "backend": backend, "complete_us": each[threads], "threads": threads,
                         "each": {str(k): v for k, v in sorted(each.items())}})
        out[scale.name] = {
            "results": rows,
            "ratios": ratios(rows, "backend", ["ruin-cpu"], ["thorvg-sw"], "complete_us"),
            "pictures": json.loads(pictures.read_text(encoding="utf-8")),
        }
    return out


def summary(record: dict) -> str:
    lines = [f"## Ruin {record['version']} against the others ({record['platform']})", ""]
    lines.append(f"On {record['machine'].get('cpu')}, {record['machine'].get('cores')} cores. Ratios are Ruin's time "
                 "divided by the other library's in this run: below 1 is faster. They're steadier from runner to runner "
                 "than the times themselves.")
    if "prepare" in record:
        lines += ["", "| Scene | Ruin / Dear ImGui | Ruin / egui | Ruin im / Dear ImGui | Ruin im / egui |",
                  "|---|--:|--:|--:|--:|"]
        for scene, r in record["prepare"]["ratios"].items():
            cells = [r.get(k) for k in ("ruin/dear-imgui", "ruin/egui", "ruin-im/dear-imgui", "ruin-im/egui")]
            lines.append(f"| {scene} | " + " | ".join("" if c is None else f"{c:.2f}" for c in cells) + " |")
    for scale, suite in record.get("software", {}).items():
        lines += ["", f"Completed software frames at {scale}:", "",
                  "| Scene | ruin-cpu / imgui-wgpu | ruin-cpu / egui-wgpu | ruin-cpu / rmlui-gl3 | ruin-cpu / thorvg-sw |",
                  "|---|--:|--:|--:|--:|"]
        for scene, r in suite["ratios"].items():
            cells = [r.get(f"ruin-cpu/{o}") for o in ("imgui-wgpu", "egui-wgpu", "rmlui-gl3", "thorvg-sw")]
            lines.append(f"| {scene} | " + " | ".join("" if c is None else f"{c:.2f}" for c in cells) + " |")
    for scale, suite in record.get("drawing", {}).items():
        lines += ["", f"Drawing alone at {scale}, in µs (threads), and how many pixels the two drew differently:", "",
                  "| Scene | Ruin | ThorVG | Ruin / ThorVG | Pixels |", "|---|--:|--:|--:|--:|"]
        by = {(r["scene"], r["backend"]): ", ".join(f"{us:.0f} ({n})" for n, us in r["each"].items()) for r in suite["results"]}
        for picture in suite["pictures"]:
            scene = picture["scene"]
            lines.append(f"| {scene} | {by.get((scene, 'ruin-cpu'), '')} | {by.get((scene, 'thorvg-sw'), '')} | "
                         f"{suite['ratios'].get(scene, {}).get('ruin-cpu/thorvg-sw', '')} | {picture['different_percent']:.2f}% |")
    missing = [(f"{m['scene']} / {m['library']}", m["why"]) for m in record.get("prepare", {}).get("unavailable", [])]
    for scale, suite in record.get("software", {}).items():
        missing += [(f"{m['scene']} / {m['backend']} ({scale})", m["why"]) for m in suite.get("unavailable", [])]
    if missing:
        lines += ["", "Not in this version, so not measured:", ""] + [f"- {what}: {why}" for what, why in missing]
    fixes_used = record["harness"].get("build_fixes", [])
    if fixes_used:
        lines += ["", "Built with: " + ", ".join(f["name"] for f in fixes_used) + " (bench/history/fixes.py)."]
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
    p.add_argument("--thorvg", action="append", default=[],
                   help="SCALE=DIR of ThorVG's runner (bench/thorvg), on its CPU engine")
    p.add_argument("--drawing", type=Path, help="drawing alone, Ruin against ThorVG (drawing.sh)")
    p.add_argument("--rendered", action="append", default=[],
                   help="SCALE=DIR of a completed-frame run on a hardware adapter (--rendered), such as a GPU's")
    p.add_argument("--run-url", default="")
    p.add_argument("--build-fix", action="append", default=[],
                   help="a build fix the sources needed (fixes.py), as overlay.sh records them")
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
    if args.build_fix:
        record["harness"]["build_fixes"] = [fixes.describe(name) for name in args.build_fix]
    if args.prepare:
        record["prepare"] = prepare(args.prepare)
    software = merge(completed(args.software), completed(args.rmlui), completed(args.thorvg))
    if software:
        record["software"] = software
    if args.drawing and (drawn := drawing(args.drawing)):
        record["drawing"] = drawn
    rendered = merge(completed(args.rendered), {})
    if rendered:
        record["rendered"] = rendered
    record["hardware"] = hardware_of(record)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(record, indent=1) + "\n")
    print(summary(record))


if __name__ == "__main__":
    main()
