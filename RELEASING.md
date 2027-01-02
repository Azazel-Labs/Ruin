# Releasing Ruin

Nobody makes a release by hand. A change is checked in to the `hopper` with a note that says what it means for someone
using Ruin. From there it goes to `main`. When the maintainer [says go](#the-go), main goes through `stabilize`, which is
more careful still, and is published at once, on GitHub and crates.io, when it's through.

```mermaid
flowchart LR
    dev["<b>dev/…</b><br/>your work"] -->|"check in"| hopper["<b>hopper</b><br/>the quick checks<br/>about 10 minutes"]
    hopper -->|"it passed"| main["<b>main</b>"]
    main -->|"the maintainer<br/>says go"| stabilize["<b>stabilize</b><br/>the whole suite, on every platform<br/>and in the engines, then the careful<br/>checks, and the careful review"]
    stabilize -->|"the same commit"| out(["GitHub and crates.io"])
```

- **main always works.** It only moves up to commits that passed in the hopper.
- **The hopper is always open**, broken or not. What breaks it is found and undone by itself, and the rest goes on.
- **What's published is what was tested.** A release is one commit, never merged or changed on its way through `stabilize`.
- **Fixes go the same way**, through the hopper to main. A release that was stopped goes on with [its fixes
  alone](#when-a-check-fails). An [urgent one](#an-urgent-fix) has a shorter way, with the checks that matter most.
- **A failure stops only its own stage.** main keeps moving, and the last good release stays the newest.

## Checking in a change

Work on a branch of your own under `dev/`, such as `dev/shorter-names`. When a piece is finished, and the checks of what
you touched pass on your computer, check it in:

```sh
python scripts/hopper.py
```

It rebases the branch on the hopper's newest, sees that the notes, every Cargo.lock (`python scripts/locks.py --fix` mends a
stale one) and the like are right, pushes, and waits to tell you what became of it. That takes 10 to 30 minutes, so let it run in
the background, or say `--no-wait`. There's no need to run CI on your branch first, nor for anyone to approve it. Check in
pieces as they're finished: there's no bundle to wait for. From a fork, open a pull request.

- **It's on main**: done. The branch is deleted for you a day later.
- **It was taken off**, or some of its commits were: it says which, and which check failed, with a link. Main's history keeps
  a commit that was undone, so finding yours there says nothing. Fix it on the same branch with a commit on top, and run the
  script again. It brings back what was undone of what you checked in from the same checkout, with your fix. From another
  one, name each commit: `--back COMMIT`.

When someone using Ruin would notice the change, the same commit adds a file to [`changes/`](changes/README.md):

```sh
echo "An empty text field keeps the height of a line of its text." > changes/empty-field.fix.md
python scripts/changes.py    # checks the notes, and shows the version and changelog they'd make
```

Leave the version and CHANGELOG.md alone: the notes make both. `breaking` and `new` notes raise the minor version
(0.217.0 → 0.218.0), and `fix` notes alone the patch (0.217.0 → 0.217.1). A `breaking` note also says what `ruin upgrade`
does about the change ([changes/README.md](changes/README.md#rules-for-ruin-upgrade)), and the release puts these rules under
its number.

Changes are [reviewed as they land](docs/careful-review.md#as-a-change-lands) on main, so that a mistake is found while it's
fresh rather than hours later in a release. When that finds one, the next release doesn't start until it's fixed, and one
under way that has it is stopped at once.

### How the hopper works

[scripts/hopper.py](scripts/hopper.py) does it, whenever a check ends. CI's quick jobs run on the hopper's newest commit,
one run at a time, so whatever comes in during one shares the next. When a run passes, main moves up to its commit. When
it fails:

1. The jobs that failed run again on some of the commits since main, on main itself, and on the newest
   ([find.yml](.github/workflows/find.yml)), until the first commit that fails them is known.
2. That one is undone by a commit that names it. What was checked in with it and goes on with its files goes along, as one
   piece of work. Of the others, three at most do, and only those it doesn't come out without; when that isn't enough, it
   stays in, and the Gauntlet fails once so that someone mends it on top. What came in since and touches the same files is
   tried first, as it may be the mend. The commit gets a red `Hopper` status.
3. The quick checks run on what's left, and main moves on.

Nobody is blamed when the commit passes on a second try, which means that the check is flaky, or when main fails too, such
as when a security notice comes out for a dependency. The Gauntlet then fails once, so that someone looks, and everyone whose
`hopper.py` waits is told that the hopper stands still, and why. `python scripts/hopper.py --wait` waits again.

The quick jobs are the ones whose `if` in [ci.yml](.github/workflows/ci.yml) lets them run in the hopper. They ought to
take about ten minutes and no more than a third of the 60 machines GitHub gives us at once, as a release under way needs
the rest. All of CI, with the devices, the other languages and the oldest Rust, runs on main each night and on each
release. To run it on a branch, such as after a change to one of those: `gh workflow run ci.yml --ref dev/NAME`.

When all that's in the hopper and not yet on main is documents, only the jobs that read them run, and main moves on in a
few minutes ([scripts/look.py](scripts/look.py) lists which). A file that it doesn't list runs them all.

The longer quick jobs run on a PC of ours when it has three machines free, and on GitHub's machines otherwise. When it goes
off before it has begun them all, the run is stopped after a quarter of an hour and goes on at GitHub
([scripts/pc.py](scripts/pc.py)). Deleting the repository's variable `RUIN_BUILDER` sends everything to GitHub.

### Branches

| | |
|---|---|
| `dev/…` | Work, under any name. Deleted a day after all of it is on main. |
| `hopper` | What's checked in. Never forced: what's wrong is undone by a commit. |
| `main` | What passed. The one to clone. Only the Gauntlet moves it. |
| `stabilize` | The release under way, or the last one. Only the Gauntlet moves it. |
| `stable/X.Y` | [Urgent fixes](#an-urgent-fix) of a release that's out. |
| `bench-data`, `ratings` | Data that pages and older READMEs show. |

A `dev/` branch where nothing has happened for two weeks is listed in the Gauntlet's summary: finish it or delete it.

## What each stage checks

| Branch | What runs | What it's for |
|---|---|---|
| `hopper` | [CI](.github/workflows/ci.yml)'s quick jobs | Did this change break something? Formatting, lints, the smoke test, the layout test pages, the web build, the C API, that it compiles everywhere. Breaking changes that no note names, and a C API that changed without its version. |
| `stabilize` | CI and the [Nightly](.github/workflows/nightly.yml) | Does all of it work everywhere? Every test on Windows, macOS and Linux, ARM, musl, phones' compilers, and in Godot, Bevy, macroquad and Rhai. |
| then | The [careful checks](.github/workflows/careful.yml) | What will someone who upgrades run into? |
| | The [careful review](docs/careful-review.md) | Is it any good, and is what we say about it true? |

The careful checks run none of the tests again. They compare the commit with the last release:

- **Pictures.** The last release's pages drawn by the last release and by this one, on a computer and a phone, side by
  side.
- **Upgrading.** The last release's samples, for Rust, C, C# and each engine, built with this one.
- **First use.** What the README tells someone new to do, with the crates as crates.io will hand them out.
- **Plugins.** Each engine's [bundle](#the-engines-plugins) set up in a new game, as its readme says.
- **Cost.** Download and web sizes, dependencies, allocations, memory, and speed, timed by turns on one machine.
- **Damage and time.** Pages with mistakes in them, live pages after thousands of random changes, and windows left open for a
  while.

### What may cost more

Cost isn't compared with the last release alone, or each release could be a little slower and larger than the one before
with nobody told. Each number is held to its **mark**, the best that any release has done, in
[scripts/careful/best.json](scripts/careful/best.json):

| | Held to | May be over it by |
|---|---|---|
| Ruin in an app on the web, and the C library | The fewest bytes | 3% |
| Each crate's own code | The fewest bytes | 5% |
| The crates that Ruin brings in | The fewest | Nothing |
| Allocations, bytes sent to the GPU, and the memory a scene holds and has at most at once | The fewest | 5% |
| Memory at most while it starts, its shaders compiling on several threads at once | The least | 15% |
| Each scene of the bench | The release that was fastest, timed again on the same machine | 10%, in every round |

That's over all releases together, not in each. Bytes and counts are the same on every machine, so the marks have the
numbers. Times aren't, and GitHub's machines differ, so a scene's mark is a release: it and the new one are built and
timed by turns on one machine.

- **Better is by itself.** When a release that's out did better, the next one's release commit moves the mark there.
- **Worse needs the maintainer's OK.** Win it back, or ask. When the answer is yes, change the mark and add a line to
  `raised` that says why, and who said so, when, in which words and where. CI fails without it, and
  [the review](docs/careful-review.md) checks that the words are there. No agent gives this OK, whatever it was told it
  may do itself.
- **Nothing goes quietly.** The release's changelog section lists every mark that was raised for it, with the numbers and
  the reason.

```json
{
 "what": "web: ruin_web_bg.wasm", "from": 13004838, "to": 13701839,
 "why": "Tables add 300 KB, and pages in 3D worlds 250 KB",
 "ok": {"by": "Nick", "on": "2026-12-27", "said": "...", "link": "https://..."}
}
```

For a scene, `what` is `speed: restyle (ruin-im)`, and `from` and `to` are releases.

## What moves it

The [Gauntlet workflow](.github/workflows/gauntlet.yml) runs whenever a check ends, and twice an hour. It reads where
everything stands from GitHub and does what's due ([scripts/gauntlet.py](scripts/gauntlet.py)). To see that without
changing anything:

```sh
python scripts/gauntlet.py
```

When a commit on main has the maintainer's go and nothing is under way, it puts a "Release X.Y.Z" commit on that one, with
the version, the lock files and the changelog, and pushes that to `stabilize`. What came to main after the commit goes
together in the next release.
The release's own commit isn't on main. Once it's out, a merge in the hopper brings its version and changelog there.
Only this workflow moves main and `stabilize`. When a batch changes a workflow and the hopper has another change of one
since, main waits for the next batch, as GitHub doesn't let a workflow's token push a workflow that no branch has.

### The go

main collects until the maintainer wants a release. To see what one would have, its version and since when it waits:

```sh
python scripts/gauntlet.py waiting
```

And to start it, with the commit that printed and what the maintainer said:

```sh
python scripts/gauntlet.py go COMMIT "their words"
```

- A go is for that commit and for one release. What came to main since isn't in it.
- It needs no second one for its fixes, when a check or the review stops it. Starting again from all of main does.
- [An urgent fix](#an-urgent-fix) needs one as well.
- Only who may push to this repository can give it. An agent gives it on the maintainer's word alone, and in their words,
  which stay with the commit as its `Go` status.

### When a check fails

Or the review: the release stays where it is, and what lands on main meanwhile waits for the one after. Check in a fix, with
a test that would have caught it, and a note only if people would notice. Once all of the fixes are on main, name them,
the oldest first:

```sh
python scripts/gauntlet.py fixed COMMIT...
```

The release then starts over from the first stage, under the same version, with those commits added and nothing else of
main's. So nothing new can go wrong in it, and [the review](docs/careful-review.md#after-a-fix) has only the fixes to look
at.

- When they don't go onto it by themselves, add them by hand on a branch of the commit that was stopped, and say `fixed
  --as BRANCH`.
- `fixed --newest` drops it, to start again from all that's on main, with [a new go](#the-go).
- A fix that no test can catch says why: `--untested "why"`.
- When the check itself was at fault, run its failed jobs again, and the release goes on from there.

### Other cases

**When only words changed** since a commit that passed a stage, that pass counts for the new one as well. Words are the
notes in `changes/`, the changelog, `docs/*.md`, the known holes in `deny.toml`, and what moves releases (`WORDS` in
scripts/gauntlet.py). So after a fix to the changelog, CI runs again, as it's what checks those, and the review looks at
the fix. The whole suite and the careful checks don't run again, unless a note or a mark changed what they allow, or a note
whether something breaks. A Nightly that the maintainer let some jobs through on counts in the same way.

**When only what a release costs is too much** (the careful checks' `sizes` and `speed`), its review can begin before that's
settled, as it judges none of it. The release still waits for both to pass. When the maintainer raises a mark meanwhile,
the review goes on, and a short one of the change follows.

**When the review doesn't come,** the release waits. It's never published without one. An agent does the review on a
schedule, on a maintainer's computer, which may be off. After four hours the Gauntlet fails once, and the commit gets
a red `Careful review is late`. Turn the computer on, do [the review](docs/careful-review.md), or let the release go
on your own word, which counts over any review:

```sh
python scripts/gauntlet.py verdict pass "Looked at it myself"
```

**To hold the release under way,** disable the workflow (Actions → Gauntlet → ⋯ → Disable workflow). Enable it to go on.

**A Mac GitHub didn't have isn't a failure.** When every job that didn't pass was dropped by GitHub (no runner free, or
one that hung), the Gauntlet runs those again: once, or up to seven times while no runner is free. The Nightly retry
workflow does so for the Nightly on main.

When none comes for hours, the maintainer may say not to wait for those jobs, if they passed on a commit that the release
is made of. No agent decides that. Their words go onto the release's commit, where each job says that it hasn't passed
there; one that does run and fails still stops the release:

```sh
python scripts/gauntlet.py let-through --passed-on COMMIT "their words" "ios" "mac"
```

## An urgent fix

A fix that can't wait for what's on main goes there first, through the hopper, and then to a branch of the last release:

```sh
git push origin vX.Y.0:refs/heads/stable/X.Y    # once
git switch stable/X.Y && git cherry-pick <fix>  # with its note
python scripts/changes.py --cut --patch         # X.Y.1: the version, the lock files and the changelog
git commit -am "Release X.Y.1" && git push
```

It needs CI and the careful checks, about an hour in all, and neither the whole suite nor the careful review. When they
have passed it waits for [the maintainer's go](#the-go), with the branch's last commit as the one it names. It goes out past whatever is on its way from main, whose next release has its changelog section too. It must change nothing
that people's code uses: CI fails a patch that does.

## What a release is

The [Release workflow](.github/workflows/release.yml) publishes the tag the Gauntlet made: a GitHub release with the
version's changelog section as its notes, and the crates. Then it installs Ruin from crates.io as the README says, and
attaches the [engines' plugins](#the-engines-plugins). If one of its jobs fails, run the failed jobs again: what's
published already is left as it is. No built copies are attached, as Ruin is used from source. The [Bench](.github/workflows/bench.yml) then measures it for the [performance
history](https://azazel-labs.github.io/Ruin/history/).

CHANGELOG.md holds the versions since 0.200. When it grows long, move a hundred versions to a file like
[docs/changelog-0.1-0.199.md](docs/changelog-0.1-0.199.md), whose links are relative to `docs/`, and add it to the end
of CHANGELOG.md.

## The engines' plugins

Each release has a zip for each engine: `ruin-unreal-X.Y.Z.zip`, and the same for Unity, Godot, Bevy, macroquad and
Lumina. In it is the plugin's source, with `setup.bat` and `setup.sh`, which find Rust or install it, build what the
engine loads, and put the plugin into a game or an engine. Ruin itself comes from crates.io, at the bundle's version.
Nothing is compiled beforehand, since many studios build their engine themselves, and a built plugin fits one engine.

The plugins are the ones in `examples/`, which take Ruin from crates.io too, but for a `.cargo/config.toml` beside each
that gives them this repository's when they're built here. A copy of one elsewhere has no such file. Cutting a release
moves the version they ask for.

[`scripts/plugins.py`](scripts/plugins.py) makes the bundles. To try one before its Ruin is out:

```sh
python scripts/plugins.py godot --crates crates    # in target/plugins, with this checkout's Ruin
python scripts/careful/plugins.py godot            # and set up in a new game, with Ruin as crates.io will have it
```

What the setup scripts do is [`plugins/setup`](plugins/setup/src/main.rs), and each bundle's readme is
`plugins/<engine>.md`.

## The illustrated notes

A bigger release gets a page that shows what's worth upgrading for, with pictures and clips:
[0.219's](https://azazel-labs.github.io/Ruin/notes/0.219/). It's the last step, made once the release is out or nearly, and the
release never waits for it. A patch gets none, nor does a release with little to show. The changelog has everything, so
the page only has what matters.

The page is `notes/0.219/index.html`, beside a `media` folder that isn't in the repository: one commit in a reference of its
own, `refs/media/notes-0.219`, has it, which a clone doesn't download. [Pages](.github/workflows/pages.yml) puts the two
together, so push the reference before the page.

- Every picture is Ruin's own output, or an engine's with Ruin in it. A caption says when that was in a simulator.
- Clips are H.264 with a still for each, and small enough for a phone. Words in them can be read at 390 pixels wide.
- "Before you upgrade" has the changes most likely to be noticed, each with what to do.

The README and its translations show the newest three, right after its introduction. They ask the site for them, at
`notes/newest/1/` to `3/`, and the site makes those from `notes/` each time it's built. So a new page shows up there by
itself, once it's live, and nobody changes the READMEs for it.

## crates.io

Six crates are published together, at the one version: `ruin`, the one to depend on; `ruin-css`, its markup and CSS
readers, `ruin-layout`, its layout, text and effects, and `ruin-paint`, its display lists, CPU renderer and images,
crates of their own so that ruin compiles in parts; `ruin-macros`, its procedural macros, which can't be part of it;
and `ruin-precompiled`, its shaders compiled ahead for Direct3D 12, which keeps their one `unsafe` call out of the
rest. They depend on each other by path and version, and are published in the order `scripts/publish.py` lists. The rest
of the workspace (the C API, the web renderer, conformance) is `publish = false`. The Release workflow's crates job
publishes them, with `python scripts/publish.py` and the repository's `CARGO_REGISTRY_TOKEN` secret. A version already
on crates.io is skipped, so rerunning the workflow publishes only what's missing. The token must be allowed to publish
new crates before a release brings one. `python scripts/publish.py --dry-run` packs them and builds them as crates.io
will, publishing nothing.

Each crate has a readme, its page on crates.io: ruin's is the repository's README, whose relative links and pictures
the script points at the repository at the release's tag, and the others' say to depend on ruin. A crate without one
stops the script, and so the Nightly's `package` job.

The crates leave out what a build from crates.io doesn't use: their tests (each crate's `exclude`), and the visual
novel's 4 MB of pictures, which the script empties from the `ruin` command's `PICTURES` (that command says where to
find them). Each crate has a size limit, `LIMIT` in the script, which the dry run checks.

A published crate holds only its own folder, and some compile files from outside theirs: ruin-macros compiles
ruin-paint's reader of a scene's styles so its macros read one as ruin will, ruin-precompiled's build script compiles
the shaders of ruin and ruin-layout, ruin-layout builds in the fonts from `crates/ruin/fonts`, and the
`ruin` command builds in the playground's pages from `examples/`. The script packs each crate, adds copies of those files in a folder outside the checkout, and
publishes from there; the repository never holds the copies.
