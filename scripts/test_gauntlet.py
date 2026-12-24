"""Tests of scripts/gauntlet.py: a pretended GitHub, stepped through what happens to a release on its way."""
import datetime, os, subprocess, tempfile, unittest, unittest.mock

import gauntlet
from gauntlet import FAILED, MISSING, PASSED, RUNNING, step, together, verdict_of

NOW = datetime.datetime(2027, 1, 1, 12, tzinfo=datetime.timezone.utc)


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
        self.hours = 1
        self.alarms = 0

    def alarm(self, sha):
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
            self.assertEqual(repo.steps(), [])
            repo.runs["ci.yml", "fix"] = PASSED
            self.assertEqual(repo.steps()[0], "main=release2 next=release2")
            self.assertEqual(repo.version("release2"), "0.6.0")
            self.assertNotIn("0.6.0", repo.tags)

    def test_a_failure_doesnt_wait_for_the_stages_other_runs(self):
        repo = self.started()
        repo.ends("release1", FAILED, "ci.yml")
        repo.land("fix")
        self.assertEqual(repo.steps()[0], "main=release2 next=release2")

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


class Runs(unittest.TestCase):
    def run_(self, status="completed", conclusion="success", attempt=1, minutes=60, path=".github/workflows/nightly.yml"):
        return {"status": status, "conclusion": conclusion, "run_attempt": attempt, "path": path,
                "updated_at": (NOW - datetime.timedelta(minutes=minutes)).strftime("%Y-%m-%dT%H:%M:%SZ")}

    def test_verdicts(self):
        run = self.run_
        self.assertEqual(verdict_of([], NOW), MISSING)
        self.assertEqual(verdict_of([run()], NOW), PASSED)
        self.assertEqual(verdict_of([run("in_progress", None)], NOW), RUNNING)
        self.assertEqual(verdict_of([run("completed", "failure")], NOW), FAILED)
        self.assertEqual(verdict_of([run("completed", "cancelled"), run()], NOW), PASSED)

    def test_a_nightly_gets_time_to_run_again(self):
        run = self.run_
        self.assertEqual(verdict_of([run("completed", "failure", minutes=2)], NOW), RUNNING)
        self.assertEqual(verdict_of([run("completed", "failure", attempt=2, minutes=2)], NOW), FAILED)
        self.assertEqual(verdict_of([run("completed", "failure", minutes=2, path=".github/workflows/ci.yml")], NOW), FAILED)

    def test_stages(self):
        self.assertEqual(together([PASSED, PASSED]), PASSED)
        self.assertEqual(together([PASSED, RUNNING]), RUNNING)
        self.assertEqual(together([RUNNING, FAILED, MISSING]), FAILED)


if __name__ == "__main__":
    unittest.main()
