"""Fails when a Rust source file is longer than FILE lines, or a function in the crates longer than FUNCTION.

Files and functions longer than that when the limits came in are listed in `scripts/long-files.txt` with their length
then: each may shrink but not grow, and once one is within the limit its line must go, so the list only gets shorter. A
line starting with `generated` names a file a script writes (a data table), and one starting with `table` a function that
is one line or two for each property, command or the like, in a `match` or a list, and that grows with them. Both are
exempt. Tests may be as long as they like in one function.

    python3 scripts/long-files.py           # check
    python3 scripts/long-files.py --update  # lower the listed lengths to what they are now, drop the short ones
"""

import pathlib
import re
import subprocess
import sys

FILE = 1500
FUNCTION = 200
ROOT = pathlib.Path(__file__).resolve().parent.parent
LIST = ROOT / "scripts" / "long-files.txt"

FN = re.compile(r'(\s*)(?:pub(?:\([^)]*\))? )?(?:default )?(?:const )?(?:async )?(?:unsafe )?(?:extern "[^"]*" )?fn (\w+)')
TEST = re.compile(r"/(tests|benches|examples)/|(^|[/_])tests?\.rs$")


def functions(lines):
    """The functions of a file as rustfmt leaves it, each with its line count: the longest of those with the same name."""
    found = {}
    for i, line in enumerate(lines):
        start = FN.match(line)
        if not start:
            continue
        # Its closing brace is the first as far in as it is; a declaration without a body ends in a semicolon before one.
        indent, name = start.groups()
        if line.endswith("}"):
            found.setdefault(name, 1)
            continue
        for j in range(i, len(lines)):
            if lines[j] == indent + "}":
                found[name] = max(found.get(name, 0), j - i + 1)
                break
            if lines[j].endswith(";") and (j == i or lines[j].startswith(indent + ")")):
                break
    return found


def sources():
    """The line count of every Rust file git tracks or would, and of every function of the crates, by what the list calls it."""
    names = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "*.rs"], cwd=ROOT, check=True, capture_output=True, text=True
    ).stdout.split()
    lengths = {}
    for name in names:
        if not (ROOT / name).exists():
            continue
        lines = (ROOT / name).read_text(encoding="utf-8").splitlines()
        lengths[name] = len(lines)
        if name.startswith("crates/") and not TEST.search(name):
            lengths.update({f"{name} {fn}": n for fn, n in functions(lines).items()})
    return lengths


def limit(name):
    return FUNCTION if " " in name else FILE


def listed():
    """What's listed, as (lengths, exempt, other lines kept for --update)."""
    lengths, exempt, head = {}, set(), []
    for line in LIST.read_text(encoding="utf-8").splitlines():
        words = line.split()
        if not words or line.startswith("#"):
            head.append(line)
        elif words[0] in ("generated", "table"):
            exempt.add(" ".join(words[1:]))
            head.append(line)
        else:
            lengths[" ".join(words[1:])] = int(words[0])
    return lengths, exempt, head


def check(lines, lengths, exempt):
    """What's wrong, a line each."""
    update = "run `python3 scripts/long-files.py --update`"
    problems = []
    for name, n in sorted(lines.items()):
        if name in exempt:
            continue
        allowed, most = lengths.get(name), limit(name)
        split = "functions, each a step" if " " in name else "modules"
        if allowed is None and n > most:
            problems.append(f"{name}: {n} lines, over the limit of {most}; split it into {split}")
        elif allowed is not None and n > allowed:
            problems.append(f"{name}: {n} lines, more than the {allowed} it's listed at; it may only shrink")
        elif allowed is not None and n <= most:
            problems.append(f"{name}: {n} lines, within the limit now; {update}")
    for name in sorted(set(lengths) - set(lines)):
        problems.append(f"{name}: listed but gone; {update}")
    for name in sorted(exempt - set(lines)):
        problems.append(f"{name}: exempt but gone; take its line out of scripts/long-files.txt")
    return problems


def main():
    lines = sources()
    lengths, exempt, head = listed()
    if "--update" in sys.argv:
        kept = {name: min(n, lines[name]) for name, n in lengths.items() if lines.get(name, 0) > limit(name)}
        body = [f"{n:>5} {name}" for name, n in sorted(kept.items(), key=lambda kv: (-kv[1], kv[0]))]
        LIST.write_text("\n".join(head + body) + "\n", encoding="utf-8", newline="")
        return 0
    problems = check(lines, lengths, exempt)
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
