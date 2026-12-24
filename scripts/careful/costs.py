#!/usr/bin/env python3
"""Compares what Ruin costs someone with the last release: downloads, sizes, dependencies, and the work of a frame.

    python3 scripts/careful/costs.py measure CHECKOUT GROUP... > numbers.json   # for each of the two checkouts, built
    python3 scripts/careful/costs.py compare OLD.json NEW.json

None of these depend on how fast the machine is. Each group has a limit on how much it may grow in one release. A change
that's worth more says so in its note, with the group's name: `<!-- allow: web -->` (changes/README.md).
"""
import io, json, os, re, subprocess, sys, tarfile, tempfile, urllib.error, urllib.request

import common

# {group: (what it is, the share it may grow by, the growth that's never worth a word)}
GROUPS = {
    "crate": ("What crates.io hands out, bytes", 0.10, 50_000),
    "web": ("The web build, bytes", 0.05, 50_000),
    "command": ("The `ruin` command and the C library, bytes", 0.05, 100_000),
    "dependencies": ("Crates that building Ruin brings in", 0, 0),
    "work": ("Allocations and bytes sent to the GPU in a frame", 0.10, 64),
    "memory": ("Heap a scene holds, and at most at once, bytes", 0.10, 65_536),
}
# Which threads happen to overlap decides the most a scene has at once: a quarter more or less from run to run.
PEAK = 0.50
# What each way of using Ruin builds: its features.
USES = {"document only": "", "a window": "window", "widgets in a window": "window,im,widgets", "a window without a GPU": "window-software"}


def crates(root):
    """What crates.io hands out, by crate: of a released version as it says, and of another as it'd be packed."""
    version = re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', open(f"{root}/Cargo.toml", encoding="utf-8").read(), re.M | re.S)[1]
    out = {}
    for crate in sorted(os.listdir(f"{root}/crates")):
        req = urllib.request.Request(f"https://crates.io/api/v1/crates/{crate}/{version}", headers={"User-Agent": "ruin-costs"})
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                out[crate] = json.load(r)["version"]["crate_size"]
        except urllib.error.HTTPError as e:
            if e.code != 404:
                raise
    if not out:
        with tempfile.TemporaryDirectory() as folder:
            subprocess.run([sys.executable, f"{root}/scripts/publish.py", "--unpack", folder], check=True, stdout=sys.stderr)
            for crate in os.listdir(folder):
                packed = io.BytesIO()
                with tarfile.open(fileobj=packed, mode="w:gz", compresslevel=6) as tar:
                    tar.add(os.path.join(folder, crate), crate)
                out[crate] = len(packed.getvalue())
    return out


def files(root, paths):
    return {os.path.basename(p): os.path.getsize(f"{root}/{p}") for p in paths}


def dependencies(root):
    out = {}
    for name, features in USES.items():
        tree = subprocess.run(["cargo", "tree", "-p", "ruin", "--no-default-features", *(["--features", features] if features else []),
                               "--edges", "normal,build", "--prefix", "none", "--format", "{p}", "--locked"],
                              cwd=root, check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout
        out[name] = len({line.removesuffix(" (*)") for line in tree.splitlines() if line})
    return out


def work(root):
    smoke = subprocess.run([f"{root}/bench/target/release/ruin-bench", "--smoke", "--library", "ruin,ruin-im"],
                           check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout
    out = {}
    for scene, library, allocations, size in re.findall(r"^\| ([^|]+) \| ([^|]+) \| (\d+) \| (\d+) \|$", smoke, re.M):
        out[f"{scene} ({library}), allocations"] = int(allocations)
        out[f"{scene} ({library}), bytes"] = int(size)
    return out


def memory(root):
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "memory.json")
        subprocess.run([f"{root}/bench/target/release/ruin-bench", "--memory", "--library", "ruin,ruin-im", "--json", path], check=True, stdout=subprocess.DEVNULL)
        with open(path, encoding="utf-8") as f:
            rows = json.load(f)
    return {f"{r['scene']} ({r['library']}), {kind}": r[kind] for r in rows for kind in ("held", "peak") if kind in r}


MEASURE = {
    "crate": crates,
    "web": lambda root: files(root, ["target/web/ruin_web_bg.wasm", "target/web/ruin_web.js"]),
    "command": lambda root: files(root, ["target/release/ruin", "target/release/libruin_capi.so"]),
    "dependencies": dependencies,
    "work": work,
    "memory": memory,
}


def share(group, name):
    """The share that `name` of the group may grow by."""
    return PEAK if name.endswith(", peak") else GROUPS[group][1]


def grew(group, name, old, new):
    """Whether `new` is more than `name` of the group may grow to from `old`."""
    return new > old * (1 + share(group, name)) and new - old > GROUPS[group][2]


def main():
    args = sys.argv[1:]
    if args[:1] == ["measure"] and len(args) > 2:
        json.dump({group: MEASURE[group](os.path.abspath(args[1])) for group in args[2:]}, sys.stdout, indent=1)
        return
    if args[:1] != ["compare"] or len(args) != 3:
        sys.exit(__doc__)
    old, new = (json.load(open(p, encoding="utf-8")) for p in args[1:])
    report = common.Report("What Ruin costs, against the last release")
    for group in new:
        what, rows, over = GROUPS[group][0], [], []
        for name, now in new[group].items():
            before = old[group].get(name)
            if before is None or before == now:
                continue
            rows.append((name, f"{before:,}", f"{now:,}", f"{(now - before) / max(before, 1):+.1%}"))
            if grew(group, name, before, now):
                most = share(group, name)
                over.append(f"{name} went from {before:,} to {now:,}, more than {f'{most:.0%} more' if most else 'before'}")
        same = len(new[group]) - len(rows)
        report.say(f"### {what}\n\n{same} of {len(new[group])} are as they were.\n")
        if rows:
            report.table(["", "Last release", "Now", "Change"], rows)
        for text in over:
            if common.allowed(group):
                report.say(f"- {text}. A note allows it")
            else:
                report.problem(f"{text}: take it back, or put `<!-- allow: {group} -->` in the note of the change that's worth it")
    report.end()


if __name__ == "__main__":
    main()
