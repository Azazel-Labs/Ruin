"""Tests of pc.py: which jobs our PC hasn't begun."""
import unittest

import pc


class Waiting(unittest.TestCase):
    def test_only_what_asks_for_the_pc_and_hasnt_begun(self):
        job = lambda name, label, status: {"name": name, "labels": [label], "status": status, "created_at": "1970-01-01T00:01:40Z"}
        jobs = [job("smoke", "pc", "queued"), job("quality", "pc", "in_progress"), job("breaking", "pc", "completed"), job("web", "ubuntu-latest", "queued")]
        self.assertEqual(pc.waiting(jobs, "pc", 160), {"smoke": 60})


if __name__ == "__main__":
    unittest.main()
