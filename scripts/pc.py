#!/usr/bin/env python3
"""Looks after what our own PC was given to do in a run of ci.yml (RELEASING.md): a job that it hasn't begun after a quarter of
an hour won't be begun, as when the PC went off. GitHub can't move such a job, so the whole run is stopped. The hopper's next
step then asks for what's left of it again, which goes to GitHub's machines (scripts/hopper.py).

    python scripts/pc.py RUN LABEL   # until each job of the run that asks for LABEL has begun
"""
import datetime, json, os, subprocess, sys, time

# Longer than a job waits when all of the PC's machines are busy with the others of its run.
PATIENCE = 15 * 60
REPO = os.environ.get("GITHUB_REPOSITORY", "Azazel-Labs/Ruin")


def waiting(jobs, label, now):
    """The jobs that ask for `label` and haven't begun, as {name: for how many seconds}."""
    made = lambda job: datetime.datetime.fromisoformat(job["created_at"].replace("Z", "+00:00")).timestamp()
    return {j["name"]: now - made(j) for j in jobs if label in j["labels"] and j["status"] not in ("in_progress", "completed")}


def main():
    run, label = sys.argv[1:]
    while True:
        # Not being able to look says nothing about them.
        got = subprocess.run(["gh", "api", f"repos/{REPO}/actions/runs/{run}/jobs?per_page=100"], stdout=subprocess.PIPE, encoding="utf-8")
        if not got.returncode:
            left = waiting(json.loads(got.stdout)["jobs"], label, time.time())
            if not left:
                return print("The PC has begun all of its jobs")
            if max(left.values()) > PATIENCE:
                print(f"::warning::The PC hasn't begun {', '.join(left)}: they go to GitHub's machines")
                return subprocess.run(["gh", "run", "cancel", run, "--repo", REPO], check=True)
        time.sleep(30)


if __name__ == "__main__":
    main()
