#!/usr/bin/env python3
"""Every comparison the cloud bench runs, on this machine's GPU: for its owner to see what Sprig does on their own
hardware. Run it when the machine is otherwise idle (close games, browsers, builds); background work skews it.

    python bench/local.py            # build everything, time everything (several minutes)
    python bench/local.py --smoke    # build everything and check each runner draws, with no timings

It runs, in order, each into bench/results/<time>/ (kept out of git):

- prepare: Sprig, Dear ImGui and egui building the same scenes, CPU time per frame including the GPU upload
- gpu-1x, gpu-2x: completed frames on the GPU adapter: Sprig's GPU renderer, its CPU renderer, egui and ImGui
  through their wgpu renderers
- rmlui-1x, rmlui-2x: RmlUi 6.3 through its GL3 renderer on the GPU (needs CMake and a C++ compiler)
- thorvg-1x, thorvg-2x: ThorVG 1.1.4's CPU engine with its worker threads (needs Meson, installed into
  bench/results/meson-venv when missing, and a C++ compiler)

and writes summary.md: one table of each scene's completed-frame median for every library, then each suite's own
tables. A runner that can't build or run here is a line saying why; the rest still run.
"""

import argparse
import datetime
import os
import re
import shutil
import subprocess
import sys
import venv
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BENCH = ROOT / "bench"
TARGET = BENCH / "target"
FONT = ROOT / "crates" / "sprig-text" / "fonts" / "InterVariable.ttf"
SPINNER = BENCH / "assets" / "spinner.json"
EXE = ".exe" if os.name == "nt" else ""
# The order of the summary's columns.
LIBRARIES = ["sprig-gpu", "sprig-cpu", "imgui-wgpu", "egui-wgpu", "rmlui-gl3", "thorvg-sw"]


def step(title):
    print(f"\n=== {title}", flush=True)


def run(cmd, cwd=ROOT, out=None):
    """Runs cmd, echoing it; its stdout goes to `out` (and the console) when given. True when it succeeded."""
    print("> " + " ".join(str(c) for c in cmd), flush=True)
    try:
        if out is None:
            return subprocess.run([str(c) for c in cmd], cwd=cwd).returncode == 0
        p = subprocess.run([str(c) for c in cmd], cwd=cwd, stdout=subprocess.PIPE, text=True, encoding="utf-8")
        out.write_text(p.stdout, encoding="utf-8")
        print(p.stdout, end="", flush=True)
        return p.returncode == 0
    except FileNotFoundError as e:
        print(f"  {e}", flush=True)
        return False


def table_rows(md):
    """(scene, backend, complete median) of each row of a results.md table, whichever suite wrote it."""
    rows = []
    if not md.exists():
        return rows
    header = None
    for line in md.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if not line.startswith("|") or len(cells) < 3 or set(cells[0]) <= set("-:"):
            continue
        if cells[0] == "Scene":
            header = cells
            continue
        if header is None:
            continue
        col = next((i for i, h in enumerate(header) if h.startswith("Complete") and "p99" not in h), None)
        if col is not None and col < len(cells):
            rows.append((cells[0], cells[1], cells[col]))
    return rows


def meson():
    """The command that runs Meson (and puts Ninja on PATH), installing both into a venv when missing."""
    if shutil.which("meson") and shutil.which("ninja"):
        return ["meson"]
    env_dir = BENCH / "results" / "meson-venv"
    scripts = env_dir / ("Scripts" if os.name == "nt" else "bin")
    if not (scripts / f"meson{EXE}").exists():
        print("Meson isn't installed: installing it and Ninja into bench/results/meson-venv", flush=True)
        venv.create(env_dir, with_pip=True)
        if not run([scripts / f"python{EXE}", "-m", "pip", "install", "--quiet", "meson==1.5.1", "ninja==1.11.1.1"]):
            return None
    os.environ["PATH"] = str(scripts) + os.pathsep + os.environ["PATH"]
    return [str(scripts / f"meson{EXE}")]


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--smoke", action="store_true", help="check every runner draws, with no timings")
    ap.add_argument("--scales", default="1,2", help="device scales to run the frame suites at (1, 1.5, 2)")
    args = ap.parse_args()
    mode = ["--smoke"] if args.smoke else ["--local"]
    scales = [s.strip() for s in args.scales.split(",") if s.strip()]
    out = BENCH / "results" / datetime.datetime.now().strftime("%Y%m%d-%H%M%S")
    out.mkdir(parents=True)
    notes = []
    if not args.smoke:
        print("Timing on this machine: keep it otherwise idle until this finishes.", flush=True)

    step("Building the Sprig bench (release)")
    bench = BENCH / "target" / "release" / f"sprig-bench{EXE}"
    if not run(["cargo", "build", "--release", "--locked"], cwd=BENCH):
        sys.exit("the Sprig bench didn't build")

    step("Sprig, Dear ImGui and egui building the scenes")
    prepare = ["--smoke"] if args.smoke else ["--local", "--json", out / "prepare.json"]
    if not run([bench, *prepare], cwd=BENCH, out=out / "prepare.md"):
        notes.append("prepare: the run failed (see the console)")

    for s in scales:
        step(f"Completed frames on the GPU, {s}x")
        if not run([bench, "--rendered", *mode, "--scale", s, "--out", out / f"gpu-{s}x"], cwd=BENCH):
            notes.append(f"gpu {s}x: the run failed; is there a GPU adapter (not a CPU stand-in)?")

    step("RmlUi")
    rml_dir = TARGET / "rmlui"
    built = shutil.which("cmake") and run(
        ["cmake", "-S", BENCH / "rmlui", "-B", rml_dir, "-DCMAKE_BUILD_TYPE=Release"]
    ) and run(["cmake", "--build", rml_dir, "--config", "Release", "--target", "sprig-rmlui", "--parallel"])
    rml = next((p for p in [rml_dir / "Release" / f"sprig-rmlui{EXE}", rml_dir / f"sprig-rmlui{EXE}"] if p.exists()),
               None)
    if not built or rml is None:
        notes.append("rmlui: didn't build (needs CMake and a C++ compiler)")
    else:
        for s in scales:
            if not run([rml, *mode, "--scale", s, "--font", FONT, "--out", out / f"rmlui-{s}x"]):
                notes.append(f"rmlui {s}x: the run failed (see the console)")

    step("ThorVG")
    # Outside bench/target, a link cargo's cache may make, through which Ninja finds its manifest always dirty.
    tvg_dir = BENCH / "results" / "thorvg-build"
    m = meson()
    built = m is not None and (
        (tvg_dir / "build.ninja").exists() or run([*m, "setup", tvg_dir, BENCH / "thorvg"])
    ) and run([*m, "compile", "-C", tvg_dir, "sprig-thorvg"])
    tvg = tvg_dir / f"sprig-thorvg{EXE}"
    if not built or not tvg.exists():
        notes.append("thorvg: didn't build (needs Meson and a C++ compiler)")
    else:
        # A MinGW build loads its compiler's C++ runtime DLLs: put that compiler's folder first, ahead of another
        # MinGW's (Git's) older ones.
        gxx = shutil.which("g++")
        if os.name == "nt" and gxx:
            os.environ["PATH"] = str(Path(gxx).parent) + os.pathsep + os.environ["PATH"]
        for s in scales:
            if not run([tvg, *mode, "--scale", s, "--font", FONT, "--spinner", SPINNER, "--out", out / f"thorvg-{s}x"]):
                notes.append(f"thorvg {s}x: the run failed (see the console)")

    step("Summary")
    lines = [f"# Sprig against everyone on this machine ({out.name})", ""]
    env = out / f"gpu-{scales[0]}x" / "environment.txt"
    if env.exists():
        lines += ["```", env.read_text(encoding="utf-8").strip(), "```", ""]
    if args.smoke:
        lines += ["A smoke run: every runner drew and was checked; nothing was timed.", ""]
    for s in scales:
        cells = {}
        for suite in ["gpu", "rmlui", "thorvg"]:
            for scene, backend, us in table_rows(out / f"{suite}-{s}x" / "results.md"):
                cells[(scene, backend)] = us
        if not cells:
            continue
        scenes = list(dict.fromkeys(scene for scene, _ in cells))
        libs = [l for l in LIBRARIES if any((sc, l) in cells for sc in scenes)]
        lines += [f"## Completed frames at {s}x, median µs (lower is better)", "",
                  "| Scene | " + " | ".join(libs) + " |", "|---|" + "--:|" * len(libs)]
        for scene in scenes:
            vals = [cells.get((scene, l), "") for l in libs]
            nums = [float(v) for v in vals if re.fullmatch(r"[0-9.]+", v or "") and float(v) > 0]
            best = min(nums) if nums else None
            shown = [f"**{v}**" if best is not None and v and re.fullmatch(r"[0-9.]+", v) and float(v) == best else v
                     for v in vals]
            lines.append(f"| {scene} | " + " | ".join(shown) + " |")
        lines.append("")
    if (out / "prepare.md").exists():
        lines += ["## Building each frame (Sprig, Dear ImGui, egui)", "",
                  (out / "prepare.md").read_text(encoding="utf-8").strip(), ""]
    for suite in ["gpu", "rmlui", "thorvg"]:
        for s in scales:
            d = out / f"{suite}-{s}x"
            if (d / "results.md").exists():
                lines += [f"## {suite} {s}x", ""]
                if (d / "environment.txt").exists():
                    lines += ["```", (d / "environment.txt").read_text(encoding="utf-8").strip(), "```", ""]
                lines += [(d / "results.md").read_text(encoding="utf-8").strip(), ""]
    if notes:
        lines += ["## Not run", ""] + [f"- {n}" for n in notes] + [""]
    summary = out / "summary.md"
    summary.write_text("\n".join(lines), encoding="utf-8")
    print("\n".join(lines))
    print(f"\nSummary: {summary}")


if __name__ == "__main__":
    main()
