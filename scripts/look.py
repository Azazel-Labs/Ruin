#!/usr/bin/env python3
"""Which of CI's quick jobs a change of documents alone can't break, so that the hopper needn't wait for them (RELEASING.md).

    python scripts/look.py [SINCE]   # one line for ci.yml: "spared= smoke web " or, when all are to run, "spared="

SINCE is main if it isn't said. Whatever is in the hopper and not on main hasn't passed yet, however many commits ago it
came in, so all of that counts. A file that isn't listed here could matter to any job.
"""
import os, re, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The jobs there are to spare. `words` checks what's written, and always runs.
QUICK = {"style", "quality", "features", "dependencies", "breaking", "conformance", "smoke", "platforms", "web", "webgl", "c-api"}
# The documents, and the jobs that read them. The first that fits a file counts.
READ_BY = [
    # The names in them are what the API is allowed to break.
    (r"changes/[^/]+\.breaking\.md", {"breaking"}),
    (r"changes/[^/]+\.md", set()),
    # Its first page is opened. The guide shows programs as they are in the examples.
    (r"README\.md|docs/binding\.md", {"smoke"}),
    # The C API's test keeps a table in it.
    (r"docs/design\.md", QUICK),
    (r"(AGENTS|CHANGELOG|CLAUDE|CONTRIBUTING|RELEASING|SECURITY)\.md|llms\.txt|docs/[^/]+\.md|docs/i18n/README\.[\w-]+\.md|examples/[^/]+/README\.md", set()),
    # The site's front page and the illustrated notes of releases, which only the site's own scripts read: `words` tests those.
    (r"(home|notes/[^/]+)/index\.html", set()),
]


def spared(changed):
    """The jobs that can't notice a change, whose lines are those of `git diff --name-status --no-renames`."""
    needed = set()
    for line in changed:
        status, _, path = line.partition("\t")
        # One that's gone may be missed by anything, as by a test that has its text built in.
        jobs = next((jobs for pattern, jobs in READ_BY if re.fullmatch(pattern, path)), QUICK) if status in "AM" else QUICK
        needed |= jobs
    return QUICK - needed if changed else set()


def main():
    since = sys.argv[1] if len(sys.argv) > 1 else "origin/main"
    git = lambda *args: subprocess.run(["git", "-C", ROOT, *args], stdout=subprocess.PIPE, encoding="utf-8")
    changed = []
    if not git("merge-base", "--is-ancestor", since, "HEAD").returncode:
        diff = git("-c", "core.quotePath=false", "diff", "--name-status", "--no-renames", since, "HEAD")
        changed = [] if diff.returncode else diff.stdout.splitlines()
    print("\n".join(changed[:50]) or "Nothing to go by", file=sys.stderr)
    jobs = sorted(spared(changed))
    print(f"spared= {' '.join(jobs)} " if jobs else "spared=")


if __name__ == "__main__":
    main()
