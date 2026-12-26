#!/usr/bin/env python3
"""Runs a workflow run's failed jobs again when each of them was GitHub's fault, not Ruin's.

    python3 scripts/retry.py [--dry-run] RUN_ID

GitHub says why it ended a job in the job's annotations: that no runner took it, that its runner went away, or that it ran
out of time. One job that ended any other way (a test that failed, a run someone canceled) and nothing runs again. Needs
gh, signed in. scripts/gauntlet.py asks it about a release's checks, and .github/workflows/nightly-retry.yml runs it after
any other Nightly.
"""

import json
import os
import subprocess
import sys

REPO = os.environ.get("GITHUB_REPOSITORY", "Azazel-Labs/Ruin")
# What GitHub's annotations say of a job that Ruin had no part in ending. A job that ran out of time may be a real hang:
# it then runs out of time again, and stays failed.
GITHUBS_FAULT = (
    "was not acquired by Runner",
    "lost communication with the server",
    "has received a shutdown signal",
    "has exceeded the maximum execution time",
)


def api(path):
    out = subprocess.run(["gh", "api", "--paginate", "--slurp", f"repos/{REPO}/{path}"], check=True, stdout=subprocess.PIPE)
    return json.loads(out.stdout)


def again(run, dry=False):
    """Runs `run`'s failed jobs again if GitHub ended each of them, and says whether it did, or would when `dry`."""
    jobs = [job for page in api(f"actions/runs/{run}/jobs?per_page=100") for job in page["jobs"]]
    # A job after one that failed is skipped, and runs again with it.
    ended = [job for job in jobs if job["conclusion"] not in ("success", "skipped", "neutral")]
    ours = False
    for job in ended:
        notes = [note["message"] or "" for page in api(f"check-runs/{job['id']}/annotations") for note in page]
        why = next((note for note in notes if any(fault in note for fault in GITHUBS_FAULT)), None)
        ours |= why is None
        print(f"- {job['name']}: {why or str(job['conclusion']) + ', not by GitHub'}")
    if not ended:
        print(f"Every job of run {run} passed")
        return False
    if ours:
        print(f"Not running {run} again")
        return False
    if dry:
        print(f"Would run {run}'s dropped jobs again")
        return True
    subprocess.run(["gh", "run", "rerun", str(run), "--failed", "--repo", REPO], check=True)
    print(f"Running {run}'s dropped jobs again")
    return True


def main():
    args = [a for a in sys.argv[1:] if a != "--dry-run"]
    if len(args) != 1:
        sys.exit(__doc__)
    again(args[0], dry="--dry-run" in sys.argv)


if __name__ == "__main__":
    main()
