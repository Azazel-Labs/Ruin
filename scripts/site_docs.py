#!/usr/bin/env python3
"""Puts Ruin's docs for people on its site: docs/ (docs/README.md, all of them by subject) and docs/start/ (docs/start.md).

    python3 scripts/site_docs.py site           # as the newest release on crates.io has them
    python3 scripts/site_docs.py site --newest  # as they're here, to look at a change to them

`cargo add ruin` gives people the newest release, so the site has the docs of that one, from its tag, and not main's, which may
tell of what isn't out yet. A release from before these two were written has none: then this adds nothing, and the site's
menu (scripts/menu.py) leaves out its link to them.

The other docs stay on GitHub, and links to them go there, at the same release. What's here of Markdown is what those two
use. Anything else stops this, and test_site_docs.py turns both into pages in CI, so that's found before a release has it.
"""
import argparse
import html
import json
import re
import subprocess
import sys
from pathlib import Path

import fetch
import menu

ROOT = Path(__file__).resolve().parent.parent
INDEX = "https://index.crates.io/ru/in/ruin"
# Each document, its folder on the site, and what a search engine or a shared link says of it.
PAGES = {
    "docs/README.md": ("docs", "Everything there is to read about Ruin, by subject: your first window, HTML and CSS, tools in Rust, games and engines."),
    "docs/start.md": ("docs/start", "From an empty folder to a window with working UI in a few minutes, in HTML and CSS or in Rust."),
}
# What stands out in a program: comments and texts first, as a word in one isn't a keyword.
CODE = {
    "rust": r"(?P<c>//[^\n]*)|(?P<s>\"[^\"]*\")|(?P<k>\b(?:use|fn|let|mut|move|for|in|if|else|struct|impl|self|Some|None|Ok)\b|#\[[^\]]*\])",
    "html": r"(?P<s>\"[^\"]*\")|(?P<k></?[a-z0-9]+\b|>)|(?P<c>\{\{[^}]*\}\})",
    "sh": r"(?P<c>(?<=\s)\#[^\n]*)",
}


class Wrong(Exception):
    """Something in a document that this can't turn into a page."""


def slug(text, taken):
    """The name GitHub gives a heading, which links use."""
    name = first = re.sub(r"[^\w\- ]", "", text.strip().lower()).replace(" ", "-")
    again = 0
    while name in taken:
        again += 1
        name = f"{first}-{again}"
    taken.append(name)
    return name


def code(text, language):
    """A program, with its comments, texts and keywords marked."""
    if language not in CODE:
        raise Wrong(f"a block of code in {language or 'no language'}, which scripts/site_docs.py has no colors for")
    out, at = "", 0
    for m in re.finditer(CODE[language], text):
        out += f"{html.escape(text[at:m.start()], quote=False)}<i class={m.lastgroup}>{html.escape(m[0], quote=False)}</i>"
        at = m.end()
    return out + html.escape(text[at:], quote=False)


class Page:
    """A document as a page of the site."""

    def __init__(self, path, text, tag, exists):
        self.path, self.tag, self.exists = path, tag, exists
        self.up = "../" * (PAGES[path][0].count("/") + 1)
        self.pictures, self.headings, self.names, self.here = [], [], [], []
        self.body = self.blocks(text)
        if gone := [a for a in self.here if a not in self.names]:
            raise Wrong(f"{path}: no heading for its links to {', '.join(gone)}")

    def link(self, to):
        """Where a link in the document goes from its page."""
        if re.match(r"[a-z]+:", to):
            return to
        path, _, anchor = to.partition("#")
        if not path:
            self.here.append(anchor)
            return to
        path = self.file(path)
        if path in PAGES:
            return f"{self.up}{PAGES[path][0]}/{'#' + anchor if anchor else ''}"
        return f"{menu.GITHUB}/blob/{self.tag}/{path}{'#' + anchor if anchor else ''}"

    def file(self, path):
        parts = self.path.split("/")[:-1]
        for part in path.split("/"):
            parts = parts[:-1] if part == ".." else [*parts, part]
        if not self.exists("/".join(parts)):
            raise Wrong(f"{self.path}: {path} isn't there")
        return "/".join(parts)

    def words(self, text):
        """A line of text: `code`, **bold** and [links](to)."""
        out = ""
        for i, part in enumerate(re.split(r"(`[^`]+`)", re.sub(r"\s*\n\s*", " ", text.strip()))):
            # Code goes back in at the end, as what looks like a link in it isn't one.
            out += f"\0{i}\0" if i % 2 else html.escape(part, quote=False)
        out = re.sub(r"\[([^\]]+)\]\(([^)\s]+)\)", lambda m: f'<a href="{html.escape(self.link(html.unescape(m[2])))}">{m[1]}</a>', out)
        out = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", out)
        if left := re.search(r"!<a |[*\[\]]|&lt;[a-z/!]|(?<!\w)_\w", out):
            raise Wrong(f"{self.path}: {left[0]!r} in {text.strip()[:60]!r}, which scripts/site_docs.py doesn't know")
        parts = re.split(r"`([^`]+)`", re.sub(r"\s*\n\s*", " ", text.strip()))
        return re.sub(r"\0(\d+)\0", lambda m: f"<code>{html.escape(parts[int(m[1])], quote=False)}</code>", out)

    def picture(self, tag):
        attributes = dict(re.findall(r'(\w+)="([^"]*)"', tag))
        if set(attributes) != {"src", "width", "alt"}:
            raise Wrong(f"{self.path}: a picture needs src, width and alt, and nothing else: {tag}")
        path = self.file(attributes["src"])
        self.pictures.append(path)
        return f'<img src="{self.up}docs/{path.split("/")[-1]}" width="{attributes["width"]}" alt="{attributes["alt"]}">'

    def blocks(self, text):
        out, fence = [], r"(?ms)^```([^\n]*)\n(.*?)^```$"
        for i, part in enumerate(re.split(fence, text)):
            if i % 3 == 1:
                language = part.split(",")[0]
            elif i % 3 == 2:
                out.append(f'<div class="code"><pre tabindex="0"><code>{code(part, language)}</code></pre></div>')
            else:
                out += [self.block(b) for b in re.split(r"\n\s*\n", part.strip("\n")) if b.strip()]
        return "\n".join(out)

    def block(self, text):
        lines = text.split("\n")
        if m := re.fullmatch(r"(#{1,3}) (.+)", text):
            title = self.words(m[2])
            plain = html.unescape(re.sub(r"<[^>]+>", "", title))
            name, level = slug(plain, self.names), len(m[1])
            if level == 1:
                self.title = plain
                return f'<h1 id="{name}">{title}<i>.</i></h1>'
            if level == 2:
                self.headings.append((name, title))
            return f'<h{level} id="{name}"><a href="#{name}">{title}</a></h{level}>'
        if text.startswith("<img "):
            return self.picture(text)
        if text.startswith("- "):
            items = re.split(r"(?m)^- ", text)[1:]
            if any(re.search(r"\n(?!  \S)|\n\s*- ", item.rstrip("\n")) for item in items):
                raise Wrong(f"{self.path}: a list in a list, or a line that isn't indented, after {lines[0]!r}")
            return "<ul>\n" + "\n".join(f"<li>{self.words(item)}</li>" for item in items) + "\n</ul>"
        if text.startswith("|"):
            rows = [[self.words(cell) for cell in line.strip().strip("|").split("|")] for line in lines if not re.fullmatch(r"[|\-: ]+", line)]
            if len({len(row) for row in rows}) != 1:
                raise Wrong(f"{self.path}: the rows of a table differ in length: {lines[0]!r}")
            cells = "\n".join("<tr>" + "".join(f"<{'td' if i else 'th'}>{cell}</{'td' if i else 'th'}>" for cell in row) + "</tr>" for i, row in enumerate(rows))
            return f'<div class="table"><table>\n{cells}\n</table></div>'
        if re.match(r"[>#<+]|\d+[.)] |[*] |    ", text):
            raise Wrong(f"{self.path}: {lines[0]!r}, which scripts/site_docs.py doesn't know")
        return f"<p>{self.words(text)}</p>"

    def html(self):
        folder, about = PAGES[self.path]
        contents = "".join(f'<li><a href="#{name}">{title}</a></li>\n' for name, title in self.headings)
        values = {
            "TITLE": html.escape(self.title if "Ruin" in self.title else f"{self.title} with Ruin"), "ABOUT": html.escape(about), "FOLDER": folder, "UP": self.up, "CONTENTS": contents,
            "BODY": self.body, "VERSION": html.escape(self.tag.removeprefix("v")), "SOURCE": f"{menu.GITHUB}/blob/{self.tag}/{self.path}",
        }  # fmt: skip
        # In one pass, so that a document can say any of these words.
        return re.sub(r"\{\{(" + "|".join(values) + r")\}\}", lambda m: values[m[1]], PAGE)


PAGE = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{{TITLE}}</title>
<meta name="description" content="{{ABOUT}}">
<meta property="og:type" content="website">
<meta property="og:title" content="{{TITLE}}">
<meta property="og:description" content="{{ABOUT}}">
<meta property="og:url" content="https://azazel-labs.github.io/Ruin/{{FOLDER}}/">
<meta property="og:image" content="https://azazel-labs.github.io/Ruin/press/pictures/ruin-social.png">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="{{UP}}press/icon/favicon.ico">
<meta name="viewport" content="width=device-width, initial-scale=1">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@500;600;700;800;900&display=swap" rel="stylesheet">
<style>
/* The release notes' and press kit's cream, ink and tomato. */
:root { color-scheme: light; --ground: #f3ede2; --sheet: #fffaf2; --ink: #141414; --quiet: #5f584d; --tomato: #ff4f2b; --line: #d9cfbc;
  --mono: ui-monospace, "Cascadia Code", "SF Mono", Menlo, Consolas, monospace; }
* { box-sizing: border-box; }
html { scroll-padding-top: 20px; }
body { margin: 0; background: var(--ground); color: var(--ink); font: 500 17px/1.6 Inter, system-ui, sans-serif; }
.page { max-width: 1080px; margin: 0 auto; padding: 48px 20px 80px; display: grid; grid-template-columns: minmax(0, 1fr) 220px; gap: 0 60px; }
main { min-width: 0; }
h1, h2, h3, p, ul, pre { margin: 0; }
h1 { font-size: clamp(38px, 7vw, 64px); line-height: 1.05; font-weight: 900; letter-spacing: -0.04em; margin-bottom: 22px; }
h1 i { color: var(--tomato); font-style: normal; }
h2 { font-size: 30px; line-height: 1.2; font-weight: 800; letter-spacing: -0.02em; margin: 56px 0 14px; }
h3 { font-size: 21px; line-height: 1.3; font-weight: 800; letter-spacing: -0.01em; margin: 36px 0 10px; }
h2 a, h3 a { text-decoration: none; }
p, main ul { max-width: 68ch; margin-bottom: 16px; }
main ul { padding-left: 22px; }
li { margin-bottom: 7px; }
li::marker { color: var(--tomato); }
a { color: inherit; text-decoration-color: var(--tomato); text-decoration-thickness: 2px; text-underline-offset: 3px; }
a:hover { background: #ffc531; }
:focus-visible { outline: 3px solid #2348ff; outline-offset: 3px; }
code { font: 500 0.88em/1.5 var(--mono); background: #e6dcc9; border-radius: 5px; padding: 2px 5px; overflow-wrap: anywhere; }
.code { position: relative; margin: 20px 0; }
pre { background: #141414; color: #f3ede2; padding: 18px 20px; border-radius: 16px; overflow-x: auto; color-scheme: dark; scrollbar-color: #5f584d #141414; }
pre code { font-size: 14.5px; line-height: 1.6; background: none; padding: 0; overflow-wrap: normal; font-variant-ligatures: none; }
pre i { font-style: normal; }
pre .c { color: #a89f90; } pre .s { color: #ffc531; } pre .k { color: #ff8d73; }
.code button { position: absolute; top: 9px; right: 9px; font: 700 13px/1 Inter, system-ui, sans-serif; padding: 9px 12px; min-width: 66px;
  border: 0; border-radius: 9px; background: #333; color: #f3ede2; cursor: pointer; }
.code button:hover { background: #ffc531; color: var(--ink); }
main > img { display: block; max-width: 100%; height: auto; margin: 24px 0; border-radius: 12px; border: 1px solid var(--line); }
.table { overflow-x: auto; margin: 20px 0; background: var(--sheet); border: 1px solid var(--line); border-radius: 16px; }
table { border-collapse: collapse; width: 100%; font-size: 16px; line-height: 1.5; }
th, td { text-align: left; vertical-align: top; padding: 12px 18px; border-top: 1px solid var(--line); min-width: 130px; }
tr:first-child > * { border-top: 0; }
.about { margin: 64px 0 0; padding-top: 18px; border-top: 1px solid var(--line); font-size: 15px; color: var(--quiet); }
aside { font-size: 15px; line-height: 1.4; }
aside nav { position: sticky; top: 28px; }
aside b { display: block; margin-bottom: 10px; }
aside ul { list-style: none; padding: 0; }
aside a { text-decoration: none; color: var(--quiet); }
aside a:hover { color: var(--ink); }
@media (max-width: 940px) { .page { grid-template-columns: minmax(0, 1fr); padding-top: 32px; } aside { display: none; } }
@media (max-width: 600px) { body { font-size: 16px; } pre { padding: 16px; } pre code { font-size: 13px; }
  table { font-size: 14px; } th, td { min-width: 0; padding: 10px; } }
</style>
</head>
<body>
<div class="page">
<main>
{{BODY}}
<p class="about">This is about Ruin {{VERSION}}, the newest release. <a href="{{SOURCE}}">The same page on GitHub</a> takes corrections.</p>
</main>
<aside><nav aria-label="On this page"><b>On this page</b><ul>
{{CONTENTS}}</ul></nav></aside>
</div>
<script>
for (const block of document.querySelectorAll(".code")) {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = "Copy";
  button.onclick = async () => {
    let said = "Copied";
    try { await navigator.clipboard.writeText(block.querySelector("code").textContent); } catch { said = "Can't copy"; }
    button.textContent = said;
    setTimeout(() => (button.textContent = "Copy"), 1500);
  };
  block.append(button);
}
</script>
</body>
</html>
"""


def newest(lines):
    """The newest release in crates.io's list of Ruin's: a line of JSON each. One that was taken back doesn't count."""
    out = [r["vers"] for r in map(json.loads, lines.split("\n")) if not r["yanked"] and re.fullmatch(r"\d+\.\d+\.\d+", r["vers"])]
    return max(out, key=lambda v: [int(n) for n in v.split(".")])


def git(*args):
    return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True)


def build(site, tag, read):
    """Writes the pages of `tag`, whose files `read` gives as bytes, or None for one it doesn't have. Whether it has them."""
    texts = {path: read(path) for path in PAGES}
    if not all(texts.values()):
        return False
    pages = [Page(path, text.decode().replace("\r\n", "\n"), tag, lambda p: read(p) is not None) for path, text in texts.items()]
    for page in pages:
        folder = site / PAGES[page.path][0]
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "index.html").write_text(page.html(), encoding="utf-8", newline="\n")
        for picture in page.pictures:
            (site / "docs" / picture.split("/")[-1]).write_bytes(read(picture))
    return True


def here(path):
    file = ROOT / path
    return file.read_bytes() if file.is_file() else b"" if file.is_dir() else None


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("site", type=Path, help="the folder Pages is about to publish")
    parser.add_argument("--newest", action="store_true", help="the docs as they're here, rather than the newest release's")
    args = parser.parse_args()
    if args.newest:
        tag, read = "main", here
    else:
        tag = "v" + newest(fetch.fetch(INDEX, "ruin-site-docs").decode().strip())
        if git("rev-parse", "--verify", "--quiet", f"refs/tags/{tag}").returncode:
            sys.exit(f"crates.io has Ruin {tag[1:]}, and there's no {tag} here: git fetch --tags")

        def read(path):
            got = git("show", f"{tag}:{path}")
            return None if got.returncode else got.stdout

    try:
        there = build(args.site, tag, read)
    except Wrong as e:
        sys.exit(str(e))
    print(f"{args.site}: the docs of {tag}" if there else f"{tag} is from before the docs for the site, so it has none")


if __name__ == "__main__":
    main()
