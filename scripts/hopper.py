#!/usr/bin/env python3
"""The hopper: the branch where work is checked in, and what main moves up to once it has passed (RELEASING.md).

    python scripts/hopper.py            # check in what this branch has, and wait until it's on main or was taken off
    python scripts/hopper.py --no-wait  # only check it in

It's open whatever state it's in. CI's quick checks run on its newest commit whenever the last run is done, so on whatever
came in meanwhile, together. When they pass, main moves up to that commit. When they fail, the checks that failed run
again on the commits in between, a few at a time, until the first that fails them is known (.github/workflows/find.yml).
That one is undone in the hopper by a commit that names it, and the rest goes on. Its author fixes it on its branch and
checks it in again with this script, which brings back what was undone.

scripts/gauntlet.py calls `step` for all but the checking in.
"""
import argparse, json, os, re, subprocess, sys, time

import changes

# The trailers of the commit that undoes some, and of the one that brings them back.
OFF, BACK_ON = "Taken-off", "Back-on"
# How many commits are tried at once, besides the ends.
TRIED = 4
# After how many days a branch is asked about.
QUIET = 14
CONTEXT = "Hopper"


def jobs_of(repo, run):
    """Every job of a workflow's run, as {name: what it came to}, or None for one that hasn't come to anything."""
    out, page = {}, 1
    while True:
        jobs = repo.api(f"actions/runs/{run}/jobs?per_page=100&page={page}")["jobs"]
        out |= {j["name"]: {"success": True, "failure": False, "timed_out": False}.get(j["conclusion"]) for j in jobs}
        if len(jobs) < 100:
            return out
        page += 1


def key(job):
    """The name that ci.yml has a job under, whose own may say more."""
    return "platforms" if job.startswith("compiles for ") else job


def step(repo, say):
    """Does what's due in the hopper: main up to what passed, the search for what didn't, a release's version back."""
    main, tip = repo.tip("main"), repo.tip("hopper")
    if not tip:
        return
    if os.environ.get("GITHUB_EVENT_NAME") == "schedule" or repo.look:
        tidy(repo, say, main)
    if bring_release(repo, say, tip):
        return
    waiting = repo.git("rev-list", "--first-parent", tip, f"^{main}").split()
    if not waiting:
        if main != tip:
            sys.exit("main has commits that the hopper doesn't: only this script moves it")
        return
    say(f"The hopper has {len(waiting)} commits that main doesn't")
    runs = repo.api(f"actions/workflows/ci.yml/runs?branch={repo.prefix}hopper&per_page=50")["workflow_runs"]
    runs = [r for r in runs if r["event"] != "pull_request" and r["conclusion"] != "cancelled"]
    if not any(r["status"] != "completed" or r["head_sha"] == tip for r in runs):
        repo.start("ci.yml", "hopper", tip)
    for sha in waiting:
        run = next((repo.ended(r) for r in runs if r["head_sha"] == sha), None)
        if not run or run["status"] != "completed":
            continue
        if run["conclusion"] == "success":
            say(f"main moves up to {sha[:8]}, which passed")
            if repo.push({"main": sha}) and not repo.prefix:
                subprocess.run(["gh", "workflow", "run", "pages.yml", "--ref", "main"], check=True)
            return
        find(repo, say, main, tip, list(reversed(waiting)), run)
        return
    say("Its quick checks are running")


def tried(repo, tip):
    """What the searches so far found, as {(commit, job): whether it passed}, how many there were in this `tip`'s range, and
    whether one is under way."""
    out, count, busy = {}, 0, False
    for run in repo.api("actions/workflows/find.yml/runs?per_page=20")["workflow_runs"]:
        count += run["display_title"].endswith(tip)
        if repo.ended(run)["status"] != "completed":
            busy = True
            continue
        for name, passed in jobs_of(repo, run["id"]).items():
            if " / " in name and passed is not None:
                out.setdefault(tuple(name.split(" / ", 1)), passed)
    return out, count, busy


def spread(items, most):
    """At most `most` of `items`, evenly apart."""
    if len(items) <= most:
        return items
    return [items[(i + 1) * len(items) // (most + 1)] for i in range(most)]


def find(repo, say, main, tip, commits, run):
    """Goes on with the search for the first of `commits`, the oldest first, that fails what `run` failed, and undoes it."""
    sha = run["head_sha"]
    failed = [n for n, passed in jobs_of(repo, run["id"]).items() if passed is False]
    if not failed:
        # GitHub dropped them, or somebody stopped it.
        return again(repo, say, run, "Nothing in it failed")
    what = ", ".join(failed)
    say(f"{what} failed on {sha[:8]}")
    results, count, busy = tried(repo, sha)

    def passes(commit):
        came = [results.get((commit, job)) for job in failed]
        return False if False in came else None if None in came else True

    if passes(main) is False:
        if repo.alarm(sha, f"{what} fails on main as well, so it's nobody's change"):
            sys.exit(f"{what} fails on main as well, so no change in the hopper did it: this fails once, so that someone looks")
        return
    if passes(sha):
        return again(repo, say, run, "It passes when it's tried again, so that check is flaky: find out why")
    if busy:
        say("The search for the commit that did it is running")
        return
    at = commits.index(sha)
    bad = next((i for i, c in enumerate(commits[:at + 1]) if passes(c) is False), None)
    good = max((i for i, c in enumerate(commits[:bad or 0]) if passes(c)), default=-1)
    if bad is not None and commits[bad] in undone(repo.root, tip):
        say(f"{commits[bad][:8]} did it, and is undone: the checks of what's left come next")
        return
    if passes(main) is None or bad is None:
        ask = [main, *spread(commits[:at], TRIED), sha, *([tip] if tip != sha else [])]
    elif bad - good > 1:
        ask = spread(commits[good + 1:bad], TRIED)
    elif mended := next((c for c in commits[bad + 1:] if passes(c)), None):
        say(f"{commits[bad][:8]} did it, and {mended[:8]} mended it")
        return
    else:
        return take_off(repo, say, tip, commits, commits[bad], what, run["html_url"])
    if count > 8:
        if repo.alarm(sha, "The search for the commit that did it comes to nothing"):
            sys.exit(f"The search for what broke {what} comes to nothing: this fails once, so that someone looks")
        return
    say(f"Trying {what} on {len(ask)} commits")
    if not repo.look:
        jobs = f" {' '.join(sorted({key(j) for j in failed}))} "
        subprocess.run(["gh", "workflow", "run", "find.yml", "--ref", f"{repo.prefix}main", "-f", f"commits={json.dumps(ask)}",
                        "-f", f"jobs={jobs}", "-f", f"tip={sha}"], check=True)


def again(repo, say, run, why):
    """Runs what failed in `run` again, twice at most."""
    if run["run_attempt"] > 2:
        if repo.alarm(run["head_sha"], "The quick checks fail by chance, over and over"):
            sys.exit(f"{why}. It has run three times: this fails once, so that someone looks")
        return
    say(why)
    if not repo.look:
        subprocess.run(["gh", "run", "rerun", str(run["id"]), "--failed"], check=True)


def take_off(repo, say, tip, commits, bad, what, link):
    """Undoes the commit `bad` in the hopper."""
    subject = repo.git("log", "-1", "--format=%s", bad)
    say(f"{bad[:8]} did it: {subject}")
    if repo.look:
        return
    later = list(reversed(commits[commits.index(bad) + 1:]))
    files = set(repo.changed(bad))
    with repo.checkout(tip) as tree:
        # By itself; or with the later ones that touch the same files; or, which always goes, with everything after it.
        for others in ([], [c for c in later if files & set(repo.changed(c))], later):
            undone = [*others, bad]
            if all(undo(tree, c) for c in undone):
                break
            changes.git("reset", "--quiet", "--hard", root=tree)
        message = (f"Taken off the hopper: {subject}\n\n{what} failed on it: {link}\n"
                   + ("The others touch the same files.\n" if len(undone) > 1 else "")
                   + "Fix it on its branch, and check it in again: python scripts/hopper.py\n\n"
                   + "\n".join(f"{OFF}: {c}" for c in undone))
        changes.git(*repo.bot, "commit", "--quiet", "--allow-empty", "-m", message, root=tree)
        new = changes.git("rev-parse", "HEAD", root=tree).strip()
        # When something came in meanwhile, the next step does it again.
        if not repo.push({"hopper": new}):
            return
    for c in undone:
        repo.say_status(c, CONTEXT, "failure", f"Taken off: {what} failed on {bad[:8]}")
    repo.start("ci.yml", "hopper", new)


def undo(tree, commit):
    """Undoes `commit` in the checkout `tree`, without a commit of its own. False when it doesn't go."""
    parents = changes.git("rev-list", "--parents", "-1", commit, root=tree).split()[1:]
    args = ["revert", "--no-commit", *(["-m", "1"] if len(parents) > 1 else []), commit]
    return subprocess.run(["git", "-C", tree, *args], capture_output=True).returncode == 0


def bring_release(repo, say, tip):
    """Merges the newest release into the hopper, once it's out: its version and its changelog, as all else came from main."""
    newest = changes.Repo(repo.root).tags()[-1:]
    if repo.prefix or not newest or repo.follows(repo.git("rev-parse", f"{newest[0]}^{{commit}}"), tip):
        return False
    say(f"{newest[0]} is out: its version and changelog go into the hopper")
    if repo.look:
        return False
    with repo.checkout(tip) as tree:
        changes.catch_up(changes.Repo(tree))
        repo.learn(tree)
        changes.git("add", "--all", root=tree)
        files = changes.git("write-tree", root=tree).strip()
        new = changes.git(*repo.bot, "commit-tree", files, "-p", tip, "-p", f"{newest[0]}^{{commit}}", "-m",
                          f"Ruin {newest[0][1:]} is out", root=tree).strip()
        if repo.push({"hopper": new}):
            repo.start("ci.yml", "hopper", new)
    return True


def tidy(repo, say, main):
    """Deletes the branches in dev/ whose work is all on main, a day after it was made, and lists those gone quiet."""
    now, quiet = time.time(), []
    prefix = "refs/remotes/origin/dev/"
    for line in repo.git("for-each-ref", "--format=%(refname) %(objectname) %(committerdate:unix)", prefix).splitlines():
        ref, sha, made = line.split()
        name, age = ref.removeprefix("refs/remotes/origin/"), (now - int(made)) / 86400
        if age < 1 or name.startswith("dev/rehearsal/"):
            continue
        # What was rebased on its way has another name on main, and the same change.
        if repo.follows(sha, main) or not re.search(r"(?m)^\+", repo.git("cherry", main, sha)):
            say(f"{name} is all on main: " + ("it can go" if repo.look else "deleted"))
            if not repo.look:
                repo.git("push", "--quiet", f"--force-with-lease=refs/heads/{name}:{sha}", "origin", f":refs/heads/{name}")
        elif age > QUIET:
            quiet.append(f"{name} ({age:.0f} days)")
    if quiet:
        say("Nothing has happened for two weeks on " + ", ".join(quiet))


# What someone who checks work in runs, in a checkout of their own.

def undone(root, tip="origin/hopper"):
    """What the hopper has undone and nobody has brought back, as {the commit undone: the one that did it}."""
    out, back = {}, set()
    log = changes.git("log", f"--grep=^{OFF}: ", f"--grep=^{BACK_ON}: ", "--format=%H%n%b%x00", tip, "--max-count=200", root=root)
    for entry in log.split("\0"):
        sha, _, body = entry.strip().partition("\n")
        back |= set(re.findall(rf"^{BACK_ON}: (\w+)", body, re.M))
        for c in re.findall(rf"^{OFF}: (\w+)", body, re.M):
            out.setdefault(c, sha)
    return {c: by for c, by in out.items() if by not in back}


def follows(root, old, new):
    return subprocess.run(["git", "-C", root, "merge-base", "--is-ancestor", old, new]).returncode == 0


def fetch(root):
    """Learns where the hopper and main are now, and returns nothing, or what git said when it couldn't: another worktree of
    the same repository may be fetching right then, or the network is gone."""
    done = subprocess.run(["git", "-C", root, "fetch", "--quiet", "origin", "+refs/heads/hopper:refs/remotes/origin/hopper",
                           "+refs/heads/main:refs/remotes/origin/main"], stderr=subprocess.PIPE, encoding="utf-8")
    return (done.stderr.strip() or f"git fetch ended with {done.returncode}") if done.returncode else ""


def rebase(root):
    """Puts this branch's commits onto the hopper's newest, and brings back what was undone of them."""
    base = changes.git("merge-base", "HEAD", "origin/hopper", root=root).strip()
    mine = {}
    for commit, by in undone(root).items():
        if follows(root, commit, "HEAD"):
            mine.setdefault(by, []).append(commit)
    onto = "origin/hopper"
    if mine:
        branch = changes.git("rev-parse", "--abbrev-ref", "HEAD", root=root).strip()
        head = changes.git("rev-parse", "HEAD", root=root).strip()
        changes.git("checkout", "--quiet", "--detach", onto, root=root)
        for by, commits in mine.items():
            if not undo(root, by):
                changes.git("revert", "--abort", root=root)
                changes.git("checkout", "--quiet", branch if branch != "HEAD" else head, root=root)
                sys.exit(f"What {by[:8]} undid doesn't go back by itself: revert it on your branch by hand, and check in again")
            message = changes.git("log", "-1", "--format=%B", commits[-1], root=root).strip()
            changes.git("commit", "--quiet", "-m", f"{message}\n\n{BACK_ON}: {by}", root=root)
        onto = changes.git("rev-parse", "HEAD", root=root).strip()
        changes.git("checkout", "--quiet", branch if branch != "HEAD" else head, root=root)
    done = subprocess.run(["git", "-C", root, "rebase", "--quiet", "--reapply-cherry-picks", "--onto", onto, base])
    if done.returncode:
        changes.git("rebase", "--abort", root=root)
        sys.exit("It doesn't go onto the hopper's newest by itself. Rebase it by hand: git rebase --reapply-cherry-picks origin/hopper")


def check_in(root):
    """Pushes this checkout's commits to the hopper, and returns them."""
    if changes.git("status", "--porcelain", "--untracked-files=no", root=root).strip():
        sys.exit("Commit what has changed first")
    for _ in range(5):
        for pause in (1, 2, 4, 8, 16, 0):
            if not (why := fetch(root)):
                break
            time.sleep(pause)
        else:
            sys.exit(f"Nothing is checked in, as git can't fetch:\n{why}")
        rebase(root)
        mine = changes.git("rev-list", "--reverse", "origin/hopper..HEAD", root=root).split()
        if not mine:
            sys.exit("The hopper has all of this already")
        for script in ("changes.py --check", "locks.py"):
            path, *args = script.split()
            if os.path.exists(os.path.join(root, "scripts", path)) and subprocess.run([sys.executable, "-B", f"scripts/{path}", *args], cwd=root).returncode:
                sys.exit(f"Mend that first: scripts/{script}")
        done = subprocess.run(["git", "-C", root, "push", "--quiet", "origin", "HEAD:refs/heads/hopper"], stderr=subprocess.PIPE, encoding="utf-8")
        if not done.returncode:
            print(f"Checked in, up to {mine[-1][:8]}")
            return mine
        if not re.search(r"fetch first|non-fast-forward|cannot lock ref|incorrect old value", done.stderr):
            sys.exit(done.stderr)
    sys.exit("Others keep checking in at the same moment: try again")


def came_to(root, mine):
    """What became of the commits `mine`, as of the last `fetch`: (whether all is well, what to say), or None while it's open."""
    off = undone(root)
    if by := next((off[c] for c in mine if c in off), None):
        return False, changes.git("log", "-1", "--format=%B", by, root=root).strip()
    if follows(root, mine[-1], "origin/main"):
        return True, f"It's on main: {mine[-1][:8]}"
    return None


def wait(root, mine):
    """Waits for what becomes of the commits `mine`, three hours at most: (whether all is well, what to say)."""
    missed = 0
    for _ in range(180):
        time.sleep(60)
        # Not being able to look says nothing about them.
        if why := fetch(root):
            missed += 1
            if missed == 10:
                return False, f"It's checked in, but git can't fetch for ten minutes now, so what became of it isn't known:\n{why}"
            continue
        missed = 0
        if came := came_to(root, mine):
            return came
    return False, "Three hours, and it's neither on main nor taken off: python scripts/gauntlet.py says where everything stands"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--no-wait", action="store_true", help="don't wait for what becomes of it")
    args = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    mine = check_in(changes.ROOT)
    if args.no_wait:
        return
    well, what = wait(changes.ROOT, mine)
    print(what)
    sys.exit(0 if well else 1)


if __name__ == "__main__":
    main()
