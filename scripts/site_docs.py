#!/usr/bin/env python3
"""Puts Ruin's docs on its site: docs/ (docs/README.md, all of them by subject), and a page for each doc that it links to.

    python3 scripts/site_docs.py site           # latest stable, main and the tagged releases
    python3 scripts/site_docs.py site --newest  # as they're here, to look at a change to them

`cargo add ruin` gives people the newest release, so docs/ follows its tag. docs/main/ previews the checkout. A link to
docs/0.222.0/ stays on that version when the next one ships. Releases before docs/README.md have their docs on GitHub.

docs/README.md says which docs there are, under which titles, and in what order, so a doc gets its page, its place in the list at
the side and its place in the search by getting a line there. docs/guide.md is at docs/guide/, and so on. The long ones in CHAPTERS are
a page for each chapter, and a link to a heading goes to the chapter that has it. Links to any other file go to GitHub, at the
same release.

Markdown that scripts/site_markdown.py doesn't know stops this, and so does a link to a file or a heading that isn't there:
test_site_docs.py makes all the pages in CI, so that's found before a release has it. A release's own bad links are only told of.
"""
import argparse
import functools
import hashlib
import html
import json
import re
import subprocess
import sys
import time
from pathlib import Path

import fetch
import menu
from site_markdown import Markdown, Wrong, plain, subjects, whole

ROOT = Path(__file__).resolve().parent.parent
INDEX = "https://index.crates.io/ru/in/ruin"
FRONT = "docs/README.md"
ABOUT = "Everything there is to read about Ruin, by subject: your first window, HTML and CSS, tools in Rust, games and engines."
# The docs that are a page for each chapter (##), and those of their chapters that have a page for each section (###) too.
CHAPTERS = {"docs/guide.md": ("from-rust",), "docs/design.md": ("the-subset", "status")}
# Left out of the search, where every word in them would hide what someone looks for.
UNSEARCHED = ("CHANGELOG.md", "docs/changelog-0.1-0.199.md")
# What's over each subject on docs/, by its heading's id: a picture of the front page's (refs/media/home), or some words.
# A subject that's new has neither until it gets one here.
OVER = {
    "pages-of-html-and-css": "heroes.webp", "tools-and-editors-in-rust": "editor.webp", "games": "library.webp", "in-an-engine": "unity.webp",
    "other-languages": "C  C++  C#  Lua  Swift  Python", "finding-whats-wrong-or-slow": "Ctrl + Shift + W", "how-ruin-is-made": "film.webp",
}  # fmt: skip


class Page:
    """One page: a doc, or a chapter of one."""

    def __init__(self, doc, folder, title, level, name="", parent=None):
        # `level` is how many levels up its headings go, as a chapter's title is the page's.
        self.doc, self.folder, self.title, self.level, self.name, self.parent = doc, folder, title, level, name, parent
        self.parts, self.chapters = [], []
        self.up = "../" * (folder.count("/") + 1)

    def words(self):
        """Its first paragraph, without tags."""
        texts = (part[1] if part[0] == "html" else part[1][0][1] for part in self.parts if part[0] != "heading")
        first = next((m for text in texts if (m := re.match(r"<p>(.*?)</p>", text, re.S))), None)
        return plain(first[1]) if first else ""

    def about(self, most):
        """What it's about: its first sentences, as many as fit in `most` letters."""
        text = self.words()
        if len(text) <= most:
            return text.rstrip(":")
        ends = [m.start() + 1 for m in re.finditer(r"[.!?](?= [A-Z`])", text[:most])]
        return text[: ends[-1]] if ends else text[: text.rindex(" ", 0, most)].rstrip(",;:(") + "…"


class Docs:
    """All the docs of a release. `read` gives a file as bytes, `exists` says whether there's a file or folder of that name."""

    def __init__(self, tag, read, exists, root="docs"):
        self.tag, self.read, self.exists = tag, read, exists
        self.root = root
        self.pages, self.at, self.pictures, self.problems, self.docs = [], {}, set(), [], {}
        front = self.doc(FRONT)
        self.groups = self.subjects(front)
        for _, links in self.groups:
            for path, _ in links:
                if path in self.docs or not path.endswith(".md"):
                    continue
                self.doc(path)
        self.order = self.in_order()

    # Reading them.

    def file(self, path, to):
        """The file that a doc's link leads to, from the repository's top."""
        parts = path.split("/")[:-1]
        for part in to.split("/"):
            parts = parts[:-1] if part == ".." else [*parts, part] if part not in ("", ".") else parts
        name = "/".join(parts)
        if not self.exists(name):
            self.problems.append(f"{path}: {to} isn't there")
        return name

    def doc(self, path):
        """Reads a doc, and makes its pages."""

        def link(to):
            # Where each page is comes out once all are read, so this only says which file and heading it is.
            if to == "https://docs.rs/ruin":
                return self.api()
            if re.match(r"[a-z]+:", to):
                return to
            file, _, name = to.partition("#")
            return f"\1{self.file(path, file) if file else path}#{name}\1"

        def picture(src):
            file = self.file(path, src)
            self.pictures.add(file)
            return f"\2{file}\2"

        made = Markdown(path, self.read(path).decode().replace("\r\n", "\n"), link, picture)
        top, *parts = made.parts if path in UNSEARCHED else subjects(made.parts)
        if top[:2] != ("heading", 1):
            raise Wrong(f"{path}: it doesn't start with its title")
        folder = self.root if path == FRONT else f"{self.root}/{Path(path).stem.lower()}"
        page = self.page(path, folder, top[3], 0, top[2])
        self.docs[path] = page
        self.at[path, ""] = page, ""
        chapter = page
        for part in parts:
            if part[0] == "heading" and path in CHAPTERS:
                if part[1] == 2:
                    page = chapter = self.page(path, f"{folder}/{part[2]}", part[3], 1, part[2], self.docs[path])
                    continue
                if part[1] == 3 and chapter.name in CHAPTERS[path]:
                    page = self.page(path, f"{folder}/{part[2]}", part[3], 2, part[2], chapter)
                    continue
            if part[0] == "heading":
                self.at[path, part[2]] = page, part[2]
            page.parts.append(part)
            for name in re.findall(r'<a id="([\w-]+)"></a>', whole(part)):
                self.at[path, name] = page, name
        return self.docs[path]

    def page(self, path, folder, title, level, name, parent=None):
        page = Page(path, folder, title, level, name, parent)
        if any(p.folder == folder for p in self.pages):
            raise Wrong(f"{path}: there's a page at {folder}/ already")
        self.pages.append(page)
        self.at[path, name] = page, ""
        if parent:
            parent.chapters.append(page)
        return page

    def subjects(self, front):
        """The headings of the front page, each with the links under it as (file, heading's id), or (address, None)."""
        groups = []
        for part in front.parts:
            if part[0] == "heading":
                groups.append((part, []))
            elif groups:
                for to, text in re.findall(r'<a href="([^"]+)">(.*?)</a>', part[1]):
                    file, _, name = to.strip("\1").partition("#")
                    groups[-1][1].append((file, name) if to[0] == "\1" else (to, None))
        return groups

    def in_order(self):
        """Every page once, as someone reads on from one to the next."""
        order = [self.docs[FRONT]]

        def add(page):
            if page not in order:
                order.append(page)
                for chapter in page.chapters:
                    add(chapter)

        for _, links in self.groups:
            for file, name in links:
                if file in self.docs and not name:
                    add(self.docs[file])
        return order

    # Writing them.

    def api(self):
        if self.tag == "main" or self.root == "docs":
            return "https://docs.rs/ruin"
        return f"https://docs.rs/ruin/{self.tag[1:]}/ruin/"

    def link(self, page, file, name):
        """Where a link to a file and maybe a heading in it goes from a page."""
        if (file, name) in self.at:
            to, name = self.at[file, name]
        elif file in self.docs:
            self.problems.append(f"{page.doc}: {file} has no heading for the link to #{name}")
            to = self.docs[file]
        else:
            return f"{menu.GITHUB}/blob/{self.tag}/{file}{'#' + name if name else ''}"
        if to is page and name:
            return f"#{name}"
        return f"{page.up}{to.folder}/{'#' + name if name else ''}"

    def finish(self, page, made):
        """Some HTML for a page, with the addresses of its links and pictures."""
        made = re.sub("\1([^#\1]*)#([^\1]*)\1", lambda m: html.escape(self.link(page, m[1], m[2])), made)
        return re.sub("\2([^\2]*)\2", lambda m: f"{page.up}{self.root}/{m[1].split('/')[-1]}", made)

    def body(self, page):
        """A page's text, and its headings as (level, id, html). It has an id for each long item of a list by subject too."""
        out, headings, over, taken = [], [], 1, {part[2] for part in page.parts if part[0] == "heading"}
        for part in page.parts:
            if part[0] == "topics":
                deep = min(over + 1, 4)
                for title, text in part[1]:
                    name = first = re.sub(r"[^\w]+", "-", plain(title).lower()).strip("-")
                    while name in taken:
                        name += "-more"
                    taken.add(name)
                    headings.append((deep, name, title))
                    out.append(f'<h{deep} id="{name}" class="topic"><a href="#{name}">{title}</a></h{deep}>\n{text}')
                continue
            if part[0] == "heading":
                over = max(part[1] - page.level, 2)
                headings.append((over, part[2], part[3]))
            out.append(whole(part, page.level))
        return self.finish(page, "\n".join(out)), headings

    def side(self, page):
        """The list of all the docs, with this page's place in it."""
        above, up = set(), page
        while up:
            above.add(up)
            up = up.parent

        def item(to, title=None):
            here = ' aria-current="page"' if to is page else ' class="in"' if to in above else ""
            inside = "".join(item(c) for c in to.chapters) if to in above and to.chapters else ""
            return f'<li><a href="{page.up}{to.folder}/"{here}>{title or to.title}</a>{f"<ul>{inside}</ul>" if inside else ""}</li>\n'

        out, once = "", set()
        for heading, links in self.groups:
            files = {file for file, name in links if not name}
            items = ""
            for file, name in links:
                if name is None:
                    if file == self.api():
                        label = "API docs (stable)" if self.tag == "main" else "API docs"
                        items += f'<li><a href="{self.api()}">{label}</a></li>\n'
                    continue
                to, inside = self.at.get((file, name), (None, None))
                # A chapter is under its doc already where that's in the same list, and a heading isn't a page.
                if to and not inside and to not in once and not (name and file in files):
                    once.add(to)
                    items += item(to)
            if items:
                out += f"<h2>{heading[3]}</h2>\n<ul>\n{items}</ul>\n"
        return out

    def front(self, page):
        """What docs/ shows: its introduction, and a card for each subject."""
        out, intro, cards, first = [], [], [], True
        for part in page.parts:
            if part[0] != "heading":
                (cards[-1][1] if cards else intro).append(whole(part))
            else:
                cards.append((part, []))
        for (_, _, name, title), inside in cards:
            over = OVER.get(name, "")
            if over.endswith(".webp"):
                over = f'<img src="{page.up}home/media/{over}" alt="" loading="lazy">'
            elif over:
                over = '<div class="over" aria-hidden="true">' + "".join(f"<kbd>{html.escape(w)}</kbd>" for w in re.split(r"  | \+ ", over)) + "</div>"
            if first:
                # Its links are titles, on a line of their own.
                inside = [re.sub(r"</a>: (.)", lambda m: f"</a>{m[1].upper()}", part) for part in inside]
            out.append(f'<section{" class=first" if first else ""}>{over}<div><h2 id="{name}">{title}</h2>\n{"".join(inside)}</div></section>')
            first = False
        return self.finish(page, "\n".join(intro)), self.finish(page, "\n".join(out))

    def contents(self, headings):
        # A page with very many, as the changelog, lists only the upper ones.
        if len(headings) > 60:
            headings = [h for h in headings if h[0] == 2]
        if len(headings) < 2:
            return ""
        top = min(h[0] for h in headings)
        items = "".join(f'<li class="l{level - top}"><a href="#{name}">{re.sub(r"</?a\b[^>]*>", "", title)}</a></li>\n' for level, name, title in headings if level - top < 2)
        return f'<nav aria-label="On this page"><h2>On this page</h2><ul>\n{items}</ul></nav>'

    def where(self, page):
        """What's over the title: the subject, and the doc that a chapter is of."""
        up, steps = page.parent, []
        while up:
            steps.insert(0, f'<a href="{page.up}{up.folder}/">{up.title}</a>')
            up = up.parent
        subject = next((heading for heading, links in self.groups if (page.doc, "") in links), None)
        if subject:
            steps.insert(0, f'<a href="{page.up}{self.root}/#{subject[2]}">{subject[3]}</a>')
        return " <span>/</span> ".join(steps)

    def around(self, page):
        """The pages before and after this one."""
        at, out = self.order.index(page), ""
        for step, way, rel in ((-1, "Before this", "prev"), (1, "Next", "next")):
            if 0 <= at + step < len(self.order):
                to = self.order[at + step]
                out += f'<a rel="{rel}" href="{page.up}{to.folder}/"><small>{way}</small> {to.title}</a>\n'
        return out

    def destination(self, page):
        """A chapter may have been a heading, or only its parent may exist in this edition."""
        while page.parent:
            if (page.doc, page.name) in self.at:
                return self.at[page.doc, page.name]
            page = page.parent
        return self.docs.get(page.doc, self.docs[FRONT]), ""

    def label(self):
        if self.tag == "main":
            return "main", "Unreleased"
        return "Ruin " + self.tag[1:], "Latest stable" if self.root == "docs" else "Pinned release"

    def versions(self, page, editions):
        """Ordinary links work without script and let a reader copy a link to a particular release."""
        title, state = self.label()
        if len(editions) == 1:
            return f'<div class="versions">{title} · {state}</div>'
        links = []
        for other in editions:
            dest, anchor = other.destination(page)
            note = ""
            if dest.doc != page.doc:
                note = "Docs home"
            elif page.parent and dest.name != page.name and not anchor:
                note = "Parent page"
            href = f"{page.up}{dest.folder}/" + (f"#{anchor}" if anchor else "")
            keep = " data-section" if not note and not anchor else ""
            current = ' aria-current="page"' if self is other else ""
            name, kind = other.label()
            if note:
                kind += f" · {note}"
            links.append(f'<a href="{href}"{keep}{current}>{name}<span>{kind}</span></a>')
        links.append(f'<a href="{page.up}docs/versions/">All releases<span>Version history</span></a>')
        return (
            f'<details class="versions"><summary>{title}<span>{state}</span></summary>'
            f'<nav aria-label="Documentation version">{"".join(links)}</nav></details>'
        )

    def html(self, page, templates, version, editions):
        front = page.doc == FRONT
        source = f"{menu.GITHUB}/blob/{self.tag}/{page.doc}{'#' + page.name if page.parent else ''}"
        values = {
            "TITLE": page.title, "NAME": html.escape(plain(page.title)), "FOLDER": page.folder, "UP": page.up, "STAMP": version,
            "ABOUT": html.escape(ABOUT if front else page.about(200)), "SOURCE": source,
            "SIDE": self.side(page), "ROOT": self.root, "VERSIONS": self.versions(page, editions),
            "LABEL": " · ".join(self.label()),
        }  # fmt: skip
        if front:
            values["INTRO"], values["CARDS"] = self.front(page)
        else:
            values["BODY"], headings = self.body(page)
            if page.chapters:
                cards = "".join(f'<li><a href="{page.up}{c.folder}/">{c.title}</a><p>{html.escape(c.about(130))}</p></li>\n' for c in page.chapters)
                values["BODY"] += f'\n<ul class="chapters">\n{cards}</ul>'
            # What's on the page is beside it where there's room, and else over its text, closed.
            contents = self.contents(headings)
            inside = contents and f'<details class="inside"><summary>On this page</summary>{contents}</details>'
            values |= {"CONTENTS": contents, "INSIDE": inside, "WHERE": self.where(page), "AROUND": self.around(page)}
        # In one pass, so that a document can say any of these words.
        return re.sub(r"\{\{(" + "|".join(values) + r")\}\}", lambda m: values[m[1]], templates["front.html" if front else "page.html"])

    def search(self):
        """What the search looks in: for each page its folder and title, and each of its sections as [id, title, text]."""
        out = []
        for page in self.pages:
            if page.doc in UNSEARCHED or page.doc == FRONT:
                continue
            sections = [["", "", ""]]
            made, _ = self.body(page)
            for piece in re.split(r"(?=<h[2-4] id=)", made):
                if m := re.match(r'<h[2-4] id="([^"]+)"[^>]*>(.*?)</h[2-4]>', piece, re.S):
                    sections.append([m[1], plain(m[2]), ""])
                    piece = piece[m.end() :]
                sections[-1][2] = " ".join(plain(re.sub(r"</(p|li|td|th|pre|h\d)>", " ", piece)).split())
            out.append([page.folder, plain(page.title), plain(page.parent.title) if page.parent else "", sections])
        return json.dumps(out, ensure_ascii=False, separators=(",", ":"))


def releases(lines):
    """Stable releases from the registry, newest first, excluding withdrawn versions."""
    out = [r["vers"] for r in map(json.loads, lines.split("\n")) if not r["yanked"] and re.fullmatch(r"\d+\.\d+\.\d+", r["vers"])]
    return sorted(out, key=lambda v: [int(n) for n in v.split(".")], reverse=True)


def newest(lines):
    return releases(lines)[0]


def published_index(tag):
    """A release's tag can reach GitHub before its crates reach the index served to this runner."""
    for wait in (*fetch.WAITS, None):
        lines = fetch.fetch(INDEX, "ruin-site-docs").decode().strip()
        if not tag or any("v" + json.loads(line)["vers"] == tag for line in lines.splitlines()):
            return lines
        if wait is None:
            sys.exit(f"The crates.io index still lacks {tag}. Run Pages again when it arrives.")
        time.sleep(wait)


def git(*args, data=None):
    return subprocess.run(["git", "-C", str(ROOT), *args], input=data, capture_output=True)


def build(site, tag, read, exists):
    """Build a single edition from local files, e.g. for the docs and link checks."""
    if not exists(FRONT):
        return None
    docs = Docs(tag, read, exists)
    return render(site, docs, [docs])


def render(site, docs, editions):
    look = {file.name: file.read_text(encoding="utf-8") for file in (ROOT / "home/docs").iterdir()}
    search = docs.search()
    # In the addresses of what the pages share, so that a new page never gets an old one from the browser's cache.
    version = hashlib.sha256((look["docs.css"] + look["docs.js"] + search).encode()).hexdigest()[:10]
    for page in docs.pages:
        folder = site / page.folder
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "index.html").write_text(docs.html(page, look, version, editions), encoding="utf-8", newline="\n")
    if docs.root == "docs":
        for name in ("docs.css", "docs.js"):
            (site / "docs" / name).write_text(look[name], encoding="utf-8", newline="\n")
    (site / docs.root / "search.json").write_text(search, encoding="utf-8", newline="\n")
    for picture in docs.pictures:
        if docs.exists(picture):
            (site / docs.root / picture.split("/")[-1]).write_bytes(docs.read(picture))
    return sorted(set(docs.problems))


def tagged(tag):
    """Read the exact files from one release. The stable alias and its pinned edition share the reads."""
    tree = f"refs/tags/{tag}"
    files = git("ls-tree", "-r", "-t", "--name-only", tree)
    files.check_returncode()

    @functools.cache
    def read(path):
        file = git("show", f"{tree}:{path}")
        file.check_returncode()
        return file.stdout

    return read, set(files.stdout.decode().splitlines()).__contains__


def available(versions):
    """Look up the docs index and directory for every published tag in one trip to Git."""
    # Ruin had tagged releases on GitHub long before it was published on crates.io.
    tags = git("tag", "--list", "v*", "--sort=-version:refname")
    tags.check_returncode()
    tagged = [t[1:] for t in tags.stdout.decode().splitlines() if re.fullmatch(r"v\d+\.\d+\.\d+", t)]
    paths = "".join(f"refs/tags/v{v}:{path}\n" for v in tagged for path in (FRONT, "docs"))
    result = git("cat-file", "--batch-check=%(objecttype)", data=paths.encode())
    result.check_returncode()
    kinds = result.stdout.splitlines()
    indexed, older = [], []
    for version, index, folder in zip(tagged, kinds[::2], kinds[1::2], strict=True):
        if index == b"blob":
            if version in versions:
                indexed.append(version)
        elif folder == b"tree":
            older.append(version)
    if not indexed or versions[0] != indexed[0]:
        sys.exit(f"Missing {FRONT} for v{versions[0]}. Fetch the release tags before building the site.")
    return indexed, older


def history(site, editions, older):
    """One directory of releases, including the tags that predate the web docs."""
    folder = site / "docs/versions"
    folder.mkdir(parents=True, exist_ok=True)
    links = [f'<a href="../../{docs.root}/">{docs.label()[0]} <span>{docs.label()[1]}</span></a>' for docs in editions]
    earlier = [f'<a href="{menu.GITHUB}/tree/v{v}/docs">Ruin {v}</a>' for v in older]
    template = (ROOT / "home/docs/versions.html").read_text(encoding="utf-8")
    text = template.replace("{{EDITIONS}}", "\n".join(links)).replace("{{OLDER}}", "\n".join(earlier))
    (folder / "index.html").write_text(text, encoding="utf-8", newline="\n")


def publish(site, indexed, older):
    """Resolve the switcher's destinations before writing a page of any edition."""
    main = Docs("main", lambda p: (ROOT / p).read_bytes(), lambda p: (ROOT / p).exists(), "docs/main")
    latest, *past = indexed
    tag = f"v{latest}"
    files = tagged(tag)
    editions = [Docs(tag, *files), main, Docs(tag, *files, f"docs/{latest}")]
    editions.extend(Docs(f"v{v}", *tagged(f"v{v}"), f"docs/{v}") for v in past)
    for docs in editions:
        problems = render(site, docs, editions)
        print(f"{docs.root}/: {docs.tag} ({len(docs.pages)} pages)")
        if problems:
            print(*problems, sep="\n")
            if docs is main:
                sys.exit("Those links lead nowhere.")
    history(site, editions, older)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("site", type=Path, help="the folder Pages is about to publish")
    parser.add_argument("--published", default="", help="wait for this tag to appear in the crates.io index")
    parser.add_argument("--newest", action="store_true", help="the docs as they're here, rather than the newest release's")
    args = parser.parse_args()
    try:
        if args.newest:
            problems = build(args.site, "main", lambda p: (ROOT / p).read_bytes(), lambda p: (ROOT / p).exists())
            if problems:
                sys.exit("\n".join(problems))
        else:
            publish(args.site, *available(releases(published_index(args.published))))
    except Wrong as e:
        sys.exit(str(e))


if __name__ == "__main__":
    main()
