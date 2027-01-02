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
