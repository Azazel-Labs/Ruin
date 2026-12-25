#!/usr/bin/env python3
"""Checks llms.txt, the index a coding agent that uses Ruin starts from, so that nothing in it goes stale.

    python scripts/llms.py                # its links into the repository, its commands, features and code
    python scripts/llms.py --site FOLDER  # and that FOLDER, about to be published on Pages, has the pages it links to
    python scripts/llms.py --online       # and fetch every link

CI runs the first (test_llms.py) and Pages the second. scripts/publish.py puts a copy in the `ruin` crate, with its links
pointed at the release (`pinned`).
"""
import argparse, os, re, sys, urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RAW = "https://raw.githubusercontent.com/Azazel-Labs/Ruin/main/"
TREE = "https://github.com/Azazel-Labs/Ruin/tree/main/"
SITE = "https://azazel-labs.github.io/Ruin/"
DOCS = "https://docs.rs/ruin/latest/ruin/"
VERSIONS = re.compile(r"(?<=^### Versions\n\n).*?(?=\n\n)", re.M | re.S)


def read(*path):
    with open(os.path.join(ROOT, *(path or ["llms.txt"])), encoding="utf-8") as f:
        return f.read()


def links(text):
    return re.findall(r"\]\(([^)\s]+)\)", text)


def anchors(markdown):
    """The anchors GitHub gives a Markdown file's headings."""
    out = set()
    for heading in re.findall(r"^#+ (.+)$", re.sub(r"^```.*?^```", "", markdown, flags=re.M | re.S), re.M):
        out.add(re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-"))
    return out


def problems(text, site=None):
    """What's wrong with `text`, a line each. `site` is the folder Pages publishes, once there is one."""
    out = []
    pages = read(".github", "workflows", "pages.yml")
    for link in links(text):
        url, _, anchor = link.partition("#")
        if url.startswith((RAW, TREE)):
            path = url.removeprefix(RAW).removeprefix(TREE)
            file = os.path.join(ROOT, path)
            if not (os.path.isfile(file) if url.startswith(RAW) else os.path.isdir(file)):
                out.append(f"{link}: the repository has no {path}")
            elif anchor and anchor not in anchors(read(path)):
                out.append(f"{link}: {path} has no such heading")
        elif url.startswith(SITE):
            path = url.removeprefix(SITE)
            if site:
                file = os.path.join(site, path)
                if not os.path.isfile(os.path.join(file, "index.html") if os.path.isdir(file) else file):
                    out.append(f"{link}: the site has no {path or 'index.html'}")
            elif path and f"site/{path.rstrip('/')}" not in pages:
                out.append(f"{link}: pages.yml puts no {path} on the site")
        elif url != DOCS:
            out.append(f"{link}: nothing here checks that this link still works")

    usage = set(re.findall(r"^  ruin ([a-z]+)", read("crates", "ruin", "src", "bin", "ruin", "help.rs"), re.M))
    for command in re.findall(r"`ruin ([a-z]+)", text):
        if command not in usage:
            out.append(f"`ruin {command}`: the ruin command has no {command}")
    features = re.search(r"^\[features\]\n(.*?)^\[", read("crates", "ruin", "Cargo.toml"), re.M | re.S).group(1)
    for named in re.findall(r"--features ([\w,-]+)", text):
        for feature in named.split(","):
            if not re.search(rf"^{re.escape(feature)} = ", features, re.M):
                out.append(f"--features {named}: ruin has no feature {feature}")
    # Its Rust is the crate's own example, which `cargo test` compiles and runs.
    docs = "\n".join(line[4:] for line in read("crates", "ruin", "src", "lib.rs").splitlines() if line.startswith("//!"))
    for code in re.findall(r"^```rust\n(.*?)^```", text, re.M | re.S):
        if code not in docs:
            out.append("its Rust isn't in the examples of crates/ruin/src/lib.rs, which are tested:\n" + code)
    return out


def pinned(text, version):
    """`text` with its links pointed at the code and API of `version`, for the copy that version's crate carries."""
    text = text.replace(RAW, RAW.replace("/main/", f"/v{version}/")).replace(TREE, TREE.replace("/main/", f"/v{version}/"))
    text = text.replace(DOCS, DOCS.replace("/latest/", f"/{version}/"))
    text, n = VERSIONS.subn(
        f"This copy came with version {version}, and its links are to that version's code and documentation. "
        f"[The newest]({SITE}llms.txt) may tell of more, as may the pages on {SITE.split('/')[2]}: Ruin's API still "
        "changes between versions.", text)
    if n != 1 or "/main/" in text:
        sys.exit("llms.txt has no Versions section, or links to main in a way scripts/llms.py doesn't know")
    return text


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--site", metavar="FOLDER", help="the folder Pages is about to publish")
    ap.add_argument("--online", action="store_true", help="fetch every link too")
    args = ap.parse_args()
    text = read()
    out = problems(text, args.site)
    if args.online:
        for url in dict.fromkeys(link.partition("#")[0] for link in links(text)):
            try:
                req = urllib.request.Request(url, headers={"User-Agent": "ruin-llms-check"})
                urllib.request.urlopen(req, timeout=30).close()
            except OSError as e:
                out.append(f"{url}: {e}")
    if out:
        sys.exit("llms.txt has problems:\n" + "\n".join(out))
    print(f"llms.txt is fine: {len(links(text))} links")


if __name__ == "__main__":
    main()
