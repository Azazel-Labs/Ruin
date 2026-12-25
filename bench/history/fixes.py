#!/usr/bin/env python3
"""What it takes to build today's harness against an older release: each fix changes the harness laid over the
sources, or the sources themselves, the least it can, and is recorded with the numbers (`--build-fix NAME` in
.bench-source, which record.py and batch.py keep with a description). A fix never changes what a scene does: an
API a release lacks is the bench's to adapt to (bench/build.rs, bench/src/compat.rs), and a scene it can't run is
recorded as unavailable.

    fixes.py apply SOURCES          # after overlay.sh: the fixes this release needs before building
    fixes.py retry HARNESS SOURCES  # after a failed build: the fixes to try before building again; fails if none
    fixes.py list                   # every fix, and why

Each fix is found by looking at the sources, not by version number, so a release between two eras gets what it
needs.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Callable


@dataclass
class Fix:
    name: str
    why: str
    # Whether the sources need it (before building, or after a failed build for a retry fix).
    needed: Callable[[Path, Path | None], bool]
    apply: Callable[[Path, Path | None], None]
    retry: bool = False


def read(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except OSError:
        return ""


def write(path: Path, text: str) -> None:
    path.write_text(text, encoding="utf-8", newline="\n")


# Releases before Ruin was one crate (0.181 and earlier) are Sprig's: a crate for each stage, named `sprig-*`.
SPRIG_DEPS = {
    'ruin = { path = "../crates/ruin", features = ["im"] }':
        'ruin = { package = "sprig-ui", path = "../crates/sprig-ui", features = ["im"] }',
    'ruin-paint = { path = "shims/ruin-paint" }': 'ruin-paint = { package = "sprig-paint", path = "../crates/sprig-paint" }',
    'ruin-wgpu = { path = "shims/ruin-wgpu" }': 'ruin-wgpu = { package = "sprig-wgpu", path = "../crates/sprig-wgpu" }',
}
# What the scenes name of Sprig's by its old spelling: the font's path, and the components' classes and custom
# properties (`ru-` was `sp-`), so a scene's sheet styles what that release's components draw.
SPRIG_TEXT = [
    (re.compile(r"crates/ruin/fonts/"), "crates/sprig-text/fonts/"),
    (re.compile(r"(?<![A-Za-z0-9_])(-{0,2})ru-"), r"\1sp-"),
]


def sprig_needed(sources: Path, _harness: Path | None) -> bool:
    return (sources / "crates/sprig-ui/Cargo.toml").is_file()


def sprig_apply(sources: Path, _harness: Path | None) -> None:
    path = sources / "bench/Cargo.toml"
    text = read(path)
    for new, old in SPRIG_DEPS.items():
        text = text.replace(new, old)
    write(path, text)
    for rs in sorted((sources / "bench/src").rglob("*.rs")):
        text = original = read(rs)
        for pattern, old in SPRIG_TEXT:
            text = pattern.sub(old, text)
        if text != original:
            write(rs, text)


# Immediate mode (the `im` feature) arrived in 0.39.
BENCH_IM = re.compile(r', features = \["im"\]')


def no_im_needed(sources: Path, _harness: Path | None) -> bool:
    manifest = read(sources / "crates/ruin/Cargo.toml") or read(sources / "crates/sprig-ui/Cargo.toml")
    return not re.search(r"^im = \[", manifest, re.M) and bool(BENCH_IM.search(read(sources / "bench/Cargo.toml")))


def no_im_apply(sources: Path, _harness: Path | None) -> None:
    path = sources / "bench/Cargo.toml"
    write(path, BENCH_IM.sub("", read(path), count=1))


# The libraries compared draw with wgpu 30, and Ruin does with a feature of its own since it moved to 31.
WGPU_30 = 'features = ["wgpu-30"]'


def one_wgpu_needed(sources: Path, _harness: Path | None) -> bool:
    manifest = read(sources / "crates/ruin/Cargo.toml")
    shim = read(sources / "bench/shims/ruin-wgpu/Cargo.toml")
    return bool(manifest) and not re.search(r"^wgpu-30 = \[", manifest, re.M) and WGPU_30 in shim


def one_wgpu_apply(sources: Path, _harness: Path | None) -> None:
    path = sources / "bench/shims/ruin-wgpu/Cargo.toml"
    write(path, read(path).replace(WGPU_30, 'features = ["wgpu"]'))


# The Glyphux crates the workspace names with a version, and the harness's lockfile's versions of them.
GLYPHUX_DEP = re.compile(r'^(glyphux[\w-]*) = \{ version = "([^"]+)"', re.M)


def harness_glyphux(harness: Path) -> dict[str, str]:
    lock = read(harness / "bench/Cargo.lock")
    return dict(re.findall(r'name = "(glyphux[\w-]*)"\nversion = "([^"]+)"', lock))


def glyphux_needed(sources: Path, harness: Path | None) -> bool:
    if harness is None:
        return False
    have = harness_glyphux(harness)
    return any(name in have and have[name] != version for name, version in GLYPHUX_DEP.findall(read(sources / "Cargo.toml")))


def glyphux_apply(sources: Path, harness: Path | None) -> None:
    have = harness_glyphux(harness) if harness else {}
    path = sources / "Cargo.toml"
    text = GLYPHUX_DEP.sub(lambda m: f'{m[1]} = {{ version = "{have.get(m[1], m[2])}"', read(path))
    write(path, text)


FIXES = [
    # First: the fixes after it read the manifest as this one leaves it.
    Fix(
        "sprig-crates",
        "Built against Sprig's crates, as Ruin was before it was one crate (0.181 and earlier): the same scenes, "
        "with the components' classes spelled as that release spells them.",
        sprig_needed,
        sprig_apply,
    ),
    Fix(
        "no-im-feature",
        "Built without the `im` feature, which arrived with immediate mode (0.39): Ruin im is unavailable.",
        no_im_needed,
        no_im_apply,
    ),
    Fix(
        "one-wgpu",
        "Built with the `wgpu` feature, which was wgpu 30's before Ruin moved to 31 (0.218 and earlier): the same "
        "wgpu as the libraries compared.",
        one_wgpu_needed,
        one_wgpu_apply,
    ),
    Fix(
        "glyphux-raised",
        "Built with the harness's Glyphux: the sources name a Glyphux that wasn't published when they landed. The "
        "text engine isn't Ruin's own, so its numbers may move with it.",
        glyphux_needed,
        glyphux_apply,
        retry=True,
    ),
]

BY_NAME = {f.name: f for f in FIXES}


def describe(name: str) -> dict:
    """A recorded fix, with why it was needed: a name this script no longer has is kept as it was."""
    fix = BY_NAME.get(name)
    return {"name": name, "why": fix.why if fix else None}


def record(sources: Path, applied: list[str]) -> None:
    """Adds the applied fixes to .bench-source, as record.py arguments."""
    path = sources / ".bench-source"
    words = read(path).split()
    for name in applied:
        words += ["--build-fix", name]
    write(path, " ".join(words) + "\n")


def run(sources: Path, harness: Path | None, retry: bool) -> list[str]:
    applied = []
    for fix in FIXES:
        if fix.retry == retry and fix.needed(sources, harness):
            fix.apply(sources, harness)
            applied.append(fix.name)
            print(f"Build fix {fix.name}: {fix.why}")
    record(sources, applied)
    return applied


def main() -> None:
    args = sys.argv[1:]
    if args[:1] == ["apply"] and len(args) == 2:
        run(Path(args[1]), None, retry=False)
    elif args[:1] == ["retry"] and len(args) == 3:
        if not run(Path(args[2]), Path(args[1]), retry=True):
            sys.exit(1)
    elif args[:1] == ["list"]:
        for fix in FIXES:
            print(f"{fix.name}{' (after a failed build)' if fix.retry else ''}: {fix.why}")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
