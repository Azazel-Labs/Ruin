#!/usr/bin/env python3
"""Compares what Ruin costs someone with the last release: downloads, sizes, dependencies, and the work of a frame.

    python3 scripts/careful/costs.py measure CHECKOUT GROUP... > numbers.json   # for each of the two checkouts, built
    python3 scripts/careful/costs.py compare OLD.json NEW.json

None of these depend on how fast the machine is. Each group has a limit on how much it may grow in one release. A change
that's worth more says so in its note, with the group's name: `<!-- allow: web -->` (changes/README.md).

They're Ruin's own: what an app that uses it gets. The playground and the `ruin` command have every sample in them, so
they grow with each: `samples` says by how much, with no limit.
"""
import functools, io, json, os, re, subprocess, sys, tarfile, tempfile, urllib.error, urllib.request

import common

# {group: (what it is, the share it may grow by, the growth that's never worth a word)}
GROUPS = {
    "crate": ("Each crate's own code, packed as crates.io has it, bytes", 0.10, 50_000),
    "web": ("Ruin in an app on the web, bytes", 0.05, 50_000),
    "library": ("The C library, bytes", 0.05, 100_000),
    "samples": ("What has the samples in it, bytes (no limit)", None, 0),
    "dependencies": ("Crates that building Ruin brings in", 0, 0),
    "work": ("Allocations and bytes sent to the GPU in a frame", 0.10, 64),
    "memory": ("Heap a scene holds, and at most at once, bytes", 0.10, 65_536),
}
# Which threads happen to overlap decides the most a scene has at once: a quarter more or less from run to run.
PEAK = 0.50
# What each way of using Ruin builds: its features.
USES = {"document only": "", "a window": "window", "widgets in a window": "window,im,widgets", "a window without a GPU": "window-software"}


# What the `ruin` crate has for its command alone: that, and the samples the command offers (scripts/publish.py).
COMMAND = ("ruin/src/bin/", "ruin/outside/examples/")
AGENT = {"User-Agent": "careful-checks"}


@functools.cache
def packed(root):
    """What each crate packs to, {crate: (its own code, all of it)}: a released version's from crates.io, and another's
    as it'd be packed."""
    version = re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', open(f"{root}/Cargo.toml", encoding="utf-8").read(), re.M | re.S)[1]
    with tempfile.TemporaryDirectory() as folder:
        for crate in sorted(os.listdir(f"{root}/crates")):
            url = f"https://static.crates.io/crates/{crate}/{crate}-{version}.crate"
            try:
                with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=60) as r:
                    with tarfile.open(fileobj=io.BytesIO(r.read())) as tar:
                        tar.extractall(folder, filter="data")
                os.replace(f"{folder}/{crate}-{version}", f"{folder}/{crate}")
            except urllib.error.HTTPError as e:
                if e.code not in (403, 404):
                    raise
        if not os.listdir(folder):
            subprocess.run([sys.executable, f"{root}/scripts/publish.py", "--unpack", folder], check=True, stdout=sys.stderr)
        return {crate: (pack(folder, crate, COMMAND), pack(folder, crate)) for crate in sorted(os.listdir(folder))}


def pack(folder, crate, leave_out=()):
    """The bytes that `crate` in `folder` packs to, without what's under `leave_out`."""
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz", compresslevel=6) as tar:
        tar.add(os.path.join(folder, crate), crate, filter=lambda f: None if (f.name + "/").startswith(leave_out) else f)
    return len(out.getvalue())


def crates(root):
    return {crate: own for crate, (own, _) in packed(root).items()}


def samples(root):
    return {"The playground's ruin_web_bg.wasm": os.path.getsize(f"{root}/target/web/ruin_web_bg.wasm"),
            "The `ruin` command": os.path.getsize(f"{root}/target/release/ruin"),
            "The `ruin` crate, with its command": packed(root)["ruin"][1]}


def files(root, paths):
    """The size of each that was built: the last release may have been from before one was."""
    return {os.path.basename(p): os.path.getsize(f"{root}/{p}") for p in paths if os.path.exists(f"{root}/{p}")}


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
    "web": lambda root: files(root, ["target/web-app/ruin_web_bg.wasm", "target/web-app/ruin_web.js"]),
    "library": lambda root: files(root, ["target/release/libruin_capi.so"]),
    "samples": samples,
    "dependencies": dependencies,
    "work": work,
    "memory": memory,
}


def share(group, name):
    """The share that `name` of the group may grow by."""
    return PEAK if name.endswith(", peak") else GROUPS[group][1]


def grew(group, name, old, new):
    """Whether `new` is more than `name` of the group may grow to from `old`."""
    if share(group, name) is None:
        return False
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
