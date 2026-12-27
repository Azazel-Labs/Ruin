#!/usr/bin/env python3
"""Moves Ruin's commits from main to a release: main, then `next`, then `release`, then published (RELEASING.md).

    python scripts/gauntlet.py                      # where everything stands, and what would happen now
    python scripts/gauntlet.py step                 # do it (the Gauntlet workflow does, whenever a check ends)
    python scripts/gauntlet.py review               # whether a release waits for its careful review, and what to look at
    python scripts/gauntlet.py review --take        # the same, and take that review on: one reviewer has it at a time
    python scripts/gauntlet.py verdict pass "..." --claim ID    # what the review that was taken on as ID found
    python scripts/gauntlet.py verdict fail "..." --claim ID    # ... which stops that release
    python scripts/gauntlet.py verdict pass "..."   # a maintainer's own word on the commit on `release`, claimed or not

One candidate is under way at a time. When there's none, main's newest commit has passed CI and changes/ has a note no
release had, that commit gets a "Release X.Y.Z" commit on top (scripts/changes.py), which goes to main and `next` at once.
While work keeps landing, the newest commit is always still in CI: then it's enough that one since the last start has
passed, as `next` runs CI too.
From there the same commit moves on as each stage's checks pass, and is tagged and published after the last. What lands on
main meanwhile waits and goes together in the next one. A candidate that fails stays where it is, and the next starts
when main has something newer.

Everything is read from GitHub each time, the branches, the checks' runs and the tags, and nothing is remembered
between steps: a step that was lost or ran twice does no harm. With GAUNTLET_REHEARSAL=1 the branches are
rehearsal/main, rehearsal/next and rehearsal/release, and a release is only reported, never tagged or published.
"""
import datetime, json, os, re, subprocess, sys, tempfile, time

import changes, retry

REPO = os.environ.get("GITHUB_REPOSITORY", "Azazel-Labs/Ruin")
REHEARSAL = os.environ.get("GAUNTLET_REHEARSAL") == "1"
# Each stage's workflows: a commit passes a stage when all of them have passed on it.
MAIN, NEXT, CAREFUL = ["ci.yml"], ["ci.yml", "nightly.yml"], ["careful.yml"]
# The status a careful review by a person or an agent leaves on the commit (docs/careful-review.md), and whether a release
# waits for one. It isn't published without one, however long it takes: when none has come after LATE, a step fails, once,
# and leaves the status ALARM on the commit, so that someone looks why.
VERDICT, ALARM, REVIEWED, LATE = "Careful review", "Careful review is late", True, datetime.timedelta(hours=4)
# How long a review that was taken on may go without a verdict before another may take it over.
CLAIM = datetime.timedelta(hours=3)
# What is only read, or only moves releases, and what CI alone checks. A commit that differs from one before it in these
# files alone needs nothing from the later stages that the one before had: CI runs again, the rest counts for both. The
# README isn't one of them, as a careful check does what it says.
WORDS = re.compile(r"changes/[^/]+\.md|CHANGELOG\.md|RELEASING\.md|docs/[^/]+\.md|scripts/(test_)?gauntlet\.py|scripts/retry\.py"
                   r"|\.github/workflows/(gauntlet|nightly-retry)\.yml")
# The last job of each of those workflows. GitHub starts nothing when a run ends that its own token started, as a stage's
# are, so this job starts the Gauntlet again.
BACK = "gauntlet"

# What a verdict makes the status say.
STATES = {"pass": "success", "fail": "failure"}

PASSED, RUNNING, FAILED, MISSING = "passed", "running", "failed", "not started"


def verdict_of(runs):
    """What a workflow's `runs` on one commit say of it, newest first."""
    if any(r["conclusion"] == "success" for r in runs):
        return PASSED
    if not runs:
        return MISSING
    return FAILED if runs[0]["status"] == "completed" else RUNNING


def when(said):
    """A time as GitHub says it."""
    return datetime.datetime.fromisoformat(said.replace("Z", "+00:00"))


def together(states):
    """A stage's state from its workflows' `states`: one that failed fails it, whatever the others do."""
    return next((s for s in (FAILED, MISSING, RUNNING) if s in states), PASSED)


class GitHub:
    """The repository as it is now, through git and gh."""

    def __init__(self, root=changes.ROOT, look=True):
        self.root, self.look = root, look
        self.prefix = "rehearsal/" if REHEARSAL else ""

    def git(self, *args):
        return changes.git(*args, root=self.root).strip()

    def api(self, path, *args):
        out = subprocess.run(["gh", "api", f"repos/{REPO}/{path}", *args], check=True, stdout=subprocess.PIPE, encoding="utf-8")
        return json.loads(out.stdout)

    def fetch(self):
        self.git("fetch", "--quiet", "--prune", "--tags", "origin", "+refs/heads/*:refs/remotes/origin/*")

    def tip(self, branch):
        """The commit at the end of `branch`, or None."""
        found = self.git("for-each-ref", "--format=%(objectname)", f"refs/remotes/origin/{self.prefix}{branch}").split()
        return found[0] if found else None

    def stable(self):
        """The stable/X.Y branches."""
        found = self.git("for-each-ref", "--format=%(refname:lstrip=3)", "refs/remotes/origin/stable/").split()
        return [] if REHEARSAL else found

    def version(self, sha):
        toml = self.git("show", f"{sha}:Cargo.toml")
        return re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', toml, re.M | re.S).group(1)

    def tagged(self, version):
        """The commit released as `version`, or None."""
        found = self.git("for-each-ref", "--format=%(*objectname) %(objectname)", f"refs/tags/v{version}").split()
        return found[0] if found else None

    def follows(self, old, new):
        """Whether `new` has `old` behind it, so a branch at `old` can move to it."""
        return old is None or subprocess.run(["git", "-C", self.root, "merge-base", "--is-ancestor", old, new]).returncode == 0

    def checks(self, workflows, sha):
        """Each workflow's state on `sha`. A pull request's runs test it merged with main, so they don't count."""
        out = {}
        for workflow in workflows:
            runs = self.api(f"actions/workflows/{workflow}/runs?head_sha={sha}&per_page=30")["workflow_runs"]
            runs = [r for r in runs if r["event"] != "pull_request"]
            if runs:
                runs[0] = self.ended(runs[0])
            out[workflow] = verdict_of(runs)
            # What GitHub dropped, for lack of a Mac say, runs again.
            if out[workflow] == FAILED and workflow != MAIN[0] and retry.again(runs[0]["id"], runs[0]["run_attempt"], self.look):
                out[workflow] = RUNNING
        return out

    def words_since(self, sha):
        """The newest commits behind `sha` that differ from it in WORDS alone, the nearest first."""
        for old in self.git("rev-list", "--first-parent", "--max-count=20", f"{sha}^").split():
            if not all(WORDS.fullmatch(f) for f in self.git("diff", "--name-only", "--no-renames", old, sha).splitlines()):
                return
            yield old

    def carried(self, workflow, sha):
        """The commit before `sha` whose pass of `workflow` counts for `sha` too, or None."""
        if workflow == MAIN[0]:
            return None
        released = int(self.git("for-each-ref", "--sort=-creatordate", "--count=1", "--format=%(creatordate:unix)", "refs/tags/v*") or 0)
        for old in self.words_since(sha):
            # What a note allows, and that one says something breaks, decides what the careful checks let through.
            notes = self.git("diff", "--no-renames", "--unified=0", old, sha, "--", "changes/")
            if workflow in CAREFUL and re.search(r"(?m)^[-+].*(<!--|-->|\.breaking\.md$)", notes):
                return None
            runs = self.api(f"actions/workflows/{workflow}/runs?head_sha={old}&status=success&per_page=30")["workflow_runs"]
            # They compare with the last release, so one that came since makes them stale.
            if any(r["event"] != "pull_request" and when(r["created_at"]).timestamp() > released for r in runs):
                return old
        return None

    def reviewed(self, sha):
        """The commit before `sha` that a review was done of and that differs from it in WORDS alone, with what the review
        said, or None."""
        for old in self.words_since(sha):
            said = next((s for s in self.api(f"commits/{old}/status?per_page=100")["statuses"] if s["context"] == VERDICT), None)
            if said and said["state"] != "pending" and self.claim_at(old)[0]:
                return old, said["state"], said["description"]
        return None

    def passed_since(self, old, new):
        """Whether CI has passed on a commit of main between `old` and `new`."""
        runs = self.api(f"actions/workflows/{MAIN[0]}/runs?branch={self.prefix}main&status=success&per_page=30")["workflow_runs"]
        since = self.git("rev-list", "--max-count=100", new, *([f"^{old}"] if old else [])).split()
        return any(r["head_sha"] in since for r in runs if r["event"] != "pull_request")

    def ended(self, run):
        """`run` as it ends, when only the job BACK is left of it, which may have started this step."""
        for _ in range(24):
            if run["status"] == "completed":
                break
            jobs = {j["name"]: j["status"] for j in self.api(f"actions/runs/{run['id']}/jobs?per_page=100")["jobs"]}
            if BACK not in jobs or any(state != "completed" for name, state in jobs.items() if name != BACK):
                break
            time.sleep(5)
            run = self.api(f"actions/runs/{run['id']}")
        return run

    def waited(self, sha):
        """How long ago the careful checks of `sha` passed, or its CI when they had passed before (carried)."""
        for workflow in (*CAREFUL, *MAIN):
            runs = self.api(f"actions/workflows/{workflow}/runs?head_sha={sha}&status=success&per_page=30")["workflow_runs"]
            if ended := [when(r["updated_at"]) for r in runs if r["event"] != "pull_request"]:
                return datetime.datetime.now(datetime.timezone.utc) - min(ended)

    def status(self, sha, context):
        """What the newest status `context` of `sha` says ("success", "failure", ...), or None."""
        return next((x["state"] for x in self.api(f"commits/{sha}/status?per_page=100")["statuses"] if x["context"] == context), None)

    def say_status(self, sha, context, state, why):
        self.api(f"statuses/{sha}", "-f", f"state={state}", "-f", f"context={context}", "-f", f"description={why[:140]}")

    def review(self, sha):
        """The careful review's state on `sha`."""
        said = self.status(sha, VERDICT)
        if said in (None, "pending"):
            return RUNNING if self.claimed(sha) else MISSING
        return PASSED if said == "success" else FAILED

    def alarm(self, sha):
        """Whether this is the first to say that `sha`'s review is late."""
        if self.status(sha, ALARM):
            return False
        self.say_status(sha, ALARM, "error", "No review has come. See RELEASING.md, When the review doesn't come")
        return True

    # A review is taken on by moving refs/review/COMMIT to a commit of the claim's own, only if the ref is still where it was
    # read: of two that try at once, git lets one.
    def claim_at(self, sha):
        """(The claim on `sha`'s review, how old it is), or (None, None)."""
        ref = f"refs/review/{sha}"
        if not self.git("ls-remote", "origin", ref):
            return None, None
        self.git("fetch", "--quiet", "origin", ref)
        claim, made = self.git("log", "-1", "--format=%H %ct", "FETCH_HEAD").split()
        return claim, datetime.timedelta(seconds=time.time() - int(made))

    def claimed(self, sha):
        """Whether someone is on `sha`'s review."""
        claim, age = self.claim_at(sha)
        return bool(claim) and age < CLAIM

    def claim(self, sha):
        """Takes `sha`'s review on: the claim, or None when someone else has it."""
        old, age = self.claim_at(sha)
        if old and age < CLAIM:
            return None
        name = ["-c", "user.name=Careful review", "-c", "user.email=review@invalid"]
        # The number tells apart two claims made in the same second.
        new = self.git(*name, "commit-tree", f"{sha}^{{tree}}", "-m", f"Reviewing {sha}, {os.urandom(8).hex()}")
        ref = f"refs/review/{sha}"
        done = subprocess.run(["git", "-C", self.root, "push", "--quiet", f"--force-with-lease={ref}:{old or ''}", "origin", f"{new}:{ref}"],
                              stderr=subprocess.PIPE, encoding="utf-8")
        if done.returncode and "[rejected]" not in done.stderr and "[remote rejected]" not in done.stderr:
            sys.exit(done.stderr)
        # One that just ended may have let go of it since this one looked.
        return new if not done.returncode and self.claim_at(sha)[0] == new and self.status(sha, VERDICT) in (None, "pending") else None

    def cut(self, sha):
        """(The commit to release from `sha`, its version): `sha` with a release commit on top, or as it is when it says all
        its release has to. None when nothing waits for a release."""
        with tempfile.TemporaryDirectory() as folder:
            tree = os.path.join(folder, "tree")
            self.git("worktree", "add", "--quiet", "--detach", tree, sha)
            try:
                version = changes.cut(changes.Repo(tree))
                if version is None:
                    return None
                changes.git("add", "--all", root=tree)
                if changes.git("status", "--porcelain", root=tree).strip():
                    name = ["-c", "user.name=github-actions[bot]",
                            "-c", "user.email=41898282+github-actions[bot]@users.noreply.github.com"]
                    changes.git(*name, "commit", "--quiet", "-m", f"Release {version}", root=tree)
                return changes.git("rev-parse", "HEAD", root=tree).strip(), version
            finally:
                self.git("worktree", "remove", "--force", tree)

    def push(self, moves):
        """Moves branches, {name: commit}, all or none. False when one has moved on by itself since."""
        refs = [f"{sha}:refs/heads/{self.prefix}{branch}" for branch, sha in moves.items()]
        done = subprocess.run(["git", "-C", self.root, "push", "--atomic", "origin", *refs], stderr=subprocess.PIPE, encoding="utf-8")
        if done.returncode and not re.search(r"\[(remote )?rejected\].*(fetch first|non-fast-forward|cannot lock ref|incorrect old value)", done.stderr):
            sys.exit(done.stderr)
        self.fetch()
        return done.returncode == 0

    def start(self, workflow, branch, sha):
        """Runs `workflow` on `branch`, and waits until GitHub lists the run, so that no other step starts one too."""
        stable = branch.startswith("stable/")
        subprocess.run(["gh", "workflow", "run", workflow, "--repo", REPO, "--ref", branch if stable else self.prefix + branch], check=True)
        for _ in range(20):
            time.sleep(3)
            if self.api(f"actions/workflows/{workflow}/runs?head_sha={sha}&event=workflow_dispatch&per_page=1")["total_count"]:
                return
        sys.exit(f"GitHub took {workflow}'s run on {branch} and doesn't list it")

    def publish(self, sha, version):
        """Tags `sha`; the workflow makes the release of the tag it's told of (GITHUB_OUTPUT)."""
        if REHEARSAL:
            return
        name = ["-c", "user.name=github-actions[bot]", "-c", "user.email=41898282+github-actions[bot]@users.noreply.github.com"]
        self.git(*name, "tag", "-a", f"v{version}", "-m", f"Ruin {version}", sha)
        self.git("push", "origin", f"refs/tags/v{version}")
        if out := os.environ.get("GITHUB_OUTPUT"):
            with open(out, "a", encoding="utf-8") as f:
                f.write(f"tag=v{version}\n")


class Watcher:
    """A repository to look at only: says what a step would do."""

    def __init__(self, real, say):
        self.real, self.say = real, say

    def __getattr__(self, name):
        return getattr(self.real, name)

    def push(self, moves):
        self.say("Would move " + " and ".join(f"{b} to {s[:8]}" for b, s in moves.items()))
        return False

    def start(self, workflow, branch, sha):
        self.say(f"Would run {workflow} on {branch}")

    def alarm(self, sha):
        self.say("Would raise the alarm, if it hasn't been")
        return False

    def publish(self, sha, version):
        self.say(f"Would publish {version}, which is {sha[:8]}")


def run_stage(repo, say, name, branch, sha, workflows):
    """A stage's state, once whatever of it hadn't started has been."""
    states = repo.checks(workflows, sha)
    for workflow, state in states.items():
        if state in (MISSING, RUNNING) and (old := repo.carried(workflow, sha)):
            say(f"{workflow} passed on {old[:8]}, and only words have changed since")
            states[workflow] = PASSED
    if together(states.values()) == FAILED:
        say(f"{name} failed: {', '.join(w for w, s in states.items() if s == FAILED)}")
        return FAILED
    for workflow, state in states.items():
        if state == MISSING:
            repo.start(workflow, branch, sha)
            states[workflow] = RUNNING
    say(f"{name}: " + ", ".join(f"{w} {s}" for w, s in states.items()))
    return together(states.values())


def careful(repo, say, branch, sha, reviewed):
    """The last stage: its workflow, and the review when a release waits for one."""
    state = run_stage(repo, say, f"The careful checks of {branch}", branch, sha, CAREFUL)
    review = repo.review(sha)
    # A review that found something stops the release, waited for or not.
    if review == FAILED:
        say("The careful review stopped it")
        return FAILED
    if reviewed and state == PASSED and review != PASSED:
        waited = repo.waited(sha)
        say(f"It waits for its careful review, which {'is under way' if review == RUNNING else 'nobody has taken on yet'}")
        if waited > LATE and review != RUNNING:
            say(f"That's {waited.total_seconds() / 3600:.0f} hours now (RELEASING.md, When the review doesn't come)")
            if repo.alarm(sha):
                sys.exit("The careful review is late: this fails once, so that someone looks")
        return RUNNING
    return state


def stable(repo, say):
    """Urgent fixes: a stable/X.Y branch's release needs CI and the careful checks, and not the whole suite or a review."""
    for branch in repo.stable():
        sha = repo.tip(branch)
        version = repo.version(sha)
        if repo.tagged(version):
            continue
        say(f"{branch} has {version}, not released yet")
        # A push there starts CI by itself.
        state = together(repo.checks(MAIN, sha).values())
        if state != PASSED:
            say(f"CI on it: {state}")
        elif careful(repo, say, branch, sha, reviewed=False) == PASSED:
            say(f"Publishing {version}")
            repo.publish(sha, version)
            return


def step(repo, say=print, reviewed=REVIEWED):
    """Does whatever is due now."""
    repo.fetch()
    stable(repo, say)
    under_way = repo.tip("next")
    if under_way and repo.tagged(repo.version(under_way)):
        under_way = None
    if under_way:
        version = repo.version(under_way)
        say(f"{version} ({under_way[:8]}) is under way")
        if repo.tip("release") != under_way:
            state = run_stage(repo, say, "The full suite", "next", under_way, NEXT)
            if state == RUNNING:
                return
            if state == PASSED:
                say("On to the careful checks")
                if not repo.push({"release": under_way}):
                    return
        if repo.tip("release") == under_way:
            state = careful(repo, say, "release", under_way, reviewed)
            if state == RUNNING:
                return
            if state == PASSED:
                say(f"Publishing {version}")
                repo.publish(under_way, version)
                return
    # Nothing is, or what was has failed: start the next one, from something newer.
    sha = repo.tip("main")
    if sha == under_way:
        say("It waits for a fix on main")
        return
    ci = together(repo.checks(MAIN, sha).values())
    # The release commit itself had its CI on `next`; any other commit's starts as it's pushed.
    # While work keeps landing, the newest commit is always still in CI.
    if ci != PASSED and (ci == FAILED or not repo.passed_since(repo.tip("next"), sha)):
        say(f"main is at {sha[:8]}, whose CI is {ci}: nothing starts until it has passed")
        return
    made = repo.cut(sha)
    if not made:
        say("Nothing in changes/ waits for a release")
        return
    candidate, version = made
    if not repo.follows(repo.tip("next"), candidate):
        sys.exit("`next` has commits that main doesn't: only this script moves it")
    say(f"Starting {version} from main's {sha[:8]}")
    if repo.push({"main": candidate, "next": candidate}):
        run_stage(repo, say, "The full suite", "next", candidate, NEXT)
    else:
        say("main has moved on: its next CI run comes back here")


def waits_for_review(repo, take):
    """Prints the release that waits for a careful review, with what docs/careful-review.md needs to start."""
    repo.fetch()
    sha = repo.tip("release")
    state = sha and repo.checks(CAREFUL, sha)[CAREFUL[0]]
    # The commit that the careful checks ran on.
    checked = sha if state == PASSED else sha and state != FAILED and repo.carried(CAREFUL[0], sha)
    if not checked or repo.tagged(repo.version(sha)) or repo.review(sha) != MISSING:
        print("Nothing waits for a careful review")
        return
    if take:
        claim = repo.claim(sha)
        if not claim:
            print("Nothing waits for a careful review: another has just taken it on")
            return
        print(f"This review is yours for {CLAIM.total_seconds() / 3600:g} hours. End it with: verdict pass|fail \"why\" --claim {claim}\n")
    run = repo.api(f"actions/workflows/{CAREFUL[0]}/runs?head_sha={checked}&status=success&per_page=1")["workflow_runs"][0]
    last = [t for t in changes.Repo(repo.root).tags() if changes.key(t) < changes.key(repo.version(sha))][-1]
    print(f"Ruin {repo.version(sha)} waits for its careful review (docs/careful-review.md)\n"
          f"commit: {sha}\nlast release: {last}\ncareful checks: {run['html_url']}\n"
          f"its artifacts: gh run download {run['id']} --repo {REPO}\n")
    if before := repo.reviewed(sha):
        old, state, why = before
        print(f"Only words have changed since {old}, which was reviewed: {state}, \"{why}\".\n"
              "So this is a short review (docs/careful-review.md, When only words changed), of this:\n\n"
              + repo.git("diff", old, sha))
        return
    print("Commits:\n"
          + repo.git("log", "--format=%h %s", f"{last}..{sha}") + "\n\nWhat its changelog says:\n")
    print(repo.git("diff", f"{last}..{sha}", "--", "CHANGELOG.md"))


def verdict(repo, word, why, claim=None):
    """Says what the review of the commit on `release` found. With a `claim`, only when that's still the one on it."""
    repo.fetch()
    sha = repo.tip("release")
    if claim and repo.claim_at(sha)[0] != claim:
        sys.exit("This review isn't yours any more: it took too long and another took it over, or another release is under way. Say nothing.")
    if claim and repo.status(sha, VERDICT) not in (None, "pending"):
        sys.exit("A maintainer has given the verdict meanwhile. Say nothing.")
    repo.say_status(sha, VERDICT, STATES[word], why)
    if repo.status(sha, ALARM):
        repo.say_status(sha, ALARM, "success", "It has come")
    print(f"{repo.version(sha)} ({sha[:8]}): {word}")


def main():
    args = sys.argv[1:]
    # A changelog and a diff hold more than Windows' own encoding can say, which a pipe there takes.
    sys.stdout.reconfigure(encoding="utf-8")
    repo = GitHub(look=args != ["step"])
    if args[:1] == ["verdict"] and args[1:2] and args[1] in STATES and (len(args) == 3 or len(args) == 5 and args[3] == "--claim"):
        verdict(repo, args[1], args[2], args[4] if len(args) == 5 else None)
        return
    if args in (["review"], ["review", "--take"]):
        waits_for_review(repo, take=len(args) == 2)
        return
    if args not in ([], ["step"]):
        sys.exit(__doc__)
    lines = []

    def say(text):
        print(text, flush=True)
        lines.append(f"- {text}")

    step(repo if args else Watcher(repo, say), say)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
