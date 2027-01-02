"""Memory peaks in performance history keep the phases measured by the harness."""

import json
import tempfile
import unittest
from pathlib import Path

import record


class Preparation(unittest.TestCase):
    def test_setup_and_running_peaks_follow_the_scene_and_library(self):
        def row(scene, library):
            return dict(scene=scene, library=library, median_us=1, p99_us=2, allocations=0, bytes=0)

        rows = [row("idle", "ruin"), row("idle", "ruin-im"), row("feed", "ruin")]
        memory = [
            dict(scene="feed", library="ruin", held=4, peak=9, starting=9, running=6),
            dict(scene="idle", library="ruin-im", held=5, peak=8),
            dict(scene="idle", library="ruin", held=3, peak=7, starting=0, running=7),
        ]
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)
            (path / "round-1.json").write_text(json.dumps(rows))
            (path / "memory.json").write_text(json.dumps(memory))
            idle, old, feed = record.prepare(path)["results"]
        self.assertEqual((idle["starting"], idle["running"], idle["peak"]), (0, 7, 7))
        self.assertEqual((feed["starting"], feed["running"], feed["peak"]), (9, 6, 9))
        self.assertEqual((old["held"], old["peak"]), (5, 8))
        self.assertNotIn("starting", old)
        self.assertNotIn("running", old)


class Drawing(unittest.TestCase):
    def test_each_side_has_the_median_of_its_rounds_on_the_threads_it_is_faster_with(self):
        runs = {"ruin-1": ("ruin-cpu", 4, 30), "ruin-2": ("ruin-cpu", 4, 10), "ruin-3": ("ruin-cpu", 4, 20),
                "ruin-one-1": ("ruin-cpu", 1, 50), "thorvg-1": ("thorvg-sw", 4, 80), "thorvg-one-1": ("thorvg-sw", 1, 40)}
        with tempfile.TemporaryDirectory() as folder:
            for scale in ("1x", "2x"):
                for run, (backend, threads, us) in runs.items():
                    path = Path(folder) / scale / run / "results.json"
                    path.parent.mkdir(parents=True)
                    path.write_text(json.dumps([dict(scene="boxes", backend=backend, threads=threads, complete_us=us)]))
            pictures = Path(folder) / "1x" / "pictures"
            pictures.mkdir()
            (pictures / "pictures.json").write_text(json.dumps([dict(scene="boxes", different_percent=.1)]))
            drawn = record.drawing(Path(folder))
        # Nobody compared the pictures at 2x, so its times aren't kept.
        self.assertEqual(list(drawn), ["1x"])
        ruin, thorvg = drawn["1x"]["results"]
        self.assertEqual((ruin["complete_us"], ruin["threads"], ruin["each"]), (20, 4, {"1": 50, "4": 20}))
        self.assertEqual((thorvg["complete_us"], thorvg["threads"]), (40, 1))
        self.assertEqual(drawn["1x"]["ratios"], {"boxes": {"ruin-cpu/thorvg-sw": .5}})
