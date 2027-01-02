#!/usr/bin/env python3
"""Lists the shortcuts Ruin's code admits to, with where each is and how old.

A known shortcut, or code that's only there for a while, says so in a comment of this form (AGENTS.md, "Code"):

    // DEBT(until winit 0.31): the sample opens its window itself, as winit can't on HarmonyOS yet.

In the parentheses is what has to happen before it can go, and after them what the shortcut is. Beside those the list has
what tends to hide one: TODO, FIXME, HACK and XXX in comments, `todo!()` and its like, tests that are skipped, checks whose
failure is let through, and silenced warnings.

    python scripts/debt.py                # print the list
    python scripts/debt.py --site FOLDER  # write it as FOLDER/tech-debt/index.html, and as debt.json beside that

Pages does the second on each push to main (https://azazel-labs.github.io/Ruin/tech-debt/), so the list is never committed.
The page was at debt/ once, which leads there. It says what's there and fails on none of it. A line's age is from `git blame`,
which needs the repository's whole history.
"""
import argparse, bisect, collections, concurrent.futures, datetime, html, json, os, pathlib, re, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
GITHUB = "https://github.com/Azazel-Labs/Ruin"

# How each language writes strings (left alone, as what's in one isn't a comment) and comments.
SLASHES = r"//[^\n]*|/\*.*?\*/"
QUOTED = r'"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])*\''
LANGUAGES = {
    "rust": (r'\b(?:b|c)?r(?P<h>#*)".*?"(?P=h)|"(?:\\.|[^"\\])*"|\'(?:\\[^\n]|[^\'\\\n])[^\'\n]{0,8}?\'(?!\w)', SLASHES),
    "c": (r'"""+.*?"""+|@"(?:[^"]|"")*"|' + QUOTED, SLASHES),
    "script": (r"`(?:\\.|[^`\\])*`|" + QUOTED, SLASHES),
    "css": (QUOTED, r"/\*.*?\*/"),
    "python": (r'"""(?:\\.|[^\\])*?"""|\'\'\'(?:\\.|[^\\])*?\'\'\'|' + QUOTED, r"#[^\n]*"),
    "hash": (None, r"(?:(?<=\s)|(?<![^\n]))#[^\n]*"),
    "lua": (QUOTED, r"--\[\[.*?\]\]|--[^\n]*"),
    "html": (None, r"<!--.*?-->"),
}
KINDS = {
    ".rs": "rust", ".js": "script", ".mjs": "script", ".cjs": "script", ".css": "css", ".py": "python", ".gd": "python",
    ".sh": "hash", ".toml": "hash", ".yml": "hash", ".yaml": "hash", ".lua": "lua", ".html": "html",
    **dict.fromkeys(
        ".c .h .cpp .hpp .cs .m .mm .swift .java .kt .wgsl .hlsl .hlsli .glsl .slang .shader .cginc .usf .ush .rhai .rnx .gradle .kts".split(), "c"
    ),
}  # fmt: skip
SYNTAX = {
    kind: re.compile((f"(?P<string>{string})|" if string else "") + f"(?P<comment>{comment})", re.S)
    for kind, (string, comment) in LANGUAGES.items()
}

# This script and its test write the marks they look for, and conform/ has other people's test pages.
SKIPPED = ("scripts/debt.py", "scripts/test_debt.py", "conform/pages/", "conform/wpt/")

MARK = re.compile(r"(?:^|(?<=\s))DEBT(?=\s*[(:])|^DEBT\b")
FORM = re.compile(r"DEBT\(until (?P<until>\S(?:[^()]|\([^()]*\))*)\): (?P<what>\S.*)", re.S)
OLD = re.compile(r"\b(?:TODO|FIXME|HACK|XXX)\b")
UNFINISHED = re.compile(r"\b(?:todo|unimplemented)!\s*[(\[{]|\braise NotImplementedError\b|\bnew NotImplementedException\b")
SKIPS = re.compile(r"@unittest\.skip\w*\([^\n]*|\b(?:test|it|describe)\.skip\(|\[Ignore\b[^\n]*")
SILENCED = {
    "comment": re.compile(r"\b(?:noqa\b.*|type: ignore.*|shellcheck disable=.*|eslint-disable.*|@ts-(?:ignore|expect-error).*|NOLINT.*)"),
    "c": re.compile(r"#\s*pragma (?:(?:GCC|clang) diagnostic ignored[^\n]*|warning\s*(?:disable|\(\s*disable)[^\n]*)|\[\w*SuppressMessage\([^\n]*"),
    "toml": re.compile(r'^[\w:-]+\s*=\s*(?:"allow"|\{[^}\n]*level\s*=\s*"allow")[^\n]*', re.M),
}

SECTIONS = {
    "debt": ("Tech debt", "Marked <code>DEBT(until …)</code> in the code, with what has to happen before each can go."),
    "old": ("TODO and FIXME", "Notes of the older kind, which don't say when they're due. Most came with the layout code that began as a copy of Taffy."),
    "unfinished": ("Unfinished code", "<code>todo!()</code>, <code>unimplemented!()</code> and the like, which stop the program when reached."),
    "skipped": ("Skipped tests, and failures let through", "Tests that only run when asked for, and steps on GitHub whose failure doesn't count."),
    "silenced": ("Silenced warnings", "Where the code tells a checker to say nothing."),
}

Found = collections.namedtuple("Found", "section line what until")


def split(text, kind):
    """The comments in `text`, as (offset, comment), and `text` with its comments and strings blanked out."""
    comments = []

    def blank(match):
        if match.lastgroup == "comment" or match.group("comment"):
            comments.append((match.start(), match.group()))
        return re.sub(r"[^\n]", " ", match.group())

    return comments, SYNTAX[kind].sub(blank, text)


def paragraphs(text, comments):
    """Each comment as (offset, what it says), those on lines of their own that follow each other as one, and a new one
    after an empty line or before a mark."""
    out, end = [], None
    for at, comment in comments:
        start = text.rfind("\n", 0, at) + 1
        alone = not text[start:at].strip()
        follows = alone and end is not None and not text[end:at].strip() and text.count("\n", end, at) == 1
        for i, line in enumerate(comment.split("\n")):
            said = re.sub(r"^\s*(?://[/!]?|/\*[*!]?|\*(?!/)|#+|--(?:\[\[)?|<!--)?\s?|\s*(?:\*/|-->|\]\])?\s*$", "", line).strip()
            here = at + sum(len(l) + 1 for l in comment.split("\n")[:i])
            if out and said and out[-1][1] and (follows or i) and not MARK.match(said) and not OLD.match(said):
                out[-1][1] += " " + said
            else:
                out.append([here, said])
        end = at + len(comment) if alone else None
    return [(at, said) for at, said in out if said]


def enclosed(code, opening):
    """Where each match of `opening` starts, and where the bracket it ends with closes."""
    for match in re.finditer(opening, code):
        depth = 0
        for bracket in re.compile(r"[(\[{]|[)\]}]").finditer(code, match.end() - 1):
            depth += 1 if bracket.group() in "([{" else -1
            if not depth:
                yield match.start(), bracket.end()
                break


def look(name, text):
    """What's in the file `name`, which holds `text`."""
    kind = KINDS[pathlib.PurePosixPath(name).suffix]
    comments, code = split(text, kind)
    starts = [0] + [m.end() for m in re.finditer("\n", text)]
    out = []

    def add(section, at, what, until=None):
        out.append(Found(section, bisect.bisect_right(starts, at), " ".join(what.split()), until))

    def whole_line(at):
        return text[text.rfind("\n", 0, at) + 1 :].split("\n", 1)[0].strip()

    for at, said in paragraphs(text, comments):
        if mark := MARK.search(said):
            form = FORM.match(said, mark.start())
            add("debt", at, form["what"] if form else said[mark.start() :], " ".join(form["until"].split()) if form else None)
        elif old := OLD.search(said):
            add("old", at, said[old.start() :])
    for at, comment in comments:
        if silenced := SILENCED["comment"].search(comment):
            add("silenced", at + silenced.start(), silenced.group())
    # Code that's quoted, for a macro or a test to read, never runs.
    quoted = list(enclosed(code, r"\b(?:parse_)?quote(?:_spanned)?!\s*[(\[{]")) if kind == "rust" else []
    for match in UNFINISHED.finditer(code):
        if not any(start < match.start() < end for start, end in quoted):
            add("unfinished", match.start(), whole_line(match.start()))
    if kind == "rust":
        for start, end in enclosed(code, r"#!?\["):
            attribute, written = code[start:end], text[start:end]
            if re.match(r"#\[\s*(?:cfg_attr\(.*,\s*)?ignore\b", attribute, re.S):
                why = re.search(r'ignore\s*=\s*"([^"]*)"', written)
                add("skipped", start, why[1] if why else "no reason given")
            for lints in re.finditer(r"\b(?:allow|expect)\(([^()]*)\)", attribute):
                why = re.search(r'reason\s*=\s*"([^"]*)"', written[lints.start() : lints.end()])
                names = [n.strip() for n in lints[1].split(",") if n.strip() and "=" not in n]
                add("silenced", start + lints.start(), ", ".join(names) + (f": {why[1]}" if why else ""))
    else:
        for match in SKIPS.finditer(code):
            add("skipped", match.start(), whole_line(match.start()))
    if kind == "c":
        for match in SILENCED["c"].finditer(code):
            add("silenced", match.start(), whole_line(match.start()))
    if name.endswith("Cargo.toml"):
        for match in SILENCED["toml"].finditer(code):
            add("silenced", match.start(), match.group())
    if name.startswith(".github/workflows/"):
        for match in re.finditer(r"^[ -]*continue-on-error:[ ]*(?!false)\S[^\n]*", code, re.M):
            add("skipped", match.start(), step(text, match.start()))
    return out


def step(text, at):
    """What a workflow's `continue-on-error` at `at` is about: its step's name, or its job's."""
    before = text[:at].split("\n")
    line = text[at:].split("\n", 1)[0]
    indent = len(line) - len(line.lstrip(" -"))
    if indent <= 4:
        job = next((l.strip(" :") for l in reversed(before) if re.match(r"  [\w-]+:\s*$", l)), "a job")
        return f"the job {job}: {line.strip()}"
    lines, i = text.split("\n"), len(before) - 1
    while i and not lines[i].lstrip().startswith("- "):
        i -= 1
    return f"{lines[i].strip().removeprefix('- ').removeprefix('name: ')}: {line.strip(' -')}"


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def dates(name, lines):
    """When each of `lines` of the file `name` was written, as a time, or None for one that isn't committed."""
    ranges = [f"-L{n},{n}" for n in sorted(set(lines))]
    out, line, commit, times = {}, None, None, {}
    for row in git("blame", "--porcelain", "-w", "-M", *ranges, "--", name).split("\n"):
        if head := re.match(r"([0-9a-f]{40}) \d+ (\d+)", row):
            commit, line = head[1], int(head[2])
        elif row.startswith("author-time "):
            times[commit] = int(row.split()[1])
        elif row.startswith("\t"):
            out[line] = times[commit] if commit.strip("0") else None
    return out


def cut_short():
    """Whether this commit's own history is missing its start. Git calls a clone shallow for any branch that was fetched so,
    as the films are where Pages builds the site, and those don't matter here."""
    ends = ROOT / git("rev-parse", "--git-path", "shallow").strip()
    return ends.is_file() and not set(ends.read_text().split()).isdisjoint(git("rev-list", "HEAD").split())


def collect():
    """Everything found, as dictionaries, the oldest first."""
    if cut_short():
        sys.exit("this clone has only part of the history, so no line's age is known: run `git fetch --unshallow`")
    found = {}
    for name in git("ls-files", "-z").split("\0"):
        file = ROOT / name
        if pathlib.PurePosixPath(name).suffix in KINDS and not name.startswith(SKIPPED) and file.is_file():
            if here := look(name, file.read_text(encoding="utf-8", errors="replace")):
                found[name] = here
    with concurrent.futures.ThreadPoolExecutor(min(16, os.cpu_count() or 1)) as pool:
        written = dict(zip(found, pool.map(lambda name: dates(name, [f.line for f in found[name]]), found)))
    items = [{"file": name, **f._asdict(), "written": written[name].get(f.line)} for name in found for f in found[name]]
    return sorted(items, key=lambda i: (list(SECTIONS).index(i["section"]), i["written"] or float("inf"), i["file"], i["line"]))


def age(written, now):
    if written is None:
        return "not committed"
    days = max(0, int((now - written) // 86400))
    return "today" if not days else f"{days} day{'s' * (days != 1)}"


def told(items, now):
    """The list as text."""
    out = []
    for section, (title, _) in SECTIONS.items():
        here = [i for i in items if i["section"] == section]
        out.append(f"{title}: {len(here)}")
        for i in here:
            until = f" (until {i['until']})" if i["until"] else " (doesn't say until when)" if section == "debt" else ""
            out.append(f"  {i['file']}:{i['line']}  {age(i['written'], now)}  {i['what']}{until}")
        out.append("")
    return "\n".join(out)


def rows(items, commit, now):
    out = []
    for i in items:
        link = f"{GITHUB}/blob/{commit}/{i['file']}#L{i['line']}"
        until = ""
        if i["section"] == "debt":
            until = f"<td>{html.escape(i['until']) if i['until'] else '<b>It doesn’t say</b>'}</td>"
        out.append(
            f"<tr><td>{html.escape(i['what'])}</td>{until}"
            f'<td class="where"><a href="{html.escape(link)}">{html.escape(i["file"])}:{i["line"]}</a></td><td class="age">{age(i["written"], now)}</td></tr>'
        )
    until = "<th>Until</th>" if items[0]["section"] == "debt" else ""
    return f'<div class="scroll"><table><tr><th>What</th>{until}<th>Where</th><th>Age</th></tr>\n' + "\n".join(out) + "\n</table></div>"


def page(items, commit, now):
    """The list as a web page."""
    day = datetime.datetime.fromtimestamp(now, datetime.timezone.utc).strftime("%B %d, %Y").replace(" 0", " ")
    counts, body = [], []
    for section, (title, about) in SECTIONS.items():
        here = [i for i in items if i["section"] == section]
        counts.append(f'<li><a href="#{section}"><b>{len(here)}</b> {title}</a></li>')
        body.append(f'<h2 id="{section}">{title} <span>{len(here)}</span></h2>\n<p>{about}</p>')
        if not here:
            body.append("<p>None.</p>")
        elif section == "silenced":
            # Most say the same few things, so they're told by what they silence, the most common first.
            kinds = collections.defaultdict(list)
            for i in here:
                kinds[re.split(r"(?<!noqa)(?<!ignore): | # ", i["what"])[0]].append(i)
            for what, some in sorted(kinds.items(), key=lambda k: (-len(k[1]), k[0])):
                body.append(f"<details><summary>{html.escape(what)} <span>{len(some)}</span></summary>{rows(some, commit, now)}</details>")
        else:
            body.append(rows(here, commit, now))
    return PAGE.format(
        counts="\n".join(counts), body="\n".join(body), day=day, commit=commit[:8], commit_link=f"{GITHUB}/commit/{commit}", github=GITHUB
    )


PAGE = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Tech debt in Ruin's code</title>
<style>
  :root {{ color-scheme: light dark; --plane: #f9f9f9; --surface: #ffffff; --ink: #191919; --ink-2: #666666; --grid: #e7e7e7; --accent: #1f6dc4; }}
  @media (prefers-color-scheme: dark) {{
    :root {{ --plane: #0b0b0b; --surface: #191919; --ink: #efefef; --ink-2: #9c9c9c; --grid: #303030; --accent: #5aa5f5; }}
  }}
  * {{ box-sizing: border-box; }}
  body {{ margin: 0; background: var(--plane); color: var(--ink); font: 14px/1.5 system-ui, -apple-system, "Segoe UI", sans-serif; }}
  main {{ max-width: 1280px; margin: 0 auto; padding: 24px 20px 64px; }}
  h1 {{ font-size: 22px; margin: 0 0 4px; }}
  h2 {{ font-size: 17px; margin: 36px 0 4px; }}
  h2 span, summary span {{ color: var(--ink-2); font-weight: 400; margin-left: 4px; }}
  p {{ margin: 6px 0 10px; max-width: 80ch; color: var(--ink-2); }}
  a {{ color: var(--accent); }}
  ul {{ display: flex; flex-wrap: wrap; gap: 8px; margin: 18px 0; padding: 0; list-style: none; }}
  li a {{ display: block; padding: 8px 12px; background: var(--surface); border-radius: 8px; color: var(--ink); text-decoration: none; }}
  li a:hover {{ color: var(--accent); }}
  .scroll {{ overflow-x: auto; background: var(--surface); border-radius: 8px; padding: 4px 8px; }}
  table {{ border-collapse: collapse; width: 100%; }}
  th, td {{ text-align: left; vertical-align: top; padding: 6px 8px; border-bottom: 1px solid var(--grid); min-width: 9em; }}
  tr:last-child td {{ border-bottom: 0; }}
  th {{ color: var(--ink-2); font-weight: 600; }}
  .where {{ overflow-wrap: anywhere; min-width: 16em; }}
  .age {{ white-space: nowrap; min-width: 0; }}
  details {{ margin: 4px 0; }}
  summary {{ cursor: pointer; padding: 4px 0; overflow-wrap: anywhere; }}
</style>
</head>
<body>
<main>
<h1>Tech debt in Ruin's code</h1>
<p>What the code itself says is temporary, unfinished or switched off, read from <a href="{commit_link}">{commit}</a> on {day}.
It's made again on each push to main, and is also here <a href="debt.json">as JSON</a>. What Ruin doesn't support of CSS is
<a href="../conform/">another list</a>.</p>
<ul>
{counts}
</ul>
{body}
</main>
</body>
</html>
"""

# At the page's old address, debt/. It keeps the part of the page that a link names.
MOVED = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Tech debt in Ruin's code</title>
<link rel="canonical" href="https://azazel-labs.github.io/Ruin/tech-debt/">
<script>location.replace("../tech-debt/" + location.search + location.hash)</script>
<meta name="viewport" content="width=device-width, initial-scale=1">
</head>
<body>
<p>This page is now at <a href="../tech-debt/">tech-debt/</a>.</p>
</body>
</html>
"""


def write(site, items, commit, now):
    """The list on the site, as a page and as JSON, and what leads there from its old address."""
    data = json.dumps({"commit": commit, "made": int(now), "items": items}, indent=1, ensure_ascii=False) + "\n"
    for name, text in [("tech-debt", page(items, commit, now)), ("debt", MOVED)]:
        folder = pathlib.Path(site, name)
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "index.html").write_text(text, encoding="utf-8", newline="\n")
        (folder / "debt.json").write_text(data, encoding="utf-8", newline="\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--site", metavar="FOLDER", help="write FOLDER/tech-debt/index.html and debt.json")
    args = parser.parse_args()
    items, now = collect(), datetime.datetime.now(datetime.timezone.utc).timestamp()
    if not args.site:
        sys.stdout.reconfigure(encoding="utf-8")
        print(told(items, now))
        return
    write(args.site, items, git("rev-parse", "HEAD").strip(), now)


if __name__ == "__main__":
    main()
