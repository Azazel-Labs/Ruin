"""Counts the ratings people send with the "Rate Ruin" form, and draws them for the README's "Tried by humans" table.

    ratings.py count ISSUES.json    prints the totals as JSON, from GitHub's list of the issues labeled `rating`
    ratings.py labels ISSUES.json   prints the labels to add to the issues and to remove: each one's place and stars
    ratings.py settled ISSUES.json  prints the numbers of the issues to close: counted, 3 stars or more, never closed
    ratings.py draw TOTALS OUT      writes the pictures of each place, light and dark, and a page of them as text
    ratings.py table                prints the README's table

.github/workflows/ratings.yml runs these. People type the issues, so nothing they wrote leaves this file: an answer is
compared with the form's own options, and what comes out is the names below and whole numbers.

An account counts once in each place, with its newest rating there. A rating counts for six months, as Ruin changes
quickly. Labeling an issue `invalid`, or deleting it, takes its rating out.

A place where Ruin has only run in an emulator, a simulator or a virtual machine says so in its picture, until the first
person rates it there.

The README's links never change, only its pictures do. So a place has two, side by side: its stars, which open its
reviews, and what asks for a rating, which opens the form. While nobody has rated a place, its stars are a blank pixel
and the other picture has all the room, so that what there is to click opens the form.
"""

import json
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
from urllib.parse import quote

REPO = "Azazel-Labs/Ruin"
IMAGES = f"https://raw.githubusercontent.com/{REPO}/ratings"
COUNTS_FOR = timedelta(days=183)

# Where Ruin runs today, in the groups of the README's "Why Ruin" and a few more: the name of each place's pictures, and
# the form's option. Add a place here and in the form, and paste what `ratings.py table` prints into the README.
GROUPS = {
    "🖥️ Computers": {
        "windows": "Windows",
        "macos": "macOS",
        "linux": "Linux",
        "linux-console": "Linux with no desktop",
        "steam-deck": "Steam Deck",
        "stream-deck": "Elgato Stream Deck",
    },
    "📱 Phones and tablets": {
        "android": "Android app",
        "ios": "iPhone or iPad app",
        "linux-phone": "Linux phone",
        "harmony": "HarmonyOS app",
    },
    "🌐 The web": {
        "web": "Browser on a computer",
        "web-phone": "Browser on a phone or tablet",
        "cloud-phone": "Cloud Phone",
    },
    "🎮 Game engines": {
        "unreal": "Unreal Engine",
        "unity": "Unity",
        "godot": "Godot",
        "bevy": "Bevy",
        "lumina": "Lumina",
        "macroquad": "macroquad",
        "c-api": "Your own engine",
    },
    "🧩 Other languages": {
        "python": "Python",
        "lua": "Lua or LÖVE",
        "csharp": "C# without an engine",
    },
    "🪟 In other programs": {
        "audio-plugin": "Audio plugin",
        "terminal": "Terminal",
        "obs": "Overlay in OBS",
    },
    "📺 TVs": {
        "tv": "Android TV or Google TV",
        "apple-tv": "Apple TV",
    },
    "📖 E-readers": {
        "ereader": "reMarkable or Kobo",
    },
    "⌚ Watches and cars": {
        "wear": "Wear OS watch",
        "apple-watch": "Apple Watch",
        "car": "Android Automotive car",
    },
    "🥽 Headsets": {
        "vr": "VR headset's browser",
        "vision-pro": "Apple Vision Pro",
    },
    "👓 Smart glasses": {
        "ray-ban-display": "Meta Ray-Ban Display",
        "even-g2": "Even Realities G2",
    },
    "👾 Handheld consoles": {
        "nds": "Nintendo DS",
        "3ds": "Nintendo 3DS",
        "vita": "PS Vita",
        "psp": "Sony PSP",
        "handheld": "Linux retro handheld",
    },
    "🕹️ Tiny things": {
        "embedded": "Embedded Linux device",
        "playdate": "Playdate",
        "gba": "Game Boy Advance",
        "analogue-pocket": "Analogue Pocket",
        "esp32": "ESP32",
        "pico": "Raspberry Pi Pico",
        "flipper": "Flipper Zero",
        "ti89": "TI-89",
        "numworks": "NumWorks",
        "pebble": "Pebble",
        "epaper": "Electronic paper",
    },
}
PLACES = {place: option for group in GROUPS.values() for place, option in group.items()}
# What the form called a place before, so that a rating sent then still counts.
OLD_OPTIONS = {"Web browser on a computer": "web", "Web browser on a phone or tablet": "web-phone",
               "A custom engine, through the C API": "c-api"}
OPTIONS = {option: place for place, option in PLACES.items()} | OLD_OPTIONS
# Where nobody has used Ruin on the real thing, as far as we know. The first rating of a place shows instead of this, so
# nothing here has to change for it. Take a place out once one of us has tried it.
UNTRIED = {"linux-console", "steam-deck", "stream-deck", "android", "ios", "linux-phone", "harmony", "tv", "apple-tv",
           "ereader", "wear", "apple-watch", "car", "vr", "vision-pro", "ray-ban-display", "even-g2", "nds", "3ds",
           "vita", "psp", "handheld", "cloud-phone", "embedded", "playdate", "gba", "analogue-pocket", "pico",
           "flipper", "ti89", "numworks", "pebble", "epaper"}
STARS = {
    "5 stars: great": 5,
    "4 stars: good, with rough edges": 4,
    "3 stars: OK": 3,
    "2 stars: frustrating": 2,
    "1 star: it didn't really work": 1,
}
# The labels an issue gets from its answers, so that GitHub's own list of issues is a list of a place's reviews. (It
# refuses a label like ★★★★☆.)
PLACE_LABEL = "tried: "
STAR_LABELS = {stars: option.split(":")[0] for option, stars in STARS.items()}
PLACE_QUESTION = "### Where did you use Ruin?"
STARS_QUESTION = "### How did it go?"

# Three places and a group's name fit the width of GitHub's page, or it would shrink the pictures.
WIDTH = 194
ACROSS = 3
STAR = "M8 .9l2.2 4.5 4.9.7-3.6 3.4.9 4.9L8 12.1l-4.4 2.3.9-4.9L.9 6.1l4.9-.7z"
# GitHub's own text, muted and link colors in each theme.
THEMES = {
    "": {"text": "#1f2328", "muted": "#59636e", "link": "#0969da", "full": "#bf8700", "empty": "#d1d9e0"},
    "-dark": {"text": "#f0f6fc", "muted": "#9198a1", "link": "#4493f8", "full": "#e3b341", "empty": "#3d444d"},
}


def answer(body):
    """The place and stars of an issue's text, or None when it isn't what the form writes."""
    lines = [line.strip() for line in (body or "").splitlines() if line.strip()][:4]
    if len(lines) < 4 or lines[0] != PLACE_QUESTION or lines[2] != STARS_QUESTION:
        return None
    place = OPTIONS.get(lines[1])
    stars = STARS.get(lines[3])
    return (place, stars) if place and stars else None


def ratings(issues):
    """Each issue that is a rating, with its place and stars, oldest first."""
    for issue in sorted(issues, key=lambda issue: issue["number"]):
        labels = {label["name"] for label in issue["labels"]}
        user = issue["user"]
        # A deleted account's issues all become one user's, "ghost", so they can't be told apart.
        if "pull_request" in issue or "rating" not in labels or "invalid" in labels:
            continue
        if not user or user["type"] != "User" or user["login"] == "ghost":
            continue
        if found := answer(issue["body"]):
            yield issue, *found


def count(issues, now):
    newest = {}
    for issue, place, stars in ratings(issues):
        newest[place, issue["user"]["id"]] = (stars, datetime.fromisoformat(issue["created_at"]))
    # `ever` counts the ratings that are too old to show as well.
    totals = {place: {"people": 0, "stars": 0, "ever": 0} for place in PLACES}
    for (place, _), (stars, sent) in newest.items():
        totals[place]["ever"] += 1
        if now - sent <= COUNTS_FOR:
            totals[place]["people"] += 1
            totals[place]["stars"] += stars
    return totals


def labels(issues):
    """What to change for each issue to have the labels of its answers alone: its number, `add` or `remove`, and one."""
    wanted = {issue["number"]: {PLACE_LABEL + PLACES[place], STAR_LABELS[stars]} for issue, place, stars in ratings(issues)}
    for issue in issues:
        has = {label["name"] for label in issue["labels"]}
        has = {label for label in has if label.startswith(PLACE_LABEL) or label in STAR_LABELS.values()}
        wants = wanted.get(issue["number"], set())
        yield from ((issue["number"], "add", label) for label in sorted(wants - has))
        yield from ((issue["number"], "remove", label) for label in sorted(has - wants))


def settled(issues):
    """A reopened issue has a state_reason, so one that somebody opened again isn't closed again."""
    return [issue["number"] for issue, _, stars in ratings(issues)
            if stars >= 3 and issue["state"] == "open" and issue["state_reason"] is None]


def checked(totals):
    """The totals, once they are nothing but known places and possible numbers."""
    if set(totals) != set(PLACES):
        raise ValueError("The totals don't list the places Ruin runs")
    for total in totals.values():
        people, stars, ever = total["people"], total["stars"], total["ever"]
        if any(type(number) is not int for number in (people, stars, ever)):
            raise ValueError("A total isn't a number")
        if not 0 <= people <= stars <= 5 * people or people > ever:
            raise ValueError("A total isn't a possible one")
    return {place: (totals[place]["people"], totals[place]["stars"], totals[place]["ever"]) for place in PLACES}


def short(people):
    return f"{people / 1000:.1f}k" if people >= 1000 else f"{people}"


def words(place, people, stars, ever):
    """The average, what's said beside it, and what asks for a rating when there's none."""
    if people:
        many = short(people)
        return f"{stars / people:.1f}", f"{many} {'person' if people == 1 else 'people'}", ""
    if ever:
        return "", "", "Rate it again"
    if place in UNTRIED:
        return "", "Not on a real one yet", "Got one?"
    return "", "", "Be the first"


def row_of_stars(average, theme, size=1):
    # The stars are 16 wide and 18 apart: whole ones and their gaps, then the part of the next.
    whole, part = divmod(average, 1)
    row = "".join(f'<path transform="translate({18 * i})" d="{STAR}"/>' for i in range(5))
    return (f'<clipPath id="c"><rect width="{whole * 18 + part * 16:.2f}" height="20"/></clipPath>'
            f'<g transform="translate(0 {10 - 8 * size:g}) scale({size})"><g fill="{theme["empty"]}">{row}</g>'
            f'<g fill="{theme["full"]}" clip-path="url(#c)">{row}</g></g>')


def bold(text, theme):
    return f'<tspan font-weight="600" fill="{theme["text"]}">{text}</tspan>'


def link(text, theme):
    return f'<tspan fill="{theme["link"]}">{text}</tspan>'


def svg(width, theme, drawn="", left=0, text=""):
    text = text and (
        f'<text x="{left}" y="15" font-size="13" fill="{theme["muted"]}" '
        f'font-family="-apple-system,BlinkMacSystemFont,\'Segoe UI\',\'Noto Sans\',Helvetica,Arial,sans-serif">{text}</text>')
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="20" viewBox="0 0 {width} 20">'
            f"{drawn}{text}</svg>\n")


def picture(place, people, stars, ever, theme):
    """All of it in one, for the READMEs from before December 30, 2026: those of older releases, and translations."""
    average, who, ask = words(place, people, stars, ever)
    text = " · ".join(part for part in [average and bold(average, theme), who, ask and link(ask, theme)] if part)
    # Empty stars would say that people rate it there, so a place that nobody has tried has none.
    if who and ask:
        return svg(WIDTH, theme, text=text)
    return svg(WIDTH, theme, row_of_stars(stars / people if people else 0, theme), 97, text)


def pictures(place, people, stars, ever, theme):
    """The two of a place: its stars, and what asks for a rating."""
    if people:
        average = stars / people
        said = f'{bold(f"{average:.1f}", theme)} {link(f"({short(people)})", theme)}'
        return svg(146, theme, row_of_stars(average, theme, .85), 80, said), svg(WIDTH - 146, theme, "", 4, link("Rate it", theme))
    if ever:
        return svg(100, theme, "", 0, link("Older reviews", theme)), svg(WIDTH - 100, theme, "", 4, link("Rate it again", theme))
    return svg(1, theme), picture(place, people, stars, ever, theme).replace(f'"{WIDTH}"', f'"{WIDTH - 1}"')


def reviews(place):
    """The address of a place's reviews, newest first."""
    query = f'is:issue label:rating label:"{PLACE_LABEL}{PLACES[place]}"'
    return f"https://github.com/{REPO}/issues?q={quote(query, safe='')}"


def form(place):
    # GitHub fills in the title, and the place where it lets a link choose a dropdown's option.
    option = PLACES[place]
    return (f"https://github.com/{REPO}/issues/new?template=rating.yml"
            f"&title={quote('Rating: ' + option)}&place={quote(option)}")


def draw(totals, out):
    out.mkdir(parents=True, exist_ok=True)
    page = ["# Tried by humans", "",
            f"What people think of Ruin, from [their ratings](https://github.com/{REPO}/issues?q=label%3Arating). The",
            "Ratings workflow (`.github/workflows/ratings.yml`) writes this branch, a single commit that is replaced each",
            "time, and the README on `main` shows its pictures. Nothing here is edited by hand.", "",
            "| Where | Average | From | |", "|---|---:|---|---|"]
    for place, total in checked(totals).items():
        for name, theme in THEMES.items():
            stars, rate = pictures(place, *total, theme)
            for part, drawn in {"": picture(place, *total, theme), "-stars": stars, "-rate": rate}.items():
                (out / f"{place}{part}{name}.svg").write_text(drawn, encoding="utf-8", newline="\n")
        average, who, ask = words(place, *total)
        people, _, ever = total
        if ever:
            who = f"[{who or 'Older reviews'}]({reviews(place)})"
        page.append(f"| {PLACES[place]} | {average} | {who} | [{ask or 'Rate it'}]({form(place)}) |")
    (out / "README.md").write_text("\n".join(page) + "\n", encoding="utf-8", newline="\n")


def table():
    """Three places to a line, each group on lines of its own. As names don't wrap, a phone scrolls the table: else it
    would shrink the pictures until nobody could read them. A place's name is alone on its line, which is
    how scripts/readme_languages.py finds the words to translate."""
    rows = ["<table>"]
    for group, places in GROUPS.items():
        places = list(places.items())
        lines = [places[at:at + ACROSS] for at in range(0, len(places), ACROSS)]
        for at, line in enumerate(lines):
            rows.append("<tr>")
            if at == 0:
                rows.append(f'<td rowspan="{len(lines)}"><b>{group}</b></td>')
            for place, option in line:
                # With nothing between the two pictures, as a blank one would leave a gap there.
                links = "".join(
                    f'<a href="{address.replace("&", "&amp;")}"><picture>'
                    f'<source media="(prefers-color-scheme: dark)" srcset="{image}-dark.svg">'
                    f'<img alt="{alt}" src="{image}.svg"></picture></a>'
                    for address, image, alt in [
                        (reviews(place), f"{IMAGES}/{place}-stars", f"Rating for {option}"),
                        (form(place), f"{IMAGES}/{place}-rate", "Rate it")])
                rows += [f"<td nowrap>{option}<br>", f"{links}</td>"]
            rows += ["<td></td>"] * (ACROSS - len(line)) + ["</tr>"]
    return "\n".join([*rows, "</table>"])


def main(args):
    match args:
        case ["count", issues]:
            print(json.dumps(count(json.loads(Path(issues).read_text("utf-8")), datetime.now(timezone.utc))))
        case ["labels", issues]:
            for change in labels(json.loads(Path(issues).read_text("utf-8"))):
                print(*change, sep="\t")
        case ["settled", issues]:
            print(*settled(json.loads(Path(issues).read_text("utf-8"))), sep="\n")
        case ["draw", totals, out]:
            draw(json.loads(totals), Path(out))
        case ["table"]:
            print(table())
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    main(sys.argv[1:])
