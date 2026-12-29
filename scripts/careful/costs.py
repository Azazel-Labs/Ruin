#!/usr/bin/env python3
"""Holds what Ruin costs someone to the least it ever has: downloads, sizes, dependencies, and the work of a frame.

    python3 scripts/careful/costs.py measure CHECKOUT GROUP... > numbers.json   # for each of the two checkouts, built
    python3 scripts/careful/costs.py compare OLD.json NEW.json [FOUND.json]
    python3 scripts/careful/costs.py came OLD NEW   # the crates that came and went from one checkout to another

None of these depend on how fast the machine is. Each number has a mark, the least any release had (best.json), and each
group a limit on how far over its marks it may be: over all releases together, not in each. A change that's worth more
needs its mark raised, which takes the maintainer's OK (best.py). FOUND.json gets the numbers, for the marks to follow.

They're Ruin's own: what an app that uses it gets. The playground and the `ruin` command have every sample in them, so
they grow with each: `samples` says by how much, with no limit.
"""
import collections, functools, io, json, os, re, statistics, subprocess, sys, tarfile, tempfile, urllib.error

import best, common
from fetch import fetch

# {group: (what it is, the share it may be over its mark, the growth that's never worth a word)}
GROUPS = {
    "crate": ("Each crate's own code, packed as crates.io has it, bytes", 0.05, 50_000),
    "web": ("Ruin in an app on the web, bytes", 0.03, 50_000),
    "library": ("The C library, bytes", 0.03, 100_000),
    "samples": ("What has the samples in it, bytes (no limit)", None, 0),
    "dependencies": ("Crates that building Ruin brings in", 0, 0),
    "work": ("Allocations and bytes sent to the GPU in a frame", 0.05, 64),
    "memory": ("Heap a scene holds, and at most at once (its peak), bytes", 0.05, 65_536),
}
# The most a scene has at once counts from when its renderer is made, and is the same in every run. Making one compiles
# shaders on several threads, and which of them overlap is chance: half as much again from run to run in one scene. The
# middle of all the scenes varies by a tenth, so that's what starting up is held to.
STARTING = "starting up (the middle scene), peak"
MAY_START = 0.15
# What each way of using Ruin builds: its features.
USES = {"document only": "", "a window": "window", "widgets in a window": "window,im,widgets", "a window without a GPU": "window-software"}


# What the `ruin` crate has for its command alone: that, and the samples the command offers (scripts/publish.py).
COMMAND = ("ruin/src/bin/", "ruin/outside/examples/")
AGENT = "careful-checks"


@functools.cache
def packed(root):
    """What each crate packs to, {crate: (its own code, all of it)}: a release's from crates.io, and any other checkout's as
    it'd be packed. Between releases a checkout still has the last one's version, so its tag says which it is."""
    version = re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', open(f"{root}/Cargo.toml", encoding="utf-8").read(), re.M | re.S)[1]
    tags = subprocess.run(["git", "-C", root, "tag", "--points-at", "HEAD"], check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout.split()
    with tempfile.TemporaryDirectory() as folder:
        for crate in sorted(os.listdir(f"{root}/crates")) if f"v{version}" in tags else []:
            url = f"https://static.crates.io/crates/{crate}/{crate}-{version}.crate"
            try:
                with tarfile.open(fileobj=io.BytesIO(fetch(url, AGENT, timeout=60))) as tar:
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


def building(root, features):
    """The crates that building `ruin` with `features` brings in, as "name version"."""
    # In color, the (*) of a crate that was listed above has codes around it, and the crate would count twice.
    tree = subprocess.run(["cargo", "--color", "never", "tree", "-p", "ruin", "--no-default-features", *(["--features", features] if features else []),
                           "--edges", "normal,build", "--prefix", "none", "--format", "{p}", "--locked"],
                          cwd=root, check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout
    return {line.removesuffix(" (*)") for line in tree.splitlines() if line}


def dependencies(root):
    return {name: len(building(root, features)) for name, features in USES.items()}


def came(old, new):
    """What `new`, a checkout, brings in that `old` doesn't, and the other way round, a line for each way of using Ruin.
    A crate that's there in two versions counts twice, as it's built twice."""
    def names(root, features):
        return collections.Counter(line.split()[0] for line in building(root, features))
    for name, features in USES.items():
        a, b = names(old, features), names(new, features)
        moved = [f"+{n}" for n in sorted((b - a).elements())] + [f"-{n}" for n in sorted((a - b).elements())]
        print(f"{name}: {' '.join(moved) or 'the same crates'}")


def bench(root, *how):
    """What a whole run of the bench says of each scene. It only runs all of its frames where it's told it's in CI."""
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "rows.json")
        subprocess.run([f"{root}/bench/target/release/ruin-bench", *how, "--library", "ruin,ruin-im", "--json", path],
                       check=True, stdout=subprocess.DEVNULL, env={**os.environ, "CI": "1"})
        with open(path, encoding="utf-8") as f:
            return json.load(f)


def titled(key):
    """A key as the bench's tables have it, which the marks go by: "Live numbers" for "live-numbers"."""
    return key.replace("-", " ").capitalize()


def work(root):
    """Of all of a scene's frames: the first few after it opens do more than those that follow (`--smoke` has only those)."""
    return {f"{titled(r['scene'])} ({titled(r['library'])}), {kind}": round(r[kind]) for r in bench(root) for kind in ("allocations", "bytes") if kind in r}


def memory(root):
    rows = [r for r in bench(root, "--memory") if "held" in r]
    out = {f"{r['scene']} ({r['library']}), {kind}": r[of] for r in rows for kind, of in (("held", "held"), ("peak", "running"))}
    return out | {STARTING: round(statistics.median(r["starting"] for r in rows))}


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
    return MAY_START if name == STARTING else GROUPS[group][1]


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
    if args[:1] == ["came"] and len(args) == 3:
        came(*map(os.path.abspath, args[1:]))
        return
    if args[:1] != ["compare"] or len(args) not in (3, 4):
        sys.exit(__doc__)
    with open(args[1], encoding="utf-8") as was, open(args[2], encoding="utf-8") as now:
        old, new = json.load(was), json.load(now)
    held = best.load()
    marks, raised = held["counted"], {r["what"] for r in best.raised(held, best.before())}
    if args[3:]:
        with open(args[3], "w", encoding="utf-8") as f:
            json.dump({"counted": {g: names for g, names in new.items() if GROUPS[g][1] is not None}}, f)
    report = common.Report("What Ruin costs, against the last release and the best one")
    for group in new:
        what, rows, over = GROUPS[group][0], [], []
        for name, now in new[group].items():
            before = old[group].get(name)
            mark = marks.get(group, {}).get(name)
            # What the last release did better counts before its mark follows, unless it was raised over that.
            if before is not None and (mark is None or f"{group}: {name}" not in raised):
                mark = before if mark is None else min(mark, before)
            if mark is None:
                continue
            if before != now or mark != now:
                last = "" if before is None else f"{before:,}"
                rows.append((name, f"{mark:,}", last, f"{now:,}", *(f"{(now - n) / max(n, 1):+.1%}" if n is not None else "" for n in (before, mark))))
            if grew(group, name, mark, now):
                most = share(group, name)
                over.append(f"{name} is {now:,}, and the least it has been is {mark:,}: {f'more than {most:.0%} over that' if most else 'more than that'}")
        same = len(new[group]) - len(rows)
        report.say(f"### {what}\n\n{same} of {len(new[group])} are as they were, and at their best.\n")
        if rows:
            report.table(["", "Best", "Last release", "Now", "Since the last", "Since the best"], rows)
        for text in over:
            report.problem(f"{text}. Win it back, or ask the maintainer whether its mark may be raised (RELEASING.md, What may cost more)")
    report.end()


if __name__ == "__main__":
    main()
