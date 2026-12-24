#!/usr/bin/env python3
"""Draft an "### Upgrading from X.Y" part for a release's CHANGELOG section (RELEASING.md).

    python scripts/upgrading.py            # since the newest version on crates.io
    python scripts/upgrading.py 0.190.0    # since this version

It gathers every "- Breaking: ..." line of the changelog's sections after that version (CHANGELOG.md, then the older
versions in docs/changelog-*.md), newest first, with the version each came in, as a list to edit into steps: what to
rename, what to match on, what to call instead. It changes no file. A breaking change that its section didn't mark is
missed, so read the sections too; scripts/breaking.py finds those the Rust compiler would.
"""
import glob, json, os, re, sys, urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def on_crates_io():
    req = urllib.request.Request(
        "https://crates.io/api/v1/crates/ruin", headers={"User-Agent": "ruin-upgrading (https://github.com/Azazel-Labs/Ruin)"}
    )
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)["crate"]["max_stable_version"]


def key(v):
    return tuple(int(p) for p in re.match(r"(\d+)\.(\d+)\.(\d+)", v).groups())


def changelog():
    """The changelog's sections, as (version, text): CHANGELOG.md's, then the older ones."""
    older = sorted(glob.glob(os.path.join(ROOT, "docs", "changelog-*.md")), reverse=True)
    out = []
    for path in [os.path.join(ROOT, "CHANGELOG.md"), *older]:
        text = open(path, encoding="utf-8").read()
        parts = re.split(r"^## (\d+\.\d+\.\d+\S*)[^\n]*\n", text, flags=re.M)
        out += zip(parts[1::2], parts[2::2])
    return out


def breaking(since):
    """The "- Breaking: ..." items of the versions after `since`, as (version, text)."""
    out = []
    for version, body in changelog():
        if key(version) <= key(since):
            continue
        # A bullet runs on over its indented lines.
        for item in re.findall(r"^- Breaking:(.*(?:\n  .*)*)", body, flags=re.M):
            out.append((version, " ".join(item.split())))
    return out


def main():
    since = sys.argv[1] if len(sys.argv) > 1 else on_crates_io()
    out = [f"- {item} ({version})" for version, item in breaking(since)]
    print(f"### Upgrading from {'.'.join(since.split('.')[:2])}\n")
    print("\n".join(out) if out else "Nothing breaks: change the version and build.")


if __name__ == "__main__":
    main()
