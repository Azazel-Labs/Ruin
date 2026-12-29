#!/usr/bin/env python3
"""Puts the menu on the pages of Ruin's site, and writes the two pages that only list others: notes/ and films/.

    python3 scripts/menu.py site             # the lists, the menu on every page, and a check that its links lead somewhere
    python3 scripts/menu.py site index.html  # the menu on that page alone, for a check that uses the page before then

The menu is MENU and STYLE below and nowhere else: each page gets a copy of it, so it shows with the page, and asks for no
file. A page that's new on the site has it by itself, unless it's in BARE. Running this twice changes nothing.

The lists are made of the pages they link to, by what's in each one's head: its description, its picture (og:image) and,
for the release notes, its dates (ruin:from and ruin:to, or the line that says when it was released). A folder in notes/ is
named after the release it's about, as 0.219, or the first and the last of several, as 0.99-0.149. Where a page of notes has
moved, MOVED leads its old address to the new one.
"""
import datetime
import html
import re
import sys
from pathlib import Path

SITE = "https://azazel-labs.github.io/Ruin/"
GITHUB = "https://github.com/Azazel-Labs/Ruin"
# Ahead of the links, on a phone too: Ruin's logo and GitHub's mark (from Octicons, MIT), one link to the code.
LOGO = (Path(__file__).parent.parent / "press/logo/ruin-logo-color-on-dark.svg").read_text(encoding="utf-8")
LOGO = re.sub(r"<svg[^>]*?( viewBox=\"[^\"]+\")[^>]*>", r'<svg\1 aria-hidden="true">', LOGO.strip())
MARK = (
    '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6.766 11.328c-2.063-.25-3.516-1.734-3.516-3.656 0-.781.281-1.625.75-2.188-.203-.515'
    "-.172-1.609.063-2.062.625-.078 1.468.25 1.968.703.594-.187 1.219-.281 1.985-.281.765 0 1.39.094 1.953.265.484-.437 1.344-.765 1.969-.687"
    ".218.422.25 1.515.046 2.047.5.593.766 1.39.766 2.203 0 1.922-1.453 3.375-3.547 3.64.531.344.89 1.094.89 1.954v1.625c0 .468.391.734.86.547"
    "C13.781 14.359 16 11.53 16 8.03 16 3.61 12.406 0 7.984 0 3.563 0 0 3.61 0 8.031a7.88 7.88 0 0 0 5.172 7.422c.422.156.828-.125.828-.547v"
    "-1.25c-.219.094-.5.156-.75.156-1.031 0-1.64-.562-2.078-1.609-.172-.422-.36-.672-.719-.719-.187-.015-.25-.093-.25-.187 0-.188.313-.328.625"
    '-.328.453 0 .844.281 1.25.86.313.452.64.655 1.031.655s.641-.14 1-.5c.266-.265.47-.5.657-.656"/></svg>'
)

# Each link: what it says, its folder, and the other folders whose pages it stands for.
MENU = [
    ("Playground", "", ()),
    ("Release notes", "notes/", ()),
    ("Films", "films/", ("film/", "fireflies/")),
    ("Performance", "history/", ()),
    ("CSS support", "conform/", ()),
    ("Press kit", "press/", ()),
    ("Known shortcuts", "debt/", ()),
]

# Notes that became part of another page: the old folder in notes/, and the one it leads to.
MOVED = {"0.1-0.18": "0.1-0.98", "0.19-0.38": "0.1-0.98", "0.39-0.98": "0.1-0.98"}
FILMS = ("film", "fireflies")
# Folders whose pages go without it: a whole app, for a phone's screen of 240 by 320 with no pointer.
BARE = ("cloud-phone",)

# One dark bar on every page, whatever the page's own colors. Under 860px it's a button that opens the list, with a second
# button over the rest of the screen, so that a tap there closes the list and doesn't also press what's under it. The
# browser does all of this, and closes the list on Escape, so there's no script. `all: unset` keeps each page's own styles out
# (but not of a drawing, whose shapes it would unset too).
# A page that fills the window leaves `--site-menu` free at its top, where there's a menu.
STYLE = """
:root { --site-menu: calc(40px + env(safe-area-inset-top, 0px)) }
#site-menu, #site-menu :not(svg *) { all: unset; box-sizing: border-box }
#site-menu {
  display: flex; flex: none; height: var(--site-menu); background: #141414; color: #f3ede2; text-align: left;
  padding: env(safe-area-inset-top, 0px) env(safe-area-inset-right, 0px) 0 env(safe-area-inset-left, 0px);
  font: 600 14px/40px system-ui, -apple-system, "Segoe UI", sans-serif;
}
#site-menu button { display: none }
#site-menu ul { display: flex; padding: 0 4px }
#site-menu li { display: block }
#site-menu li:last-child { display: none }
#site-menu a { display: block; height: 40px; padding: 0 12px; white-space: nowrap; cursor: pointer }
#site-menu > a { display: flex; flex: none; align-items: center; gap: 9px; padding: 0 14px 0 16px }
#site-menu svg { display: block; width: auto; height: 17px; fill: currentcolor }
#site-menu a:hover, #site-menu button:hover { background: #333 }
#site-menu a[aria-current] { border-bottom: 3px solid #ff4f2b }
#site-menu a:focus-visible, #site-menu button:focus-visible { outline: 2px solid #ffc531; outline-offset: -3px }
@media (max-width: 860px) {
  #site-menu button { display: flex; align-items: center; gap: 10px; flex: 1; height: 40px; padding: 0 14px; cursor: pointer }
  #site-menu i { width: 16px; height: 2px; background: currentcolor; box-shadow: 0 -5px, 0 5px }
  #site-menu b { margin-left: auto; font-weight: 400; color: #c9c1b3 }
  #site-menu ul { display: none }
  #site-menu ul:popover-open {
    display: flex; flex-direction: column; position: fixed; inset: var(--site-menu) 0 0; padding: 0; overflow: auto;
    color: #f3ede2; font: inherit;
  }
  #site-menu li { background: #141414 }
  #site-menu li:last-child { flex: 1; display: flex; background: rgb(0 0 0 / 0.5) }
  #site-menu li button, #site-menu li button:hover { height: auto; background: none }
  #site-menu li a { height: 48px; padding: 0 14px; line-height: 48px }
  #site-menu li a[aria-current] { border-bottom: 0; border-left: 4px solid #ff4f2b; padding-left: 10px }
}
@media print { #site-menu { display: none } }
"""
START, END = "<!-- The site's menu: scripts/menu.py -->", "<!-- /menu -->"


def menu(page):
    """The menu for the page at `page`, a path from the site's top such as notes/0.219/index.html."""
    up = "../" * page.count("/")
    here = next(m for m in reversed(MENU) if page.startswith((m[1], *m[2])))
    links = ""
    for item in MENU:
        name, folder, _ = item
        # "page" is for the link to this very page, and "true" for the one to the part of the site it's in.
        current = "" if item is not here else ' aria-current="page"' if page == f"{folder}index.html" else ' aria-current="true"'
        links += f'<li><a href="{up + folder or "./"}"{current}>{name}</a></li>\n'
    links += '<li><button type="button" popovertarget="site-menu-list" popovertargetaction="hide" aria-label="Close the menu"></button></li>\n'
    # The film takes the keys pressed anywhere in its window, so the menu keeps its own.
    return (
        f'{START}\n<style>{STYLE}</style>\n<nav id="site-menu" lang="en" dir="ltr" aria-label="Ruin’s site" onkeydown="event.stopPropagation()">\n'
        f'<a href="{GITHUB}" title="Ruin’s code on GitHub" aria-label="Ruin’s code on GitHub">{LOGO}{MARK}</a>\n'
        f'<button type="button" popovertarget="site-menu-list"><i></i>Menu <b>{here[0]}</b></button>\n'
        f'<ul id="site-menu-list" popover>\n{links}</ul>\n</nav>\n{END}\n'
    )


def pages_of(site):
    """Every page that has the menu, as paths from the site's top."""
    pages = sorted(file.relative_to(site) for file in site.rglob("index.html"))
    return [page.as_posix() for page in pages if page.parts[0] not in BARE]


def add_menu(site, page):
    """Puts the menu first in the page's body, in place of the one it may have."""
    file = site / page
    # As bytes: the film is one line of 20 MB, and what's packed in it has to stay as it is.
    text = file.read_bytes()
    start, end = START.encode(), END.encode() + b"\n"
    if start in text:
        text = text[: text.index(start)] + text[text.index(end) + len(end) :]
    # A page that leaves out <body> starts it after its styles. A script may have one in a text, which isn't the page's.
    top = text.partition(b"<script")[0]
    at = re.search(rb"<body\b[^>]*>\n?", top) or re.search(rb"</style>\n?", top)
    if not at:
        sys.exit(f"{page}: there's no <body> or </style> to put the menu after")
    file.write_bytes(text[: at.end()] + menu(page).encode() + text[at.end() :])


class Head:
    """What a page says about itself."""

    def __init__(self, site, folder):
        self.folder = folder
        text = (site / folder / "index.html").read_bytes()
        head = text[: text.index(b"</head>")].decode()
        self.metas = {k: html.unescape(v) for k, v in re.findall(r'<meta (?:name|property)="([^"]+)" content="([^"]*)">', head)}
        self.title = html.unescape(re.search(r"<title>(.*?)</title>", head, re.S)[1])
        self.about = self.need("description")
        picture = self.need("og:image")
        self.picture = picture.removeprefix(SITE)
        if not (site / self.picture).is_file():
            sys.exit(f"{folder}/index.html: its og:image, {picture}, isn't on the site")
        when = re.search(rb'<p class="when">Released (\w+ \d+, \d{4})</p>', text)
        self.released = when and when[1].decode()

    def need(self, name):
        return self.metas.get(name) or sys.exit(f'{self.folder}/index.html: its head has no <meta> with "{name}", which the list of pages shows')

    def dates(self):
        if "ruin:from" in self.metas:
            first, last = (datetime.date.fromisoformat(self.need(name)) for name in ("ruin:from", "ruin:to"))
        elif self.released:
            first = last = datetime.datetime.strptime(self.released, "%B %d, %Y").date()
        else:
            sys.exit(f"{self.folder}/index.html: it doesn't say when: it needs ruin:from and ruin:to, or its line that starts with Released")
        end = f"{last:%B} {last.day}, {last.year}"
        if first == last:
            return end
        if first.year != last.year:
            return f"{first:%B} {first.day}, {first.year} to {end}"
        return f"{first:%B} {first.day} to {last.day if first.month == last.month else f'{last:%B} {last.day}'}, {last.year}"


def versions(folder):
    """0.1-0.18 as [(0, 1), (0, 18)]."""
    return [tuple(int(n) for n in v.split(".")) for v in folder.split("-")]


def cards(pages):
    out = ""
    for i, (head, title, small, about) in enumerate(pages):
        # The first picture is in sight as the page opens, and the others wait until they're near.
        out += (
            f'<li><img src="../{html.escape(head.picture)}" alt="" width="1280" height="720"{" loading=lazy" if i else ""}>\n'
            f'  <div>{f"<p class=when>{small}</p>" if small else ""}<h2><a href="../{head.folder}/">{html.escape(title)}</a></h2>'
            f"<p>{html.escape(about)}</p></div></li>\n"
        )
    return out


def write_lists(site):
    notes = []
    folders = [f.parent.name for f in site.glob("notes/*/index.html") if f.parent.name not in MOVED]
    for name in sorted(folders, key=versions, reverse=True):
        head = Head(site, f"notes/{name}")
        # The list says which release it is, so its line needn't say that again.
        about = re.sub(r"^What[’']s new in Ruin [^:]*?, in pictures: ", "", head.about)
        notes.append((head, "Ruin " + name.replace("-", " to "), head.dates(), about[:1].upper() + about[1:]))
    if not notes:
        sys.exit("notes/ has no release notes to list")
    films = [(head, head.title, "", head.about) for head in (Head(site, name) for name in FILMS)]
    for folder, title, description, lede, pages in [
        ("notes", "Release notes", "What’s new in each release of Ruin, in pictures, newest first.",
         f'What’s new in Ruin, in pictures. Every change, however small, is in <a href="{GITHUB}/blob/main/CHANGELOG.md">the changelog</a>.', notes),
        ("films", "Films", "Films about Ruin: how it draws a button, and how fireflies draw a menu.",
         "What goes on inside Ruin, to watch.", films),
    ]:  # fmt: skip
        (site / folder).mkdir(exist_ok=True)
        page = PAGE.replace("TITLE", title).replace("DESCRIPTION", description).replace("FOLDER", folder)
        page = page.replace("PICTURE", html.escape(SITE + pages[0][0].picture)).replace("LEDE", lede).replace("CARDS", cards(pages))
        (site / folder / "index.html").write_text(page, encoding="utf-8", newline="\n")


def write_moved(site):
    """A page at each old address that sends its visitor on. The lists are written before, so they leave these out."""
    for old, new in MOVED.items():
        if not (site / "notes" / new / "index.html").is_file():
            continue
        title = "Ruin " + new.replace("-", " to ")
        (site / "notes" / old).mkdir(exist_ok=True)
        (site / "notes" / old / "index.html").write_text(
            f'<!DOCTYPE html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n<title>{title}</title>\n'
            f'<link rel="canonical" href="{SITE}notes/{new}/">\n<meta http-equiv="refresh" content="0; url=../{new}/">\n'
            f'<meta name="viewport" content="width=device-width, initial-scale=1">\n</head>\n<body>\n'
            f'<p>These notes are part of <a href="../{new}/">{title}</a> now.</p>\n</body>\n</html>\n',
            encoding="utf-8", newline="\n")  # fmt: skip


# The same cream, ink and tomato as the release notes themselves and the press kit.
PAGE = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Ruin: TITLE</title>
<meta name="description" content="DESCRIPTION">
<meta property="og:type" content="website">
<meta property="og:title" content="Ruin: TITLE">
<meta property="og:description" content="DESCRIPTION">
<meta property="og:url" content="https://azazel-labs.github.io/Ruin/FOLDER/">
<meta property="og:image" content="PICTURE">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="../press/icon/favicon.ico">
<meta name="viewport" content="width=device-width, initial-scale=1">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@500;600;700;800;900&display=swap" rel="stylesheet">
<style>
:root { color-scheme: light; --ground: #f3ede2; --sheet: #fffaf2; --ink: #141414; --quiet: #5f584d; --tomato: #ff4f2b; --line: #d9cfbc; }
* { box-sizing: border-box; }
body { margin: 0; background: var(--ground); color: var(--ink); font: 500 17px/1.55 Inter, system-ui, sans-serif; }
main { max-width: 1080px; margin: 0 auto; padding: 48px 20px 80px; }
h1, h2, p, ul { margin: 0; }
h1 { font-size: clamp(38px, 7vw, 64px); line-height: 1.05; font-weight: 900; letter-spacing: -0.04em; }
h1 i { color: var(--tomato); font-style: normal; }
.lede { margin-top: 14px; font-size: 19px; max-width: 56ch; }
a { color: inherit; text-decoration-color: var(--tomato); text-decoration-thickness: 2px; text-underline-offset: 3px; }
ul { list-style: none; padding: 0; margin-top: 36px; display: grid; gap: 28px; grid-template-columns: repeat(auto-fit, minmax(min(100%, 420px), 1fr)); }
li { position: relative; background: var(--sheet); border: 1px solid var(--line); border-radius: 16px; overflow: hidden; }
li:hover { border-color: var(--ink); }
li:focus-within:has(:focus-visible) { outline: 3px solid #2348ff; outline-offset: 3px; }
li img { display: block; width: 100%; height: auto; aspect-ratio: 16 / 9; object-fit: cover; background: #0c0f12; }
li div { padding: 18px 22px 22px; }
h2 { font-size: 26px; line-height: 1.2; font-weight: 800; letter-spacing: -0.02em; margin-bottom: 8px; }
/* The whole card is its link. */
h2 a { text-decoration: none; outline: none; }
h2 a::after { content: ""; position: absolute; inset: 0; }
.when { font-size: 14px; color: var(--quiet); }
</style>
</head>
<body>
<main>
  <h1>TITLE<i>.</i></h1>
  <p class="lede">LEDE</p>
  <ul>
CARDS  </ul>
</main>
</body>
</html>
"""


def broken(site):
    """The links in the pages' menus, and on the lists, that lead nowhere on the site."""
    out = []
    for page in pages_of(site):
        file = site / page
        text = file.read_bytes()
        if page not in ("notes/index.html", "films/index.html"):
            text = text[text.index(START.encode()) : text.index(END.encode())]
        for link in re.findall(r'(?:href|src)="([^"#]+)"', text.decode()):
            to = file.parent / link
            if "://" not in link and not (to / "index.html" if link.endswith("/") else to).is_file():
                out.append(f"{page}: its link to {link} leads nowhere")
    return out


def main(site, *pages):
    site = Path(site)
    for page in pages:
        add_menu(site, page)
    if pages:
        return
    write_lists(site)
    write_moved(site)
    pages = pages_of(site)
    for page in pages:
        add_menu(site, page)
    if wrong := broken(site):
        sys.exit("the site's menu has problems:\n" + "\n".join(wrong))
    print(f"{site}: the menu is on {len(pages)} pages, and its {len(MENU)} links work")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(*sys.argv[1:])
