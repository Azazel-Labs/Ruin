#!/usr/bin/env python3
"""Publish Ruin to crates.io: the crates it's made of, then ruin, at the version in Cargo.toml.

    python scripts/publish.py --dry-run   # pack them and build them as crates.io will, publishing nothing
    python scripts/publish.py             # publish (needs `cargo login` or CARGO_REGISTRY_TOKEN)
    python scripts/publish.py --unpack F  # leave each crate, as crates.io will hand it out, in F/<crate>

The Release workflow runs it for each release. A crate already on crates.io at this version is left as it is, so a
retry publishes only what's missing.

A published crate carries only the files in its own folder, and some compile files from outside theirs: ruin-macros
compiles ruin-paint's reader of a scene's styles so its macros read one as ruin will, ruin-precompiled's build script
compiles ruin's shaders, and the `ruin` command builds in the playground's pages from examples/. So each crate is
packed as cargo packs it, unpacked into a folder outside the checkout, given copies of those files with its paths pointed at them, and published from there. The folder is deleted
after; the repository never holds the copies. Each crate needs a readme for its page on crates.io, and the relative links
in ruin's, the repository's README, are pointed at the repository at the release's tag. ruin also carries llms.txt, the
index for coding agents that use it, its links pointed at the same tag.
"""
import argparse, os, re, shutil, subprocess, sys, tarfile, tempfile, urllib.error

import llms
from fetch import fetch

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LIT = r'"((?:[^"\\]|\\.)*)"'
DOC_TEST = re.compile(r"#\[cfg\((?:all\()?doctest\b[^\]]*\]\s*#\[doc\s*=\s*$")
OUTSIDE = re.compile(r'(include_(?:str|bytes)!\(\s*|#\[path\s*=\s*)' + LIT)


def run(*args, cwd=ROOT):
    print("+", " ".join(args), flush=True)
    subprocess.run(args, cwd=cwd, check=True)


# In the order they're published: each needs the ones before it.
CRATES = ["ruin-css", "ruin-layout", "ruin-paint", "ruin-macros", "ruin-precompiled", "ruin"]
# The most each may pack to, with room to grow: crates.io takes 10 MB, and every download of Ruin pays for what's here.
# ruin was 7.7 MB with the visual novel's pictures and the tests in it, 2.5 MB without them.
LIMIT = {"ruin-css": 1e6, "ruin-layout": 2e6, "ruin-paint": 1e6, "ruin-macros": 0.25e6, "ruin-precompiled": 0.25e6,
         "ruin": 3.5e6}


def version():
    toml = open(os.path.join(ROOT, "Cargo.toml"), encoding="utf-8").read()
    return re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', toml, re.M | re.S).group(1)


def published(pkg, ver):
    """Whether crates.io has `pkg` at `ver`."""
    url = f"https://crates.io/api/v1/crates/{pkg}/{ver}"
    try:
        fetch(url, "ruin-publish (https://github.com/Azazel-Labs/Ruin)")
        return True
    except urllib.error.HTTPError as e:
        if e.code == 404:
            return False
        raise


def pack(pkgs, allow_dirty):
    """Packs `pkgs` as cargo would publish them: together, so each finds the ones it needs beside it before crates.io
    has them."""
    args = ["cargo", "package", "-q", "--no-verify"] + [a for p in pkgs for a in ("-p", p)]
    if allow_dirty:
        args.append("--allow-dirty")
    run(*args)


def unpack(pkg, ver, stage):
    """Unpacks the packed `pkg` into `stage`/`pkg`."""
    crate = os.path.join(ROOT, "target", "package", f"{pkg}-{ver}.crate")
    with tarfile.open(crate) as tar:
        tar.extractall(stage, filter="data")
    out = os.path.join(stage, pkg)
    os.replace(os.path.join(stage, f"{pkg}-{ver}"), out)
    # Cargo writes these again when the folder is packed.
    for name in ("Cargo.toml.orig", ".cargo_vcs_info.json"):
        if os.path.exists(os.path.join(out, name)):
            os.remove(os.path.join(out, name))
    return out


def bring_in(out, home):
    """Copies what `out`'s sources reach outside `home` (the crate's folder in the checkout) into `out`/outside, laid
    out as in the checkout, and points the paths at the copies. A path ending in mod.rs brings the module's whole
    folder; a single file brings what it reaches in turn. Tests aren't built from crates.io, so test code's paths are
    left."""

    def mirror(target):
        copy = os.path.join(out, "outside", os.path.relpath(target, ROOT))
        if os.path.exists(copy):
            return copy
        os.makedirs(os.path.dirname(copy), exist_ok=True)
        if os.path.basename(target) == "mod.rs":
            shutil.copytree(os.path.dirname(target), os.path.dirname(copy), dirs_exist_ok=True)
            return copy
        shutil.copyfile(target, copy)
        # A font goes with its license, as the SIL Open Font License asks.
        if target.endswith((".ttf", ".otf", ".woff2")):
            for name in os.listdir(os.path.dirname(target)):
                if re.search(r"OFL|LICENSE", name) and name.endswith(".txt"):
                    shutil.copyfile(os.path.join(os.path.dirname(target), name), os.path.join(os.path.dirname(copy), name))
        if target.endswith(".rs"):
            src = open(target, encoding="utf-8").read()
            for m in OUTSIDE.finditer(src):
                reached = os.path.normpath(os.path.join(os.path.dirname(target), m.group(2)))
                if os.path.exists(reached) and not test_only(target, src, m.start()):
                    mirror(reached)
        return copy

    for dirpath, _, files in os.walk(os.path.join(out, "src")):
        for name in files:
            if not name.endswith(".rs"):
                continue
            path = os.path.join(dirpath, name)
            original = os.path.join(home, os.path.relpath(path, out))
            src = open(path, encoding="utf-8").read()

            def one(m):
                target = os.path.normpath(os.path.join(os.path.dirname(original), m.group(2)))
                if os.path.commonpath([target, home]) == home or not os.path.exists(target):
                    return m.group(0)
                if test_only(original, src, m.start()):
                    return m.group(0)
                return m.group(1) + '"' + os.path.relpath(mirror(target), dirpath).replace("\\", "/") + '"'

            new = OUTSIDE.sub(one, src)
            if new != src:
                open(path, "w", encoding="utf-8", newline="").write(new)


def unpin(out, pkg):
    """Drops `pkg`'s checksum from `out`'s Cargo.lock. Packing the crates together pins the one packed beside, but
    it's published from its own staged folder with copies brought in, so crates.io's checksum differs; cargo takes
    crates.io's when the lock has none."""
    path = os.path.join(out, "Cargo.lock")
    lock = open(path, encoding="utf-8").read()
    new = re.sub(r'(\[\[package\]\]\nname = "' + re.escape(pkg) + r'"\n(?:(?!\n\n).)*?)\nchecksum = "[0-9a-f]+"', r"\1",
                 lock, flags=re.S)
    open(path, "w", encoding="utf-8", newline="").write(new)


# A link or picture in a readme: Markdown's `](...)`, or HTML's src, href or srcset.
PICTURE_TYPES = (".png", ".webp", ".svg", ".jpg", ".jpeg", ".gif")
LINK = re.compile(r'(\]\(|\b(?:src|href|srcset)=")([^)"\s]+)')


def readme(out, pkg, ver):
    """Checks that `pkg`, unpacked in `out`, has a readme for crates.io's page, and makes its links whole. Its relative
    links and pictures name files in the checkout, which crates.io would look for in the crate's own folder: they go to
    the repository at this release's tag, pictures as raw files."""
    toml = open(os.path.join(out, "Cargo.toml"), encoding="utf-8").read()
    named = re.search(r'^readme = "([^"]+)"', toml, re.M)
    if not named or not os.path.exists(os.path.join(out, named.group(1))):
        sys.exit(f"{pkg} has no readme: give it one in its Cargo.toml, for its page on crates.io")
    repo = re.search(r'^repository = "https://github.com/([^"]+)"', toml, re.M).group(1)
    # Where the readme is in the checkout, which its links are relative to.
    original = re.search(r'^readme = "([^"]+)"', open(os.path.join(ROOT, "crates", pkg, "Cargo.toml"),
                                                       encoding="utf-8").read(), re.M).group(1)
    home = os.path.dirname(os.path.normpath(os.path.join(ROOT, "crates", pkg, original)))
    path = os.path.join(out, named.group(1))
    text = open(path, encoding="utf-8").read()

    def whole(m):
        link = m.group(2)
        if re.match(r"[a-z][a-z0-9+.-]*:|#|/", link, re.I):
            return m.group(0)
        file, _, anchor = link.partition("#")
        there = os.path.relpath(os.path.normpath(os.path.join(home, file)), ROOT).replace("\\", "/")
        if there.startswith(".."):
            sys.exit(f"{pkg}'s readme links to {link}, outside the repository")
        picture = m.group(1) in ('src="', 'srcset="') or file.lower().endswith(PICTURE_TYPES)
        url = (f"https://raw.githubusercontent.com/{repo}/v{ver}/{there}" if picture
               else f"https://github.com/{repo}/blob/v{ver}/{there}")
        return m.group(1) + url + ("#" + anchor if anchor else "")

    new = LINK.sub(whole, text)
    if new != text:
        open(path, "w", encoding="utf-8", newline="").write(new)


def leave_out_pictures(out):
    """Empties `PICTURES`, the visual novel's 4 MB of pictures, in the `ruin` command's built-in files in `out`, so the
    crate doesn't carry them: the command installed from crates.io says where to find them."""
    path = os.path.join(out, "src", "bin", "ruin", "sample_files.rs")
    src = open(path, encoding="utf-8").read()
    new, n = re.subn(r"(pub const PICTURES: &\[\(&str, &\[u8\]\)\] = &\[)\n.*?^\];", r"\1];", src, flags=re.S | re.M)
    if n != 1:
        sys.exit("ruin's sample_files.rs has no PICTURES list to leave out")
    open(path, "w", encoding="utf-8", newline="").write(new)


def test_only(path, src, at):
    """Whether position `at` of the file at `path` is test code: a test module's own file, after `#[cfg(test)]`, or a guide
    whose programs are tested as documentation."""
    parts = os.path.normpath(path).split(os.sep)
    return "tests" in parts or parts[-1] == "tests.rs" or "#[cfg(test)]" in src[:at] or bool(DOC_TEST.search(src[:at]))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dry-run", action="store_true", help="pack and build the crates, and publish nothing")
    ap.add_argument("--unpack", metavar="FOLDER", help="write the crates as they'd be published into this empty folder, and stop")
    ap.add_argument("--allow-dirty", action="store_true", help="pack uncommitted changes too")
    args = ap.parse_args()
    ver = version()
    stage = tempfile.mkdtemp(prefix="ruin-publish-")
    keep = args.unpack and os.path.abspath(args.unpack)
    # One target folder for all, kept in the checkout's (ignored) target/ so a second run builds less.
    target = os.path.join(ROOT, "target", "publish")
    try:
        pack(CRATES, args.allow_dirty)
        folders = {}
        for pkg in CRATES:
            folders[pkg] = unpack(pkg, ver, stage)
            if pkg == "ruin":
                leave_out_pictures(folders[pkg])
                with open(os.path.join(folders[pkg], "llms.txt"), "w", encoding="utf-8", newline="") as f:
                    f.write(llms.pinned(llms.read(), ver))
            bring_in(folders[pkg], os.path.join(ROOT, "crates", pkg))
            readme(folders[pkg], pkg, ver)
        if keep:
            shutil.copytree(stage, keep, dirs_exist_ok=True)
            return
        publish = ["cargo", "publish", "--target-dir", target]
        if args.dry_run:
            # Each needs the ones before it, which crates.io doesn't have yet: build against the packed ones.
            patch = []
            for pkg in CRATES[:-1]:
                run(*publish, "--dry-run", *patch, cwd=folders[pkg])
                # Its dry run keeps no .crate to measure.
                run("cargo", "package", "-q", "--no-verify", "--target-dir", target, *patch, cwd=folders[pkg])
                patch += ["--config", f"patch.crates-io.{pkg}.path={folders[pkg]!r}".replace("'", '"')]
            # Its verify builds the library alone, so the command (`cli`, which brings in examples/) is built too.
            ruin = folders["ruin"]
            run("cargo", "check", "-q", "--target-dir", target, "--all-features", *patch, cwd=ruin)
            run("cargo", "package", "--no-verify", "--target-dir", target, *patch, cwd=ruin)
            large = []
            for pkg in CRATES:
                size = os.path.getsize(os.path.join(target, "package", f"{pkg}-{ver}.crate"))
                print(f"{pkg} {ver} packs to {size / 1e6:.2f} MB (at most {LIMIT[pkg] / 1e6:.1f} MB)")
                if size > LIMIT[pkg]:
                    large.append(pkg)
            if large:
                sys.exit(f"{', '.join(large)} packs larger than its limit: see what it carries with `tar tvzf` on "
                         f"target/publish/package/<crate>-{ver}.crate, and leave out what crates.io's build doesn't need")
        else:
            for i, pkg in enumerate(CRATES):
                if published(pkg, ver):
                    print(f"{pkg} {ver} is on crates.io already")
                else:
                    for needed in CRATES[:i]:
                        unpin(folders[pkg], needed)
                    run(*publish, cwd=folders[pkg])
    finally:
        shutil.rmtree(stage, ignore_errors=True)


if __name__ == "__main__":
    main()
