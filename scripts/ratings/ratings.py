"""Counts the ratings people send with the "Rate Ruin" form, and draws them for the README's "Tried by humans" table.

    ratings.py count ISSUES.json    prints the totals as JSON, from GitHub's list of the issues labeled `rating`
    ratings.py settled ISSUES.json  prints the numbers of the issues to close: counted, 3 stars or more, never closed
    ratings.py draw TOTALS OUT      writes a picture of each place's rating, light and dark, and a page of them as text
    ratings.py table                prints the README's table

.github/workflows/ratings.yml runs these. People type the issues, so nothing they wrote leaves this file: an answer is
compared with the form's own options, and what comes out is the names below and whole numbers.

An account counts once in each place, with its newest rating there. A rating counts for six months, as Ruin changes
quickly. Labeling an issue `invalid`, or deleting it, takes its rating out.
"""

import json
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
from urllib.parse import quote

REPO = "Azazel-Labs/Ruin"
COUNTS_FOR = timedelta(days=183)

# Where Ruin runs today: the name of its pictures, and the form's option. Add a place here and in the form, and paste
# what `ratings.py table` prints into the README.
PLACES = {
    "windows": "Windows",
    "macos": "macOS",
    "linux": "Linux",
    "web": "Web browser on a computer",
    "web-phone": "Web browser on a phone or tablet",
    "unreal": "Unreal Engine",
    "unity": "Unity",
    "godot": "Godot",
    "bevy": "Bevy",
    "lumina": "Lumina",
    "c-api": "A custom engine, through the C API",
    "embedded": "Embedded Linux device",
}
STARS = {
    "5 stars: great": 5,
    "4 stars: good, with rough edges": 4,
    "3 stars: OK": 3,
    "2 stars: frustrating": 2,
    "1 star: it didn't really work": 1,
}
PLACE_QUESTION = "### Where did you use Ruin?"
STARS_QUESTION = "### How did it go?"

STAR = "M8 .9l2.2 4.5 4.9.7-3.6 3.4.9 4.9L8 12.1l-4.4 2.3.9-4.9L.9 6.1l4.9-.7z"
# GitHub's own text and muted colors in each theme.
THEMES = {
    "": {"text": "#1f2328", "muted": "#59636e", "full": "#bf8700", "empty": "#d1d9e0"},
    "-dark": {"text": "#f0f6fc", "muted": "#9198a1", "full": "#e3b341", "empty": "#3d444d"},
}


def answer(body):
    """The place and stars of an issue's text, or None when it isn't what the form writes."""
    lines = [line.strip() for line in (body or "").splitlines() if line.strip()][:4]
    if len(lines) < 4 or lines[0] != PLACE_QUESTION or lines[2] != STARS_QUESTION:
        return None
    place = next((key for key, option in PLACES.items() if option == lines[1]), None)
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
    totals = {place: {"people": 0, "stars": 0} for place in PLACES}
    for (place, _), (stars, sent) in newest.items():
        if now - sent <= COUNTS_FOR:
            totals[place]["people"] += 1
            totals[place]["stars"] += stars
    return totals


def settled(issues):
    """A reopened issue has a state_reason, so one that somebody opened again isn't closed again."""
    return [issue["number"] for issue, _, stars in ratings(issues)
            if stars >= 3 and issue["state"] == "open" and issue["state_reason"] is None]


def checked(totals):
    """The totals, once they are nothing but known places and possible numbers."""
    if set(totals) != set(PLACES):
        raise ValueError("The totals don't list the places Ruin runs")
    for total in totals.values():
        people, stars = total["people"], total["stars"]
        if type(people) is not int or type(stars) is not int or not 0 <= people <= stars <= 5 * people:
            raise ValueError("A total isn't a possible one")
    return {place: (totals[place]["people"], totals[place]["stars"]) for place in PLACES}


def words(people, stars):
    if not people:
        return "", "Be the first"
    return f"{stars / people:.1f}", f"{people:,} {'person' if people == 1 else 'people'}"


def picture(people, stars, theme):
    average, who = words(people, stars)
    filled = 0
    if people:
        # The stars are 16 wide and 18 apart: whole ones and their gaps, then the part of the next.
        whole, part = divmod(stars / people, 1)
        filled = whole * 18 + part * 16
    row = "".join(f'<path transform="translate({18 * i})" d="{STAR}"/>' for i in range(5))
    text = (f'<tspan font-weight="600" fill="{theme["text"]}">{average}</tspan> · ' if people else "") + who
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="220" height="20" viewBox="0 0 220 20">'
        f'<clipPath id="c"><rect width="{filled:.2f}" height="20"/></clipPath>'
        f'<g transform="translate(0 2)"><g fill="{theme["empty"]}">{row}</g>'
        f'<g fill="{theme["full"]}" clip-path="url(#c)">{row}</g></g>'
        f'<text x="98" y="15" font-size="14" fill="{theme["muted"]}" '
        f'font-family="-apple-system,BlinkMacSystemFont,\'Segoe UI\',\'Noto Sans\',Helvetica,Arial,sans-serif">{text}</text>'
        f"</svg>\n")


def draw(totals, out):
    out.mkdir(parents=True, exist_ok=True)
    page = ["# Tried by humans", "",
            f"What people think of Ruin, from [their ratings](https://github.com/{REPO}/issues?q=label%3Arating). The",
            "Ratings workflow (`.github/workflows/ratings.yml`) writes this branch, a single commit that is replaced each",
            "time, and the README on `main` shows its pictures. Nothing here is edited by hand.", "",
            "| Where | Average | From |", "|---|---:|---|"]
    for place, (people, stars) in checked(totals).items():
        for name, theme in THEMES.items():
            (out / f"{place}{name}.svg").write_text(picture(people, stars, theme), encoding="utf-8", newline="\n")
        average, who = words(people, stars)
        page.append(f"| {PLACES[place]} | {average} | {who} |")
    (out / "README.md").write_text("\n".join(page) + "\n", encoding="utf-8", newline="\n")


def table():
    rows = ["| Where | What people think | |", "|---|---|---|"]
    for place, option in PLACES.items():
        # GitHub fills in the title, and the place where it lets a link choose a dropdown's option.
        form = (f"https://github.com/{REPO}/issues/new?template=rating.yml"
                f"&title={quote('Rating: ' + option)}&place={quote(option)}")
        image = f"https://raw.githubusercontent.com/{REPO}/ratings/{place}"
        rows.append(f'| {option} | <a href="{form.replace("&", "&amp;")}"><picture>'
                    f'<source media="(prefers-color-scheme: dark)" srcset="{image}-dark.svg">'
                    f'<img alt="Rating for {option}" src="{image}.svg"></picture></a> | [Rate&nbsp;it]({form}) |')
    return "\n".join(rows)


def main(args):
    match args:
        case ["count", issues]:
            print(json.dumps(count(json.loads(Path(issues).read_text("utf-8")), datetime.now(timezone.utc))))
        case ["settled", issues]:
            print(*settled(json.loads(Path(issues).read_text("utf-8"))), sep="\n")
        case ["draw", totals, out]:
            draw(json.loads(totals), Path(out))
        case ["table"]:
            print(table())
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
