#!/usr/bin/env python3
"""The film about how Ruin works is on the site twice: at film/ as the newest release plays it, and at film/main/ as main does.

    python3 scripts/film.py    # the newest release's tag, whose player Pages builds for film/

Each is the film, its player and Ruin from that commit, so what visitors get has been through a release's checks. This is how
to change from one to the other, which scripts/menu.py puts on both pages: a list at the end of the site's menu, and the same
two on a right click on the film. Either opens the other page where this one is in the film.
"""
import html

# Where the two are, and what each folder's version.txt says: 0.222.0, and main's commit.
PAGES = ("film/index.html", "film/main/index.html")
STYLE = """
#site-menu #film-version {
  flex: none; align-self: center; height: 28px; margin: 0 12px 0 auto; padding: 0 26px 0 10px; border: 1px solid #666; border-radius: 6px;
  background: #141414 url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='10' height='6'%3E%3Cpath d='M1 1l4 4 4-4' fill='none' stroke='%23f3ede2' stroke-width='1.6'/%3E%3C/svg%3E") no-repeat right 9px center;
  line-height: 26px; cursor: pointer; color-scheme: dark;
}
#site-menu #film-version:hover { background-color: #333 }
#site-menu #film-version:focus-visible { outline: 2px solid #ffc531; outline-offset: 1px }
#film-versions {
  position: fixed; inset: auto; margin: 0; padding: 6px; border: 1px solid #555; border-radius: 8px; background: #141414; color: #f3ede2;
  box-shadow: 0 8px 24px #0008; font: 600 14px/1.4 system-ui, -apple-system, "Segoe UI", sans-serif;
}
#film-versions button { all: unset; display: block; box-sizing: border-box; width: 100%; padding: 7px 16px 7px 30px; border-radius: 4px; cursor: pointer; white-space: nowrap }
#film-versions button:hover, #film-versions button:focus-visible { background: #333 }
#film-versions [aria-checked=true]::before { content: "✓"; float: left; margin-left: -20px; color: #ff4f2b }
#film-versions small { color: #c9c1b3; font: inherit; font-weight: 400 }
/* Safari zooms in on a list with smaller letters. */
@media (max-width: 980px) { #site-menu #film-version { font-size: 16px } }
"""
SCRIPT = """
{
  const list = document.getElementById("film-version"), menu = document.getElementById("film-versions"), here = list.value;
  const choices = [...menu.children];
  // The other page opens at the same moment of the film. The language is kept by the player.
  const open = (to) => {
    if (to === here) return;
    const at = globalThis.player?.time?.() ?? 0;
    location.href = to + (at >= 1 ? `#${at.toFixed(1)}` : "");
  };
  list.addEventListener("change", () => open(list.value));
  // Back to this page, as it was left.
  addEventListener("pageshow", () => { list.value = here; });
  const close = () => { if (menu.matches(":popover-open")) menu.hidePopover(); };
  document.getElementById("player").addEventListener("contextmenu", (e) => {
    // A finger that rests on the film's bar is looking for a moment.
    if (e.pointerType === "touch") return;
    e.preventDefault();
    close();
    menu.showPopover();
    menu.style.left = `${Math.max(0, Math.min(e.clientX, innerWidth - menu.offsetWidth))}px`;
    menu.style.top = `${Math.max(0, Math.min(e.clientY, innerHeight - menu.offsetHeight))}px`;
    choices[0].focus();
  });
  for (const choice of choices) choice.addEventListener("click", () => (close(), open(choice.value)));
  // The player takes the keys pressed anywhere in the window, but not these.
  menu.addEventListener("keydown", (e) => {
    e.stopPropagation();
    if (e.key === "Escape" || e.key === "Tab") close();
    if (e.key === "ArrowDown" || e.key === "ArrowUp") choices[1 - choices.indexOf(document.activeElement)]?.focus();
  });
  // A press beside the menu closes it, and doesn't press what's there too.
  let beside = false;
  for (const name of ["pointerdown", "pointerup", "click"]) {
    addEventListener(name, (e) => {
      if (name === "pointerdown") beside = menu.matches(":popover-open") && !menu.contains(e.target);
      if (!beside) return;
      e.stopPropagation();
      close();
    }, true);
  }
}
"""


def switch(site, page):
    """What the menu of this page has of it: something inside, something after it. Nothing where there's no second film."""
    if page not in PAGES or not all((site / p).is_file() for p in PAGES):
        return "", ""
    release, main = (html.escape((site / p).with_name("version.txt").read_text(encoding="utf-8").strip()) for p in PAGES)
    names = [f"Ruin {release}", "Ruin main"]
    more = ["the newest release", f"at {main}"]
    # From this page to each, and which this is.
    ways = [("./", "main/"), ("../", "./")][PAGES.index(page)]
    chosen = [p == page for p in PAGES]
    options = "".join(f'<option value="{w}"{" selected" if c else ""}>{n}</option>' for w, n, c in zip(ways, names, chosen))
    items = "".join(
        f'<button type="button" role="menuitemradio" value="{w}" aria-checked="{str(c).lower()}">{n} <small>{m}</small></button>'
        for w, n, m, c in zip(ways, names, more, chosen)
    )
    return (
        f'<select id="film-version" aria-label="The Ruin that plays the film" title="The Ruin that plays the film">{options}</select>\n',
        f'<style>{STYLE}</style>\n<div id="film-versions" lang="en" dir="ltr" popover="manual" role="menu" aria-label="The Ruin that plays the film">{items}</div>\n'
        # The player is further down in the page.
        f'<script>document.addEventListener("DOMContentLoaded", () => {SCRIPT.strip()});</script>\n',
    )


if __name__ == "__main__":
    import fetch, site_docs

    print("v" + site_docs.newest(fetch.fetch(site_docs.INDEX, "ruin-site-film").decode().strip()))
