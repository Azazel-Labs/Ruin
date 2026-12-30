#!/usr/bin/env python3
"""Moves Ruin's commits from the hopper to a release: `hopper`, then main, then `stabilize`, then published (RELEASING.md).

    python scripts/gauntlet.py                      # where everything stands, and what would happen now
    python scripts/gauntlet.py step                 # do it (the Gauntlet workflow does, whenever a check ends)
    python scripts/gauntlet.py review               # whether a release waits for its careful review, and what to look at
    python scripts/gauntlet.py review --take        # the same, and take that review on: one reviewer has it at a time
    python scripts/gauntlet.py verdict pass "..." --claim ID    # what the review that was taken on as ID found
    python scripts/gauntlet.py verdict fail "..." --claim ID    # ... which stops that release
    python scripts/gauntlet.py verdict pass "..."   # a maintainer's own word on the commit under way, claimed or not
    python scripts/gauntlet.py review --landed --take    # the same for what landed on main and nobody has reviewed
    python scripts/gauntlet.py fixed COMMIT...      # what stopped a release is fixed by these commits on main
    python scripts/gauntlet.py waiting              # what the next release would have, for the maintainer to decide on
    python scripts/gauntlet.py go COMMIT "..."      # release that commit of main's: the maintainer said so, in these words
    python scripts/gauntlet.py let-through --passed-on COMMIT "..." JOB...    # don't wait for these jobs of the Nightly: the
                                                    # maintainer said so. They passed on COMMIT, which the release is made of

Work is checked in to the hopper, and main moves up to what passes there (scripts/hopper.py), so main always works.

One candidate is under way at a time, and none starts before the maintainer says so: a go names a commit on main and is good
for one release. That commit goes to `stabilize` with a "Release X.Y.Z" commit on top (scripts/changes.py). That commit passes CI and the whole suite there,
then the careful checks and the review, and is tagged and published. What gets to main meanwhile goes together in the next
one. A candidate that fails stays where it is until someone says which commits on main fix it (`fixed`). It then starts
over with only those added, so that nothing new can go wrong, and the review has only them to look at. The release's own
commit isn't on main: once it's out, a merge in the hopper brings its version and changelog there.

Changes are also reviewed as they land on main. What that finds stops a candidate that has it at once, and keeps the
next from starting until it's fixed.

Everything is read from GitHub each time, the branches, the checks' runs and the tags, and nothing is remembered
between steps: a step that was lost or ran twice does no harm. With GAUNTLET_REHEARSAL=1 the branches are
dev/rehearsal/hopper and so on, and a release is only reported, never tagged or published.
"""
import argparse, datetime, glob, json, os, re, subprocess, sys, tempfile, time

import changes, hopper, retry

REPO = os.environ.get("GITHUB_REPOSITORY", "Azazel-Labs/Ruin")
REHEARSAL = os.environ.get("GAUNTLET_REHEARSAL") == "1"
# Each stage's workflows: a commit passes a stage when all of them have passed on it.
CI, SUITE, CAREFUL = ["ci.yml"], ["ci.yml", "nightly.yml"], ["careful.yml"]
# The status a careful review by a person or an agent leaves on the commit (docs/careful-review.md), and whether a release
# waits for one. It isn't published without one, however long it takes: when none has come after LATE, a step fails, once,
# and leaves the status ALARM on the commit, so that someone looks why.
VERDICT, ALARM, REVIEWED, LATE = "Careful review", "Careful review is late", True, datetime.timedelta(hours=4)
# How long a review that was taken on may go without a verdict before another may take it over.
CLAIM = datetime.timedelta(hours=3)
# A candidate that failed this long after it was made has been forgotten.
STUCK = datetime.timedelta(hours=8)
# The status that a review of what landed leaves, and the name of its claim.
LANDED, LANDING = "Reviewed as it landed", "landing"
# The status that keeps the maintainer's words on the commit they said go for.
GO = "Go"
# The careful checks of what a release costs. A review looks at nothing they say, so it needn't wait until they pass.
COSTS = {"sizes", "speed"}
# Begins the status that says a job of the Nightly isn't waited for, on the maintainer's word: GitHub had no machine for it.
LET = "Let through: "
# What a fix has to bring one of: a change to a file of tests, or a line that begins a test.
TESTS = re.compile(r"(^|/)tests?(/|\.rs$)|(^|/)test_[^/]+\.py$|_tests?\.\w+$|^conform/|^scripts/careful/|^scripts/web-[^/]+\.mjs$")
# What is only read, or only moves releases, and what CI alone checks. A commit that differs from one before it in these
# files alone needs nothing from the later stages that the one before had: CI runs again, the rest counts for both. The
# README isn't one of them, as a careful check does what it says.
WORDS = re.compile(r"changes/[^/]+\.md|CHANGELOG\.md|RELEASING\.md|docs/[^/]+\.md|deny\.toml|scripts/(test_)?(gauntlet|hopper)\.py|scripts/retry\.py"
                   r"|\.github/workflows/(gauntlet|find|nightly-retry)\.yml|scripts/careful/best\.json")
# The last job of each of those workflows. GitHub starts nothing when a run ends that its own token started, as a stage's
# are, so this job starts the Gauntlet again.
BACK = "gauntlet"

# What a verdict makes the status say.
STATES = {"pass": "success", "fail": "failure"}
# Who makes a release's commits.
BOT = ["-c", "user.name=github-actions[bot]", "-c", "user.email=41898282+github-actions[bot]@users.noreply.github.com"]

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
        self.prefix = "dev/rehearsal/" if REHEARSAL else ""
        self.bot = BOT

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
        """Whether `new` has `old` behind it, so a branch at `old` can move to it. No branch, None, has nothing behind it."""
        if new is None:
            return old is None
        return old is None or subprocess.run(["git", "-C", self.root, "merge-base", "--is-ancestor", old, new]).returncode == 0

    def checks(self, workflows, sha):
        """Each workflow's state on `sha`. A pull request's runs test it merged with main, so they don't count, nor do the
        hopper's, which are only the quick checks."""
        out = {}
        for workflow in workflows:
            runs = self.api(f"actions/workflows/{workflow}/runs?head_sha={sha}&per_page=30")["workflow_runs"]
            runs = [r for r in runs if r["event"] != "pull_request" and r["head_branch"] != f"{self.prefix}hopper"]
            if runs:
                runs[0] = self.ended(runs[0])
            out[workflow] = verdict_of(runs)
            if workflow == SUITE[1] and runs and out[workflow] != PASSED and self.rest_passed(sha, runs[0]):
                out[workflow] = PASSED
            # What GitHub dropped, for lack of a Mac say, runs again.
            if out[workflow] == FAILED and workflow != CI[0] and retry.again(runs[0]["id"], runs[0]["run_attempt"], self.look):
                out[workflow] = RUNNING
        return out

    def let_through(self, sha):
        """The jobs of the Nightly that the maintainer said not to wait for on `sha`."""
        said = self.api(f"commits/{sha}/status?per_page=100")["statuses"]
        return {x["context"].removeprefix(LET) for x in said if x["context"].startswith(LET)}

    def rest_passed(self, sha, run):
        """Whether all of `run` passed but jobs that were let through. One of those that ran and failed still counts."""
        let = self.let_through(sha)
        left = self.left(run) if let else None
        return left is not None and all(name in let and said != "failure" for name, said in left.items())

    def left(self, run):
        """What each of `run`'s jobs that hasn't passed says, {name: its conclusion or None}, or None when it has no jobs yet."""
        jobs = self.api(f"actions/runs/{run['id']}/jobs?per_page=100")["jobs"]
        return {j["name"]: j["conclusion"] for j in jobs if j["name"] != BACK and j["conclusion"] not in ("success", "skipped", "neutral")} if jobs else None

    def only_costs(self, sha):
        """The careful checks' newest run on `sha`, when all of it passed but COSTS, or None."""
        runs = self.api(f"actions/workflows/{CAREFUL[0]}/runs?head_sha={sha}&per_page=30")["workflow_runs"]
        runs = [r for r in runs if r["event"] != "pull_request"]
        left = self.left(runs[0]) if runs and runs[0]["status"] == "completed" else None
        return runs[0] if left is not None and left.keys() <= COSTS else None

    def words_since(self, sha):
        """The newest commits behind `sha` that differ from it in WORDS alone, the nearest first."""
        for old in self.git("rev-list", "--first-parent", "--max-count=20", f"{sha}^").split():
            if not all(WORDS.fullmatch(f) for f in self.git("diff", "--name-only", "--no-renames", old, sha).splitlines()):
                return
            yield old

    def carried(self, workflow, sha):
        """The commit before `sha` whose pass of `workflow` counts for `sha` too, or None."""
        if workflow == CI[0]:
            return None
        released = int(self.git("for-each-ref", "--sort=-creatordate", "--count=1", "--format=%(creatordate:unix)", "refs/tags/v*") or 0)
        for old in self.words_since(sha):
            # What a note allows, and that one says something breaks, decides what the careful checks let through.
            notes = self.git("diff", "--no-renames", "--unified=0", old, sha, "--", "changes/")
            if workflow in CAREFUL and re.search(r"(?m)^[-+].*(<!--|-->|\.breaking\.md$)", notes):
                return None
            # So do the marks.
            if workflow in CAREFUL and self.git("diff", "--name-only", old, sha, "--", "scripts/careful/best.json"):
                return None
            runs = self.api(f"actions/workflows/{workflow}/runs?head_sha={old}&status=success&per_page=30")["workflow_runs"]
            # They compare with the last release, so one that came since makes them stale.
            if any(r["event"] != "pull_request" and when(r["created_at"]).timestamp() > released for r in runs):
                return old
            if workflow == SUITE[1] and self.let_through(old) and self.checks([workflow], old)[workflow] == PASSED:
                return old
        return None

    def reviewed(self, sha):
        """The commit before `sha` that a review was done of, and that differs from it in WORDS or by its fixes alone, as
        (it, the review's state, what it said, whether only words differ), or None."""
        words = list(self.words_since(sha))
        fixes = []
        for old in [] if self.follows(sha, self.tip("main")) else self.git("rev-list", "--first-parent", "--max-count=50", f"{sha}^").split():
            fixes.append(old)
            if self.follows(old, self.tip("main")):
                break
        for old in [*words, *(f for f in fixes if f not in words)]:
            said = next((s for s in self.api(f"commits/{old}/status?per_page=100")["statuses"] if s["context"] == VERDICT), None)
            if said and said["state"] != "pending" and self.claim_at(old)[0]:
                return old, said["state"], said["description"], old in words
        return None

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
        for workflow in (*CAREFUL, *CI):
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

    # What's kept between steps, each a ref that anyone can read: refs/review/retry is the commit that `fixed` said to go on
    # with, refs/review/faulty the commit of main's that a review found a mistake in, refs/review/mended the last that fixed
    # one, refs/review/landed the last one that was reviewed as it landed, and refs/review/go the one to release.
    def mark(self, name):
        """The commit refs/review/NAME is at, or None."""
        ref = f"refs/review/{self.prefix}{name}"
        found = self.git("ls-remote", "origin", ref).split()
        if found:
            self.git("fetch", "--quiet", "origin", ref)
        return found[0] if found else None

    def waiting(self, sha):
        """What a release of `sha` would have, as (its version, its notes, the day the first of them landed), or None."""
        with self.checkout(sha) as tree:
            repo = changes.Repo(tree)
            planned = changes.plan(repo)
            if not planned:
                return None
            version, notes, _ = planned
            log = self.git("log", "--reverse", "--diff-filter=A", "--name-only", "--format=%x00%cs", f"{repo.tags()[-1]}..{sha}", "--", "changes/")
            days = [day for day, *files in (part.split() for part in log.split("\0") if part.strip())
                    if any(os.path.basename(f) in notes for f in files)]
            return version, notes, days[0] if days else None

    def set_mark(self, name, sha):
        """Moves it to `sha`, or takes it away."""
        self.git("push", "--quiet", "--force", "origin", f"{sha or ''}:refs/review/{self.prefix}{name}")

    def alarm(self, sha, why="No review has come. See RELEASING.md, When the review doesn't come"):
        """Whether this is the first to say that `sha` has waited too long."""
        if self.status(sha, ALARM):
            return False
        self.say_status(sha, ALARM, "error", why)
        return True

    def age(self, sha):
        """How long ago `sha` was made."""
        return datetime.timedelta(seconds=time.time() - int(self.git("log", "-1", "--format=%ct", sha)))

    def landed(self, old, new):
        """The commits between `old` and `new` that change more than WORDS, the oldest first. A release's own isn't one."""
        # Nor are the copies of fixes that a release got, which are behind main once it's out.
        out = changes.Repo(self.root).tags()[-1:]
        found = self.git("log", "--reverse", "--no-merges", "--format=%H %s", f"{old}..{new}", *(f"^{t}" for t in out)).splitlines()
        # What the hopper undid isn't there to review, nor what undid it.
        gone = {c for by in self.git("log", f"--grep=^{hopper.OFF}: ", "--format=%H", f"{old}..{new}").split()
                for c in (by, *re.findall(rf"(?m)^{hopper.OFF}: (\w+)", self.git("log", "-1", "--format=%b", by)))}
        return [c for c, subject in (line.split(" ", 1) for line in found) if c not in gone
                and not re.fullmatch(r"Release \d+\.\d+\.\d+", subject)
                and not all(WORDS.fullmatch(f) for f in self.changed(c))]

    def changed(self, sha):
        """The files that the commit `sha` changes."""
        return self.git("diff-tree", "--root", "--no-commit-id", "--name-only", "-r", sha).splitlines()

    def tests(self, sha):
        """Whether `sha` brings a test, or needs none as it only changes words."""
        files = self.changed(sha)
        return (any(TESTS.search(f) for f in files) or all(WORDS.fullmatch(f) for f in files)
                or bool(re.search(r"(?m)^\+\s*#\[test\]", self.git("show", "--format=", sha))))

    # A review is taken on by moving refs/review/COMMIT to a commit of the claim's own, only if the ref is still where it was
    # read: of two that try at once, git lets one.
    def claim_at(self, sha):
        """(The claim on `sha`'s review, or on LANDING's, how old it is), or (None, None)."""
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

    def claim(self, sha, name=None):
        """Takes `sha`'s review on: the claim, or None when someone else has it. `name` is LANDING for what landed up to it."""
        old, age = self.claim_at(name or sha)
        if old and age < CLAIM:
            return None
        who = ["-c", "user.name=Careful review", "-c", "user.email=review@invalid"]
        # The number tells apart two claims made in the same second.
        new = self.git(*who, "commit-tree", f"{sha}^{{tree}}", "-m", f"Reviewing {sha}, {os.urandom(8).hex()}")
        ref = f"refs/review/{name or sha}"
        done = subprocess.run(["git", "-C", self.root, "push", "--quiet", f"--force-with-lease={ref}:{old or ''}", "origin", f"{new}:{ref}"],
                              stderr=subprocess.PIPE, encoding="utf-8")
        if done.returncode and "[rejected]" not in done.stderr and "[remote rejected]" not in done.stderr:
            sys.exit(done.stderr)
        # One that just ended may have let go of it since this one looked.
        mine = not done.returncode and self.claim_at(name or sha)[0] == new
        return new if mine and (name or self.status(sha, VERDICT) in (None, "pending")) else None

    def cut(self, sha):
        """(The commit to release from `sha`, its version): `sha` with a release commit on top, or as it is when it says all
        its release has to. None when nothing waits for a release."""
        with self.checkout(sha) as tree:
            version = self.write_release(tree)
            return version and (changes.git("rev-parse", "HEAD", root=tree).strip(), version)

    def learn(self, tree):
        """Moves the marks in `tree`'s scripts/careful/best.json to what the last release did better, once for each."""
        path = os.path.join(tree, "scripts/careful/best.json")
        last = changes.Repo(tree).tags()[-1]
        if not os.path.exists(path):
            return
        with open(path, encoding="utf-8") as f:
            if json.load(f)["until"] == last[1:]:
                return
        sha = self.git("rev-parse", f"{last}^{{commit}}")
        for commit in (sha, *self.words_since(sha)):
            runs = self.api(f"actions/workflows/{CAREFUL[0]}/runs?head_sha={commit}&status=success&per_page=1")["workflow_runs"]
            if runs:
                with tempfile.TemporaryDirectory() as folder:
                    # None when they weren't kept, as before there were marks: the next release's are as good a start.
                    subprocess.run(["gh", "run", "download", str(runs[0]["id"]), "--repo", REPO, "--pattern", "best-*", "--dir", folder])
                    if found := sorted(glob.glob(f"{folder}/**/*.json", recursive=True)):
                        subprocess.run([sys.executable, "-B", "scripts/careful/best.py", "learn", last[1:], *found], cwd=tree, check=True)
                return

    def checkout(self, sha):
        """A worktree of `sha`'s own, for as long as it's needed."""
        return changes.checkout(sha, self.root)

    def write_release(self, tree):
        """Commits what the notes in `tree` make of its version and changelog, if it isn't there yet, and returns the version.
        What the last release did better than any before is what this one is held to."""
        version = changes.cut(changes.Repo(tree))
        if version:
            self.learn(tree)
        if version:
            changes.git("add", "--all", root=tree)
            if changes.git("status", "--porcelain", root=tree).strip():
                changes.git(*BOT, "commit", "--quiet", "-m", f"Release {version}", root=tree)
        return version

    def with_fixes(self, old, commits):
        """`old`, a release that was stopped, with `commits` of main's added: a commit that isn't on main itself."""
        with self.checkout(old) as tree:
            for sha in commits:
                done = subprocess.run(["git", "-C", tree, *BOT, "cherry-pick", "-x", sha], capture_output=True, encoding="utf-8")
                if done.returncode:
                    sys.exit(f"{sha[:8]} doesn't go onto {old[:8]} by itself. Add the fixes there by hand, on a branch, and say: "
                             f"gauntlet.py fixed --as BRANCH\n\n{done.stdout}{done.stderr}")
            self.write_release(tree)
            return changes.git("rev-parse", "HEAD", root=tree).strip()

    def push(self, moves):
        """Moves branches, {name: commit}, all or none. False when one has moved on by itself since. Only `stabilize`
        may leave commits behind: a release that got its fixes has them on main as commits of their own."""
        leases = [f"--force-with-lease=refs/heads/{self.prefix}{b}:{self.tip(b) or ''}" for b in moves if b == "stabilize"]
        refs = [f"{sha}:refs/heads/{self.prefix}{branch}" for branch, sha in moves.items()]
        done = subprocess.run(["git", "-C", self.root, "push", "--atomic", *leases, "origin", *refs], stderr=subprocess.PIPE, encoding="utf-8")
        if done.returncode and not re.search(r"\[(remote )?rejected\].*(fetch first|stale info|non-fast-forward|cannot lock ref|incorrect old value)", done.stderr):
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

    def resume(self, run):
        """Runs what's left of a run that was stopped. False when GitHub won't, as when nothing of it had begun."""
        return not subprocess.run(["gh", "run", "rerun", str(run), "--repo", REPO, "--failed"]).returncode

    def publish(self, sha, version):
        """Tags `sha`; the workflow makes the release of the tag it's told of (GITHUB_OUTPUT)."""
        if REHEARSAL:
            return
        self.git(*BOT, "tag", "-a", f"v{version}", "-m", f"Ruin {version}", sha)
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

    def resume(self, run):
        self.say(f"Would run what's left of {run}")
        return True

    def alarm(self, sha, why=None):
        self.say("Would raise the alarm, if it hasn't been")
        return False

    def publish(self, sha, version):
        self.say(f"Would publish {version}, which is {sha[:8]}")


def run_stage(repo, say, name, branch, sha, workflows):
    """A stage's state, once whatever of it hadn't started has been."""
    states = repo.checks(workflows, sha)
    for workflow, state in states.items():
        if state in (MISSING, RUNNING) and (old := repo.carried(workflow, sha)):
            without = f" without {', '.join(sorted(let))}" if workflow == SUITE[1] and (let := repo.let_through(old)) else ""
            say(f"{workflow} passed on {old[:8]}{without}, and only words have changed since")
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
        state = together(repo.checks(CI, sha).values())
        if state != PASSED:
            say(f"CI on it: {state}")
        elif careful(repo, say, branch, sha, reviewed=False) == PASSED:
            if repo.mark(go_of(branch)) != sha:
                say(f"It has passed, and waits for the maintainer: gauntlet.py go {sha[:8]} \"their words\"")
                continue
            say(f"Publishing {version}")
            repo.publish(sha, version)
            return


def go_of(branch):
    """The mark that says what of a stable/X.Y branch may go out."""
    return f"go-{branch.removeprefix('stable/')}"


def where(repo):
    """(The release under way, or None, and what `fixed` said to go on with instead, or None)."""
    tip = under_way = repo.tip("stabilize")
    if under_way and repo.tagged(repo.version(under_way)):
        under_way = None
    retry = repo.mark("retry")
    # What `fixed` said counts once.
    if retry and (tip and repo.follows(retry, tip) or repo.tagged(repo.version(retry)) == retry):
        retry = None
    return under_way, retry


def unfit(repo, sha, retry):
    """Why main's `sha` can't be released, or None."""
    if repo.follows(sha, repo.tip("stabilize")):
        return "is in a release already"
    for mark, what in ((repo.mark("mended"), "what a review found"), (retry, "what stopped the last one")):
        if mark and not repo.follows(mark, sha):
            return f"doesn't have {mark[:8]}, which fixes {what}"
    return None


def counted(notes):
    """`notes` as "12 notes (1 breaking, 4 new, 7 fix)"."""
    kinds = [changes.NAME.fullmatch(n)[2] for n in notes]
    return f"{len(notes)} notes (" + ", ".join(f"{kinds.count(k)} {k}" for k in changes.KINDS if k in kinds) + ")"


def step(repo, say=print, reviewed=REVIEWED):
    """Does whatever is due now."""
    repo.fetch()
    stable(repo, say)
    hopper.step(repo, say)
    under_way, retry = where(repo)
    if under_way and not retry:
        version = repo.version(under_way)
        say(f"{version} ({under_way[:8]}) is under way")
        if let := repo.let_through(under_way):
            say(f"On the maintainer's word it doesn't wait for {', '.join(sorted(let))}")
        state = PASSED
        if repo.review(under_way) == FAILED:
            say("A review stopped it")
            state = FAILED
        else:
            state = run_stage(repo, say, "The full suite", "stabilize", under_way, SUITE)
        if state == PASSED:
            state = careful(repo, say, "stabilize", under_way, reviewed)
        if state == PASSED:
            say(f"Publishing {version}")
            repo.publish(under_way, version)
        elif state == FAILED:
            say("It waits until what stopped it is fixed on main, and someone says so: gauntlet.py fixed COMMIT...")
            if repo.age(under_way) > STUCK and repo.alarm(under_way, "It failed, and nobody has said that it's fixed. See RELEASING.md, When a check fails"):
                sys.exit("It has waited long for a fix: this fails once, so that someone looks")
        return
    if retry and not repo.follows(retry, repo.tip("main")):
        say(f"Going on with {repo.version(retry)} as {retry[:8]}, which has what stopped it fixed")
        if repo.push({"stabilize": retry}):
            run_stage(repo, say, "The full suite", "stabilize", retry, SUITE)
        return
    if faulty := repo.mark("faulty"):
        say(f"Nothing starts until what a review found in {faulty[:8]} is fixed on main, and someone says so: gauntlet.py fixed COMMIT...")
        return
    # The next one starts when the maintainer says so, and is made of the commit they named.
    sha = repo.mark("go")
    if not sha or (why := unfit(repo, sha, retry)):
        if sha and not repo.follows(sha, repo.tip("stabilize")):
            say(f"{sha[:8]} has a go, and {why}: it takes a new one")
        waits = repo.waiting(repo.tip("main"))
        say(f"{waits[0]} waits for the maintainer, with {counted(waits[1])}: gauntlet.py waiting" if waits else "Nothing in changes/ waits for a release")
        return
    made = repo.cut(sha)
    if not made:
        say("Nothing in changes/ waits for a release")
        return
    candidate, version = made
    say(f"Starting {version} from main's {sha[:8]}")
    if repo.push({"stabilize": candidate}):
        run_stage(repo, say, "The full suite", "stabilize", candidate, SUITE)


def waiting(repo):
    """Prints what the next release would have, so that the maintainer can say whether it's time."""
    repo.fetch()
    sha = repo.tip("main")
    waits = repo.waiting(sha)
    if not waits:
        print("Nothing in changes/ waits for a release")
        return
    version, notes, day = waits
    print(f"Ruin {version}, from main's {sha[:8]}: {counted(notes)}" + (f", the first of {day}" if day else ""))
    named = {n: changes.NAME.fullmatch(n) for n in sorted(notes)}
    if breaks := [m[1] for m in named.values() if m[2] == "breaking"]:
        print(changes.wrap("Something breaks in: " + ", ".join(breaks), "\n", ""))
    # The headlines, each a sentence in bold.
    if heads := [h for n, m in named.items() for text in changes.render(m[2], notes[n])[0] for h in re.findall(r"^\*\*(.+?)\*\*", text, re.S)]:
        print("\nIts headlines:\n" + "\n".join(changes.wrap(h) for h in heads))
    print("\nAll of it, in a checkout of main: python scripts/changes.py")
    under_way, retry = where(repo)
    faulty = repo.mark("faulty")
    if under_way and not retry:
        print(f"\n{repo.version(under_way)} is under way, and this one comes after it")
    elif faulty:
        print(f"\nIt can't start before what a review found in {faulty[:8]} is fixed: gauntlet.py fixed COMMIT...")
    else:
        print(f"\nWhen the maintainer says so: python scripts/gauntlet.py go {sha[:8]} \"their words\"")


def go(repo, commit, words):
    """Says that the maintainer wants `commit` released, in their `words`: one of main's, or the end of a stable/X.Y branch."""
    repo.fetch()
    sha = repo.git("rev-parse", "--verify", f"{commit}^{{commit}}")
    branch = next((b for b in repo.stable() if repo.tip(b) == sha), None)
    if not words.strip():
        sys.exit("Say in which words the maintainer said so")
    if branch:
        version, name = repo.version(sha), go_of(branch)
        if repo.tagged(version):
            sys.exit(f"{version} is out already")
    else:
        if not repo.follows(sha, repo.tip("main")):
            sys.exit(f"{sha[:8]} is neither on main nor the end of a stable branch")
        under_way, retry = where(repo)
        if under_way and not retry:
            sys.exit(f"{repo.version(under_way)} is under way. A go is for one release: say it once that one is out")
        if faulty := repo.mark("faulty"):
            sys.exit(f"What a review found in {faulty[:8]} comes first: gauntlet.py fixed COMMIT...")
        if why := unfit(repo, sha, retry):
            sys.exit(f"{sha[:8]} {why}")
        waits = repo.waiting(sha)
        if not waits:
            sys.exit("Nothing in changes/ waits for a release there")
        version, name = waits[0], "go"
    repo.set_mark(name, sha)
    # This starts the Gauntlet.
    repo.say_status(sha, GO, "success", words)
    print(f"{version} goes out once all of its checks pass, made of {sha[:8]}")


def let_through(repo, jobs, passed_on, words):
    """Says that the release under way doesn't wait for `jobs` of the Nightly, in the maintainer's `words`. Each has passed on
    `passed_on`, which the release is made of. They aren't marked as passed: what they are is said on the release's commit."""
    repo.fetch()
    sha = repo.tip("stabilize")
    if not sha or repo.tagged(repo.version(sha)):
        sys.exit("No release is under way")
    if not words.strip():
        sys.exit("Say in which words the maintainer said so")
    old = repo.git("rev-parse", "--verify", f"{passed_on}^{{commit}}")
    if not repo.follows(old, sha):
        sys.exit(f"{old[:8]} isn't what the release is made of")
    runs = repo.api(f"actions/workflows/{SUITE[1]}/runs?head_sha={old}&per_page=30")["workflow_runs"]
    passed = {j["name"] for r in runs for j in repo.api(f"actions/runs/{r['id']}/jobs?per_page=100")["jobs"] if j["conclusion"] == "success"}
    if missing := [j for j in jobs if j not in passed]:
        sys.exit(f"On {old[:8]} these haven't passed either: {', '.join(missing)}")
    for job in jobs:
        repo.say_status(sha, LET + job, "failure", f"Not passed here. It passed on {old[:8]}, and the maintainer said: {words}")
    print(f"{repo.version(sha)} doesn't wait for {', '.join(jobs)}. What differs from {old[:8]}, where they passed:")
    print(repo.git("diff", "--stat", old, sha))


def waits_for_review(repo, take):
    """Prints the release that waits for a careful review, with what docs/careful-review.md needs to start."""
    repo.fetch()
    sha = repo.tip("stabilize")
    state = sha and repo.checks(CAREFUL, sha)[CAREFUL[0]]
    # The commit that the careful checks ran on, and their run when only what the release costs has failed.
    costs = repo.only_costs(sha) if state == FAILED else None
    checked = sha if state == PASSED or costs else sha and state != FAILED and repo.carried(CAREFUL[0], sha)
    if not checked or repo.tagged(repo.version(sha)) or repo.review(sha) != MISSING:
        print("Nothing waits for a careful review")
        return
    if take:
        claim = repo.claim(sha)
        if not claim:
            print("Nothing waits for a careful review: another has just taken it on")
            return
        print(f"This review is yours for {CLAIM.total_seconds() / 3600:g} hours. End it with: verdict pass|fail \"why\" --claim {claim}\n")
    run = costs or repo.api(f"actions/workflows/{CAREFUL[0]}/runs?head_sha={checked}&status=success&per_page=1")["workflow_runs"][0]
    last = [t for t in changes.Repo(repo.root).tags() if changes.key(t) < changes.key(repo.version(sha))][-1]
    print(f"Ruin {repo.version(sha)} waits for its careful review (docs/careful-review.md)\n"
          f"commit: {sha}\nlast release: {last}\ncareful checks: {run['html_url']}\n"
          f"its artifacts: gh run download {run['id']} --repo {REPO}\n")
    if before := repo.reviewed(sha):
        old, said, why, words = before
        print(f"It's {old}, which was reviewed, with {'only words' if words else 'its fixes'} added. That review said: {said}, \"{why}\".\n"
              f"So this is a short review (docs/careful-review.md, After a fix), of what `git diff {old} {sha}` shows:\n\n"
              + repo.git("log", "--format=%h %s", f"{old}..{sha}") + "\n\n" + repo.git("diff", *([] if words else ["--stat"]), old, sha))
        return
    log = ["log", "--no-merges", "--format=%h %s", sha, f"^{last}"]
    landed = repo.mark("landed")
    new = repo.git(*log, *([f"^{landed}"] if landed else [])).splitlines()
    if seen := [c for c in repo.git(*log).splitlines() if c not in new]:
        print("Reviewed one by one as they landed, so look at how they work together (docs/careful-review.md):\n" + "\n".join(seen) + "\n")
    print("Not reviewed yet:\n" + ("\n".join(new) or "none") + "\n")
    print("What its changelog says:\n\n" + repo.git("diff", f"{last}..{sha}", "--", "CHANGELOG.md"))


def landed_review(repo, take):
    """Prints what landed on main and no review has looked at, with what docs/careful-review.md needs to start."""
    repo.fetch()
    sha = repo.tip("main")
    since = repo.mark("landed") or repo.tagged(changes.Repo(repo.root).tags()[-1][1:])
    new = repo.landed(since, sha)
    if not new:
        print("Nothing that landed waits for a review")
        return
    if take:
        claim = repo.claim(sha, LANDING)
        if not claim:
            print("Nothing that landed waits for a review: another is on it")
            return
        print(f"This review is yours for {CLAIM.total_seconds() / 3600:g} hours. End it with: verdict pass \"why\" --claim {claim}\n"
              f"or, with the commit that has the mistake: verdict fail \"why\" --claim {claim} --commit COMMIT\n")
    print(f"These landed on main and wait for a review (docs/careful-review.md, As a change lands), up to {sha}:\n\n"
          + "\n".join(repo.git("log", "-1", "--format=%h %an: %s", c) for c in new))


def verdict(repo, word, why, claim=None, commit=None):
    """Says what the review of the commit under way found. With a `claim`, only when that's still the one on it, or what the
    review of what landed found, when it's that one's: a fail names the `commit` with the mistake."""
    repo.fetch()
    if claim and repo.claim_at(LANDING)[0] == claim:
        landed_verdict(repo, word, why, claim, commit)
        return
    sha = repo.tip("stabilize")
    if claim and repo.claim_at(sha)[0] != claim:
        # What was under way may have got a change of WORDS since. The review of it as it is now is then a short one.
        sha = sha and next((old for old in repo.words_since(sha) if repo.claim_at(old)[0] == claim), None)
    if not sha:
        sys.exit("This review isn't yours any more: it took too long and another took it over, or another release is under way. Say nothing.")
    if claim and repo.status(sha, VERDICT) not in (None, "pending"):
        sys.exit("A maintainer has given the verdict meanwhile. Say nothing.")
    repo.say_status(sha, VERDICT, STATES[word], why)
    if repo.status(sha, ALARM):
        repo.say_status(sha, ALARM, "success", "It has come")
    print(f"{repo.version(sha)} ({sha[:8]}): {word}")


def landed_verdict(repo, word, why, claim, commit):
    """What a review found in what landed. A mistake keeps the next release from starting, and stops one that has it."""
    sha = repo.git("log", "-1", "--format=%s", claim).split()[1].rstrip(",")
    if word == "fail":
        if not commit:
            sys.exit("Name the commit that has the mistake: --commit COMMIT")
        commit = repo.git("rev-parse", "--verify", f"{commit}^{{commit}}")
        if not repo.follows(commit, sha):
            sys.exit(f"{commit[:8]} isn't among what this review is of")
        repo.say_status(commit, LANDED, "failure", why)
        repo.set_mark("faulty", commit)
        under_way = repo.tip("stabilize")
        if under_way and not repo.tagged(repo.version(under_way)) and repo.follows(commit, under_way) and repo.review(under_way) != FAILED:
            repo.say_status(under_way, VERDICT, "failure", f"{commit[:8]}: {why}")
            print(f"{repo.version(under_way)}, which is under way, has it: it's stopped")
    else:
        repo.say_status(sha, LANDED, "success", why)
    repo.set_mark("landed", sha)
    repo.set_mark(LANDING, None)
    print(f"What landed up to {sha[:8]}: {word}")


def stopped(repo):
    """The commit under way, when a check or a review has stopped it, or None."""
    sha = repo.tip("stabilize")
    if not sha or repo.tagged(repo.version(sha)):
        return None
    states = [repo.review(sha), *repo.checks(SUITE, sha).values(), *repo.checks(CAREFUL, sha).values()]
    return sha if FAILED in states else None


def fixed(repo, commits, newest=False, made=None, untested=None):
    """Says that what stopped a release, or what a review found on main, is fixed by main's `commits`. A release that was
    stopped goes on with those alone added; or as `made`, which has them added by hand; or, with `newest`, as all of main."""
    repo.fetch()
    main, old, faulty = repo.tip("main"), stopped(repo), repo.mark("faulty")
    if not old and not faulty:
        sys.exit("Nothing is stopped")
    commits = [repo.git("rev-parse", "--verify", f"{c}^{{commit}}") for c in commits]
    if not commits and not newest and not made:
        sys.exit("Name the commits on main that fix it, or say --newest to start again from all that's on main")
    for sha in commits:
        if not repo.follows(sha, main):
            sys.exit(f"{sha[:8]} isn't on main: a fix goes there first")
        if sha in hopper.undone(repo.root, main):
            sys.exit(f"{sha[:8]} was undone on main: name the one that brought it back")
        if not untested and not repo.tests(sha):
            sys.exit(f"{sha[:8]} has no test that would have caught it. Land one and name it too, or say why there can't be one: --untested \"why\"")
    if old and not newest:
        made = repo.git("rev-parse", "--verify", f"{made}^{{commit}}") if made else repo.with_fixes(old, commits)
        if not repo.follows(old, made):
            sys.exit(f"{made[:8]} doesn't have {old[:8]} behind it, the commit that was stopped")
    if old:
        repo.set_mark("retry", main if newest else made)
        print(f"{repo.version(old)} goes on as " + (f"main's newest, {main[:8]}" if newest else f"{made[:8]}: {old[:8]} with its fixes"))
        if newest:
            print("That's a new release, so it takes a go: gauntlet.py waiting")
    if faulty and old and not newest and not repo.follows(faulty, old):
        print(f"What a review found in {faulty[:8]}, which isn't in it, still holds the release after it: once that's fixed on main, say so too")
    elif faulty:
        # First, so that no go for a commit without the fix can slip through between the two.
        repo.set_mark("mended", commits[-1] if commits else main)
        repo.set_mark("faulty", None)
        print(f"What a review found in {faulty[:8]} no longer holds the next release")
    print(f"The next step is within half an hour, or now: gh workflow run gauntlet.yml --repo {REPO} --ref main")


def options():
    """What's asked for, as argparse reads it."""
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="command")
    sub.add_parser("step", help="do what's due")
    review = sub.add_parser("review", help="what waits for a review")
    review.add_argument("--take", action="store_true", help="take it on")
    review.add_argument("--landed", action="store_true", help="of what landed on main, rather than of a release")
    said = sub.add_parser("verdict", help="what a review found")
    said.add_argument("word", choices=STATES)
    said.add_argument("why")
    said.add_argument("--claim", help="the review it's of, as `review --take` printed it")
    said.add_argument("--commit", help="for what landed: the commit with the mistake")
    done = sub.add_parser("fixed", help="what stopped a release is fixed on main")
    done.add_argument("commits", nargs="*", help="the commits on main that fix it, the oldest first")
    done.add_argument("--newest", action="store_true", help="start again from all that's on main, not only the fixes")
    done.add_argument("--as", dest="made", metavar="COMMIT", help="go on with this one, which has the fixes added by hand")
    done.add_argument("--untested", metavar="WHY", help="why a fix has no test")
    sub.add_parser("waiting", help="what the next release would have")
    said = sub.add_parser("go", help="release a commit, once the maintainer has said so")
    said.add_argument("commit", help="one on main, or the end of a stable/X.Y branch")
    said.add_argument("words", help="what they said")
    said = sub.add_parser("let-through", help="don't wait for jobs of the Nightly, once the maintainer has said so")
    said.add_argument("--passed-on", required=True, metavar="COMMIT", help="where they passed, which the release is made of")
    said.add_argument("words", help="what they said")
    said.add_argument("jobs", nargs="+", metavar="JOB")
    return ap.parse_args()


def main():
    args = options()
    # A changelog and a diff hold more than Windows' own encoding can say, which a pipe there takes.
    sys.stdout.reconfigure(encoding="utf-8")
    repo = GitHub(look=args.command != "step")
    if args.command == "verdict":
        return verdict(repo, args.word, args.why, args.claim, args.commit)
    if args.command == "review":
        return (landed_review if args.landed else waits_for_review)(repo, args.take)
    if args.command == "waiting":
        return waiting(repo)
    if args.command == "go":
        return go(repo, args.commit, args.words)
    if args.command == "let-through":
        return let_through(repo, args.jobs, args.passed_on, args.words)
    if args.command == "fixed":
        return fixed(repo, args.commits, args.newest, args.made, args.untested)
    lines = []

    def say(text):
        print(text, flush=True)
        lines.append(f"- {text}")

    step(repo if args.command else Watcher(repo, say), say)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
