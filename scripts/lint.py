"""Fails when code breaks one of the rules in `lint/rules` (lint/README.md says what they are).

ast-grep checks them on the code's syntax tree, which tree-sitter reads: `pip install ast-grep-cli==0.51.4`. Functions that
broke a rule when it came in are listed in `scripts/lint-old.txt`: a new one can't be added, and once one keeps the rule
its line must go, so the list only gets shorter.

    python3 scripts/lint.py           # check
    python3 scripts/lint.py --update  # drop the lines of functions that keep the rules now
"""

import collections
import json
import pathlib
import shutil
import subprocess
import sys

VERSION = "0.51.4"
ROOT = pathlib.Path(__file__).resolve().parent.parent
LIST = ROOT / "scripts" / "lint-old.txt"


def tool():
    """ast-grep, from the path or beside this Python, as pip puts it."""
    beside = pathlib.Path(sys.executable).parent
    found = shutil.which("ast-grep") or shutil.which("ast-grep", path=str(beside)) or shutil.which("ast-grep", path=str(beside / "Scripts"))
    if not found:
        sys.exit(f"ast-grep isn't installed: python3 -m pip install ast-grep-cli=={VERSION}")
    return found


def breaches(lines):
    """What a scan's JSON lines say: (rule, file, function) to the places that break the rule."""
    found = collections.defaultdict(list)
    for line in lines:
        one = json.loads(line)
        file = one["file"].replace("\\", "/")
        # A rule about comments has no function to name, and nothing in the list can excuse one.
        name = one["metaVariables"]["single"].get("NAME", {"text": ""})["text"]
        place = f"{file}:{one['range']['start']['line'] + 1}: {one['message']}"
        found[one["ruleId"], file, name].append(place)
    return found


def problems(found, old):
    """What to tell: breaches that aren't listed, or are more than were, and lines that should go."""
    out = []
    for key, places in sorted(found.items()):
        if len(places) > old.get(key, 0):
            out += places
    for key, n in sorted(old.items()):
        if len(found.get(key, [])) < n:
            out.append(f"{' '.join(key)}: keeps the rule now; run `python3 scripts/lint.py --update`")
    return out


def listed(text):
    """The list's lines, as how many times each function may break each rule."""
    return collections.Counter(tuple(line.split()) for line in text.splitlines() if line and not line.startswith("#"))


def main():
    ast_grep = tool()
    tests = subprocess.run([ast_grep, "test", "--skip-snapshot-tests"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    if tests.returncode:
        print(tests.stdout + tests.stderr)
        return 1
    scan = subprocess.run([ast_grep, "scan", "--json=stream"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    # 1 says that it found some; anything else, that it couldn't look.
    if scan.returncode not in (0, 1) or (scan.returncode and not scan.stdout):
        print(scan.stderr)
        return 1
    found = breaches(scan.stdout.splitlines())
    text = LIST.read_text(encoding="utf-8")
    old = listed(text)
    if "--update" in sys.argv:
        kept = {key: min(n, len(found.get(key, []))) for key, n in old.items()}
        head = [line for line in text.splitlines() if line.startswith("#")]
        body = [" ".join(key) for key, n in sorted(kept.items()) for _ in range(n)]
        LIST.write_text("\n".join(head + body) + "\n", encoding="utf-8", newline="")
        return 0
    out = problems(found, old)
    for problem in out:
        print(problem)
    if out:
        print("lint/README.md has the rules, and what to write instead.")
    return 1 if out else 0


if __name__ == "__main__":
    sys.exit(main())
