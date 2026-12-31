"""The README's release charts, from the same records as the history page."""

import json
import math
from dataclasses import dataclass
from html import escape

# (Record key, scene, what the frame changes or draws).
PREPARE = [
    ("idle", "Idle dashboard", "1,500 cards"),
    ("hover", "Hover a button", "1,000 buttons"),
    ("scrolling", "Scroll a list", "10,000 rows"),
    ("spinners", "Animate spinners", "100 spinners"),
    ("restyle", "Switch themes", "1,500 cards"),
    ("live-numbers", "Update numbers", "1,000 values"),
    ("resize", "Resize a window", "1,400–1,600 px"),
]
# Idle suppresses drawing. Pictures run only in Ruin. Neither compares completed frames.
COMPLETE = [
    ("redraw", "Redraw", "128 buttons"),
    ("hover", "Hover a button", "128 buttons"),
    ("counter", "One counter", "1 of 128 labels"),
    ("column", "One column", "16 of 128 labels"),
    ("numbers", "All numbers", "128 labels"),
    ("scroll", "Scroll a list", "10,000 rows"),
    ("resize", "Resize a window", "960–1,280 px"),
    ("spinners", "Animate spinners", "100 spinners"),
]
# Keep the library colors of the interactive charts.
LIBRARIES = {"ruin": "Ruin", "dear-imgui": "Dear ImGui", "egui": "egui"}
BACKENDS = {"ruin-cpu": "Ruin · CPU", "imgui-wgpu": "ImGui · wgpu", "egui-wgpu": "egui · wgpu",
            "rmlui-gl3": "RmlUi · GL3", "thorvg-sw": "ThorVG · CPU"}
LIGHT = ("#ffffff", "#1f2328", "#59636e", "#d1d9e0", "#0969da", "#b44809", "#087960", "#ad3878", "#7150bc")
DARK = ("#0d1117", "#f0f6fc", "#a1adb9", "#303a46", "#65b0ff", "#ff995a", "#53d7b5", "#ff8dcc", "#bf9cff")


@dataclass
class Release:
    version: str
    cpu: str
    prepare: dict
    complete: dict
    changed: bool


def releases(data, versions):
    """One column per Linux release in index order, using the page's Every machine choice."""
    previous = None
    for version in versions:
        entry = version["platforms"].get("linux-x64")
        if not entry:
            continue
        record = json.loads((data / entry["file"]).read_text(encoding="utf-8"))
        prepare = {(r["scene"], r["library"]): r["median_us"] for r in record.get("prepare", {}).get("results", [])
                   if r.get("median_us") is not None}
        rows = record.get("software", {}).get("1x", {}).get("results", [])
        complete = {(r["scene"], r["backend"]): r["complete_us"] for r in rows
                    if r.get("complete_us") is not None and r.get("completed", 1) > 0}
        # As in page/index.html, mark a change of harness or of a library outside Ruin.
        setup = entry["harness"], {k: v for k, v in record.get("libraries", {}).items() if not k.startswith("glyphux")}
        cpu = (record.get("hardware") or {}).get("cpu") or entry.get("cpu") or ""
        yield Release(version["version"], cpu, prepare, complete, previous is not None and setup != previous)
        previous = setup


def duration(us):
    if us is None:
        return "–"
    value, unit = (us / 1000, "ms") if us >= 1000 else (us, "µs")
    number = str(round(value)) if value >= 100 else f"{value:.3g}"
    return f"{number} {unit}"


def ceiling(values):
    """The first round number at or above the slowest frame. Leave room for an all-zero series."""
    peak = max(values)
    if not peak:
        return 1
    step = 10 ** math.floor(math.log10(peak))
    return next(n * step for n in (1, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10) if n * step >= peak)


def line(xs, values, floor, height, maximum, color):
    """A zero-based linear axis. Restart after each gap and draw even isolated measurements."""
    path = []
    start = True
    for x, value in zip(xs, values):
        if value is None:
            start = True
            continue
        y = floor - height * value / maximum
        path.append(f"{'M' if start else 'L'}{x:.1f},{y:.1f}" + ("h0" if start else ""))
        start = False
    out = f'<path d="{"".join(path)}" fill="none" stroke="{color}" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>'
    if values[-1] is not None:
        out += f'<circle cx="{xs[-1]:.1f}" cy="{y:.1f}" r="3" fill="{color}"/>'
    return out


def svg(history, palette, *, completed):
    paper, ink, muted, grid, *colors = palette
    if completed:
        title, scenes, libraries = "Completed frames · 1× software", COMPLETE, BACKENDS
        times = [r.complete for r in history]
        # A new workload appears with its first measurement. Leave earlier releases blank.
        measured_scenes = {scene for t in times for scene, lib in t if lib in libraries}
        scenes = [s for s in scenes if s[0] in measured_scenes]
    else:
        title, scenes, libraries = "CPU preparation per frame", PREPARE, LIBRARIES
        times = [r.prepare for r in history]
    width, header, row = 960, 93, 94
    bottom = header + row * len(scenes)
    height = bottom + 56
    left = 162
    column = (width - left) / len(libraries)
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" '
        'font-family="Segoe UI, Arial, sans-serif" text-anchor="middle" role="img">',
        f'<title>{title} by Ruin release on Linux x64</title>',
        f'<rect width="100%" height="100%" rx="12" fill="{paper}"/>',
    ]

    def text(x, y, label, size=14, color=muted, weight=400, anchor="middle"):
        out.append(f'<text x="{x:.1f}" y="{y}" fill="{color}" font-size="{size}" font-weight="{weight}" '
                   f'text-anchor="{anchor}">{escape(label)}</text>')

    if not history or not scenes:
        text(width / 2, height / 2, "No Linux releases measured yet" if not history else "No completed frames measured yet")
        return "\n".join([*out, "</svg>\n"])

    count = len(history)
    latest = history[-1]
    heading = f"v{latest.version}" + (f" · {latest.cpu}" if latest.cpu else "")
    text(14, 27, title, 19, ink, 700, "start")
    text(14, 50, f"Linux x64 · {count} release{'s' if count != 1 else ''}", anchor="start")
    text(width - 14, 27, heading, 17, ink, 600, "end")
    text(width - 14, 50, "Latest medians · lower is better", anchor="end")
    text(14, 80, "Scene", 16, ink, 600, "start")
    for j, (_, name, detail) in enumerate(scenes):
        top = header + row * j
        out.append(f'<path d="M14 {top}H946" stroke="{grid}"/>')
        text(14, top + 43, name, 16, ink, 600, "start")
        text(14, top + 63, detail, anchor="start")

    for k, ((lib, library), color) in enumerate(zip(libraries.items(), colors)):
        x0, x1 = left + k * column + 16, left + (k + 1) * column - 16
        xs = [x0 + (x1 - x0) * i / (count - 1) for i in range(count)] if count > 1 else [x1]
        text((x0 + x1) / 2, 80, library, 17, color, 700)
        if count > 1:
            text(x0, bottom + 22, history[0].version, anchor="start")
        if count > 2 and not completed:
            text(xs[count // 2], bottom + 22, history[count // 2].version)
        text(x1, bottom + 22, latest.version, anchor="end")
        changes = [(xs[i] + xs[i - 1]) / 2 for i, r in enumerate(history) if r.changed]
        for j, (scene, _, _) in enumerate(scenes):
            values = [t.get((scene, lib)) for t in times]
            measured = [v for v in values if v is not None]
            top = header + j * row
            if not measured:
                text((x0 + x1) / 2, top + 52, "–", 18)
                continue
            high = ceiling(measured)
            floor, span = top + row - 13, 48
            text(x0, top + 23, duration(high), 13, anchor="start")
            text(x0 - 5, floor + 4, "0", 12, anchor="end")
            text(x1, top + 23, duration(values[-1]), 17, color, 700, "end")
            for y in (floor - span, floor - span // 2, floor):
                out.append(f'<path d="M{x0:.1f} {y}H{x1:.1f}" stroke="{grid}"/>')
            if changes:
                marks = "".join(f"M{x:.1f} {floor - span}v{span}" for x in changes)
                out.append(f'<path d="{marks}" stroke="{muted}" opacity=".45" stroke-dasharray="2 4"/>')
            out.append(line(xs, values, floor, span, high, color))

    out.append(f'<path d="M14 {bottom}H946" stroke="{grid}"/>')
    text(width / 2, bottom + 46, "Each plot runs from zero to its own labeled limit. Dashed lines mark changes to the test or libraries.")
    return "\n".join([*out, "</svg>\n"])


def write(data, versions):
    history = list(releases(data, versions))
    for name, completed in [("frames", False), ("completed", True)]:
        for suffix, palette in [("", LIGHT), ("-dark", DARK)]:
            (data / f"{name}{suffix}.svg").write_text(svg(history, palette, completed=completed), encoding="utf-8")
