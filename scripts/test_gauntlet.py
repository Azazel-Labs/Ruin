"""Tests of scripts/gauntlet.py: a pretended GitHub, stepped through what happens to a release on its way."""
import contextlib, datetime, io, os, re, subprocess, tempfile, unittest, unittest.mock

import gauntlet, retry
from gauntlet import FAILED, MISSING, PASSED, RUNNING, step, together, verdict_of



class Pretend:
    """Commits are names. `notes` says whether main's tip has something to release, and `versions` each commit's version."""

    def __init__(self):
        self.branches = {"main": "a"}
        self.versions = {"a": "0.5.0"}
        self.tags = {"0.5.0": "a"}
        self.runs = {}
        self.reviews = {}
        self.notes = False
        self.log = []
        self.cuts = 0
        self.behind = {}
        self.words = {}
        self.marks = {}
        self.hours = 1
        self.alarms = 0
        self.why = None

    def alarm(self, sha, why=None):
        self.alarms += 1
        return self.alarms == 1

    def waited(self, sha):
        return datetime.timedelta(hours=self.hours)

    def fetch(self):
        pass

    def tip(self, branch):
        return self.branches.get(branch)

    def stable(self):
        return [b for b in self.branches if b.startswith("stable/")]

    def version(self, sha):
        return self.versions[sha]

    def tagged(self, version):
        return self.tags.get(version)

    def follows(self, old, new):
        while new and new != old:
            new = self.behind.get(new)
        return old is None or new == old

    def checks(self, workflows, sha):
        return {w: self.runs.get((w, sha), MISSING) for w in workflows}

    def carried(self, workflow, sha):
        """`words` has, for a commit, the one it differs from in words alone."""
        old = self.words.get(sha)
        return old if workflow != "ci.yml" and self.runs.get((workflow, old)) == PASSED else None

    def passed_since(self, old, new):
        while new and new != old:
            if self.runs.get(("ci.yml", new)) == PASSED:
                return True
            new = self.behind.get(new)
        return False

    def mark(self, name):
        return self.marks.get(name)

    def paused(self):
        return self.why

    def age(self, sha):
        return datetime.timedelta(hours=self.hours)

    def review(self, sha):
        return self.reviews.get(sha, MISSING)

    def cut(self, sha):
        if not self.notes:
            return None
        if sha.startswith("release"):
            return sha, self.versions[sha]
        self.cuts += 1
        name = f"release{self.cuts}"
        self.versions[name] = "0.6.0" if "0.6.0" not in self.tags else "0.7.0"
        self.behind[name] = sha
        return name, self.versions[name]

    def push(self, moves):
        self.branches.update(moves)
        self.log.append(" ".join(f"{b}={s}" for b, s in moves.items()))
        return True

    def start(self, workflow, branch, sha):
        assert self.branches[branch] == sha
        self.runs[workflow, sha] = RUNNING
        self.log.append(f"run {workflow} on {branch}")

    def publish(self, sha, version):
        self.tags[version] = sha
        self.log.append(f"publish {version} {sha}")

    # What the test makes happen.
    def fixed(self, name):
        """What `gauntlet.py fixed` does: `name` is the one under way with its fixes."""
        self.behind[name], self.versions[name] = self.branches["next"], self.versions[self.branches["next"]]
        self.marks["retry"] = name

    def land(self, sha, ci=PASSED, notes=True):
        self.behind[sha] = self.branches["main"]
        self.versions[sha] = self.versions[self.branches["main"]]
        self.branches["main"] = sha
        self.runs["ci.yml", sha] = ci
        self.notes |= notes

    def ends(self, sha, state, *workflows):
        for w in workflows:
            assert self.runs[w, sha] == RUNNING, (w, sha)
            self.runs[w, sha] = state

    def steps(self, n=1, **options):
        options.setdefault("reviewed", False)
        self.log = []
        said = []
        for _ in range(n):
            step(self, said.append, **options)
        return self.log


class Steps(unittest.TestCase):
    def started(self):
        repo = Pretend()
        repo.land("b")
        self.assertEqual(repo.steps(), ["main=release1 next=release1", "run ci.yml on next", "run nightly.yml on next"])
        return repo

    def test_nothing_to_release(self):
        repo = Pretend()
        repo.land("b", notes=False)
        self.assertEqual(repo.steps(3), [])

    def test_main_must_have_passed(self):
        for ci in (RUNNING, FAILED, MISSING):
            repo = Pretend()
            repo.land("b", ci)
            self.assertEqual(repo.steps(), [])

    def test_a_release_starts_while_work_keeps_landing(self):
        for newest, starts in ((RUNNING, True), (MISSING, True), (FAILED, False)):
            repo = Pretend()
            repo.land("b")
            repo.land("c", FAILED)
            repo.land("d", newest)
            self.assertEqual(repo.steps()[:1], ["main=release1 next=release1"] if starts else [], newest)
        # What passed before the release that failed says nothing of what came after.
        repo = self.started()
        repo.ends("release1", FAILED, "nightly.yml")
        repo.land("c", RUNNING)
        self.assertEqual(repo.steps(), [])

    def test_a_commit_goes_all_the_way(self):
        repo = self.started()
        self.assertEqual(repo.steps(3), [])
        repo.ends("release1", PASSED, "ci.yml")
        self.assertEqual(repo.steps(), [])
        repo.ends("release1", PASSED, "nightly.yml")
        self.assertEqual(repo.steps(2), ["release=release1", "run careful.yml on release"])
        repo.ends("release1", PASSED, "careful.yml")
        self.assertEqual(repo.steps(), ["publish 0.6.0 release1"])
        repo.notes = False
        self.assertEqual(repo.steps(2), [])

    def test_what_lands_meanwhile_goes_together_in_the_next(self):
        repo = self.started()
        repo.land("c")
        repo.land("d")
        self.assertEqual(repo.steps(2), [])
        repo.ends("release1", PASSED, "ci.yml", "nightly.yml")
        repo.steps()
        repo.ends("release1", PASSED, "careful.yml")
        self.assertEqual(repo.steps(), ["publish 0.6.0 release1"])
        self.assertEqual(repo.steps()[0], "main=release2 next=release2")
        self.assertEqual(repo.version("release2"), "0.7.0")

    def test_a_failure_waits_for_a_fix_and_keeps_the_version(self):
        for stage in ("nightly.yml", "careful.yml"):
            repo = self.started()
            if stage == "careful.yml":
                repo.ends("release1", PASSED, "ci.yml", "nightly.yml")
                repo.steps()
            repo.ends("release1", FAILED, stage)
            self.assertEqual(repo.steps(3), [])
            repo.land("fix", RUNNING)
            repo.land("other")
            self.assertEqual(repo.steps(3), [])
            repo.fixed("release1-fixed")
            self.assertEqual(repo.steps(), ["next=release1-fixed", "run ci.yml on next", "run nightly.yml on next"])
            self.assertEqual(repo.steps(), [])
            self.assertEqual(repo.version("release1-fixed"), "0.6.0")
            self.assertNotIn("0.6.0", repo.tags)

    def test_one_with_its_fixes_goes_out_and_the_next_starts_from_main(self):
        repo = self.started()
        repo.ends("release1", FAILED, "nightly.yml")
        repo.land("fix")
        repo.fixed("release1-fixed")
        repo.steps()
        repo.ends("release1-fixed", PASSED, "ci.yml", "nightly.yml")
        self.assertEqual(repo.steps(), ["release=release1-fixed", "run careful.yml on release"])
        repo.ends("release1-fixed", PASSED, "careful.yml")
        self.assertEqual(repo.steps(), ["publish 0.6.0 release1-fixed"])
        self.assertEqual(repo.steps()[0], "main=release2 next=release2")
        self.assertEqual(repo.version("release2"), "0.7.0")

    def test_one_can_start_again_from_all_of_main(self):
        repo = self.started()
        repo.ends("release1", FAILED, "nightly.yml")
        repo.land("fix", RUNNING)
        repo.marks["retry"] = "fix"
        self.assertEqual(repo.steps(), [])
        repo.runs["ci.yml", "fix"] = PASSED
        self.assertEqual(repo.steps()[0], "main=release2 next=release2")
        self.assertEqual(repo.steps(), [])

    def test_a_failure_nobody_looks_at_raises_the_alarm_once(self):
        repo = self.started()
        repo.ends("release1", FAILED, "nightly.yml")
        self.assertEqual((repo.steps(), repo.alarms), ([], 0))
        repo.hours = 9
        with self.assertRaises(SystemExit):
            repo.steps()
        self.assertEqual(repo.steps(), [])

    def test_a_mistake_in_what_landed_keeps_the_next_from_starting(self):
        repo = Pretend()
        repo.land("b")
        repo.marks["faulty"] = "b"
        self.assertEqual(repo.steps(2), [])
        del repo.marks["faulty"]
        self.assertEqual(repo.steps()[0], "main=release1 next=release1")

    def test_a_pause_keeps_the_next_from_starting_and_lets_the_one_under_way_go_on(self):
        repo = self.started()
        repo.why = "The lost speed comes back first"
        repo.ends("release1", PASSED, "ci.yml", "nightly.yml")
        self.assertIn("release=release1", repo.steps())
        repo.ends("release1", FAILED, "careful.yml")
        repo.fixed("release1b")
        self.assertEqual(repo.steps()[0], "next=release1b")
        repo.ends("release1b", PASSED, "ci.yml", "nightly.yml")
        repo.steps()
        repo.ends("release1b", PASSED, "careful.yml")
        self.assertIn("publish 0.6.0 release1b", repo.steps())
        repo.land("c")
        self.assertEqual(repo.steps(2), [])
        repo.why = None
        self.assertEqual(repo.steps()[0], "main=release2 next=release2")

    def test_a_review_stops_one_that_is_still_in_the_suite(self):
        repo = self.started()
        repo.reviews["release1"] = FAILED
        repo.ends("release1", PASSED, "ci.yml", "nightly.yml")
        self.assertEqual(repo.steps(2), [])

    def test_a_failure_doesnt_wait_for_the_stages_other_runs(self):
        repo = self.started()
        repo.ends("release1", FAILED, "ci.yml")
        repo.fixed("release1-fixed")
        self.assertEqual(repo.steps()[0], "next=release1-fixed")

    def test_when_only_words_changed_ci_alone_runs_again(self):
        repo = self.started()
        repo.ends("release1", PASSED, "ci.yml", "nightly.yml")
        repo.steps()
        repo.ends("release1", PASSED, "careful.yml")
        repo.reviews["release1"] = FAILED
        repo.fixed("release2")
        repo.words["release2"] = "release1"
        self.assertEqual(repo.steps(reviewed=True), ["next=release2", "run ci.yml on next"])
        self.assertEqual(repo.steps(reviewed=True), [])
        repo.ends("release2", PASSED, "ci.yml")
        self.assertEqual(repo.steps(reviewed=True), ["release=release2"])
        self.assertEqual(repo.steps(reviewed=True), [])
        repo.reviews["release2"] = PASSED
        self.assertEqual(repo.steps(reviewed=True), ["publish 0.6.0 release2"])

    def test_a_failure_of_its_own_counts_whatever_passed_before(self):
        repo = self.started()
        repo.runs["nightly.yml", "b"] = PASSED
        repo.words["release1"] = "b"
        repo.ends("release1", PASSED, "ci.yml")
        repo.ends("release1", FAILED, "nightly.yml")
        self.assertEqual(repo.steps(), [])

    def test_the_review(self):
        for said, published in ((MISSING, False), (RUNNING, False), (FAILED, False), (PASSED, True)):
            repo = self.started()
            repo.ends("release1", PASSED, "ci.yml", "nightly.yml")
            repo.steps()
            repo.ends("release1", PASSED, "careful.yml")
            repo.reviews["release1"] = said
            self.assertEqual(repo.steps(reviewed=True), ["publish 0.6.0 release1"] if published else [])

    def test_a_late_review_raises_the_alarm_once_and_publishes_nothing(self):
        repo = self.started()
        repo.ends("release1", PASSED, "ci.yml", "nightly.yml")
        repo.steps()
        repo.ends("release1", PASSED, "careful.yml")
        repo.hours = 13
        with self.assertRaises(SystemExit):
            repo.steps(reviewed=True)
        self.assertEqual(repo.steps(3, reviewed=True), [])
        # Whoever comes to it at last isn't late, and what they say counts.
        repo.reviews["release1"] = RUNNING
        self.assertEqual(repo.steps(reviewed=True), [])
        repo.reviews["release1"] = PASSED
        self.assertEqual(repo.steps(reviewed=True), ["publish 0.6.0 release1"])

    def test_a_review_that_found_something_stops_it_even_when_none_is_waited_for(self):
        repo = self.started()
        repo.ends("release1", PASSED, "ci.yml", "nightly.yml")
        repo.steps()
        repo.ends("release1", PASSED, "careful.yml")
        repo.reviews["release1"] = FAILED
        self.assertEqual(repo.steps(reviewed=False), [])

    def test_an_urgent_fix_goes_out_past_the_one_under_way(self):
        repo = self.started()
        repo.branches["stable/0.5"] = "s"
        repo.versions["s"] = "0.5.1"
        self.assertEqual(repo.steps(), [])
        repo.runs["ci.yml", "s"] = PASSED
        self.assertEqual(repo.steps(), ["run careful.yml on stable/0.5"])
        repo.ends("s", PASSED, "careful.yml")
        self.assertEqual(repo.steps(), ["publish 0.5.1 s"])
        self.assertEqual(repo.steps(), [])
        self.assertEqual(repo.checks(["nightly.yml"], "release1"), {"nightly.yml": RUNNING})

    def test_next_never_goes_backwards(self):
        repo = Pretend()
        repo.branches["next"] = "elsewhere"
        repo.versions["elsewhere"] = "0.5.0"
        repo.land("b")
        with self.assertRaises(SystemExit):
            repo.steps()

    def test_looking_changes_nothing(self):
        repo = Pretend()
        repo.land("b")
        said = []
        step(gauntlet.Watcher(repo, said.append), said.append)
        self.assertEqual(repo.log, [])
        self.assertEqual(repo.branches, {"main": "b"})


class Claims(unittest.TestCase):
    """Taking a review on, against a real git repository, with the statuses pretended."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.origin, self.said = os.path.join(folder.name, "origin"), {}
        git = lambda *args, at=None: subprocess.run(["git", *(["-C", at] if at else []), *args], check=True, capture_output=True, encoding="utf-8").stdout.strip()
        git("init", "--quiet", "--bare", self.origin)
        self.reviewers = []
        for name in ("one", "two"):
            root = os.path.join(folder.name, name)
            git("clone", "--quiet", self.origin, root)
            repo = gauntlet.GitHub(root)
            repo.status = lambda sha, context: self.said.get(context)
            self.reviewers.append(repo)
            if name == "one":
                git("-c", "user.name=a", "-c", "user.email=a@invalid", "commit", "--quiet", "--allow-empty", "-m", "a", at=root)
                git("push", "--quiet", "origin", "HEAD:refs/heads/release", at=root)
                self.sha = git("rev-parse", "HEAD", at=root)

    def test_one_has_it_at_a_time(self):
        one, two = self.reviewers
        self.assertFalse(one.claimed(self.sha))
        claim = one.claim(self.sha)
        self.assertEqual(two.claim_at(self.sha)[0], claim)
        self.assertTrue(two.claimed(self.sha))
        self.assertIsNone(two.claim(self.sha))

    def test_of_two_that_saw_it_free_one_gets_it(self):
        one, two = self.reviewers
        look = two.claim_at
        two.claim_at = lambda sha: (None, None)  # it looked just before the other took it
        claim = one.claim(self.sha)
        self.assertIsNone(two.claim(self.sha))
        self.assertEqual(look(self.sha)[0], claim)

    def test_one_that_went_silent_is_taken_over(self):
        one, two = self.reviewers
        first = one.claim(self.sha)
        with unittest.mock.patch.object(gauntlet, "CLAIM", datetime.timedelta(seconds=-60)):
            second = two.claim(self.sha)
        self.assertEqual(one.claim_at(self.sha)[0], second)
        self.assertNotEqual(first, second)
        with self.assertRaises(SystemExit):
            gauntlet.verdict(one, "pass", "...", first)

    def test_a_verdict_given_meanwhile_ends_it(self):
        one, _ = self.reviewers
        self.said[gauntlet.VERDICT] = "success"
        self.assertIsNone(one.claim(self.sha))


class Fixes(unittest.TestCase):
    """A stopped release that gets its fixes, and reviews of what lands, in real git repositories."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        origin, self.root = os.path.join(folder.name, "origin"), os.path.join(folder.name, "one")
        subprocess.run(["git", "init", "--quiet", "--bare", origin], check=True)
        subprocess.run(["git", "clone", "--quiet", origin, self.root], check=True, stderr=subprocess.DEVNULL)
        self.repo = gauntlet.GitHub(self.root)
        self.repo.git("config", "core.autocrlf", "false")
        self.said, self.failed = {}, set()
        self.repo.status = lambda sha, context: self.said.get((sha, context))
        self.repo.say_status = lambda sha, context, state, why: self.said.__setitem__((sha, context), state)
        self.repo.api = lambda path: {"statuses": [{"context": c, "state": s, "description": "why"} for (sha, c), s in self.said.items() if sha in path]}
        self.repo.checks = lambda workflows, sha: {w: FAILED if sha in self.failed else PASSED for w in workflows}
        self.write("CHANGELOG.md", "# Changelog\n\n## 0.5.0\n\n- Five.")
        self.write("Cargo.lock", "")
        self.write("Cargo.toml", '[workspace.package]\nversion = "0.5.0"')
        self.repo.git("tag", "v0.5.0")
        self.write("a.rs", "1\n2\n3")
        self.write("changes/a.new.md", "A.")
        self.release, _ = self.repo.cut(self.repo.git("rev-parse", "HEAD"))
        self.repo.git("reset", "--quiet", "--hard", self.release)
        self.repo.git("push", "--quiet", "origin", "v0.5.0", "HEAD:refs/heads/main", "HEAD:refs/heads/next")
        self.failed.add(self.release)

    def write(self, name, text, more=()):
        for name, text in ((name, text), *more):
            path = os.path.join(self.root, name)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8", newline="\n") as f:
                f.write(text + "\n")
        self.repo.git("add", "--all")
        self.repo.git("-c", "user.name=a", "-c", "user.email=a@invalid", "commit", "--quiet", "-m", name)
        return self.repo.git("rev-parse", "HEAD")

    def land(self, *args, **more):
        sha = self.write(*args, **more)
        self.repo.git("push", "--quiet", "origin", "HEAD:refs/heads/main")
        return sha

    def fixed(self, *args, **more):
        with contextlib.redirect_stdout(io.StringIO()) as out:
            gauntlet.fixed(self.repo, *args, **more)
        return out.getvalue()

    def test_it_goes_on_with_its_fixes_alone(self):
        self.land("new.rs", "Not for this one")
        fix = self.land("a.rs", "1\n2\nthree", more=[("tests/a.rs", "3 is three"), ("changes/b.fix.md", "B.")])
        self.fixed([fix])
        retry = self.repo.mark("retry")
        self.assertEqual(self.repo.git("diff", "--name-only", self.release, retry).split(), ["CHANGELOG.md", "a.rs", "changes/b.fix.md", "tests/a.rs"])
        self.assertIn("## 0.6.0\n\n- A.\n- B.", self.repo.git("show", f"{retry}:CHANGELOG.md"))
        self.assertTrue(self.repo.push({"next": retry}))
        self.assertEqual(self.repo.tip("next"), retry)
        # Once that's out, main's next has it behind it in the changelog, and `next` may go back to main.
        self.repo.git("tag", "v0.6.0", retry)
        self.land("changes/c.fix.md", "C.")
        candidate, version = self.repo.cut(self.repo.tip("main"))
        self.assertEqual(version, "0.6.1")
        self.assertIn("## 0.6.1\n\n- C.\n\n## 0.6.0\n\n- A.\n- B.\n\n## 0.5.0", self.repo.git("show", f"{candidate}:CHANGELOG.md"))
        self.assertTrue(self.repo.push({"main": candidate, "next": candidate}))
        self.assertEqual(self.repo.tip("next"), candidate)

    def test_the_review_after_that_is_of_the_fixes(self):
        self.said[self.release, gauntlet.VERDICT] = "failure"
        self.repo.claim_at = lambda sha: ("claim", None) if sha == self.release else (None, None)
        self.fixed([self.land("tests/a.rs", "1")])
        retry = self.repo.mark("retry")
        self.assertEqual(self.repo.reviewed(retry), (self.release, "failure", "why", False))
        self.assertIsNone(self.repo.reviewed(self.repo.tip("main")))

    def test_what_isnt_a_fix(self):
        with self.assertRaisesRegex(SystemExit, "Name the commits"):
            self.fixed([])
        with self.assertRaisesRegex(SystemExit, "isn't on main"):
            self.fixed([self.write("tests/b.rs", "1")])
        with self.assertRaisesRegex(SystemExit, "no test"):
            self.fixed([self.land("b.rs", "1")])
        self.fixed([self.land("c.rs", "1")], untested="It's only seen on a watch")
        self.fixed([self.land("d.rs", "1\n#[test]")])
        self.fixed([], newest=True)
        self.assertEqual(self.repo.mark("retry"), self.repo.tip("main"))
        self.land("a.rs", "1")
        with self.assertRaisesRegex(SystemExit, "by hand"):
            self.fixed([self.land("a.rs", "one", more=[("tests/a.rs", "1")])])
        self.failed.clear()
        with self.assertRaisesRegex(SystemExit, "Nothing is stopped"):
            self.fixed([], newest=True)

    def landed(self, take=True):
        with contextlib.redirect_stdout(io.StringIO()) as out:
            gauntlet.landed_review(self.repo, take)
        found = re.search(r"--claim (\w+)", out.getvalue())
        return out.getvalue(), found and found[1]

    def test_what_lands_is_reviewed_once(self):
        self.repo.git("tag", "--delete", "v0.5.0")
        self.repo.git("push", "--quiet", "origin", "--delete", "v0.5.0")
        self.repo.git("tag", "v0.6.0", self.release)
        self.repo.git("push", "--quiet", "origin", "v0.6.0")
        self.assertIn("Nothing that landed", self.landed()[0])
        self.land("docs/a.md", "Words")
        self.assertIn("Nothing that landed", self.landed()[0])
        self.land("b.rs", "1")
        said, claim = self.landed()
        self.assertIn("b.rs", said)
        self.assertNotIn("docs/a.md", said)
        self.assertIn("another is on it", self.landed()[0])
        with contextlib.redirect_stdout(None):
            gauntlet.verdict(self.repo, "pass", "Fine", claim)
        self.assertIn("Nothing that landed", self.landed()[0])

    def test_a_mistake_in_what_landed_stops_the_one_that_has_it(self):
        self.failed.clear()
        faulty = self.land("b.rs", "1")
        self.repo.git("push", "--quiet", "origin", f"{faulty}:refs/heads/next")
        self.land("c.rs", "1")
        claim = self.landed()[1]
        with contextlib.redirect_stdout(None):
            with self.assertRaisesRegex(SystemExit, "--commit"):
                gauntlet.verdict(self.repo, "fail", "It's blurry", claim)
            gauntlet.verdict(self.repo, "fail", "It's blurry", claim, faulty)
        self.assertEqual(self.repo.mark("faulty"), faulty)
        self.assertEqual(self.repo.review(faulty), FAILED)
        self.fixed([self.land("tests/b.rs", "1")])
        self.assertIsNone(self.repo.mark("faulty"))
        self.assertEqual(self.repo.git("diff", "--name-only", faulty, self.repo.mark("retry")), "tests/b.rs")

    def test_a_mistake_that_landed_after_the_stopped_one_holds_the_next(self):
        faulty = self.land("b.rs", "1")
        self.repo.set_mark("faulty", faulty)
        self.fixed([self.land("tests/a.rs", "1")])
        self.assertEqual(self.repo.mark("faulty"), faulty)
        self.fixed([], newest=True)
        self.assertIsNone(self.repo.mark("faulty"))


class Words(unittest.TestCase):
    """A repository of its own, where runs passed on the commits in `passed`."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.repo = gauntlet.GitHub(folder.name, look=False)
        self.passed, self.ran = set(), "2100-01-01T00:00:00Z"
        self.repo.api = lambda path: {"workflow_runs": [
            {"event": "workflow_dispatch", "created_at": self.ran}] * (re.search(r"head_sha=(\w+)", path)[1] in self.passed)}
        self.repo.git("init", "--quiet")
        self.write("crates/a.rs", "1")
        self.first = self.write("README.md", "Hello")
        self.passed.add(self.first)

    def write(self, name, text):
        path = os.path.join(self.repo.root, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(text + "\n")
        self.repo.git("add", "--all")
        self.repo.git("-c", "user.name=a", "-c", "user.email=a@invalid", "commit", "--quiet", "-m", name)
        return self.repo.git("rev-parse", "HEAD")

    def test_a_pass_counts_while_only_words_change(self):
        for name in ("changes/a.fix.md", "CHANGELOG.md", "docs/guide.md", "deny.toml", "scripts/gauntlet.py", ".github/workflows/gauntlet.yml"):
            sha = self.write(name, name)
            self.assertEqual([self.repo.carried(w, sha) for w in ("ci.yml", "nightly.yml", "careful.yml")], [None, self.first, self.first], name)

    def test_anything_else_ends_it(self):
        for name in ("crates/a.rs", "README.md", "Cargo.toml", "docs/fixtures/a.md", "scripts/careful/costs.py", ".github/workflows/nightly.yml"):
            sha = self.write(name, f"{name} 2")
            self.assertIsNone(self.repo.carried("nightly.yml", sha), name)
            self.passed.add(sha)
            self.assertEqual(self.repo.carried("nightly.yml", self.write("CHANGELOG.md", name)), sha)

    def test_code_that_changed_and_changed_back_ends_it_too(self):
        self.write("crates/a.rs", "2")
        self.assertIsNone(self.repo.carried("nightly.yml", self.write("CHANGELOG.md", "a")))

    def test_a_note_that_allows_or_breaks_something_has_the_careful_checks_again(self):
        for name, text in (("changes/a.fix.md", "Faster. <!-- allow: web -->"), ("changes/b.breaking.md", "- Breaking: `a` is gone.")):
            sha = self.write(name, text)
            self.assertEqual([self.repo.carried(w, sha) for w in ("nightly.yml", "careful.yml")], [self.first, None])
            os.remove(os.path.join(self.repo.root, name))
            self.passed.add(self.write("CHANGELOG.md", name))
            self.first = self.repo.git("rev-parse", "HEAD")

    def test_a_release_since_has_them_again(self):
        sha = self.write("CHANGELOG.md", "a")
        self.repo.git("-c", "user.name=a", "-c", "user.email=a@invalid", "tag", "-a", "v0.5.1", "-m", "0.5.1")
        self.assertEqual(self.repo.carried("careful.yml", sha), self.first)
        self.ran = "2001-01-01T00:00:00Z"
        self.assertIsNone(self.repo.carried("careful.yml", sha))


class Runs(unittest.TestCase):
    def run_(self, status="completed", conclusion="success", attempt=1):
        return {"id": 7, "status": status, "conclusion": conclusion, "run_attempt": attempt, "event": "workflow_dispatch"}

    def test_verdicts(self):
        run = self.run_
        self.assertEqual(verdict_of([]), MISSING)
        self.assertEqual(verdict_of([run()]), PASSED)
        self.assertEqual(verdict_of([run("in_progress", None)]), RUNNING)
        self.assertEqual(verdict_of([run("completed", "failure")]), FAILED)
        self.assertEqual(verdict_of([run("completed", "cancelled"), run()]), PASSED)

    def checks(self, *answers, workflow="nightly.yml", dropped=False):
        """The state of `workflow` when GitHub gives these `answers`, and whether it was asked to run jobs again."""
        repo = gauntlet.GitHub(look=False)
        answers = iter(answers)
        with unittest.mock.patch.object(repo, "api", lambda path: next(answers)), unittest.mock.patch("time.sleep"), \
                unittest.mock.patch("retry.again", return_value=dropped) as again:
            return repo.checks([workflow], "abc")[workflow], again.called

    def test_what_github_dropped_runs_again(self):
        failed = {"workflow_runs": [self.run_(conclusion="failure")]}
        self.assertEqual(self.checks(failed, dropped=True), (RUNNING, True))
        self.assertEqual(self.checks(failed), (FAILED, True))
        self.assertEqual(self.checks(failed, workflow="ci.yml", dropped=True), (FAILED, False))

    def test_a_job_that_got_no_machine_is_tried_longer_than_one_that_hung(self):
        def again(attempt, *notes):
            jobs = [{"id": i, "name": f"job {i}", "conclusion": "cancelled"} for i in range(len(notes))]
            answer = lambda path: [{"jobs": jobs}] if path.startswith("actions/") else [[{"message": notes[int(path.split("/")[1])]}]]
            with unittest.mock.patch("retry.api", answer), unittest.mock.patch("subprocess.run") as run, unittest.mock.patch("builtins.print"):
                said = retry.again(7, attempt)
            self.assertEqual(said, run.called)
            return said

        none = "The job was not acquired by Runner of type hosted even after multiple attempts"
        hung = "The job has exceeded the maximum execution time of 45m0s"
        self.assertTrue(again(1, none) and again(1, hung) and again(1, none, hung))
        self.assertTrue(again(2, none) and again(retry.TRIES - 1, none, none))
        self.assertFalse(again(2, hung) or again(2, none, hung) or again(retry.TRIES, none))
        self.assertFalse(again(1, "Process completed with exit code 1.") or again(1, none, "Process completed with exit code 1."))

    def test_a_run_with_only_its_last_job_left_is_waited_for(self):
        going = self.run_("in_progress", None)
        jobs = lambda *states: {"jobs": [{"name": n, "status": s} for n, s in zip(["test", gauntlet.BACK], states)]}
        self.assertEqual(self.checks({"workflow_runs": [going]}, jobs("completed", "in_progress"), going,
                                     jobs("completed", "completed"), self.run_()), (PASSED, False))
        self.assertEqual(self.checks({"workflow_runs": [going]}, jobs("in_progress")), (RUNNING, False))

    def test_each_stage_comes_back_when_its_jobs_are_done(self):
        for workflow in {*gauntlet.NEXT, *gauntlet.CAREFUL}:
            with open(os.path.join(gauntlet.changes.ROOT, ".github", "workflows", workflow), encoding="utf-8") as f:
                jobs = re.split(r"(?m)^  ([\w-]+):\n", f.read().split("\njobs:\n")[1])[1:]
            names, last = jobs[::2], jobs[-1]
            self.assertEqual(names[-1], gauntlet.BACK, workflow)
            needs = re.search(r"needs:\s*\[(.*?)\]", last, re.S)[1]
            self.assertEqual(re.findall(r"[\w-]+", needs), names[:-1], f"{workflow}: its last job needs every other")

    def test_stages(self):
        self.assertEqual(together([PASSED, PASSED]), PASSED)
        self.assertEqual(together([PASSED, RUNNING]), RUNNING)
        self.assertEqual(together([RUNNING, FAILED, MISSING]), FAILED)


if __name__ == "__main__":
    unittest.main()
