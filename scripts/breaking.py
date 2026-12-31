#!/usr/bin/env python3
"""Check that a note says what breaks for Rust code that uses Ruin (changes/README.md, RELEASING.md).

    cargo install cargo-semver-checks --locked   # once
    python scripts/breaking.py                   # against the newest version on crates.io below Cargo.toml's
    python scripts/breaking.py 0.215.0           # against this one

It compares each library crate's public API with that version's, using cargo-semver-checks, and its public fields' types
(fields.py), which that doesn't. Then it looks for every breaking change it finds in the "- Breaking: ..." lines of the
notes in changes/ and of the changelog's sections since: a line covers a change when it has the item's name, or its
type's, in backticks; for a field with another type, only the field's will do. Breaking something is fine while Ruin is
0.x. It fails when nothing mentions a change, or when Cargo.toml has a patch to release (0.216.1 after 0.216.0), which
people's builds take by themselves, and it breaks anything.

It can't see everything: a function that does something else under the same name, a changed type of a parameter or of
what a function returns, macros (ruin-macros), or the C API. A tool failure, such as a new Rust it doesn't know yet,
fails too.
"""
import glob, json, os, re, subprocess, sys, urllib.error

import changes
import fields
from fetch import fetch
from upgrading import ROOT, breaking, key

# What `ruin` re-exports from the crates under it is checked where it's defined.
CRATES = ["ruin-css", "ruin-layout", "ruin-paint", "ruin-precompiled", "ruin"]
# Where a finding is: ", previously in file /x/y.rs:12" or " in /x/y.rs:12".
PLACE = re.compile(r",?\s+(?:previously\s+)?(?:in|at)\s+(?:file\s+)?\S+\.rs:\d+.*$")
# With CARGO_TARGET_DIR set, cargo-semver-checks has rustdoc write both versions' JSON to one file (documented()).
ENV = {name: value for name, value in os.environ.items() if name != "CARGO_TARGET_DIR"}
KINDS = "struct|enum|union|trait|type|function|method|field|constant|static|mod|macro|feature"


def released(crate):
    """`crate`'s versions on crates.io, without yanked ones and pre-releases, oldest first."""
    try:
        page = fetch(f"https://crates.io/api/v1/crates/{crate}", "ruin-breaking (https://github.com/Azazel-Labs/Ruin)")
        versions = [v["num"] for v in json.loads(page)["versions"] if not v["yanked"]]
    except urllib.error.HTTPError as e:
        # A crate that the next release brings isn't there yet.
        if e.code != 404:
            raise
        return []
    return sorted((v for v in versions if "-" not in v), key=key)


def findings(output):
    """The breaking changes in cargo-semver-checks' `output`, as (what kind, the item it's in)."""
    out, title, listing = [], None, False
    for line in output.splitlines():
        head = re.match(r"--- (\w+) \w+: (.*) ---$", line)
        if head:
            title, listing = head.group(2) if head.group(1) == "failure" else None, False
        elif line.startswith("Failed in:"):
            listing = True
        elif listing and title and line.startswith("  ") and line.strip():
            out.append((title, PLACE.sub("", line.strip()).removesuffix(" in the package's Cargo.toml")))
        else:
            listing = False
    return out


def names(item):
    """The names in a finding that a changelog line would use: the item's own, and its type's."""
    out = set()
    # cargo-semver-checks writes a variant as `Shading:Boxes`, with one colon.
    for path in re.findall(r"[A-Za-z_]\w*(?:(?:::?|\.)[A-Za-z_]\w*)+", item):
        parts = re.split(r"::?|\.", path)
        out.add(parts[-1])
        if parts[-2][0].isupper():
            out.add(parts[-2])
    # Names on their own: a type's, or what follows its kind ("method scroll of trait Host").
    out.update(re.findall(r"(?<![\w:.])[A-Z]\w*(?![\w:.])", item))
    out.update(re.findall(rf"\b(?:{KINDS}) ([a-z_][\w-]*)(?![\w:.-])", item))
    return out


def mentioned(item, lines):
    """Whether one of the changelog's breaking `lines` has one of the names in `item`, in backticks."""
    code = {word for line in lines for span in re.findall(r"`([^`]+)`", line) for word in re.findall(r"[\w-]+|\w+", span.replace("::", " "))}
    return bool(names(item) & code)


def waiting():
    """The "- Breaking: ..." items of the notes that no release had yet."""
    repo = changes.Repo(ROOT)
    released = repo.released_notes()
    return [item for name, text in repo.notes().items() if (name, text) not in released and changes.NAME.fullmatch(name)
            for item in changes.render(changes.NAME.fullmatch(name)[2], text)[1] if item.startswith("- Breaking:")]


def documented(crate, version, since):
    """What cargo-semver-checks just had rustdoc write about `crate`: as `since` has it, and as it is here."""
    asked = ["cargo", "metadata", "--no-deps", "--format-version", "1"]
    target = json.loads(subprocess.run(asked, cwd=ROOT, env=ENV, stdout=subprocess.PIPE, check=True).stdout)["target_directory"]
    name = crate.replace("-", "_")
    out = []
    for where in [f"cache/{name}-{since.replace('.', '_')}-*.json",
                  f"local-{name}-{version.replace('.', '_')}-*/target/**/doc/{name}.json"]:
        files = [f for f in glob.glob(os.path.join(glob.escape(target), "semver-checks", where), recursive=True)
                 if not f.endswith(".metadata.json")]
        if not files:
            sys.exit(f"cargo-semver-checks left no {where} in {target}/semver-checks, which the fields' types are read from. "
                     "A newer version may keep it elsewhere: see documented() in scripts/breaking.py.")
        with open(max(files, key=os.path.getmtime), encoding="utf-8") as f:
            out.append(json.load(f))
    return out


def retyped(old, new):
    """The fields with another type, as findings() has them. Only a field that has no name goes by its type's."""
    out = []
    for path, was, now in fields.retyped(old, new):
        *_, module, of, name = ["", *path.split("::")]
        item = f"field {name} of {module}::{of}" if name.isdigit() else f"field {name}"
        out.append((f"public field of {of} is {now} instead of {was}", item))
    return out


def compare(crate, version, since):
    """What breaks in `crate`, which is `version` here, since version `since`."""
    # A minor release of a 0.x crate may break, so the tool would check nothing: ask as if this one may not.
    # By its manifest, not its name, which bench/shims has too.
    args = ["cargo", "semver-checks", "--manifest-path", f"crates/{crate}/Cargo.toml", "--baseline-version", since,
            "--release-type", "minor", "--color", "never"]
    print("+", " ".join(args), flush=True)
    run = subprocess.run(args, cwd=ROOT, env=ENV, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8")
    print(run.stdout, flush=True)
    found = findings(run.stdout)
    # 100 says that something breaks; anything else but 0, that it couldn't check.
    if run.returncode not in (0, 100) or (run.returncode == 100) != bool(found):
        sys.exit(f"cargo-semver-checks couldn't check {crate} (exit code {run.returncode}); it says why above. "
                 "After a new Rust release it may need a newer version of itself.")
    return found + retyped(*documented(crate, version, since))


def is_patch(version, since, released, noted, branch):
    """Whether what's checked goes out as a patch of `since`. While main waits for its patch release to go through, its
    Cargo.toml has the patch's version, but a breaking note (`noted`) that landed since makes the next one a minor
    release. A stable branch's are always patches."""
    return version not in released and key(version)[:2] == key(since)[:2] and (branch.startswith("stable/") or not noted)


def main():
    toml = open(os.path.join(ROOT, "Cargo.toml"), encoding="utf-8").read()
    version = re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', toml, re.M | re.S).group(1)
    on_crates_io = released("ruin")
    # Between releases, that's the version Cargo.toml still has.
    since = sys.argv[1] if len(sys.argv) > 1 else [v for v in on_crates_io if key(v) <= key(version)][-1]
    noted = waiting()
    lines = [text for _, text in breaking(since)] + noted
    patch = is_patch(version, since, on_crates_io, noted, os.environ.get("GITHUB_REF_NAME", ""))

    found = {crate: compare(crate, version, since) for crate in CRATES if since in released(crate)}
    missing = [(crate, title, item) for crate, items in found.items() for title, item in items
               if patch or not mentioned(item, lines)]
    total = sum(map(len, found.values()))
    said = "" if patch else f", {total - len(missing)} of them in a note or the changelog"
    print(f"{total} breaking changes in {', '.join(found)} since {since}{said}.")
    if not missing:
        return
    if patch:
        say = f"{version} is a patch of {since}, which must not break anything. Make it a minor version, or take these out:"
    else:
        say = "No note mentions these. Name each in backticks in a changes/what-changed.breaking.md that says what to do instead:"
    if os.environ.get("GITHUB_ACTIONS"):
        items = "%0A".join(f"{crate}: {item} ({title})" for crate, title, item in missing[:40])
        print(f"::error title=Breaking changes::{say}%0A{items}")
    print(f"\n{say}\n")
    for crate, title, item in missing:
        print(f"  {crate}: {item}\n      {title}")
    sys.exit(1)


if __name__ == "__main__":
    main()
