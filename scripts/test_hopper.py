"""Tests of scripts/hopper.py, in real git repositories, with GitHub's answers made up."""
import contextlib, io, json, os, re, subprocess, tempfile, time, unittest, unittest.mock

import changes, gauntlet, hopper


class Repos(unittest.TestCase):
    """`work` is somebody's checkout, `repo` the Gauntlet's. A commit fails `smoke` when bad.txt is in it."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.origin, self.work, root = (os.path.join(folder.name, n) for n in ("origin", "work", "root"))
        subprocess.run(["git", "init", "--quiet", "--bare", "--initial-branch=main", self.origin], check=True)
        subprocess.run(["git", "clone", "--quiet", self.origin, self.work], check=True, stderr=subprocess.DEVNULL)
        for name, value in (("core.autocrlf", "false"), ("user.name", "a"), ("user.email", "a@invalid")):
            self.git("config", name, value)
        self.write("Cargo.toml", '[workspace.package]\nversion = "0.5.0"\n')
        self.write("Cargo.lock", "")
        self.write("CHANGELOG.md", "# Changelog\n\n## 0.5.0\n\n- Five.\n")
        self.first = self.commit("Release 0.5.0")
        self.git("tag", "v0.5.0")
        self.git("push", "--quiet", "origin", "v0.5.0", "HEAD:refs/heads/main", "HEAD:refs/heads/hopper")
        subprocess.run(["git", "clone", "--quiet", self.origin, root], check=True)
        self.repo = repo = gauntlet.GitHub(root, look=False)
        repo.git("config", "core.autocrlf", "false")
        self.runs, self.finds, self.started, self.said, self.alarms, self.pushed = [], [], [], {}, [], []
        repo.start = lambda workflow, branch, sha: self.started.append((workflow, branch, sha))
        repo.say_status = lambda sha, context, state, why: self.said.__setitem__(sha, (context, state, why))
        repo.alarm = lambda sha, why=None: self.alarms.append(sha) or len(self.alarms) == 1
        repo.learn = lambda tree: None
        repo.api = self.api
        repo.resume = lambda run: self.started.append(("resume", run)) or self.resumes
        self.resumes = True
        self.real = subprocess.run
        patch = unittest.mock.patch("subprocess.run", self.run_)
        patch.start()
        self.addCleanup(patch.stop)

    def git(self, *args):
        return changes.git(*args, root=self.work).strip()

    def write(self, name, text):
        path = os.path.join(self.work, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)

    def commit(self, subject):
        self.git("add", "--all")
        self.git("commit", "--quiet", "-m", subject)
        return self.git("rev-parse", "HEAD")

    def check_in(self, name, text="1\n", subject=None):
        """A commit of one file, checked in as anyone would."""
        self.write(name, text)
        self.commit(subject or f"Adds {name}")
        return self.lands()

    def lands(self):
        with contextlib.redirect_stdout(None):
            self.pushed.append(hopper.check_in(self.work)[-1])
        return self.pushed[-1]

    # GitHub, as far as the hopper asks it.
    def run_(self, args, **more):
        if args[0] != "gh":
            return self.real(args, **more)
        if "find.yml" in args:
            given = dict(a.split("=", 1) for a in args if "=" in a)
            self.finds.append({"commits": json.loads(given["commits"]), "jobs": given["jobs"], "tip": given["tip"]})
        self.started.append(tuple(args[1:4]))

    def good(self, commit):
        return "bad.txt" not in self.repo.git("ls-tree", "--name-only", commit).split()

    def api(self, path):
        if path.startswith("actions/workflows/ci.yml"):
            # Each push starts the checks, and one that comes while others wait cancels theirs.
            passed_by = set(self.pushed) - {self.repo.tip("hopper")} - {r["head_sha"] for r in self.runs}
            return {"workflow_runs": [*reversed(self.runs), *({"head_sha": c, "event": "push", "status": "completed", "conclusion": "cancelled"} for c in passed_by)]}
        if path.startswith("actions/workflows/find.yml"):
            return {"workflow_runs": [{"id": 1000 + i, "display_title": f"Find what broke {f['tip']}", "status": "completed"}
                                      for i, f in enumerate(self.finds)]}
        number = int(re.search(r"runs/(\d+)/jobs", path)[1])
        if number >= 1000:
            return {"jobs": [{"name": f"{c} / smoke", "conclusion": "success" if self.good(c) else "failure"} for c in self.finds[number - 1000]["commits"]]}
        run = self.runs[number]
        return {"jobs": [{"name": "quality", "conclusion": "success"}, {"name": "gba", "conclusion": "skipped"}, {"name": "smoke", "conclusion": run["conclusion"]}]}

    def checked(self, commit=None, conclusion=None):
        """The quick checks end on `commit`, the newest."""
        self.repo.fetch()
        commit = commit or self.repo.tip("hopper")
        conclusion = conclusion or ("success" if self.good(commit) else "failure")
        self.runs.append({"id": len(self.runs), "head_sha": commit, "event": "push", "status": "completed", "conclusion": conclusion,
                          "run_attempt": 1, "html_url": "https://run"})

    def step(self, n=1):
        said = []
        for _ in range(n):
            self.repo.fetch()
            hopper.step(self.repo, said.append)
        self.repo.fetch()
        return said

    def tips(self):
        return self.repo.tip("main"), self.repo.tip("hopper")


class Main(Repos):
    def test_main_moves_up_to_what_passed(self):
        self.assertEqual(self.step(), [])
        a = self.check_in("a.txt")
        self.step()
        self.assertEqual(self.tips(), (self.first, a))
        self.assertEqual(self.started, [("ci.yml", "hopper", a)], "one that no push started")
        self.checked()
        b = self.check_in("b.txt")
        self.step()
        self.assertEqual(self.tips(), (a, b))
        self.assertIn(("workflow", "run", "pages.yml"), self.started)
        self.assertNotIn(("workflow", "run", "ratings.yml"), self.started)
        self.checked()
        self.check_in("scripts/ratings/ratings.py")
        self.checked()
        self.step()
        self.assertIn(("workflow", "run", "ratings.yml"), self.started)

    def test_main_waits_when_a_workflow_changed_again(self):
        """GitHub would refuse to let main move there."""
        one = self.check_in(".github/workflows/a.yml", "1\n")
        self.checked()
        two = self.check_in(".github/workflows/a.yml", "2\n")
        self.assertIn("main moves with the next that passes", self.step()[-1])
        self.assertEqual((self.tips(), self.alarms), ((self.first, two), []))
        self.checked()
        three = self.check_in("a.txt")
        self.step()
        self.assertEqual(self.tips(), (two, three), "the hopper's newest has the same")
        self.checked()
        self.check_in(".github/workflows/a.yml", "4\n")
        self.step()
        self.assertEqual(self.tips()[0], three, "main has the same")
        self.assertTrue(self.repo.follows(one, three))

    def test_the_bad_one_is_undone_and_the_rest_goes_on(self):
        for i in range(9):
            self.check_in(f"{i}.txt")
        bad = self.check_in("bad.txt", subject="Breaks it")
        for i in range(9, 14):
            self.check_in(f"{i}.txt")
        self.checked()
        last = self.check_in("late.txt")
        self.repo.fetch()
        self.runs.append({"id": 1, "head_sha": self.first, "event": "push", "status": "in_progress", "conclusion": None, "run_attempt": 1})
        self.step(4)
        self.assertIn(("run", "cancel", "1"), self.started, "what's under way has it too")
        self.runs.pop()
        self.assertLessEqual(len(self.finds), 3)
        self.assertTrue(all(f["jobs"] == " smoke " and len(f["commits"]) <= hopper.TRIED + 3 for f in self.finds))
        main, tip = self.tips()
        self.assertEqual(main, self.first)
        self.assertEqual(self.repo.git("rev-parse", f"{tip}^"), last)
        self.assertEqual(self.repo.git("diff", "--name-status", last, tip), "D\tbad.txt")
        said = self.repo.git("log", "-1", "--format=%B", tip)
        self.assertIn("Taken off the hopper: Breaks it", said)
        self.assertIn(f"Taken-off: {bad}", said)
        self.assertEqual(self.said[bad][:2], ("Hopper", "failure"))
        self.checked()
        self.step()
        self.assertEqual(self.tips(), (tip, tip))
        self.assertIn(bad, self.repo.git("log", "--format=%H", tip), "main has it, and what undid it")
        self.assertNotIn(bad, self.repo.landed(self.first, tip))
        self.assertNotIn(tip, self.repo.landed(self.first, tip))

    def test_later_changes_to_the_same_file_go_with_it(self):
        self.write("shared.txt", "1\n")
        self.check_in("bad.txt")
        self.check_in("shared.txt", "2\n")
        good = self.check_in("other.txt")
        self.checked()
        self.step(3)
        self.assertEqual(self.repo.git("diff", "--name-only", self.first, "origin/hopper"), "other.txt")
        self.assertEqual(self.repo.git("rev-parse", "origin/hopper^"), good)

    def test_a_piece_goes_as_a_whole(self):
        """What came in with it, and goes on with its files, may not build without it."""
        self.write("x.txt", "1\n")
        self.checked(self.check_in("shared.txt", "1\n"), "success")
        self.write("bad.txt", "1\n")
        self.write("x.txt", "2\n")
        bad = self.commit("Breaks it")
        self.write("x.txt", "3\n")
        self.write("y.txt", "1\n")
        next_ = self.commit("Goes on")
        self.write("alone.txt", "1\n")
        alone = self.commit("Something else")
        self.write("y.txt", "2\n")
        third = self.commit("Goes on from there")
        self.lands()
        self.checked()
        after = self.check_in("y.txt", "2\nafter\n")
        self.step(4)
        off = hopper.undone(self.repo.root)
        self.assertTrue({bad, next_, third} <= off.keys())
        self.assertNotIn(alone, off)
        self.assertIn(after, off, "it changes the same line")
        self.assertEqual(self.repo.git("ls-tree", "--name-only", "origin/hopper", "--", "bad.txt", "y.txt", "alone.txt"), "alone.txt")

    def test_a_branch_comes_in_and_goes_as_one_merge(self):
        base = self.git("rev-parse", "HEAD")
        self.check_in("shared.txt", "1\n")
        self.git("checkout", "--quiet", "-b", "long", base)
        self.write("shared.txt", "0\n")
        self.commit("Changes the same")
        self.git("merge", "--quiet", "--strategy-option=ours", "-m", "Has the hopper's newest", "origin/hopper")
        self.write("bad.txt", "1\n")
        self.commit("Breaks it")
        self.git("checkout", "--quiet", "-b", "in", "origin/hopper")
        self.git("merge", "--quiet", "--no-ff", "-m", "All of it", "long")
        merge = self.git("rev-parse", "HEAD")
        self.assertEqual(self.lands(), merge)
        self.checked()
        self.step(4)
        self.assertEqual(hopper.undone(self.repo.root).keys(), {merge})
        self.assertEqual(self.repo.git("diff", "--name-only", f"{merge}^1", "origin/hopper"), "")

    def test_what_took_one_off_is_never_undone(self):
        """That would bring back what was wrong."""
        self.check_in("bad.txt")
        self.checked()
        self.step(3)
        tip = self.tips()[1]
        self.assertEqual(len(hopper.undone(self.repo.root)), 1)
        self.good = lambda commit: commit != tip
        self.checked()
        with self.assertRaisesRegex(SystemExit, "was taken off: something later builds on it"):
            self.step(4)
        self.step(2)
        self.assertEqual(self.tips(), (self.first, tip))

    def test_no_more_goes_with_it_than_has_to(self):
        lines = [f"{i}\n" for i in range(30)]
        self.check_in("shared.txt", "".join(lines))
        self.write("bad.txt", "1\n")
        bad = self.check_in("shared.txt", "".join(["bad\n", *lines[1:]]))
        apart = self.check_in("shared.txt", "".join(["bad\n", *lines[1:29], "apart\n"]))
        near = self.check_in("shared.txt", "".join(["near\n", *lines[1:29], "apart\n"]))
        self.checked()
        self.step(3)
        self.assertEqual(self.repo.git("show", "origin/hopper:shared.txt"), "".join([*lines[:29], "apart"]).strip())
        self.assertEqual(set(hopper.undone(self.repo.root)), {bad, near})
        self.assertNotIn(apart, self.said)

    def test_one_that_much_builds_on_stays_in(self):
        self.write("bad.txt", "1\n")
        bad = self.check_in("shared.txt", "0\n")
        for i in range(1, 6):
            tip = self.check_in("shared.txt", f"{i}\n")
        self.checked()
        self.step()
        with self.assertRaisesRegex(SystemExit, "it stays in, and main waits for a mend"):
            self.step()
        self.step(2)
        self.assertEqual((self.tips(), len(self.finds)), ((self.first, tip), 1))
        self.assertIn("mend it on top", self.said[bad][2])

    def test_what_came_since_is_tried_before_anything_is_undone(self):
        self.check_in("bad.txt")
        self.checked()
        self.step()
        self.git("rm", "--quiet", "bad.txt")
        self.commit("Mends it")
        mended = self.lands()
        said = self.step(2)
        self.assertEqual(self.finds[-1]["commits"], [mended])
        self.assertIn("mended it", said[-1])
        self.assertEqual(self.tips(), (self.first, mended))

    def test_an_old_failure_leaves_what_came_back_alone(self):
        """The run that failed is still the newest that ended when the commit it blames is back with its fix."""
        self.write("more.txt", "1\n")
        self.check_in("bad.txt")
        self.checked()
        self.step(3)
        self.assertEqual(len(hopper.undone(self.repo.root)), 1)
        self.git("rm", "--quiet", "bad.txt")
        self.commit("Its fix")
        fixed = self.lands()
        said = self.step(3)
        self.assertIn("was undone since", said[-1])
        self.assertEqual(self.tips(), (self.first, fixed))
        self.checked()
        self.step()
        self.assertEqual(self.tips(), (fixed, fixed))

    def test_the_next_one_is_found_behind_one_that_was_undone(self):
        self.check_in("bad.txt")
        self.checked()
        self.step(3)
        self.check_in("a.txt")
        self.git("checkout", "--quiet", "-b", "other", "origin/hopper")
        self.write("bad.txt", "2\n")
        second = self.check_in("b.txt")
        self.checked()
        self.step(5)
        self.assertIn(second, hopper.undone(self.repo.root))
        self.assertIn("a.txt", self.repo.git("ls-tree", "--name-only", "origin/hopper").split())

    def test_one_that_was_mended_meanwhile_stays(self):
        self.check_in("bad.txt")
        self.checked()
        self.git("rm", "--quiet", "bad.txt")
        self.commit("Mends it")
        mended = self.lands()
        said = self.step(3)
        self.assertEqual(self.tips(), (self.first, mended))
        self.assertIn("mended it", said[-1])

    def test_a_check_that_passes_when_tried_again_blames_nobody(self):
        a = self.check_in("a.txt")
        self.checked(conclusion="failure")
        self.step(2)
        self.assertIn(("run", "rerun", "0"), self.started)
        self.assertEqual(self.tips(), (self.first, a))
        self.runs[0]["run_attempt"] = 3
        with self.assertRaisesRegex(SystemExit, "three times"):
            self.step()

    def test_one_that_was_stopped_goes_on(self):
        """As when our PC didn't begin its jobs."""
        a = self.check_in("a.txt")
        self.checked(conclusion="cancelled")
        self.step()
        self.assertEqual(self.started, [("resume", 0)])
        self.resumes = False
        self.step()
        self.assertEqual(self.started[1:], [("resume", 0), ("ci.yml", "hopper", a)], "nothing of it had begun")
        self.runs[0]["run_attempt"] = 3
        self.step()
        self.assertEqual(self.started[3:], [("ci.yml", "hopper", a)])
        # Newer work is checked by its own run.
        b = self.check_in("b.txt")
        self.step()
        self.assertEqual(self.started[4:], [("ci.yml", "hopper", b)])

    def test_what_fails_on_main_too_blames_nobody(self):
        self.good = lambda commit: False
        a = self.check_in("a.txt")
        self.checked()
        self.step()
        with self.assertRaisesRegex(SystemExit, "main as well"):
            self.step()
        self.step(3)
        self.assertEqual((self.tips(), len(self.finds)), ((self.first, a), 1))

    def test_looking_changes_nothing(self):
        self.check_in("bad.txt")
        tip = self.check_in("a.txt")
        self.checked()
        self.step()
        self.repo.look = True
        self.started.clear()
        self.assertIn("did it", self.step()[-1])
        self.assertEqual((self.tips(), self.started), ((self.first, tip), []))


class Branches(Repos):
    def branch(self, name, days, more=()):
        """A branch with one commit of its own, made `days` ago."""
        self.git("checkout", "--quiet", "-b", name, self.first)
        when = {"GIT_COMMITTER_DATE": f"{int(time.time() - days * 86400)} +0000"}
        with unittest.mock.patch.dict(os.environ, when):
            self.write(f"{name[4:]}.txt", "1\n")
            sha = self.commit(f"Adds {name}")
        self.git("push", "--quiet", "origin", name)
        return sha

    def test_what_is_on_main_goes_and_the_rest_stays(self):
        done, new, quiet = self.branch("dev/done", 2), self.branch("dev/new", 0), self.branch("dev/quiet", 20)
        self.git("checkout", "--quiet", "-b", "main-too", self.first)
        self.git("commit", "--quiet", "--allow-empty", "-m", "Something else")
        self.git("cherry-pick", done, new)
        self.git("push", "--quiet", "origin", "HEAD:refs/heads/main", "HEAD:refs/heads/hopper")
        with unittest.mock.patch.dict(os.environ, {"GITHUB_EVENT_NAME": "push"}):
            self.assertEqual(self.step(), [])
        with unittest.mock.patch.dict(os.environ, {"GITHUB_EVENT_NAME": "schedule"}):
            said = self.step()
        self.assertEqual(said, ["dev/done is all on main: deleted", "Nothing has happened for two weeks on dev/quiet (20 days)"])
        left = self.repo.git("ls-remote", "origin", "refs/heads/dev/*")
        self.assertEqual(re.findall(r"dev/\w+", left), ["dev/new", "dev/quiet"])

    def test_what_was_undone_keeps_its_branch(self):
        """Main's history has those commits, and the branch may be all that has the change."""
        for rebased in (False, True):
            with self.subTest(rebased=rebased):
                name = f"dev/lost{rebased:d}"
                sha = self.branch(name, 2)
                if rebased:
                    self.git("checkout", "--quiet", "-B", "main-too", "origin/main")
                    self.git("commit", "--quiet", "--allow-empty", "-m", "Something else")
                    self.git("cherry-pick", sha)
                    sha = self.git("rev-parse", "HEAD")
                self.git("revert", "--no-commit", sha)
                self.git("commit", "--quiet", "-m", f"Taken off the hopper: it\n\nTaken-off: {sha}")
                self.git("push", "--quiet", "origin", "HEAD:refs/heads/main", "HEAD:refs/heads/hopper")
                self.git("fetch", "--quiet")
                with unittest.mock.patch.dict(os.environ, {"GITHUB_EVENT_NAME": "schedule"}):
                    self.assertEqual(self.step(), [])
                self.assertIn(name, self.repo.git("ls-remote", "origin", "refs/heads/dev/*"))


class First(Repos):
    def test_what_fails_already_keeps_nobody_out(self):
        self.write("scripts/long-files.py", "import os, sys\nsys.exit(os.path.exists('long.txt'))\n")
        self.check_in("a.txt")
        self.write("long.txt", "1\n")
        self.commit("Too long")
        with self.assertRaisesRegex(SystemExit, "Mend that first: scripts/long-files.py"):
            self.lands()
        self.git("push", "--quiet", "origin", "HEAD:refs/heads/hopper")
        self.assertEqual(self.check_in("b.txt"), self.git("rev-parse", "HEAD"))

    def test_lock_files_are_read_only_where_one_can_be_stale(self):
        def ran(name):
            with unittest.mock.patch.object(hopper, "fails", return_value=False) as fails:
                self.check_in(name)
            scripts = [call.args[1] for call in fails.call_args_list]
            self.assertEqual([s for s in hopper.FIRST if s != "scripts/locks.py"], [s for s in scripts if s != "scripts/locks.py"])
            return "scripts/locks.py" in scripts

        self.assertFalse(ran("a.txt") or ran("docs/Cargo.toml.md"))
        self.assertTrue(ran("examples/a/Cargo.toml") and ran("examples/a/Cargo.lock") and ran("examples/a/.cargo/config.toml"))


class Back(Repos):
    def came_to(self, mine):
        self.assertEqual(hopper.fetch(self.work), "")
        return hopper.came_to(self.work, mine)

    def taken_off(self):
        """A commit that was undone, still on the branch it was made on."""
        self.write("bad.txt", "1\n")
        self.write("feature.txt", "1\n")
        bad = self.commit("A feature\n\nIt does something.")
        self.lands()
        self.assertIsNone(self.came_to([bad]))
        self.checked()
        self.step(3)
        well, why = self.came_to([bad])
        self.assertFalse(well)
        self.assertIn("Taken off the hopper: A feature", why)
        return bad

    def test_what_was_undone_comes_back_with_its_fix(self):
        for merged in (False, True):
            with self.subTest(merged=merged):
                self.taken_off()
                if merged:
                    self.checked()
                    self.step()
                self.git("rm", "--quiet", "bad.txt")
                self.commit("Its fix")
                fixed = self.lands()
                self.assertEqual(self.repo.git("ls-remote", "origin", "refs/heads/hopper").split()[0], fixed)
                self.assertIn("feature.txt", self.git("ls-tree", "--name-only", fixed).split())
                self.assertEqual(self.git("log", "-2", "--format=%s"), "Its fix\nA feature")
                self.assertEqual(hopper.undone(self.work), {})
                self.checked()
                self.step()
                self.assertEqual(self.came_to([fixed])[0], True)
                self.git("rm", "--quiet", "feature.txt")
                self.commit("Without it")
                self.lands()
                self.checked()
                self.step()

    def test_what_was_brought_back_by_hand_is_left_as_it_is(self):
        self.taken_off()
        (off,) = hopper.undone(self.work)
        self.git("fetch", "--quiet", "origin", "hopper:refs/remotes/origin/hopper")
        self.git("rebase", "--quiet", "origin/hopper")
        self.write("feature.txt", "mended")
        by_hand = self.commit(f"A feature, mended\n\n{hopper.BACK_ON}: {off}")
        self.assertEqual(self.lands(), by_hand)
        self.assertEqual(hopper.undone(self.work), {})

    def test_each_that_was_undone_is_named(self):
        """The last one checked in stays, and gets to main."""
        self.write("bad.txt", "1\n")
        bad = self.commit("A feature")
        self.write("other.txt", "1\n")
        other = self.commit("Something else")
        self.lands()
        self.checked()
        self.step(3)
        self.checked()
        self.step()
        self.assertEqual(hopper.checked_in(self.work), [bad, other])
        well, why = self.came_to([bad, other])
        self.assertTrue(hopper.follows(self.work, other, "origin/main") and hopper.follows(self.work, bad, "origin/main"))
        self.assertFalse(well)
        self.assertRegex(why, rf"^1 of the commits you checked in was undone in the hopper:\n  {bad[:7]}\w* A feature\n\nTaken off the hopper: ")
        self.assertNotRegex(why, "Something else|Taken-off")
        said = io.StringIO()
        with (contextlib.redirect_stdout(said), unittest.mock.patch.object(changes, "ROOT", self.work),
              unittest.mock.patch("time.sleep"), unittest.mock.patch("sys.argv", ["hopper.py", "--wait"]),
              unittest.mock.patch.object(said, "reconfigure", create=True), self.assertRaises(SystemExit) as end):
            hopper.main()
        self.assertEqual((end.exception.code, said.getvalue().strip()), (1, why))

    def test_what_someone_else_lost_stays_undone(self):
        self.taken_off()
        self.git("checkout", "--quiet", "-b", "other", self.first)
        self.check_in("other.txt")
        self.assertNotIn("feature.txt", self.git("ls-tree", "--name-only", "origin/hopper").split())

    def test_a_branch_brings_back_its_own_alone(self):
        """Even when it's on the hopper of before the other's was undone, and so has that too."""
        self.write("feature.txt", "1\n")
        theirs = self.check_in("bad.txt")
        self.checked()
        # Another worktree, which knows nothing of it.
        other = os.path.join(os.path.dirname(self.work), "other")
        self.git("worktree", "add", "--quiet", "-b", "other", other)
        self.step(3)
        with open(os.path.join(other, "mine.txt"), "w", encoding="utf-8") as f:
            f.write("1\n")
        changes.git("add", "--all", root=other)
        changes.git("commit", "--quiet", "-m", "Mine", root=other)
        with contextlib.redirect_stdout(io.StringIO()) as said:
            tip = hopper.check_in(other)[-1]
        self.assertIn(f"name it with --back:\n  {theirs[:7]}", said.getvalue())
        self.assertEqual(self.git("ls-tree", "--name-only", tip).split(), ["CHANGELOG.md", "Cargo.lock", "Cargo.toml", "mine.txt"])
        with self.assertRaisesRegex(SystemExit, "isn't undone"):
            hopper.check_in(other, ["HEAD"])
        with contextlib.redirect_stdout(None):
            tip = hopper.check_in(other, [theirs])[-1]
        self.assertIn("feature.txt", self.git("ls-tree", "--name-only", tip).split())
        self.assertEqual(hopper.undone(self.work), {})

    def test_a_fetch_that_fails_says_nothing_about_the_work(self):
        mine = self.check_in("a.txt")
        fetch, answers = hopper.fetch, []
        with unittest.mock.patch("time.sleep"), unittest.mock.patch.object(hopper, "fetch", lambda root: answers.pop(0) if answers else fetch(root)):
            answers += ["cannot lock ref"] * 9
            self.checked()
            self.step()
            self.assertEqual(hopper.wait(self.work, [mine]), (True, f"It's on main: {mine[:8]}"))
            answers += ["no network"] * 10
            well, why = hopper.wait(self.work, [mine])
            self.assertFalse(well)
            self.assertIn("isn't known:\nno network", why)
            # Nor does it stop the checking in, unless it goes on.
            answers += ["cannot lock ref"] * 3
            self.check_in("b.txt")
            answers += ["no network"] * 6
            with self.assertRaisesRegex(SystemExit, "Nothing is checked in.*\nno network"):
                self.check_in("c.txt")
        self.git("remote", "set-url", "origin", "nowhere")
        self.assertIn("nowhere", hopper.fetch(self.work))

    def test_who_waits_hears_that_the_hopper_stands_still(self):
        mine = self.check_in("a.txt")
        answers = [None, "It fails on main as well"]
        with unittest.mock.patch("time.sleep") as slept, unittest.mock.patch.object(hopper, "stands_still", lambda root: answers.pop(0)):
            well, why = hopper.wait(self.work, [mine])
        self.assertFalse(well)
        self.assertEqual((slept.call_count, "it isn't your change that did it: It fails on main as well" in why), (10, True))

    def test_the_alarm_is_the_gauntlets(self):
        self.assertEqual(hopper.ALARM, gauntlet.ALARM)

    def test_what_isnt_ready_stays_out(self):
        with self.assertRaisesRegex(SystemExit, "has all of this"):
            self.lands()
        self.write("Cargo.lock", "changed")
        with self.assertRaisesRegex(SystemExit, "Commit what"):
            self.lands()
        self.git("checkout", "--quiet", "Cargo.lock")
        self.check_in("a.txt", "1\n")
        self.git("checkout", "--quiet", "-b", "other", self.first)
        self.write("a.txt", "2\n")
        mine = self.commit("Another a.txt")
        with self.assertRaisesRegex(SystemExit, "by hand"), contextlib.redirect_stderr(io.StringIO()):
            self.lands()
        self.assertEqual(self.git("rev-parse", "other"), mine)

    def test_a_commit_that_credits_an_ai_stays_out(self):
        self.write("a.txt", "1\n")
        self.commit("A button\n\nCo-Authored-By: Claude Opus <noreply@anthropic.com>")
        with self.assertRaisesRegex(SystemExit, "credits an AI.*Co-Authored-By: Claude"):
            self.lands()
        for line in ("Claude-Session: https://claude.ai/code/x", "\U0001f916 Generated with [Claude Code](https://claude.ai/code)"):
            self.assertRegex(f"A button\n\n{line}\n", hopper.CREDIT)
        for line in ("Co-authored-by: Ada <ada@example.com>", "The header is generated with cargo", "Claude reads llms.txt",
                     "`cursor: pointer` is drawn", "Written by hand, with the cursor over it"):
            self.assertNotRegex(f"A button\n\n{line}\n", hopper.CREDIT)
        self.git("commit", "--quiet", "--amend", "-m", "A button\n\nCo-authored-by: Ada <ada@example.com>")
        self.assertEqual(self.lands(), self.git("rev-parse", "HEAD"))


class Release(Repos):
    def test_a_release_thats_out_comes_back(self):
        self.write("changes/a.new.md", "A.\n")
        a = self.check_in("a.txt")
        self.checked()
        self.step()
        candidate, version = self.repo.cut(a)
        self.assertEqual(version, "0.6.0")
        self.write("changes/b.fix.md", "B.\n")
        b = self.check_in("b.txt")
        self.repo.git("tag", "v0.6.0", candidate)
        self.repo.git("push", "--quiet", "origin", "v0.6.0")
        self.step()
        tip = self.tips()[1]
        self.assertEqual(self.repo.git("log", "-1", "--format=%P", tip).split(), [b, candidate])
        self.assertEqual(self.repo.version(tip), "0.6.0")
        self.assertIn("# Changelog\n\n## 0.6.0\n\n- A.\n\n## 0.5.0\n", self.repo.git("show", f"{tip}:CHANGELOG.md"))
        self.assertIn("b.txt", self.repo.git("ls-tree", "--name-only", tip).split())
        self.checked()
        self.step(2)
        self.assertEqual(self.tips(), (tip, tip))
        following, version = self.repo.cut(tip)
        self.assertEqual(version, "0.6.1")
        self.assertIn("## 0.6.1\n\n- B.\n\n## 0.6.0\n\n- A.\n\n## 0.5.0", self.repo.git("show", f"{following}:CHANGELOG.md"))
        self.assertNotIn("a.new.md", self.repo.git("ls-tree", "-r", "--name-only", following))


class Workflows(unittest.TestCase):
    def read(self, name):
        with open(os.path.join(changes.ROOT, ".github", "workflows", name), encoding="utf-8") as f:
            return f.read()

    def test_every_job_can_run_by_itself_on_another_commit(self):
        jobs = re.split(r"(?m)^  ([\w-]+):\n", self.read("ci.yml").split("\njobs:\n")[1])[1:]
        for name, text in zip(jobs[::2], jobs[1::2]):
            if name != gauntlet.BACK:
                self.assertIn(f"contains(inputs.jobs, ' {name} ')", text)
                self.assertEqual(text.count("actions/checkout@"), text.count("ref: ${{ inputs.commit }}"), name)

    def test_the_names_that_jobs_go_by(self):
        text = self.read("ci.yml")
        self.assertEqual(re.findall(r"(?m)^    name: (.*)$", text.split("\njobs:\n")[1]), ["compiles for ${{ matrix.name }}"])
        self.assertEqual(hopper.key("compiles for Android"), "platforms")
        self.assertEqual(hopper.key("smoke"), "smoke")


if __name__ == "__main__":
    unittest.main()
