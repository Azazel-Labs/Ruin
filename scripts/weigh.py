"""What makes a program large, and what holds its memory, by function and by crate.

    nm -S --defined-only PROGRAM | rustfilt | python3 scripts/weigh.py symbols HEAD.txt [BASE.txt]
    python3 scripts/weigh.py heap HEAD.json [BASE.json]

`symbols` reads files made by `nm -S --defined-only`, with the names demangled. Copies of a generic function are
counted together, with how many there are. `heap` reads what valgrind's dhat wrote: the bytes held when the most were,
by the first two functions of ours that asked for them. With two files, the second is what the first is compared with."""

import collections
import json
import re
import sys

ROWS = 45


def generic(name):
    """`name` without its hash and its types, so that a generic function's copies have one name."""
    name = re.sub(r"::h[0-9a-f]{16}$", "", name)
    name = re.sub(r"\.(llvm\.)?\d+$|\[[0-9a-f]{16}\]", "", name)
    out, depth = "", 0
    for i, c in enumerate(name):
        if c == "<" and i and name[i - 1] not in " <(&":
            depth += 1
        elif c == ">" and depth and name[i - 1] != "-":
            depth -= 1
        elif not depth:
            out += c
    return out[:110]


def crate(name):
    name = re.sub(r"^[<&(\[*]+(mut |const |dyn )*", "", name)
    found = re.match(r"[A-Za-z_]\w*(?=::)", name)
    if found:
        return found[0]
    return "(nameless data)" if re.match(r"\.L|anon|__unnamed|str\.|\.str", name) else "(others)"


def symbols(path):
    """Bytes of each kind and crate, and (bytes, copies) of each function or piece of data."""
    kinds, crates, names = collections.Counter(), collections.Counter(), collections.defaultdict(lambda: [0, 0])
    seen = set()
    with open(path, encoding="utf-8", errors="replace") as f:
        lines = f.readlines()
    for line in lines:
        found = re.match(r"([0-9a-f]+) ([0-9a-f]+) (\w) (.+)", line)
        if not found or (found[1], found[2]) in seen:
            continue
        # Two names for one place are one piece.
        seen.add((found[1], found[2]))
        size, kind, name = int(found[2], 16), found[3].lower(), generic(found[4].strip())
        kind = {"t": "code", "w": "code", "r": "constants", "d": "data", "b": "zeroed"}.get(kind, kind)
        if name.startswith(("anon.", ".Lanon", ".L")):
            name = "(nameless data)"
        kinds[kind] += size
        crates[f"{crate(name)} {kind}"] += size
        names[f"{kind} {name}"][0] += size
        names[f"{kind} {name}"][1] += 1
    return kinds, crates, names


def heap(path):
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    inner = r"^(alloc|core|<alloc|<core|malloc|realloc|calloc|memalign|__rust|std|<std|hashbrown|<hashbrown|smallvec"
    inner += r"|<smallvec|<ruin_bench::Count)|library/(alloc|core|std)|vg_replace|raw_vec"
    names = collections.defaultdict(lambda: [0, 0])
    kinds = collections.Counter()
    for point in data["pps"]:
        frames = [re.sub(r"^0x[0-9A-Fa-f]+: ", "", data["ftbl"][i]) for i in point["fs"]]
        ours = [f for f in frames if not re.search(inner, f)]
        short = [generic(re.sub(r" \(.*", "", f))[-70:] + " " + "".join(re.findall(r"([^/(]+:\d+)\)$", f)) for f in ours]
        name = " < ".join(short[:2]) or "(unknown)"
        names[name][0] += point["gb"]
        names[name][1] += point["gbk"]
        kinds["held at most"] += point["gb"]
        kinds["asked for in all"] += point["tb"]
        kinds["times asked"] += point["tbk"]
    return kinds, collections.Counter(), names


def table(title, head, base, rows, by_growth=False):
    size = lambda of, k: of[k][0] if isinstance(of.get(k), list) else of.get(k, 0)
    count = lambda of, k: f" x{of[k][1]}" if isinstance(of.get(k), list) and of[k][1] > 1 else ""
    order = lambda k: -(abs(size(head, k) - size(base, k)) if by_growth else size(head, k))
    print(f"\n{title}")
    for k in sorted(set(head) | set(base) if by_growth else head, key=order)[:rows]:
        grew = f" {size(head, k) - size(base, k):+11,}" if base else ""
        print(f"{size(head, k):12,}{grew}  {k}{count(head, k)}")


def main(what, head, base=None):
    read = {"symbols": symbols, "heap": heap}[what]
    kinds, crates, names = read(head)
    was = read(base) if base else ({}, {}, {})
    table("In all, in bytes" + (" (and what it grew by)" if base else ""), kinds, was[0], 12)
    if crates:
        table("By crate", crates, was[1], 30)
    table("Largest", names, was[2], ROWS)
    if base:
        table("Changed most", names, was[2], ROWS, by_growth=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
