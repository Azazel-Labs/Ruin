"""Tests of what the careful checks hold a release to (scripts/careful/best.py, costs.py and speed.py)."""
import contextlib, copy, io, json, os, sys, tempfile, unittest, unittest.mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "careful"))
import best, costs, speed

OLD = {"until": "0.5.0", "counted": {"web": {"ruin.wasm": 1_000_000}, "memory": {"idle, peak": 1_000_000, "starting up, peak": 1_000_000}},
       "speed": {"idle (ruin)": {"release": "0.4.0"}}, "raised": []}
OK = {"by": "Nick", "on": "2026-12-27", "said": "yes", "link": "https://example.com"}


def changed(**names):
    """OLD with some of its parts changed in place."""
    new = copy.deepcopy(OLD)
    for name, change in names.items():
        change(new[name])
    return new


class Marks(unittest.TestCase):
    def test_nothing_changed(self):
        self.assertEqual(best.problems(OLD, OLD), [])
        self.assertEqual(best.problems(OLD, None), [])

    def test_better_needs_no_word(self):
        self.assertEqual(best.problems(changed(counted=lambda c: c["web"].update({"ruin.wasm": 900_000})), OLD), [])
        self.assertEqual(best.problems(changed(speed=lambda s: s.update({"idle (ruin)": {"release": "0.5.0", "times": 0.9}})), OLD), [])

    def test_worse_needs_a_line_with_an_ok(self):
        larger = lambda c: c["web"].update({"ruin.wasm": 1_100_000})
        line = {"what": "web: ruin.wasm", "from": 1_000_000, "to": 1_100_000, "why": "Tables", "ok": OK}
        self.assertEqual(len(best.problems(changed(counted=larger), OLD)), 1)
        self.assertEqual(best.problems(changed(counted=larger, raised=lambda r: r.append(line)), OLD), [])
        for wrong in ({**line, "ok": None}, {**line, "ok": {**OK, "said": " "}}, {**line, "why": ""}, {**line, "to": 1_050_000},
                      {k: v for k, v in line.items() if k != "ok"}):
            self.assertTrue(best.problems(changed(counted=larger, raised=lambda r: r.append(wrong)), OLD), wrong)

    def test_a_line_counts_for_one_release(self):
        line = {"what": "web: ruin.wasm", "from": 900_000, "to": 1_100_000, "why": "Tables", "ok": OK}
        old = changed(raised=lambda r: r.append(line))
        new = copy.deepcopy(old)
        new["counted"]["web"]["ruin.wasm"] = 1_100_000
        self.assertEqual(len(best.problems(new, old)), 1)

    def test_a_scene_held_to_a_later_release(self):
        later = lambda s: s.update({"idle (ruin)": {"release": "0.5.0"}})
        self.assertEqual(len(best.problems(changed(speed=later), OLD)), 1)
        line = {"what": "speed: idle (ruin)", "from": "0.4.0", "to": "0.5.0", "why": "It draws more", "ok": OK}
        self.assertEqual(best.problems(changed(speed=later, raised=lambda r: r.append(line)), OLD), [])

    def test_a_mark_that_is_gone(self):
        self.assertEqual(len(best.problems(changed(speed=dict.clear), OLD)), 1)
        line = {"what": "speed: idle (ruin)", "from": "0.4.0", "to": None, "why": "The scene is gone", "ok": OK}
        self.assertEqual(best.problems(changed(speed=dict.clear, raised=lambda r: r.append(line)), OLD), [])

    def test_a_release_teaches_only_what_it_did_better(self):
        new = copy.deepcopy(OLD)
        best.learn(new, {"counted": {"web": {"ruin.wasm": 1_020_000, "ruin.js": 5}, "memory": {"idle, peak": 990_000, "starting up, peak": 930_000}},
                         "speed": {"idle (ruin)": 0.8, "hover (ruin)": None}}, "0.6.0")
        self.assertEqual(new["counted"], {"web": {"ruin.wasm": 1_000_000, "ruin.js": 5}, "memory": {"idle, peak": 990_000, "starting up, peak": 1_000_000}})
        self.assertEqual(new["speed"], {"idle (ruin)": {"release": "0.6.0", "times": 0.8}, "hover (ruin)": {"release": "0.6.0"}})
        self.assertEqual(new["until"], "0.6.0")
        self.assertEqual(best.problems(new, OLD), [])

    def test_the_file_itself(self):
        self.assertEqual(best.problems(best.load(), None), [])


class Costs(unittest.TestCase):
    def compare(self, old, new, held=OLD, before=OLD):
        """(What the check says, whether it stops the release) for the web's bytes in the last release and in this one."""
        with tempfile.TemporaryDirectory() as folder:
            paths = [os.path.join(folder, n) for n in ("old.json", "new.json", "found.json")]
            for path, n in zip(paths, (old, new)):
                with open(path, "w", encoding="utf-8") as f:
                    json.dump({"web": {"ruin.wasm": n}}, f)
            said, stopped = io.StringIO(), False
            with (unittest.mock.patch.object(best, "load", lambda: held), unittest.mock.patch.object(best, "before", lambda: before),
                  unittest.mock.patch.object(sys, "argv", ["costs.py", "compare", *paths]), contextlib.redirect_stdout(said),
                  unittest.mock.patch.dict(os.environ, {"GITHUB_STEP_SUMMARY": ""})):
                try:
                    costs.main()
                except SystemExit:
                    stopped = True
            with open(paths[2], encoding="utf-8") as f:
                self.assertEqual(json.load(f), {"counted": {"web": {"ruin.wasm": new}}})
            return said.getvalue(), stopped

    def test_a_little_more_each_time_adds_up(self):
        most = int(1_000_000 * (1 + costs.GROUPS["web"][1])) + costs.GROUPS["web"][2]
        self.assertFalse(self.compare(1_000_000, 1_020_000)[1])
        # As little over the last release, and too much over the best.
        self.assertTrue(self.compare(most, most + 20_000)[1])

    def test_what_the_last_release_did_better_counts_already(self):
        self.assertTrue(self.compare(900_000, 990_000)[1])

    def test_a_raised_mark_counts_over_the_last_release(self):
        held = changed(counted=lambda c: c["web"].update({"ruin.wasm": 1_200_000}), raised=lambda r: r.append(
            {"what": "web: ruin.wasm", "from": 1_000_000, "to": 1_200_000, "why": "Tables", "ok": OK}))
        self.assertFalse(self.compare(1_000_000, 1_200_000, held)[1])


class Packed(unittest.TestCase):
    def test_a_checkout_between_releases_isnt_the_last_one(self):
        """It still has the last one's version, and the last one's crates from crates.io would hide how it grew."""
        def ran(command, **how):
            if "--points-at" in command:
                return unittest.mock.Mock(stdout=self.tags)
            os.makedirs(os.path.join(command[-1], "ruin"))

        with tempfile.TemporaryDirectory() as root, unittest.mock.patch("costs.subprocess.run", ran), unittest.mock.patch("costs.fetch") as fetch:
            os.makedirs(os.path.join(root, "crates", "ruin"))
            with open(os.path.join(root, "Cargo.toml"), "w") as f:
                f.write('[workspace.package]\nversion = "0.5.0"\n')
            self.tags = "v0.4.0\n"
            self.assertEqual(list(costs.packed(root)), ["ruin"])
            fetch.assert_not_called()
            costs.packed.cache_clear()
            self.tags, fetch.side_effect = "v0.5.0\n", ConnectionError
            with self.assertRaises(ConnectionError):
                costs.packed(root)


class Work(unittest.TestCase):
    def test_it_goes_by_whole_runs_under_the_marks_names(self):
        rows = [{"scene": "live-numbers", "library": "ruin-im", "allocations": 4.7, "bytes": 255264}, {"scene": "feed", "library": "ruin", "unavailable": "why"}]
        with unittest.mock.patch("costs.bench", lambda root, *how: self.assertNotIn("--smoke", how) or rows):
            self.assertEqual(costs.work("."), {"Live numbers (Ruin im), allocations": 5, "Live numbers (Ruin im), bytes": 255264})
        self.assertLessEqual({"Live numbers (Ruin im), allocations", "Startup (Ruin), bytes"}, best.load()["counted"]["work"].keys())


class Speed(unittest.TestCase):
    KEY = ("idle", "ruin")

    def compare(self, old, new, again=None):
        """What's said of a scene whose rounds took `old` in 0.4.0, which it's held to, and `new` in this one."""
        return speed.compare({"0.4.0": {self.KEY: old}, "0.5.0": {self.KEY: [1.5] * 3}}, {self.KEY: new}, {"idle (ruin)": "0.4.0"},
                             "0.5.0", lambda version, key: again or (old, new))

    def test_it_is_held_to_the_fastest(self):
        _, wrong, found = self.compare([10, 10, 11], [12, 12, 13])
        self.assertEqual((len(wrong), found), (1, {}))
        self.assertIn("0.4.0", wrong[0])

    def test_what_a_second_look_doesnt_see_is_let_go(self):
        self.assertEqual(self.compare([10, 10, 11], [12, 12, 13], ([10, 14], [10, 12]))[1], [])

    def test_only_a_clear_gain_moves_the_mark(self):
        self.assertEqual(self.compare([10, 10, 11], [9, 9, 9])[2], {"idle (ruin)": 0.9})
        self.assertEqual(self.compare([10, 10, 11], [9.8, 9.8, 9.8])[2], {})

    def test_a_new_scene_starts_at_this_release(self):
        rows, wrong, found = speed.compare({"0.5.0": {self.KEY: [10, 10]}}, {self.KEY: [10, 10]}, {}, "0.5.0", None)
        self.assertEqual((wrong, found, rows[0][1]), ([], {"idle (ruin)": None}, "0.5.0"))

    def test_a_mark_that_cant_be_timed_stops_it(self):
        self.assertEqual(len(speed.compare({"0.5.0": {}}, {self.KEY: [10]}, {"idle (ruin)": "0.4.0"}, "0.5.0", None)[1]), 1)


if __name__ == "__main__":
    unittest.main()
