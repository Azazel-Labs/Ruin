"""What the careful checks share (.github/workflows/careful.yml, RELEASING.md): which release to compare with, what the
waiting notes allow, and how a check says what it found."""
import os, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "scripts"))
sys.dont_write_bytecode = True
import changes


def last_release():
    """The tag of the release before this checkout: between releases, that's the version it still says. $COMPARE_WITH
    names another."""
    if tag := os.environ.get("COMPARE_WITH"):
        return tag
    repo = changes.Repo(ROOT)
    here = repo.tags("--points-at", "HEAD")
    return [t for t in repo.tags() if changes.key(t) <= changes.key(repo.version()) and t not in here][-1]


def waiting():
    """The notes no release had, {name: text}: this release's own."""
    repo = changes.Repo(ROOT)
    old = repo.released_notes()
    return {n: t for n, t in repo.notes().items() if (n, t) not in old}


def allowed(what):
    """Whether a note says that `what` is known to have changed (changes/README.md)."""
    return what in changes.allowed(waiting())


def breaks():
    """Whether a note says something breaks."""
    return any(changes.NAME.fullmatch(n) and changes.NAME.fullmatch(n)[2] == "breaking" for n in waiting())


class Report:
    """What a check found, for the run's summary."""

    def __init__(self, title):
        self.problems = 0
        self.say(f"## {title}\n")

    def say(self, text=""):
        print(text, flush=True)
        if path := os.environ.get("GITHUB_STEP_SUMMARY"):
            with open(path, "a", encoding="utf-8") as f:
                f.write(text + "\n")

    def table(self, head, rows):
        """A table whose first column is text and whose others are numbers."""
        self.say("| " + " | ".join(head) + " |\n|---" + "|--:" * (len(head) - 1) + "|")
        for row in rows:
            self.say("| " + " | ".join(map(str, row)) + " |")
        self.say()

    def problem(self, text):
        """Something that stops the release."""
        self.problems += 1
        self.say(f"- **{text}**")
        if os.environ.get("GITHUB_ACTIONS"):
            print("::error::" + text.replace("%", "%25").replace("\n", "%0A"), flush=True)

    def end(self):
        if self.problems:
            self.say(f"\n{self.problems} {'thing stops' if self.problems == 1 else 'things stop'} this release.")
            sys.exit(1)
        self.say("\nNothing here stops this release.")


if __name__ == "__main__":
    print(last_release())
