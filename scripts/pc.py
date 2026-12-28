#!/usr/bin/env python3
"""Looks after what our own PC was given to do in a run of ci.yml (RELEASING.md): when jobs wait there and it hasn't begun one
for a quarter of an hour, it won't, as when it went off. GitHub can't move such a job, so the whole run is stopped. The hopper's next
step then asks for what's left of it again, which goes to GitHub's machines (scripts/hopper.py).

    python scripts/pc.py RUN LABEL   # until each job of the run that asks for LABEL has begun
"""
import datetime, json, os, subprocess, sys, time

# Longer than any of these jobs takes, so that a PC whose machines are all busy with them has begun another by then.
PATIENCE = 15 * 60
REPO = os.environ.get("GITHUB_REPOSITORY", "Azazel-Labs/Ruin")


def waiting(jobs, label, now):
    """The jobs that ask for `label` and haven't begun, and for how many seconds none of those that ask for it has."""
    when = lambda t: datetime.datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
    ours = [j for j in jobs if label in j["labels"]]
    left = [j["name"] for j in ours if j["status"] not in ("in_progress", "completed")]
    return left, now - max((when(j["created_at" if j["name"] in left else "started_at"]) for j in ours), default=now)


def main():
    run, label = sys.argv[1:]
    while True:
        # Not being able to look says nothing about them.
        got = subprocess.run(["gh", "api", f"repos/{REPO}/actions/runs/{run}/jobs?per_page=100"], stdout=subprocess.PIPE, encoding="utf-8")
        if not got.returncode:
            left, still = waiting(json.loads(got.stdout)["jobs"], label, time.time())
            if not left:
                return print("The PC has begun all of its jobs")
            if still > PATIENCE:
                print(f"::warning::The PC has stopped beginning jobs. {', '.join(left)} go to GitHub's machines")
                return subprocess.run(["gh", "run", "cancel", run, "--repo", REPO], check=True)
        time.sleep(30)


if __name__ == "__main__":
    main()
