"""Tests of pc.py: when our PC has stopped beginning jobs."""
import unittest

import pc


class Waiting(unittest.TestCase):
    def test_counts_from_the_last_one_it_began(self):
        def job(name, label, status, began="00"):
            return {"name": name, "labels": [label], "status": status, "created_at": "1970-01-01T00:01:00Z", "started_at": f"1970-01-01T00:01:{began}Z"}

        # GitHub gives one that waits a start of its own, which means nothing.
        jobs = [job("smoke", "pc", "queued", "59"), job("web", "ubuntu-latest", "queued", "50")]
        self.assertEqual(pc.waiting(jobs, "pc", 100), (["smoke"], 40))
        jobs += [job("quality", "pc", "in_progress", "20"), job("breaking", "pc", "completed", "10"), job("style", "ubuntu-latest", "completed", "40")]
        self.assertEqual(pc.waiting(jobs, "pc", 100), (["smoke"], 20))
        self.assertEqual(pc.waiting(jobs[1:], "pc", 100)[0], [])


if __name__ == "__main__":
    unittest.main()
