"""Instructions a frame takes, by function and by source file, from callgrind's counts.

A count doesn't depend on the machine or on what else runs there, so it shows a change of a fraction of a percent,
which times don't. It isn't a time: a slow instruction, or one that waits for memory, counts as much as any other.

Each argument is `NAME=FRAMES:SHORT:LONG`: two of callgrind's files for one build, the long run with FRAMES more frames
than the short one. What they differ by is those frames alone, without the setup. With two builds, the first is
compared with the second:

    python3 scripts/instructions.py head=20:head-1.out:head-2.out base=20:base-1.out:base-2.out
"""

import collections
import re
import sys

# How many rows each table has.
ROWS = 60


def read(lines):
    """The instructions of each (function, source file) in a callgrind file's `lines`, without those of its calls."""
    names, own = {"fn": {}, "fl": {}}, collections.Counter()
    fn = file = None
    call = False

    def named(kind, value):
        # A name is written out where it's first used, as `(1) name`, and is `(1)` from there on.
        m = re.match(r"\((\d+)\)(?: (.*))?$", value)
        if not m:
            return value
        if m[2] is not None:
            names[kind][m[1]] = m[2]
        return names[kind].get(m[1], value)

    for line in lines:
        line = line.rstrip("\n")
        key, eq, value = line.partition("=")
        if eq and key == "fn":
            fn = named("fn", value)
        elif eq and key in ("fl", "fi", "fe"):
            file = named("fl", value)
        elif eq and key == "cfn":
            named("fn", value)
        elif eq and key in ("cfl", "cfi"):
            named("fl", value)
        elif eq and key == "calls":
            call = True
        elif line[:1] in "0123456789+-*" and line:
            # The line after `calls=` has what the call took, which is the callee's.
            if not call:
                cost = line.split()[1:2]
                own[fn, file] += int(cost[0]) if cost else 0
            call = False
    return own


def tidy_file(path):
    """A source file's path from its crate on, the same in every checkout."""
    path = path or "?"
    for pattern in (r".*/registry/src/[^/]+/(.*)", r".*/(library/.*)", r".*/((?:crates|bench)/.*)"):
        if m := re.match(pattern, path):
            return m[1]
    return path


def tidy_fn(name):
    """A function's name without the hash that differs from build to build."""
    return re.sub(r"\[[0-9a-f]{8,}\]|::h[0-9a-f]{16}$|'\d+$", "", name or "?")


def per_frame(spec):
    """A build's name, and its instructions a frame by function and by file."""
    name, _, rest = spec.partition("=")
    frames, short, long = re.match(r"(\d+):(.*):(.*)$", rest).groups()
    counts = []
    for path in (short, long):
        with open(path, encoding="utf-8", errors="replace") as f:
            counts.append(read(f))
    by_fn, by_file = collections.Counter(), collections.Counter()
    for (fn, file), n in counts[1].items():
        by_fn[tidy_fn(fn)] += n
        by_file[tidy_file(file)] += n
    for (fn, file), n in counts[0].items():
        by_fn[tidy_fn(fn)] -= n
        by_file[tidy_file(file)] -= n
    return name, *({k: n / int(frames) for k, n in by.items()} for by in (by_fn, by_file))


def table(title, builds):
    """One table: the rows that differ the most between two builds, or the largest of one."""
    head = builds[0]
    base = builds[1] if len(builds) > 1 else {}
    print(f"{title}:\n")
    keys = set(head) | set(base)
    if base:
        print(f"{'head':>12} {'base':>12} {'more':>12}")
        order = sorted(keys, key=lambda k: -abs(head.get(k, 0) - base.get(k, 0)))
    else:
        order = sorted(keys, key=lambda k: -head[k])
    for k in order[:ROWS]:
        row = f"{head.get(k, 0):12.0f}"
        if base:
            row += f" {base.get(k, 0):12.0f} {head.get(k, 0) - base.get(k, 0):+12.0f}"
        print(f"{row}  {k[:140]}")
    print()


def main():
    builds = [per_frame(spec) for spec in sys.argv[1:]]
    totals = [sum(by_fn.values()) for _, by_fn, _ in builds]
    for (name, *_), n in zip(builds, totals):
        print(f"{name}: {n:.0f} instructions a frame")
    if len(builds) > 1 and totals[1]:
        print(f"{builds[0][0]} takes {100 * (totals[0] / totals[1] - 1):+.2f}% of {builds[1][0]}'s")
    print()
    table("By function, with what's inlined into it", [b[1] for b in builds])
    table("By source file, wherever it's inlined", [b[2] for b in builds])


if __name__ == "__main__":
    main()
