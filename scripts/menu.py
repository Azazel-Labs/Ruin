#!/usr/bin/env python3
"""Puts the menu on the pages of Ruin's site, and writes the two pages that only list others: notes/ and films/.

    python3 scripts/menu.py site                   # the lists, the menu on every page, and a check that its links lead somewhere
    python3 scripts/menu.py site film/index.html   # the menu on that page alone, for a check that uses the page before then

The menu is MENU and STYLE below and nowhere else: each page gets a copy of it, so it shows with the page, and asks for no
file. A page that's new on the site has it by itself, unless it's in BARE. Running this twice changes nothing.

The lists are made of the pages they link to, by what's in each one's head: its description, its picture (og:image) and,
for the release notes, its dates (ruin:from and ruin:to, or the line that says when it was released). A folder in notes/ is
named after the release it's about, as 0.219, or the first and the last of several, as 0.99-0.149. Where a page of notes has
moved, MOVED leads its old address to the new one.

The README's three pictures of release notes are made here too, so a release changes them by itself: see write_newest.
In the notes, each section's title links to itself, so that someone can send a friend that one part: see link_titles.
"""
import base64
import datetime
import html
import re
import sys
from pathlib import Path

import film

SITE = "https://azazel-labs.github.io/Ruin/"
GITHUB = "https://github.com/Azazel-Labs/Ruin"
# Ahead of the list, on a phone too: Ruin's logo, which leads to the front page (scripts/home.py), and beside it a link to the
# code with GitHub's mark (from Octicons, MIT).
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

# Each link: what it says, its folder, and the other folders whose pages it stands for. The docs are the newest release's
# (scripts/site_docs.py), and one from before they were written has none, so their link waits for them.
MENU = [
    ("Playground", "playground/", ()),
    ("Docs", "docs/", ()),
    ("Release notes", "notes/", ()),
    ("Films", "films/", ("film/", "fireflies/")),
    ("Performance", "history/", ()),
    ("CSS support", "conform/", ()),
    ("Press kit", "press/", ()),
    ("Tech debt", "tech-debt/", ()),
    ("Credits", "credits/", ()),
]

# Notes that became part of another page: the old folder in notes/, and the one it leads to.
MOVED = {"0.1-0.18": "0.1-0.98", "0.19-0.38": "0.1-0.98", "0.39-0.98": "0.1-0.98"}
FILMS = ("film", "fireflies")
# Folders whose pages go without it: a whole app, for a phone's screen of 240 by 320 with no pointer.
BARE = ("cloud-phone",)

# One dark bar on every page, whatever the page's own colors. Under 980px it's a button that opens the list, with a second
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
#site-menu > a { display: flex; flex: none; align-items: center; gap: 8px }
#site-menu > a:first-child { padding: 0 14px 0 16px }
#site-menu svg { display: block; width: auto; height: 17px; fill: currentcolor }
#site-menu a:hover, #site-menu button:hover { background: #333 }
#site-menu a[aria-current] { border-bottom: 3px solid #ff4f2b }
#site-menu a:focus-visible, #site-menu button:focus-visible { outline: 2px solid #ffc531; outline-offset: -3px }
@media (max-width: 980px) {
  #site-menu button { display: flex; align-items: center; gap: 10px; flex: 1; min-width: 0; height: 40px; padding: 0 14px; cursor: pointer }
  #site-menu i { flex: none; width: 16px; height: 2px; background: currentcolor; box-shadow: 0 -5px, 0 5px }
  #site-menu b { flex: 1; overflow: hidden; text-align: right; text-overflow: ellipsis; white-space: nowrap; font-weight: 400; color: #c9c1b3 }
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


def items_of(site):
    return [item for item in MENU if item[1] != "docs/" or (site / "docs/index.html").is_file()]


def menu(site, page):
    """The menu for the page at `page`, a path from the site's top such as notes/0.219/index.html."""
    up = "../" * page.count("/")
    # The front page is the logo's, and in none of the links' parts of the site.
    here = next((m for m in MENU if page.startswith((m[1], *m[2]))), None)
    front = ' aria-current="page"' if page == "index.html" else ""
    links = ""
    for item in items_of(site):
        name, folder, _ = item
        if folder == "docs/" and (edition := re.match(r"docs/(?:main|[0-9]+\.[0-9]+\.[0-9]+)/", page)):
            folder = edition[0]
        # "page" is for the link to this very page, and "true" for the one to the part of the site it's in.
        current = "" if item is not here else ' aria-current="page"' if page == f"{folder}index.html" else ' aria-current="true"'
        links += f'<li><a href="{up + folder}"{current}>{name}</a></li>\n'
    links += '<li><button type="button" popovertarget="site-menu-list" popovertargetaction="hide" aria-label="Close the menu"></button></li>\n'
    inside, after = film.switch(site, page)
    # The film takes the keys pressed anywhere in its window, so the menu keeps its own.
    return (
        f'{START}\n<style>{STYLE}</style>\n<nav id="site-menu" lang="en" dir="ltr" aria-label="Ruin’s site" onkeydown="event.stopPropagation()">\n'
        f'<a href="{up or "./"}" title="Ruin’s front page" aria-label="Ruin’s front page"{front}>{LOGO}</a>\n'
        f'<a href="{GITHUB}" title="Ruin’s code on GitHub" aria-label="Code on GitHub">Code {MARK}</a>\n'
        f'<button type="button" popovertarget="site-menu-list"><i></i>Menu <b>{here[0] if here else ""}</b></button>\n'
        f'<ul id="site-menu-list" popover>\n{links}</ul>\n{inside}</nav>\n{after}{END}\n'
    )


# A section's title in the release notes. The mark after it always shows, as a phone has nothing to hover with. A press puts
# the section's address in the address bar, as any link does, and copies it.
TITLE_STYLE = """<style>
h2 a.here { color: inherit; text-decoration: none; border: 0 }
h2 a.here::after { content: "\\2060\\a0#"; color: #ff4f2b; font-weight: 500; opacity: .55 }
h2 a.here:hover::after, h2 a.here:focus-visible::after { opacity: 1 }
#copied {
  position: fixed; inset: auto 0 calc(24px + env(safe-area-inset-bottom, 0px)); width: fit-content; margin: auto; padding: 10px 18px; border-radius: 99px;
  background: #141414; color: #f3ede2; box-shadow: 0 0 0 1px #fff3; font: 600 16px/1.4 system-ui, -apple-system, "Segoe UI", sans-serif;
}
#copied:empty { display: none }
</style>
"""
TITLE_SCRIPT = """<output id="copied"></output>
<script>
let copied;
for (const a of document.querySelectorAll("h2 a.here")) a.addEventListener("click", async () => {
  try { await navigator.clipboard.writeText(a.href) } catch { return }
  const note = document.getElementById("copied");
  note.textContent = "Link copied";
  clearTimeout(copied);
  copied = setTimeout(() => (note.textContent = ""), 1800);
});
</script>
"""


def link_titles(site, page):
    """Makes the title of each section with an id a link to it."""
    file = site / page
    text = file.read_text(encoding="utf-8")
    if 'class="here"' in text:
        return
    parts = re.split(r"(?=<section\b)", text)
    for i, part in enumerate(parts):
        if name := re.match(r'<section\b[^>]*\bid="([^"]+)"', part):
            link = rf'\1<a class="here" href="#{name[1]}">\2</a>\3'
            parts[i] = re.sub(r"(<h2\b[^>]*>)((?:(?!</?a\b).)*?)(</h2>)", link, part, count=1, flags=re.S)
    linked = "".join(parts)
    if linked == text:
        return
    top, _, rest = linked.partition("</head>")
    # The body's end can be left out.
    body, end, after = rest.partition("</body>")
    text = f"{top}{TITLE_STYLE}</head>{body}{TITLE_SCRIPT}{end}{after}"
    file.write_text(text, encoding="utf-8", newline="\n")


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
    top = re.sub(rb"<script\b.*?</script>", lambda m: b" " * len(m[0]), text, flags=re.S)
    at = re.search(rb"<body\b[^>]*>\n?", top) or re.search(rb"</style>\n?", top)
    if not at:
        sys.exit(f"{page}: there's no <body> or </style> to put the menu after")
    file.write_bytes(text[: at.end()] + menu(site, page).encode() + text[at.end() :])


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


def news(head):
    """What a page of release notes says it's about. The lists say which release it is, so this doesn't say that again."""
    about = re.sub(r"^What[’']s new in Ruin [^:]*?, in pictures: ", "", head.about)
    return about[:1].upper() + about[1:]


def newest_notes(site):
    """The newest three releases with notes of their own."""
    folders = [f.parent.name for f in site.glob("notes/*/index.html") if "-" not in f.parent.name]
    return sorted(folders, key=versions, reverse=True)[:3]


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
        notes.append((head, "Ruin " + name.replace("-", " to "), head.dates(), news(head)))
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
        send_on(site, f"notes/{old}", new, f"../{new}/", "These notes are now part of")


def send_on(site, folder, version, to, words):
    """A page in `folder` that sends its visitor on to a release's notes, `to` from there."""
    title = "Ruin " + version.replace("-", " to ")
    (site / folder).mkdir(exist_ok=True)
    (site / folder / "index.html").write_text(
        f'<!DOCTYPE html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n<title>{title}</title>\n'
        f'<link rel="canonical" href="{SITE}notes/{version}/">\n<meta http-equiv="refresh" content="0; url={to}">\n'
        f'<meta name="viewport" content="width=device-width, initial-scale=1">\n</head>\n<body>\n'
        f'<p>{words} <a href="{to}">{title}</a>.</p>\n</body>\n</html>\n',
        encoding="utf-8", newline="\n")  # fmt: skip


# Inter's digits at weight 900, for an em of 100: how wide each is, and its shape. A picture on GitHub can't load a font.
# fmt: off
DIGITS = {
    "0": (71.1, "M35.5 1Q25.4 1 18.3 -3.5Q11.1 -7.9 7.3 -16.2Q3.4 -24.6 3.4 -36.4Q3.4 -48.1 7.2 -56.5Q11.1 -64.8 18.3 -69.3Q25.4 -73.7 35.5 -73.7Q45.7 -73.7 52.9 -69.3Q60.1 -64.8 63.9 -56.4Q67.7 -48.1 67.7 -36.3Q67.7 -24.5 63.9 -16.2Q60.1 -7.9 52.9 -3.5Q45.7 1 35.5 1ZM35.6 -15Q39.3 -15 41.9 -17.5Q44.5 -19.9 45.8 -24.7Q47.2 -29.4 47.2 -36.3Q47.2 -43.3 45.8 -48Q44.5 -52.8 41.9 -55.3Q39.3 -57.8 35.6 -57.8Q31.8 -57.8 29.2 -55.3Q26.6 -52.8 25.3 -48Q23.9 -43.3 23.9 -36.3Q23.9 -29.4 25.2 -24.7Q26.6 -19.9 29.2 -17.5Q31.8 -15 35.6 -15Z"),
    "1": (45.2, "M40.5 -72.8V0H20.8V-55.8H20.3L4.4 -45V-61.8L20.7 -72.8Z"),
    "2": (64.6, "M4.8 0V-14.2L31.9 -36.6Q34.6 -38.9 36.6 -40.8Q38.5 -42.8 39.6 -44.9Q40.6 -47 40.6 -49.6Q40.6 -52.4 39.4 -54.4Q38.2 -56.3 36.2 -57.4Q34.1 -58.5 31.3 -58.5Q28.6 -58.5 26.5 -57.4Q24.5 -56.3 23.3 -54.2Q22.2 -52.1 22.2 -49H3.4Q3.4 -56.7 6.9 -62.2Q10.3 -67.7 16.6 -70.7Q22.9 -73.7 31.3 -73.7Q40.1 -73.7 46.5 -70.9Q52.9 -68.2 56.4 -63.1Q59.9 -58.1 59.9 -51.3Q59.9 -47.1 58.1 -42.9Q56.4 -38.8 51.9 -33.8Q47.4 -28.8 39.1 -21.9L32.2 -16.2V-15.7H60.6V0Z"),
    "3": (66.9, "M33.2 1Q24.6 1 17.9 -2Q11.3 -4.9 7.5 -10.2Q3.7 -15.4 3.7 -22.2H23.5Q23.5 -20.1 24.8 -18.4Q26.1 -16.8 28.3 -15.9Q30.6 -14.9 33.4 -14.9Q36.1 -14.9 38.2 -15.9Q40.3 -16.9 41.4 -18.6Q42.6 -20.3 42.6 -22.6Q42.6 -24.8 41.2 -26.5Q39.9 -28.2 37.5 -29.1Q35.1 -30.1 31.8 -30.1H24.4V-43.8H31.8Q34.8 -43.8 37 -44.7Q39.3 -45.7 40.5 -47.4Q41.8 -49.1 41.8 -51.3Q41.8 -53.4 40.7 -55Q39.6 -56.6 37.8 -57.6Q35.9 -58.5 33.4 -58.5Q30.7 -58.5 28.5 -57.5Q26.4 -56.6 25.2 -54.9Q24 -53.2 24 -51H5.1Q5.1 -57.7 8.7 -62.8Q12.4 -67.9 18.8 -70.8Q25.1 -73.7 33.4 -73.7Q41.5 -73.7 47.7 -71Q53.9 -68.3 57.3 -63.5Q60.8 -58.7 60.8 -52.5Q60.8 -46.5 56.6 -42.6Q52.4 -38.6 45.9 -37.9V-37.4Q51.8 -36.8 55.7 -34.5Q59.6 -32.3 61.5 -28.8Q63.5 -25.3 63.5 -20.9Q63.5 -14.5 59.6 -9.5Q55.8 -4.6 49 -1.8Q42.1 1 33.2 1Z"),
    "4": (70.2, "M4.1 -11.3V-26.7L33.4 -72.8H47.3V-52.2H39.4L23.5 -27.2V-26.7H66.8V-11.3ZM39.5 0V-16L39.9 -22.8V-72.8H58.4V0Z"),
    "5": (64.6, "M32 1Q23.6 1 17.1 -2Q10.6 -4.9 6.9 -10.2Q3.2 -15.4 3.1 -22.2H22.4Q22.4 -19.7 23.7 -17.8Q25 -16 27.2 -15Q29.4 -14 32 -14Q35.1 -14 37.3 -15.3Q39.6 -16.6 40.9 -18.9Q42.2 -21.2 42.2 -24.4Q42.2 -27.6 40.9 -30Q39.6 -32.4 37.3 -33.7Q35.1 -35 32 -35Q28.9 -35 26.2 -33.4Q23.6 -31.9 22.4 -29.3L5 -32.7L7.8 -72.8H56.7V-56.9H24L22.7 -40.9H23Q24.8 -44.2 29 -46.4Q33.2 -48.5 38.7 -48.5Q43.5 -48.5 47.6 -46.8Q51.8 -45.1 54.8 -42Q57.9 -38.8 59.5 -34.5Q61.2 -30.2 61.2 -25Q61.2 -17.4 57.6 -11.5Q54 -5.7 47.4 -2.3Q40.9 1 32 1Z"),
    "6": (67.5, "M35 1Q28.6 1 22.9 -1Q17.2 -3 12.8 -7.4Q8.4 -11.7 5.9 -18.7Q3.4 -25.6 3.4 -35.5Q3.4 -44.4 5.7 -51.4Q7.9 -58.5 12.1 -63.5Q16.3 -68.5 22.1 -71.1Q27.9 -73.7 35.1 -73.7Q43.1 -73.7 49.2 -70.6Q55.3 -67.5 59 -62.4Q62.6 -57.2 63.2 -51H43.8Q43.1 -54.1 40.6 -55.5Q38.2 -56.9 35.1 -56.9Q30.9 -56.9 28.2 -54.5Q25.6 -52.1 24.3 -47.7Q23 -43.3 23 -37.4H23.4Q24.9 -40.7 27.6 -43.1Q30.4 -45.5 34.2 -46.8Q37.9 -48 42 -48Q48.6 -48 53.6 -45.1Q58.5 -42.1 61.3 -36.9Q64.1 -31.7 64.1 -25Q64.1 -17.2 60.4 -11.3Q56.6 -5.5 50.1 -2.2Q43.6 1 35 1ZM34.8 -14Q37.7 -14 40 -15.3Q42.3 -16.7 43.6 -19Q44.9 -21.3 44.9 -24.3Q44.9 -27.3 43.6 -29.6Q42.3 -32 40 -33.3Q37.7 -34.7 34.8 -34.7Q32.6 -34.7 30.8 -33.9Q29 -33.1 27.6 -31.7Q26.2 -30.3 25.5 -28.4Q24.7 -26.6 24.7 -24.3Q24.7 -21.3 26 -19Q27.3 -16.7 29.6 -15.3Q31.9 -14 34.8 -14Z"),
    "7": (59.5, "M7.7 0 36.2 -56.5V-56.9H2.7V-72.8H56.7V-56.9L28 0Z"),
    "8": (67.9, "M33.9 1Q25.1 1 18.2 -1.8Q11.3 -4.5 7.4 -9.2Q3.4 -13.9 3.4 -19.7Q3.4 -24.2 5.7 -28Q7.9 -31.7 11.7 -34.2Q15.6 -36.7 20.3 -37.4V-37.9Q14.1 -39 10.1 -43.5Q6.1 -47.9 6.1 -54Q6.1 -59.7 9.7 -64.2Q13.3 -68.6 19.6 -71.2Q25.9 -73.7 33.9 -73.7Q41.9 -73.7 48.3 -71.2Q54.6 -68.6 58.2 -64.1Q61.8 -59.7 61.8 -54Q61.8 -47.9 57.7 -43.5Q53.7 -39 47.6 -37.9V-37.4Q52.2 -36.7 56.1 -34.2Q59.9 -31.7 62.2 -28Q64.5 -24.2 64.5 -19.7Q64.5 -13.9 60.5 -9.2Q56.5 -4.5 49.6 -1.8Q42.7 1 33.9 1ZM33.9 -12.6Q36.7 -12.6 38.9 -13.7Q41.1 -14.9 42.3 -16.9Q43.6 -18.9 43.6 -21.5Q43.6 -24 42.3 -25.9Q41.1 -27.8 38.9 -29Q36.7 -30.1 33.9 -30.1Q31.2 -30.1 29 -29Q26.8 -27.9 25.6 -26Q24.3 -24 24.3 -21.5Q24.3 -18.9 25.6 -16.9Q26.8 -14.9 29 -13.8Q31.2 -12.6 33.9 -12.6ZM33.9 -43.8Q36.4 -43.8 38.3 -44.8Q40.2 -45.8 41.4 -47.6Q42.5 -49.4 42.5 -51.7Q42.5 -54 41.4 -55.7Q40.2 -57.5 38.3 -58.5Q36.4 -59.5 33.9 -59.5Q31.4 -59.5 29.5 -58.5Q27.6 -57.5 26.5 -55.7Q25.4 -54 25.4 -51.7Q25.4 -49.4 26.5 -47.6Q27.6 -45.8 29.5 -44.8Q31.4 -43.8 33.9 -43.8Z"),
    "9": (67.5, "M32.4 1.2Q24.4 1.2 18.3 -2Q12.2 -5.1 8.5 -10.4Q4.9 -15.6 4.3 -21.8H23.7Q24.4 -18.7 26.9 -17.1Q29.3 -15.6 32.4 -15.6Q36.6 -15.6 39.2 -18.1Q41.9 -20.6 43.2 -25Q44.4 -29.5 44.4 -35.4H44Q42.7 -32 39.9 -29.6Q37.1 -27.2 33.3 -26Q29.6 -24.7 25.5 -24.7Q18.9 -24.7 13.9 -27.7Q8.9 -30.7 6.2 -35.9Q3.4 -41.1 3.4 -47.8Q3.4 -55.6 7.1 -61.5Q10.8 -67.4 17.4 -70.7Q24 -73.9 32.5 -73.9Q38.9 -73.9 44.6 -71.9Q50.3 -69.9 54.7 -65.5Q59 -61.1 61.5 -54.1Q64.1 -47.1 64.1 -37.2Q64.1 -28.4 61.8 -21.3Q59.6 -14.2 55.4 -9.2Q51.2 -4.2 45.4 -1.5Q39.6 1.2 32.4 1.2ZM32.7 -38.1Q34.9 -38.1 36.7 -38.9Q38.6 -39.6 39.9 -41Q41.3 -42.4 42 -44.3Q42.8 -46.2 42.8 -48.4Q42.8 -51.4 41.5 -53.8Q40.2 -56.1 37.9 -57.4Q35.6 -58.8 32.7 -58.8Q29.8 -58.8 27.5 -57.4Q25.2 -56.1 23.9 -53.8Q22.6 -51.4 22.6 -48.4Q22.6 -45.5 23.9 -43.1Q25.2 -40.8 27.5 -39.4Q29.8 -38.1 32.7 -38.1Z"),
    ".": (37.3, "M18.7 1.2Q14.4 1.2 11.5 -1.7Q8.6 -4.5 8.6 -8.7Q8.6 -13 11.5 -15.8Q14.4 -18.7 18.7 -18.7Q22.9 -18.7 25.8 -15.8Q28.7 -13 28.7 -8.7Q28.7 -4.5 25.8 -1.7Q22.9 1.2 18.7 1.2Z"),
}
# fmt: on


def card(version, picture):
    """A release's picture with its number under it, as one drawing that needs no other file: GitHub shows no more than that."""
    x, shapes = 0, ""
    for i, c in enumerate(version + "."):
        wide, shape = DIGITS[c]
        # The last one is the full stop that ends every title of the release notes.
        color = ' fill="#ff4f2b"' if i == len(version) else ""
        shapes += f'<path transform="translate({x:.1f})"{color} d="{shape}"/>'
        x += wide - 5.5
    kind = {".png": "png", ".webp": "webp"}.get(picture.suffix, "jpeg")
    data = base64.b64encode(picture.read_bytes()).decode()
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 520">'
        '<clipPath id="a"><rect width="640" height="520" rx="24"/></clipPath><g clip-path="url(#a)">'
        '<rect width="640" height="520" fill="#f3ede2"/>'
        f'<image width="640" height="360" preserveAspectRatio="xMidYMid slice" href="data:image/{kind};base64,{data}"/>'
        f'<g fill="#141414" transform="translate(30 486) scale(1.4)">{shapes}</g></g></svg>\n'
    )


def write_newest(site):
    """notes/newest/1.svg to 3.svg, cards of the newest releases with notes, and notes/newest/1/ to 3/, which lead to them.
    The README shows these, so it has the newest three with no change to it or its translations."""
    for i, version in enumerate(newest_notes(site), 1):
        head = Head(site, f"notes/{version}")
        (site / "notes/newest" / str(i)).mkdir(parents=True, exist_ok=True)
        (site / f"notes/newest/{i}.svg").write_text(card(version, site / head.picture), encoding="utf-8", newline="\n")
        send_on(site, f"notes/newest/{i}", version, f"../../{version}/", "This page leads to")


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
    """The links in the pages' menus, and on the front page and the lists, that lead nowhere on the site."""
    out = []
    for page in pages_of(site):
        file = site / page
        text = file.read_bytes()
        if page not in ("index.html", "notes/index.html", "films/index.html"):
            text = text[text.index(START.encode()) : text.index(END.encode())]
        for link in re.findall(r'(?:href|src|poster)="([^"#]+)(?:#[^"]*)?"', text.decode()):
            path = link.partition("?")[0]
            to = file.parent / path
            if "://" not in link and not (to / "index.html" if path.endswith("/") else to).is_file():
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
    write_newest(site)
    for file in site.glob("notes/*/index.html"):
        if file.parent.name[0].isdigit() and file.parent.name not in MOVED:
            link_titles(site, file.relative_to(site))
    pages = pages_of(site)
    for page in pages:
        add_menu(site, page)
    if wrong := broken(site):
        sys.exit("the site's menu has problems:\n" + "\n".join(wrong))
    print(f"{site}: the menu is on {len(pages)} pages, and its {len(items_of(site))} links work")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(*sys.argv[1:])
