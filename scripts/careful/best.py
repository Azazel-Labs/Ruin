#!/usr/bin/env python3
"""The best any release has done, which the careful checks hold each release to (best.json, RELEASING.md). Measured
against the last release alone, a little lost each time would add up to a lot, with nobody ever told.

    python3 scripts/careful/best.py check             # that each mark raised since the last release has its reason and OK
    python3 scripts/careful/best.py learn VERSION FOUND...  # take what a release that's out did better (gauntlet.py does this)
    python3 scripts/careful/best.py releases          # the releases whose speed is a mark

A mark is a number where counting gives the same one on every machine: bytes, crates, allocations. GitHub's machines
differ, so for speed it's the release that did best on that scene: both are built and timed by turns on one machine.

What's better moves its mark by itself. What's worse by more than a check allows stops the release, and only a line
in `raised` lets it through, which needs the maintainer's OK: nobody else's, and no note's. The release's changelog
section lists each (scripts/changes.py).
"""
import json, os, re, sys

import common

PATH = "scripts/careful/best.json"
# What each line of `raised` says. `what` is "GROUP: NAME", or "speed: SCENE (LIBRARY)", whose from and to are releases.
FIELDS = {"what", "from", "to", "why", "ok"}
# Who said yes, on which day, in which words, and where they can be read.
OK = {"by", "on", "said", "link"}


def load(text=None):
    if text is None:
        with open(os.path.join(common.ROOT, PATH), encoding="utf-8") as f:
            text = f.read()
    return json.loads(text)


def save(best, root=common.ROOT):
    with open(os.path.join(root, PATH), "w", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(best, indent=1, ensure_ascii=False) + "\n")


def before():
    """The marks as the last release had them, or None from before there were any."""
    repo = common.changes.Repo(common.ROOT)
    try:
        return load(common.changes.git("show", f"{repo.tags()[-1]}:{PATH}", root=common.ROOT))
    except common.changes.subprocess.CalledProcessError:
        return None


def marks(best):
    """{"GROUP: NAME": its mark}."""
    out = {f"{group}: {name}": mark for group, names in best["counted"].items() for name, mark in names.items()}
    return out | {f"speed: {scene}": mark["release"] for scene, mark in best["speed"].items()}


def raised(best, old):
    """The lines of `raised` that the last release didn't have."""
    return [r for r in best["raised"] if r not in (old or {"raised": []})["raised"]]


def problems(best, old):
    """What's wrong with the marks, given the last release's."""
    out = []
    for r in best["raised"]:
        if set(r) != FIELDS or not str(r.get("why", "")).strip():
            out.append(f"{r.get('what', r)}: a mark that's raised says {', '.join(sorted(FIELDS))}")
        elif set(r["ok"] or {}) != OK or not all(str(v).strip() for v in r["ok"].values()):
            out.append(f"{r['what']}: raising a mark needs the maintainer's OK: who, on which day, in which words and where")
    if old is None:
        return out
    new = marks(best)
    lines = {(r["what"], r["to"]) for r in raised(best, old) if "to" in r and "what" in r}
    for what, was in marks(old).items():
        now = new.get(what)
        if now == was:
            continue
        if now is None:
            if (what, None) not in lines:
                out.append(f"{what} has no mark any more: a line in `raised` says that it's gone, from {was} to null")
        elif what.startswith("speed: "):
            faster = best["speed"][what.removeprefix("speed: ")].get("times")
            if (what, now) not in lines and not (faster and faster < 1):
                out.append(f"{what} is held to {now} in place of {was}, and nothing says that {now} was faster, or that it may be slower")
        elif now > was and (what, now) not in lines:
            out.append(f"{what} went up from {was:,} to {now:,} with no line in `raised`")
    return out


def learn(best, found, version):
    """Moves the marks to what `version` did better, and gives one to what had none. Returns what moved."""
    moved = []
    best["until"] = version
    for group, names in found.get("counted", {}).items():
        have = best["counted"].setdefault(group, {})
        for name, n in names.items():
            # What starting up takes varies from run to run (costs.py): only a clear gain counts.
            most = have.get(name, float("inf")) * (0.9 if name.startswith("starting up") else 1)
            if n < most:
                have[name] = n
                moved.append(f"{group}: {name}")
    for scene, times in found.get("speed", {}).items():
        if scene not in best["speed"] or times is not None:
            best["speed"][scene] = {"release": version, **({"times": times} if times else {})}
            moved.append(f"speed: {scene}")
    return moved


def main():
    args = sys.argv[1:]
    best = load()
    if args == ["check"]:
        wrong = problems(best, before())
        # A note could let these through before there were marks.
        for word in sorted(common.changes.allowed(common.waiting()) - {"pages"}):
            wrong.append(f"A note can't allow `{word}`: that needs its mark raised in {PATH}, with the maintainer's OK")
        for w in wrong:
            print(f"::error::{w}" if os.environ.get("GITHUB_ACTIONS") else w)
        if wrong:
            sys.exit(1)
        print(f"{len(marks(best))} marks, and {len(best['raised'])} raised with an OK")
    elif args == ["releases"]:
        print("\n".join(sorted({m["release"] for m in best["speed"].values()}, key=common.changes.key)))
    elif args[:1] == ["learn"] and len(args) > 2 and re.fullmatch(r"\d+\.\d+\.\d+", args[1]):
        for path in args[2:]:
            with open(path, encoding="utf-8") as f:
                print("\n".join(learn(best, json.load(f), args[1])))
        save(best)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
