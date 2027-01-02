#!/usr/bin/env python3
"""The notes in changes/: what each change means for someone using Ruin, which the next release's version and changelog
section are made of (changes/README.md, RELEASING.md).

    python scripts/changes.py                  # check the notes, and show the version and section they'd make
    python scripts/changes.py --rules          # write what the notes rename where `ruin upgrade` reads it
    python scripts/changes.py --cut            # write that release: the version, the lock files and CHANGELOG.md
    python scripts/changes.py --cut --patch    # the same for a stable/X.Y branch, whose releases are only patches
    python scripts/changes.py --cut 1.0.0      # as this version instead

scripts/gauntlet.py cuts each release on main, so nobody has to run --cut there. A note is in changes/ from the change
that brings it until the release after the one it's in: which notes are new is read from the tags. So a release that
didn't make it through is cut again, with whatever came since, under the same version.
"""
import contextlib, json, os, re, subprocess, sys, tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# How a change counts, in the order a section lists them. Anything new or breaking makes a minor version while Ruin is
# 0.x; fixes alone make a patch.
KINDS = ("breaking", "new", "fix")
NAME = re.compile(rf"([a-z0-9][a-z0-9.-]*)\.({'|'.join(KINDS)})\.md")
# `<!-- allow: pages -->` in a note: a careful check lets this change through (scripts/careful/common.py).
ALLOW = re.compile(r"<!--\s*allow:([^>]*?)-->")
# `<!-- upgrade: css property -ruin-old is -ruin-new -->` in a note: what `ruin upgrade` does about the change, or `none`
# and why. The command reads them from RULES, where each release has its section, and those of the next are under NEXT.
UPGRADE = re.compile(r"<!--\s*upgrade:(.*?)-->", re.S)
RULES = "crates/ruin/src/bin/ruin/upgrade/rules.txt"
NEXT = "next"
SECTION = re.compile(r"^## (\d+\.\d+\.\d+\S*)[^\n]*\n", re.M)


def key(version):
    return tuple(int(p) for p in re.match(r"v?(\d+)\.(\d+)\.(\d+)", version).groups())


def git(*args, root=ROOT):
    return subprocess.run(["git", "-C", root, *args], check=True, capture_output=True, encoding="utf-8").stdout


@contextlib.contextmanager
def checkout(sha, root=ROOT):
    """A worktree of `sha`'s own, for as long as it's needed."""
    with tempfile.TemporaryDirectory() as folder:
        tree = os.path.join(folder, "tree")
        git("worktree", "add", "--quiet", "--detach", tree, sha, root=root)
        try:
            yield tree
        finally:
            git("worktree", "remove", "--force", tree, root=root)


def shown(text):
    """A note without what's hidden in it."""
    return UPGRADE.sub("", ALLOW.sub("", text))


def upgrades(text):
    """What a note tells `ruin upgrade`: (its rules, why it has none)."""
    rules, why = [], []
    for found in UPGRADE.findall(text):
        rule = " ".join(found.split())
        none = re.fullmatch(r"none(?:, *(.*))?", rule)
        (why if none else rules).append((none[1] or "") if none else rule)
    return rules, why


def rules_of(notes):
    """The rules of `notes`, {name: text}, each once."""
    return list(dict.fromkeys(rule for name in sorted(notes) for rule in upgrades(notes[name])[0]))


def ruled(text, version, rules, drop=()):
    """`text`, the rules of each release, with those of `version` at the top, and without the sections `drop`."""
    head, *parts = re.split(r"^## (\S+)\n", text, flags=re.M)
    sections = [(v, b) for v, b in zip(parts[0::2], parts[1::2]) if v != version and v not in drop]
    if rules:
        sections.insert(0, (version, "".join(f"{rule}\n" for rule in rules)))
    return head + "".join(f"## {v}\n{b}" for v, b in sections)


def blocks(text):
    """`text`'s paragraphs and bullets: a bullet runs on over its indented lines."""
    out = []
    for part in re.split(r"\n\s*\n", shown(text).strip()):
        if part.startswith("- "):
            out += [item.rstrip() for item in re.split(r"\n(?=- )", part)]
        elif part.strip():
            out.append(part.strip())
    return out


def wrap(text, first="- ", rest="  ", width=118):
    """`text` as one bullet, its lines no longer than the changelog's."""
    lines, line = [], first
    for word in text.split():
        if len(line) + len(word) > width and line.strip("- "):
            lines.append(line.rstrip())
            line = rest
        line += word + " "
    return "\n".join([*lines, line.rstrip()])


def render(kind, text):
    """A note as what it adds to a section: (its headline paragraphs, its bullets)."""
    heads, items = [], []
    for block in blocks(text):
        if block.startswith("**"):
            heads.append(block)
            continue
        if not block.startswith("- "):
            if kind == "breaking" and not block.startswith("Breaking:"):
                block = "Breaking: " + block[0].lower() + block[1:] if not block.startswith("`") else "Breaking: " + block
            block = wrap(block)
        items.append(block)
    return heads, items


def problems(name, text):
    """What's wrong with the note file `name`, as sentences."""
    m = NAME.fullmatch(name)
    if not m:
        return [f"changes/{name}: name it what-changed.KIND.md, with KIND one of {', '.join(KINDS)}"]
    out = []
    if not blocks(text):
        out.append(f"changes/{name} says nothing")
    if re.search(r"^#", shown(text), re.M):
        out.append(f"changes/{name} has a heading: the release brings its own")
    items = render(m[2], text)[1]
    rules, why = upgrades(text)
    if m[2] == "breaking" and not rules and not any(why):
        out.append(f"changes/{name}: say what `ruin upgrade` does about it, as `<!-- upgrade: css property -ruin-old is -ruin-new -->`, "
                   "or why it can't, as `<!-- upgrade: none, a compiler finds it -->` (changes/README.md)")
    if m[2] == "breaking":
        if not any(item.startswith("- Breaking:") for item in items):
            out.append(f"changes/{name}: say what breaks and what to do instead in a `- Breaking: ...` line")
        elif not any("`" in item for item in items if item.startswith("- Breaking:")):
            out.append(f"changes/{name}: name what breaks in backticks, so CI can check it against the API")
    elif any(item.startswith("- Breaking:") for item in items):
        out.append(f"changes/{name} says something breaks: name it {m[1]}.breaking.md")
    return out


def section(notes):
    """The changelog section of `notes`, {name: text}: headlines first, then a list, what breaks first in each."""
    heads, items = [], []
    for kind in KINDS:
        for name in sorted(notes):
            if NAME.fullmatch(name)[2] == kind:
                h, i = render(kind, notes[name])
                heads += h
                items += i
    return "\n\n".join([*heads, "\n".join(items)] if items else heads) + "\n"


def allowed(notes):
    """What the notes say is known to cost more."""
    return {word for text in notes.values() for found in ALLOW.findall(text) for word in found.replace(",", " ").split()}


def next_version(newest, kinds):
    major, minor, patch = key(newest)
    if set(kinds) & {"breaking", "new"}:
        return f"{major}.{minor + 1}.0"
    return f"{major}.{minor}.{patch + 1}"


def changelog(text, version, body, missing=()):
    """`text`, CHANGELOG.md, with `version`'s section `body` at the top. `missing` are sections of releases made on a stable
    branch, as (version, body), which go in below. A section at the top newer than those was cut for a release that
    didn't make it, and is replaced."""
    head, *parts = SECTION.split(text)
    sections = [*zip(parts[0::2], parts[1::2])]
    released = {v for v, _ in missing}
    sections = [(v, b) for v, b in sections if v not in released and v != version]
    for v, b in missing:
        at = next((i for i, (other, _) in enumerate(sections) if key(other) < key(v)), len(sections))
        sections.insert(at, (v, b))
    return head + "".join(f"## {v}\n{b.rstrip()}\n\n" for v, b in [(version, "\n" + body), *sections]).rstrip() + "\n"


def bumped(text, old, new):
    """Cargo.toml with Ruin's version, and its crates' requirements on each other, moved from `old` to `new`."""
    pin = re.escape(old)
    text, n = re.subn(rf'(^\[workspace\.package\][^\[]*?^version = "){pin}"', rf'\g<1>{new}"', text, count=1, flags=re.M | re.S)
    if n != 1:
        sys.exit(f"Cargo.toml's [workspace.package] doesn't say version {old}")
    return re.sub(rf'^(.*path = .*version = "=?){pin}"', rf'\g<1>{new}"', text, flags=re.M)


def required(text, old, new):
    """An engine integration's Cargo.toml, which asks crates.io for Ruin, asking for `new` rather than `old`."""
    return re.sub(rf'^(ruin = \{{ version = "=?){re.escape(old)}"', rf'\g<1>{new}"', text, flags=re.M)


def relocked(text, crates, old, new):
    """A Cargo.lock with Ruin's own `crates` moved from `old` to `new`: they have no source, as they're found by path."""
    def one(m):
        block = m.group(0)
        name = re.search(r'^name = "([^"]+)"', block, re.M).group(1)
        if name in crates and "\nsource = " not in block:
            block = block.replace(f'\nversion = "{old}"', f'\nversion = "{new}"', 1)
        # A dependency has its version beside it where the file has two crates of the name.
        return re.sub(rf'^( "({"|".join(map(re.escape, crates))})) {re.escape(old)}",', rf'\1 {new}",', block, flags=re.M)

    return re.sub(r"^\[\[package\]\]\n(?:.+\n)*", one, text, flags=re.M)


# In a note, "`A` and `paint::B` gain the fields `c` and `d`, and `E` gains `f`": the types, and the first thing they gain.
TYPE = r"`(?:\w+::)*[A-Z]\w*`"
GAINS = re.compile(rf"({TYPE}(?:(?:, and|,| and) {TYPE})*)(?: in `[\w:]+`)?(?: there)?(?: also)? gains? (?:the (?:field|variant)s? )?(`\w+`)")
# And the rest of what they gain, right after it. What's followed by a word is where the sentence goes on.
MORE = re.compile(r"(?:, and|,| and) (`\w+`)(?=[.,;:]| and | \(|$)")


def gained(text):
    """What a note says that Rust's types gain, as {(type, field or variant)}."""
    text, at, out = " ".join(shown(text).split()), 0, set()
    while m := GAINS.search(text, at):
        at, those = m.end(), [m[2]]
        after = GAINS.search(text, at)
        while (n := MORE.match(text, at)) and not (after and after.start() < n.end()):
            at = n.end()
            those.append(n[1])
        out |= {(t.split("::")[-1], n.strip("`")) for t in re.findall(r"`([\w:]+)`", m[1]) for n in those}
    return out


def untrue(notes, sources):
    """What `notes` say that a type gains and `sources` don't have, as sentences: a later change may have taken it back or
    renamed it. Of a type that isn't in them, or is made by a macro, nothing's said."""
    wanted = {name: found for name, text in notes.items() if (found := gained(text))}
    bodies = {t: [] for found in wanted.values() for t, _ in found}
    for text in sources:
        for m in re.finditer(r"^( *)pub (?:struct|enum) (\w+)\b[^;{]*\{\n(.*?)^\1\}", text, re.M | re.S):
            if m[2] in bodies:
                bodies[m[2]].append(re.sub(r"//.*", "", m[3]))
    return [f"changes/{name}: `{t}` has no `{n}` (any more?). Say what the release will have"
            for name, found in wanted.items() for t, n in sorted(found)
            if bodies[t] and not any(re.search(rf"^\s*(?:pub(?:\([^)]*\))? )?{n}\b", body, re.M) for body in bodies[t])]


class Repo:
    """What a checkout says: its notes, its version, and which tags there are."""

    def __init__(self, root=ROOT):
        self.root = root

    def read(self, path):
        with open(os.path.join(self.root, path), encoding="utf-8", newline="") as f:
            return f.read()

    def write(self, path, text):
        with open(os.path.join(self.root, path), "w", encoding="utf-8", newline="") as f:
            f.write(text)

    def notes(self):
        folder = os.path.join(self.root, "changes")
        names = sorted(os.listdir(folder)) if os.path.isdir(folder) else []
        return {n: self.read(f"changes/{n}") for n in names if n != "README.md"}

    def sources(self):
        """The Rust of the crates that people use."""
        for folder, _, names in os.walk(os.path.join(self.root, "crates")):
            for name in names:
                if name.endswith(".rs"):
                    yield self.read(os.path.relpath(os.path.join(folder, name), self.root)).replace("\r\n", "\n")

    def waiting(self):
        """The notes that no release has yet."""
        released = self.released_notes()
        return {n: t for n, t in self.notes().items() if NAME.fullmatch(n) and (n, t) not in released}

    def version(self):
        return re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', self.read("Cargo.toml"), re.M | re.S).group(1)

    def rules(self):
        path = os.path.join(self.root, RULES)
        return self.read(RULES) if os.path.exists(path) else ""

    def next_rules(self):
        """The rules file as the notes have it: what no release's section has yet is the next one's."""
        text = self.rules()
        there = {line for v, b in zip(*[iter(re.split(r"^## (\S+)\n", text, flags=re.M)[1:])] * 2) if v != NEXT for line in b.splitlines()}
        return ruled(text, NEXT, [r for r in rules_of(self.notes()) if r not in there])

    def tags(self, *args):
        """The releases' tags, oldest first, without pre-releases."""
        found = git("tag", "--list", "v[0-9]*", *args, root=self.root).split()
        return sorted((t for t in found if re.fullmatch(r"v\d+\.\d+\.\d+", t)), key=key)

    def released_notes(self):
        """The notes, as {(name, text)}, of the newest release this commit has behind it and of every later one."""
        behind = self.tags("--merged", "HEAD")
        if git("rev-parse", "--is-shallow-repository", root=self.root).strip() == "true":
            # What's behind it isn't here, so CI fetches the tag of the version it has.
            behind = self.tags()
        out = set()
        for tag in [t for t in self.tags() if behind and key(t) >= key(behind[-1])]:
            for line in git("ls-tree", "-r", tag, "changes/", root=self.root).splitlines():
                blob, path = line.split()[2], line.split("\t")[1]
                out.add((os.path.basename(path), git("cat-file", "blob", blob, root=self.root)))
        return out

    def missing_sections(self):
        """The changelog sections of later releases that this commit's history doesn't have: a stable branch's."""
        behind = self.tags("--merged", "HEAD")
        out = []
        for tag in self.tags():
            if behind and key(tag) > key(behind[-1]):
                for v, body in zip(*[iter(SECTION.split(git("show", f"{tag}:CHANGELOG.md", root=self.root))[1:])] * 2):
                    if v == tag[1:]:
                        out.append((v, body))
        return out

    def with_released_rules(self):
        """The rules file with the sections of the releases since its newest: main gets the notes of a release, not what it
        wrote, so there they're still among the next one's."""
        text = self.rules()
        there = re.findall(r"^## (\d\S*)$", text, re.M)
        for tag in self.tags():
            if tag[1:] in there or (there and key(tag) < max(map(key, there))) or not git("ls-tree", tag, RULES, root=self.root):
                continue
            released = git("show", f"{tag}:{RULES}", root=self.root).replace("\r\n", "\n")
            _, *parts = re.split(r"^## (\S+)\n", released, flags=re.M)
            text = ruled(text, tag[1:], dict(zip(parts[0::2], parts[1::2])).get(tag[1:], "").splitlines())
        return text


def raised(repo):
    """What costs more in the next release than a check allows, on purpose, as lines for its section: each mark raised
    since the last one, and why (scripts/careful/best.py)."""
    path = "scripts/careful/best.json"
    if not os.path.exists(os.path.join(repo.root, path)):
        return ""
    try:
        old = json.loads(git("show", f"{repo.tags()[-1]}:{path}", root=repo.root))["raised"]
    except (IndexError, subprocess.CalledProcessError):
        old = []
    out = []
    for r in json.loads(repo.read(path))["raised"]:
        if r in old or r["to"] is None:
            continue
        kind, name = r["what"].split(": ", 1)
        change = (f"`{name}` may be slower than in {r['from']}" if kind == "speed"
                  else f"`{name}` ({kind}) goes from {r['from']:,} to {r['to']:,}, {r['to'] / max(r['from'], 1) - 1:+.1%}")
        out.append(wrap(f"Costs more, on purpose: {change}. {r['why'].strip()}"))
    return "\n".join(out)


def plan(repo, patch=False, version=None):
    """The next release as (version, notes, section), or None when nothing waits for one."""
    waiting = repo.waiting()
    if not waiting:
        return None
    newest = (repo.tags() if not patch else repo.tags("--merged", "HEAD"))[-1]
    kinds = ["fix"] if patch else [NAME.fullmatch(n)[2] for n in waiting]
    body, costs = section(waiting), raised(repo)
    if costs:
        # On with the list, when the section ends in one.
        body += ("" if body.rsplit("\n\n", 1)[-1].startswith("- ") else "\n") + costs + "\n"
    return version or next_version(newest, kinds), waiting, body


def cut(repo, patch=False, version=None):
    """Writes the next release into the checkout and returns its version, or None. Changes nothing when it's written."""
    planned = plan(repo, patch, version)
    if not planned:
        return None
    new, waiting, body = planned
    old = repo.version()
    text = repo.read("CHANGELOG.md")
    # A section above the newest tag's was for a release that didn't make it.
    newest = repo.tags()[-1]
    for v in SECTION.split(text)[1::2]:
        if v != new and key(v) > key(newest) and "-" not in v:
            text = re.sub(rf"^## {re.escape(v)}[^\n]*\n.*?(?=^## |\Z)", "", text, count=1, flags=re.M | re.S)
    repo.write("CHANGELOG.md", changelog(text, new, body, [] if patch else repo.missing_sections()))
    for name in repo.notes():
        if name not in waiting and NAME.fullmatch(name):
            os.remove(os.path.join(repo.root, "changes", name))
    if repo.rules():
        # Those under the number of a release that didn't make it are in this one, whose notes have them all.
        failed = [v for v in re.findall(r"^## (\d\S*)$", repo.rules(), re.M) if key(v) > key(newest)]
        repo.write(RULES, ruled(repo.rules(), new, [], failed))
        repo.write(RULES, ruled(repo.with_released_rules(), new, rules_of(waiting), [NEXT]))
    renumber(repo, old, new)
    return new


def renumber(repo, old, new):
    """Moves the checkout from the version `old` to `new`, wherever it says so."""
    if new != old:
        repo.write("Cargo.toml", bumped(repo.read("Cargo.toml"), old, new))
        # The checkout's own Ruin stands in for crates.io's only at a version they ask for (their .cargo/config.toml).
        for path in git("ls-files", "*/Cargo.toml", root=repo.root).split():
            text = repo.read(path)
            if (moved := required(text, old, new)) != text:
                repo.write(path, moved)
        locks = git("ls-files", "Cargo.lock", "*/Cargo.lock", root=repo.root).split()
        crates = sorted(set(re.findall(r'^name = "([^"]+)"\nversion = "' + re.escape(old) + r'"\n(?!source)', repo.read("Cargo.lock"), re.M)))
        for path in locks:
            repo.write(path, relocked(repo.read(path), crates, old, new))


def catch_up(repo):
    """Gives the checkout the version and the changelog sections of the releases that came since the last one behind it, and
    takes away the notes that were in those before the newest."""
    newest = repo.tags()[-1]
    there = {line.split("\t")[1] for line in git("ls-tree", "-r", newest, "changes/", root=repo.root).splitlines()}
    before = {name for name, _ in repo.released_notes() if f"changes/{name}" not in there}
    (version, body), *others = reversed(repo.missing_sections())
    repo.write("CHANGELOG.md", changelog(repo.read("CHANGELOG.md"), version, body.lstrip("\n"), others))
    for name in repo.notes():
        if name in before and NAME.fullmatch(name):
            os.remove(os.path.join(repo.root, "changes", name))
    renumber(repo, repo.version(), version)


def main():
    args = sys.argv[1:]
    patch = "--patch" in args
    version = next((a for a in args if re.match(r"\d", a)), None)
    repo = Repo()
    wrong = [p for name, text in repo.notes().items() for p in problems(name, text)]
    if "--rules" in args and not wrong:
        repo.write(RULES, repo.next_rules())
        print(f"{RULES} has the notes' rules")
        return
    if "--check" in args:
        # A note tells of its own release, and what it names may be called something else since.
        wrong += untrue(repo.waiting() if repo.tags() else repo.notes(), repo.sources())
    if repo.rules() != repo.next_rules():
        wrong.append(f"{RULES} isn't what the notes say: run `python scripts/changes.py --rules` and commit it")
    if wrong:
        for p in wrong:
            print(f"::error::{p}" if os.environ.get("GITHUB_ACTIONS") else p)
        sys.exit(1)
    if "--check" in args:
        print(f"{len(repo.notes())} notes in changes/, all as they should be")
        return
    if "--cut" in args:
        new = cut(repo, patch, version)
        print(f"Ruin is {new}: commit it as \"Release {new}\"" if new else "Nothing in changes/ waits for a release")
        return
    planned = plan(repo, patch, version)
    if planned:
        print(f"## {planned[0]}\n\n{planned[2]}", end="")
    else:
        print("Nothing in changes/ waits for a release")


if __name__ == "__main__":
    main()
