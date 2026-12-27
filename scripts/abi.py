#!/usr/bin/env python3
"""Checks that the C API's version changed when the C API did, against the last release's header.

    python scripts/abi.py             # against the newest release's tag
    python scripts/abi.py v0.215.0    # against this one's

A program built against one ruin.h and loading another library compares RUIN_ABI_VERSION with ruin_abi_version(), so that number
must go up whenever something it was built with is gone or is another: a function's parameters, a struct's fields, a
constant's value, a type. What's only added needs no new version. Two changes that each raised it to the same number, on
branches that then came together, are fine, as they come out in one release. What the shader expects of its buffers is
in the records' structs and strides, which this sees; that it reads one of them differently, this can't.
"""
import os, re, subprocess, sys

import changes

HEADER = "crates/ruin-capi/include/ruin.h"
# These change with every release or say nothing of the ABI.
NOT_ABI = {"RUIN_ABI_VERSION", "RUIN_VERSION", "RUIN_H", "RUIN_STATIC_ASSERT"}


def statements(text):
    """`text`'s declarations, each to its semicolon. Functions the header defines itself are left out: they're compiled
    into the program, so they can't go out of step."""
    start = depth = 0
    for i, c in enumerate(text):
        if c == "{":
            depth += 1
        elif c == "}" and depth:
            depth -= 1
            if not depth and re.match(r"\s*(static\s+)?inline\b|\s*static\b", text[start:i]):
                start = i + 1
        elif c == ";" and not depth:
            yield text[start:i + 1]
            start = i + 1


def declarations(header):
    """What a program is built with, as {name: its text on one line}."""
    text = re.sub(r"/\*.*?\*/|//[^\n]*", "", header, flags=re.S).replace("\\\n", " ")
    out = {}
    for line in re.findall(r"^[ \t]*#define[ \t]+(.+)$", text, re.M):
        name = re.match(r"\w+", line)[0]
        if name not in NOT_ABI:
            out[name] = " ".join(line.split())
    text = re.sub(r"^[ \t]*#.*$", "", text, flags=re.M)
    for part in statements(text.replace('extern "C" {', "")):
        said = " ".join(part.split())
        if said.startswith("RUIN_STATIC_ASSERT"):
            continue
        name = (re.search(r"\(\s*\*\s*(\w+)\s*\)\s*\(", said) if said.startswith("typedef") else re.search(r"(\w+)\s*\(", said)) \
            or re.search(r"(\w+)\s*(?:\[[^]]*\])?;$", said)
        if name:
            # A parameter's name isn't part of the ABI, but a header that renames one is rare: it asks for a look.
            out[name[1]] = said
    return out


def version(header):
    return int(re.search(r"^#define RUIN_ABI_VERSION (\d+)", header, re.M)[1])


def broken(old, new):
    """What a program built with the header `old` has wrong with `new`: [(name, what)]."""
    before, after = declarations(old), declarations(new)
    return [(name, "is gone" if name not in after else "is another")
            for name, said in before.items() if after.get(name) != said]


def main():
    repo = changes.Repo()
    here = repo.tags("--points-at", "HEAD")
    tag = sys.argv[1] if len(sys.argv) > 1 else [t for t in repo.tags() if t not in here][-1]
    old, new = changes.git("show", f"{tag}:{HEADER}"), repo.read(HEADER)
    found = broken(old, new)
    print(f"RUIN_ABI_VERSION is {version(new)}, and was {version(old)} in {tag}, since which {len(found)} things a program was built with changed")
    for name, what in found:
        print(f"  {name} {what}")
    if found and version(new) <= version(old):
        names = ", ".join(f"{name} {what}" for name, what in found[:12])
        say = f"Raise RUIN_ABI_VERSION to {version(old) + 1} (crates/ruin-capi/src), and regenerate the header: since {tag}, {names}"
        print(f"::error title=The C API changed::{say}" if os.environ.get("GITHUB_ACTIONS") else say)
        sys.exit(1)


if __name__ == "__main__":
    main()
