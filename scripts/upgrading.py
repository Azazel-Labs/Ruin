#!/usr/bin/env python3
"""Draft the "### Upgrading from X.Y" part of a monthly crates.io release's CHANGELOG section (RELEASING.md).

    python scripts/upgrading.py            # since the newest version on crates.io
    python scripts/upgrading.py 0.190.0    # since this version

It gathers every "- Breaking: ..." line of the CHANGELOG sections after that version, newest first, with the version
each came in, as a list to edit into steps: what to rename, what to match on, what to call instead. It changes no
file. A breaking change that its section didn't mark is missed, so read the sections too.
"""
import json, os, re, sys, urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def on_crates_io():
    req = urllib.request.Request(
        "https://crates.io/api/v1/crates/ruin", headers={"User-Agent": "ruin-upgrading (https://github.com/Azazel-Labs/Ruin)"}
    )
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)["crate"]["max_stable_version"]


def key(v):
    return tuple(int(p) for p in re.match(r"(\d+)\.(\d+)\.(\d+)", v).groups())


def main():
    since = sys.argv[1] if len(sys.argv) > 1 else on_crates_io()
    text = open(os.path.join(ROOT, "CHANGELOG.md"), encoding="utf-8").read()
    sections = re.split(r"^## (\d+\.\d+\.\d+\S*)[^\n]*\n", text, flags=re.M)
    out = []
    for version, body in zip(sections[1::2], sections[2::2]):
        if key(version) <= key(since):
            continue
        # A bullet runs on over its indented lines.
        for item in re.findall(r"^- Breaking:(.*(?:\n  .*)*)", body, flags=re.M):
            out.append(f"- {' '.join(item.split())} ({version})")
    print(f"### Upgrading from {'.'.join(since.split('.')[:2])}\n")
    print("\n".join(out) if out else "Nothing breaks: change the version and build.")


if __name__ == "__main__":
    main()
