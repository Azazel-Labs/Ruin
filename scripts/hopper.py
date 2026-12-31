#!/usr/bin/env python3
"""The hopper: the branch where work is checked in, and what main moves up to once it has passed (RELEASING.md).

    python scripts/hopper.py            # check in what this branch has, and wait until it's on main or was taken off
    python scripts/hopper.py --no-wait  # only check it in
    python scripts/hopper.py --wait     # wait for what this branch has checked in already

It's open whatever state it's in. CI's quick checks run on its newest commit whenever the last run is done, so on whatever
came in meanwhile, together. When they pass, main moves up to that commit. When they fail, the checks that failed run
again on the commits in between, a few at a time, until the first that fails them is known (.github/workflows/find.yml).
That one is undone in the hopper by a commit that names it, and the rest goes on. Its author fixes it on its branch and
checks it in again with this script, which brings back what was undone of what was checked in from there.

scripts/gauntlet.py calls `step` for all but the checking in.
"""
import argparse, itertools, json, os, re, subprocess, sys, time

import changes

# The trailers of the commit that undoes some, and of the one that brings them back, which names them or what undid them.
OFF, BACK_ON = "Taken-off", "Back-on"
# The Gauntlet's status on a commit that waits for someone to look (scripts/gauntlet.py).
ALARM = "Careful review is late"
# How many commits are tried at once, besides the ends.
TRIED = 8
# How many later commits may go with one that doesn't go by itself.
ALONG = 3
# After how many days a branch is asked about.
QUIET = 14
CONTEXT = "Hopper"
# Those of CI's checks that take a moment and need no build: nothing that fails one is checked in.
FIRST = ("scripts/changes.py --check", "scripts/locks.py", "scripts/long-files.py", "scripts/update-quotes.py --check",
         "scripts/careful/best.py check", "scripts/llms.py", "examples/godot/csharp.py --check")
# What only a change of these files can make fail, where a check takes longer than the others.
ONLY = {"scripts/locks.py": re.compile(r"(^|/)(Cargo\.(toml|lock)|\.cargo/[^/]+)$|^scripts/locks\.py$")}
# A line in a commit's message that credits an AI for it. People who wrote a commit together may be named.
CREDIT = re.compile(r"^\W*(co-authored-by:.*\b(claude|anthropic|codex|openai|copilot|cursor|gemini|devin)\b|(claude|codex)-session:"
                    r"|(co-)?(generated|written|authored|made) (with|by) \W*(claude|codex|copilot|cursor|gemini|devin)\b).*$", re.I | re.M)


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
    runs = [repo.ended(r) if r["head_sha"] == tip else r for r in runs if r["event"] != "pull_request"]
    stopped = next((r for r in runs if r["head_sha"] == tip and r["conclusion"] == "cancelled"), None)
    runs = [r for r in runs if r["conclusion"] != "cancelled"]
    if not any(r["status"] != "completed" or r["head_sha"] == tip for r in runs):
        # One that our PC didn't get to (scripts/pc.py) goes on at GitHub from where it stopped, twice at most.
        if stopped and stopped["run_attempt"] < 3 and repo.resume(stopped["id"]):
            return say("Its quick checks were stopped, and go on at GitHub")
        repo.start("ci.yml", "hopper", tip)
    for sha in waiting:
        run = next((repo.ended(r) for r in runs if r["head_sha"] == sha), None)
        if not run or run["status"] != "completed":
            continue
        if run["conclusion"] == "success":
            # GitHub lets this workflow's token push a commit only with workflows that some branch has already.
            if all(repo.git("diff", "--name-only", old, sha, "--", ".github/workflows") for old in (main, tip)):
                return say(f"{sha[:8]} passed, and changes a workflow that has changed again since: main moves with the next that passes")
            say(f"main moves up to {sha[:8]}, which passed")
            if repo.push({"main": sha}) and not repo.prefix:
                # GitHub starts nothing by itself for what this pushes.
                more = ["ratings.yml"] if repo.git("diff", "--name-only", main, sha, "--", "scripts/ratings/ratings.py") else []
                for workflow in ("pages.yml", *more):
                    subprocess.run(["gh", "workflow", "run", workflow, "--ref", "main"], check=True)
            return
        find(repo, say, main, tip, list(reversed(waiting)), run)
        return
    say("Its quick checks are running")


def tried(repo, tip):
    """What the searches so far found, as {(commit, job): whether it passed}, how many there were in this `tip`'s range, and
    the one that's under way, whose jobs that are done count as well."""
    out, count, busy = {}, 0, None
    for run in repo.api("actions/workflows/find.yml/runs?per_page=20")["workflow_runs"]:
        count += run["display_title"].endswith(tip)
        if repo.ended(run)["status"] != "completed":
            busy = run["id"]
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
    """Goes on with the search for the one of `commits`, the oldest first, that made what `run` failed fail, and undoes it."""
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

    def ask(*which):
        if busy:
            return say("The search for the commit that did it is running")
        if count > 8:
            return nowhere()
        say(f"Trying {what} on {len(which)} commits")
        if not repo.look:
            jobs = f" {' '.join(sorted({key(j) for j in failed}))} "
            subprocess.run(["gh", "workflow", "run", "find.yml", "--ref", f"{repo.prefix}main", "-f", f"commits={json.dumps(which)}",
                            "-f", f"jobs={jobs}", "-f", f"tip={sha}"], check=True)

    def nowhere():
        if repo.alarm(sha, "The search for the commit that did it comes to nothing"):
            sys.exit(f"The search for what broke {what} comes to nothing: this fails once, so that someone looks")

    if passes(main) is False:
        if repo.alarm(sha, f"{what} fails on main as well, so it's nobody's change"):
            sys.exit(f"{what} fails on main as well, so no change in the hopper did it: this fails once, so that someone looks")
        return
    if passes(sha):
        return again(repo, say, run, "It passes when it's tried again, so that check is flaky: find out why")
    at = commits.index(sha)
    if passes(main) is None or passes(sha) is None:
        return ask(main, *spread(commits[:at], TRIED), sha, *([tip] if tip != sha else []))
    # From the last that passed on: what broke before it was mended or undone.
    good = max((i for i, c in enumerate(commits[:at]) if passes(c)), default=-1)
    bad = next(i for i, c in enumerate(commits) if i > good and passes(c) is False)
    if bad - good > 1:
        return ask(*spread(commits[good + 1:bad], TRIED))
    did = commits[bad]
    if by := next((c for c in commits if did in trailers(repo.root, c, OFF)), None):
        if commits.index(by) > at:
            # Whether or not it's back by now, what failed was without what came with it.
            return say(f"{did[:8]} did it, and was undone since: the newer checks decide")
        return ask(by) if passes(by) is None else nowhere()
    if mended := next((c for c in commits[at + 1:] if passes(c)), None):
        return say(f"{did[:8]} did it, and {mended[:8]} mended it")
    # What came in since may have mended it.
    files = set(repo.changed(did))
    near = max((i for i, c in enumerate(commits) if i > at and files & set(repo.changed(c))), default=None)
    if near is not None and all(passes(c) is None for c in commits[near:]):
        return ask(tip)
    if off := trailers(repo.root, did, OFF):
        # Undoing that would only bring back what was wrong.
        why = f"{what} fails since {off[-1][:8]} was taken off: something later builds on it. Mend it on top, or bring that back mended"
        repo.say_status(did, CONTEXT, "failure", why)
        if repo.alarm(did, why):
            sys.exit(f"{why}. Main waits for that: this fails once, so that someone looks")
        return
    if take_off(repo, say, tip, commits, did, what, run["html_url"]) and busy:
        subprocess.run(["gh", "run", "cancel", str(busy)])


def again(repo, say, run, why):
    """Runs what failed in `run` again, twice at most."""
    if run["run_attempt"] > 2:
        if repo.alarm(run["head_sha"], "The quick checks fail by chance, over and over"):
            sys.exit(f"{why}. It has run three times: this fails once, so that someone looks")
        return
    say(why)
    if not repo.look:
        subprocess.run(["gh", "run", "rerun", str(run["id"]), "--failed"], check=True)


def piece(repo, runs, bad, after):
    """Those of `after`, the commits after `bad`, that were checked in with it and go on with its files: one piece of work,
    which may not build without all of it. A check-in ends where checks started, as `runs` say."""
    ends = {r["head_sha"] for r in runs}
    end = next((i for i, c in enumerate([bad, *after]) if c in ends), 0)
    out, files = [], set(repo.changed(bad))
    for c in after[:end]:
        if files & set(repo.changed(c)):
            files |= set(repo.changed(c))
            out.append(c)
    return out


def take_off(repo, say, tip, commits, bad, what, link):
    """Undoes the commit `bad` in the hopper, with the rest of its piece and as few others as it takes. True when that's done."""
    subject = repo.git("log", "-1", "--format=%s", bad)
    say(f"{bad[:8]} did it: {subject}")
    if repo.look:
        return False
    runs = repo.api(f"actions/workflows/ci.yml/runs?branch={repo.prefix}hopper&per_page=50")["workflow_runs"]
    # Not what's undone already, nor what this script made: a commit that brings others back, or takes them off, isn't undone
    # for another's sake.
    ours = set(undone(repo.root, tip)) | {c for c in commits if trailers(repo.root, c, OFF) or trailers(repo.root, c, BACK_ON)}
    after = commits[commits.index(bad) + 1:]
    whole = [c for c in piece(repo, runs, bad, after) if c not in ours]
    files = {f for c in (bad, *whole) for f in repo.changed(c)}
    later = [c for c in reversed(after) if files & set(repo.changed(c)) and c not in ours and c not in whole]
    with repo.checkout(tip) as tree:
        for others in (o for n in range(ALONG + 1) for o in itertools.combinations(later, n)):
            gone = [*sorted([*whole, *others], key=commits.index, reverse=True), bad]
            if all(undo(tree, c) for c in gone):
                break
            changes.git("reset", "--quiet", "--hard", root=tree)
        else:
            why = f"{bad[:8]} did it, and can't be undone without more than {ALONG} later commits"
            repo.say_status(bad, CONTEXT, "failure", f"{what} fails on it. It stays in, as later ones build on it: mend it on top")
            if repo.alarm(bad, why):
                sys.exit(f"{why}, so it stays in, and main waits for a mend: this fails once, so that someone looks")
            return False
        message = (f"Taken off the hopper: {subject}\n\n{what} failed on it: {link}\n"
                   + ("What was checked in with it or builds on it went as well.\n" if len(gone) > 1 else "")
                   + "Fix it on its branch, and check it in again: python scripts/hopper.py\n\n"
                   + "\n".join(f"{OFF}: {c}" for c in gone))
        changes.git(*repo.bot, "commit", "--quiet", "--allow-empty", "-m", message, root=tree)
        new = changes.git("rev-parse", "HEAD", root=tree).strip()
        # When something came in meanwhile, the next step does it again.
        if not repo.push({"hopper": new}):
            return False
    for c in gone:
        repo.say_status(c, CONTEXT, "failure", f"Taken off: {what} failed on {bad[:8]}")
    # Those under way have it too, and the new one would wait for them.
    for r in repo.api(f"actions/workflows/ci.yml/runs?branch={repo.prefix}hopper&per_page=10")["workflow_runs"]:
        if r["status"] != "completed" and r["event"] != "pull_request":
            subprocess.run(["gh", "run", "cancel", str(r["id"])])
    repo.start("ci.yml", "hopper", new)
    return True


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
    subject = lambda c: repo.git("log", "-1", "--format=%s", c)
    off = {c: (by, subject(c)) for c, by in undone(repo.root).items()}
    for line in repo.git("for-each-ref", "--format=%(refname) %(objectname) %(committerdate:unix)", prefix).splitlines():
        ref, sha, made = line.split()
        name, age = ref.removeprefix("refs/remotes/origin/"), (now - int(made)) / 86400
        if age < 1 or name.startswith("dev/rehearsal/"):
            continue
        # A branch may be all that has what was undone: main's history has those commits, and main doesn't have the change.
        subjects = repo.git("log", "--format=%s", sha, f"^{main}").splitlines()
        lost = any(s in subjects or repo.follows(c, sha) and not repo.follows(by, sha) for c, (by, s) in off.items())
        # What was rebased on its way has another name on main, and the same change.
        if not lost and (repo.follows(sha, main) or not re.search(r"(?m)^\+", repo.git("cherry", main, sha))):
            say(f"{name} is all on main: " + ("it can go" if repo.look else "deleted"))
            if not repo.look:
                repo.git("push", "--quiet", f"--force-with-lease=refs/heads/{name}:{sha}", "origin", f":refs/heads/{name}")
        elif age > QUIET:
            quiet.append(f"{name} ({age:.0f} days)")
    if quiet:
        say("Nothing has happened for two weeks on " + ", ".join(quiet))


# What someone who checks work in runs, in a checkout of their own.

def trailers(root, commit, name):
    """The commits that `commit` names in its trailers of that name."""
    return re.findall(rf"(?m)^{name}: (\w+)", changes.git("log", "-1", "--format=%b", commit, root=root))


def undone(root, tip="origin/hopper"):
    """What the hopper has undone and nobody has brought back, as {the commit undone: the one that did it}."""
    out = {}
    log = changes.git("log", f"--grep=^{OFF}: ", f"--grep=^{BACK_ON}: ", "--format=%H%n%b%x00", tip, "--max-count=200", root=root)
    for entry in reversed(log.split("\0")):
        sha, _, body = entry.strip().partition("\n")
        for c in re.findall(rf"^{BACK_ON}: (\w+)", body, re.M):
            out = {off: by for off, by in out.items() if c not in (off, by)}
        out |= {c: sha for c in re.findall(rf"^{OFF}: (\w+)", body, re.M)}
    return out


def follows(root, old, new):
    return subprocess.run(["git", "-C", root, "merge-base", "--is-ancestor", old, new]).returncode == 0


def fetch(root):
    """Learns where the hopper and main are now, and returns nothing, or what git said when it couldn't: another worktree of
    the same repository may be fetching right then, or the network is gone."""
    done = subprocess.run(["git", "-C", root, "fetch", "--quiet", "origin", "+refs/heads/hopper:refs/remotes/origin/hopper",
                           "+refs/heads/main:refs/remotes/origin/main"], stderr=subprocess.PIPE, encoding="utf-8")
    return (done.stderr.strip() or f"git fetch ended with {done.returncode}") if done.returncode else ""


def own(root):
    """The file that lists what was checked in from this worktree."""
    return os.path.join(root, changes.git("rev-parse", "--git-path", "ruin-checked-in", root=root).strip())


def checked_in(root):
    """What was checked in from this worktree, the oldest first."""
    if not os.path.exists(own(root)):
        return []
    with open(own(root), encoding="utf-8") as f:
        return f.read().split()


def back(root):
    """What was undone of what was checked in from here, the oldest first. A branch has what others lost too, once it has
    been rebased onto the hopper."""
    # But for what a commit here brings back by hand.
    by_hand = re.findall(rf"(?m)^{BACK_ON}: (\w+)", changes.git("log", "--format=%b", "origin/hopper..HEAD", root=root))
    here = [c for c in undone(root) if c not in by_hand and follows(root, c, "HEAD")]
    known = checked_in(root)
    mine = [c for c in here if c in known]
    if others := [c for c in here if c not in known]:
        print("Undone, and not brought back, as they weren't checked in from here. If one is yours, name it with --back:")
        print("\n".join(f"  {changes.git('log', '-1', '--format=%h %s', c, root=root).strip()}" for c in others))
    return [c for c in changes.git("rev-list", "--reverse", "--topo-order", "HEAD", root=root).split() if c in mine] if mine else []


def rebase(root, also=()):
    """Puts this branch's commits onto the hopper's newest, and brings back what was undone of them, and the commits `also`."""
    base = changes.git("merge-base", "HEAD", "origin/hopper", root=root).strip()
    onto = "origin/hopper"
    if mine := [*also, *(c for c in back(root) if c not in also)]:
        branch = changes.git("rev-parse", "--abbrev-ref", "HEAD", root=root).strip()
        head = changes.git("rev-parse", "HEAD", root=root).strip()
        changes.git("checkout", "--quiet", "--detach", onto, root=root)
        for c in mine:
            if subprocess.run(["git", "-C", root, "cherry-pick", "--no-commit", c], capture_output=True).returncode:
                changes.git("reset", "--quiet", "--hard", root=root)
                changes.git("checkout", "--quiet", branch if branch != "HEAD" else head, root=root)
                sys.exit(f"{c[:8]}, which was undone, doesn't come back by itself. By hand: git rebase origin/hopper, then git "
                         f"cherry-pick {c[:8]}, with \"{BACK_ON}: {c}\" as the last line of its message")
            message = re.sub(rf"(?m)^({OFF}|{BACK_ON}): .*\n?", "", changes.git("log", "-1", "--format=%B", c, root=root)).strip()
            changes.git("commit", "--quiet", "--allow-empty", "-m", f"{message}\n\n{BACK_ON}: {c}", root=root)
        onto = changes.git("rev-parse", "HEAD", root=root).strip()
        changes.git("checkout", "--quiet", branch if branch != "HEAD" else head, root=root)
    elif base == changes.git("rev-parse", onto, root=root).strip():
        # It's on the newest already, and git would take a merge in it apart.
        return
    done = subprocess.run(["git", "-C", root, "rebase", "--quiet", "--reapply-cherry-picks", "--onto", onto, base])
    if done.returncode:
        changes.git("rebase", "--abort", root=root)
        sys.exit("It doesn't go onto the hopper's newest by itself. Rebase it by hand: git rebase --reapply-cherry-picks origin/hopper")


def fails(root, script, quiet=False):
    """Whether the check `script` fails in the checkout `root`."""
    path, *args = script.split()
    out = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL} if quiet else {}
    return os.path.exists(os.path.join(root, path)) and subprocess.run([sys.executable, "-B", path, *args], cwd=root, **out).returncode != 0


def check_in(root, also=()):
    """Pushes this checkout's commits to the hopper, with the commits `also` that were undone there, and returns them."""
    also = [changes.git("rev-parse", "--verify", f"{c}^{{commit}}", root=root).strip() for c in also]
    if changes.git("status", "--porcelain", "--untracked-files=no", root=root).strip():
        sys.exit("Commit what has changed first")
    for _ in range(5):
        for pause in (1, 2, 4, 8, 16, 0):
            if not (why := fetch(root)):
                break
            time.sleep(pause)
        else:
            sys.exit(f"Nothing is checked in, as git can't fetch:\n{why}")
        if wrong := [c for c in also if c not in undone(root)]:
            sys.exit(f"{wrong[0][:8]} isn't undone in the hopper")
        rebase(root, also)
        mine = changes.git("rev-list", "--reverse", "origin/hopper..HEAD", root=root).split()
        if not mine:
            sys.exit("The hopper has all of this already")
        for c in mine:
            if credit := CREDIT.search(changes.git("log", "-1", "--format=%B", c, root=root)):
                sys.exit(f"{c[:8]} credits an AI, and Ruin's commits don't (AGENTS.md, Commits). Take this line out of its message "
                         f"(git commit --amend for the newest, git rebase --interactive for others): {credit[0].strip()}")
        files = changes.git("diff", "--name-only", "origin/hopper", "HEAD", root=root).splitlines()
        for script in FIRST:
            if script in ONLY and not any(map(ONLY[script].search, files)):
                continue
            if fails(root, script):
                # What's wrong in the hopper already keeps nobody out of it.
                with changes.checkout("origin/hopper", root) as tree:
                    if not fails(tree, script, quiet=True):
                        sys.exit(f"Mend that first: {script}")
                print(f"The hopper has that already, so it isn't yours: {script}")
        done = subprocess.run(["git", "-C", root, "push", "--quiet", "origin", f"{mine[-1]}:refs/heads/hopper"], stderr=subprocess.PIPE, encoding="utf-8")
        if not done.returncode:
            with open(own(root), "a", encoding="utf-8") as f:
                f.write("".join(f"{c}\n" for c in mine))
            print(f"Checked in, up to {mine[-1][:8]}")
            return mine
        if not re.search(r"fetch first|non-fast-forward|cannot lock ref|incorrect old value", done.stderr):
            sys.exit(done.stderr)
    sys.exit("Others keep checking in at the same moment: try again")


def came_to(root, mine):
    """What became of the commits `mine`, as of the last `fetch`: (whether all is well, what to say), or None while it's open.
    The commits that were undone stay in main's history, so being there says nothing about them."""
    off = undone(root)
    if gone := [c for c in mine if c in off]:
        out = [f"{len(gone)} of the commits you checked in {'was' if len(gone) == 1 else 'were'} undone in the hopper:"]
        out += [f"  {changes.git('log', '-1', '--format=%h %s', c, root=root).strip()}" for c in gone]
        for by in dict.fromkeys(off[c] for c in gone):
            message = changes.git("log", "-1", "--format=%B", by, root=root)
            out += ["", re.sub(rf"(?m)^{OFF}: .*\n?", "", message).strip()]
        return False, "\n".join(out)
    if follows(root, mine[-1], "origin/main"):
        return True, f"It's on main: {mine[-1][:8]}"
    return None


def stands_still(root):
    """Why main waits for someone to mend something, when nobody's change can be blamed or undone for it, or None."""
    tip = changes.git("rev-parse", "origin/hopper", root=root).strip()
    done = subprocess.run(["gh", "api", f"repos/{{owner}}/{{repo}}/commits/{tip}/status?per_page=100"], cwd=root, stdout=subprocess.PIPE,
                          stderr=subprocess.DEVNULL, encoding="utf-8")
    # Not being able to look says nothing.
    said = json.loads(done.stdout)["statuses"] if not done.returncode else []
    return next((s["description"] for s in said if s["context"] == ALARM and s["state"] == "error"), None)


def wait(root, mine):
    """Waits for what becomes of the commits `mine`, three hours at most: (whether all is well, what to say)."""
    missed = 0
    for minute in range(180):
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
        if minute % 5 == 4 and (why := stands_still(root)):
            return False, (f"The hopper stands still until someone mends it, and it isn't your change that did it: {why}\n"
                           "Yours is checked in and goes on after that. Wait for it with: python scripts/hopper.py --wait")
    return False, "Three hours, and it's neither on main nor taken off: python scripts/gauntlet.py says where everything stands"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--no-wait", action="store_true", help="don't wait for what becomes of it")
    ap.add_argument("--wait", action="store_true", help="check nothing in, and wait for what this branch has checked in already")
    ap.add_argument("--back", metavar="COMMIT", action="append", default=[], help="bring back this one too, which was undone")
    args = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    if args.wait:
        fetch(changes.ROOT)
        if not (mine := checked_in(changes.ROOT)):
            sys.exit("Nothing was checked in from here")
    else:
        mine = check_in(changes.ROOT, args.back)
    if args.no_wait:
        return
    well, what = wait(changes.ROOT, mine)
    print(what)
    sys.exit(0 if well else 1)


if __name__ == "__main__":
    main()
