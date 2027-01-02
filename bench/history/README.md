# Performance history

Every release of Ruin is measured by the bench on GitHub's runners, and the results are kept on the
`bench-data` branch. The [history page](https://azazel-labs.github.io/Ruin/history/) charts them: each scene
over versions, Ruin against Dear ImGui, egui, RmlUi and ThorVG, as ratios, times, allocations and memory, under a video
of what every scene draws, so each number can be tied to the picture that cost it.

Charts start at **0.219.0** because some earlier releases skipped scenes or ran simpler versions of them.
Choose [All releases](https://azazel-labs.github.io/Ruin/history/?range=all) under **Releases** to include
the archive. A link to an older version opens that range automatically.

For frame times, **Time axis** starts at zero. Switch to **Logarithmic** to see smaller values when the times
span several orders of magnitude. Each chart uses one scale across libraries. Pick **Version** to see all the
numbers for one release and share its link.

## How a release gets measured

When a release is tagged `vX.Y.Z`, the [Bench workflow](../../.github/workflows/bench.yml) runs on that tag:

1. **measure** (Linux and Windows): three rounds of the preparation suite and a memory run (Linux), the
   completed-frame suite on the software adapter at 1x and 2x, and RmlUi and ThorVG (Linux), and [drawing alone](drawing.sh) in Ruin and ThorVG,
   with their pictures compared (Linux). [record.py](record.py) turns
   each runner's results into one record.
2. **video** (Linux): `--video`, untimed: every scene's first frames in Ruin, one after another, each under a
   caption naming it. Skipped when a later release is stored already, as only the newest release's video is kept.
3. **store**: [store.py](store.py) writes the records, and the video if it's the newest release, to `bench-data`.
   It rebuilds the index, then runs [ruin-charts](src/main.rs) to generate the SVGs for the README and front
   page. Ruin renders each at 2× on the CPU and checks the heading and the plotted points. A diagnostic
   or a missing mark stops publication. This is the only job with write access (`contents: write`).
   Every other job reads only.

To measure an earlier release, or measure one again, dispatch the workflow with `ref` set to its tag and
`store` ticked. Several tags, separated by spaces, are measured in parallel and stored together by the run's one
store job, so a back-fill is one run and its writes to `bench-data` don't race:

```sh
gh workflow run bench.yml -f ref=v0.98.0 -f store=true
gh workflow run bench.yml -f ref="v0.90.2 v0.89.0 v0.88.0" -f store=true -f windows=false   # Linux only: a quarter of the time
```

A tag that doesn't build or measure is left out; the others are still stored. A tag that builds but lacks some
scenes is stored, with those scenes marked unavailable (see below).

An earlier release is measured with today's harness: [overlay.sh](overlay.sh) lays the current `bench/`
directory and `rust-toolchain.toml` over the release's sources, so every version runs the same scenes. The
bench's lockfile names the Ruin version it was written for, so an earlier release is built without `--locked`:
Cargo changes only what it must, and the record says so (`harness.lock_adjusted`) and lists the compared
libraries' versions it built with.

Today's harness still builds against every release back to 0.12, though older ones lack APIs it uses:

- **Feature detection.** [../build.rs](../build.rs) searches the release's sources for each API the harness
  uses, such as `Document::update_timings`, `VirtualList`, `Document::input` and the retained CPU renderer. It
  then sets a `ruin_*` cfg for each one it finds. It searches the text, not the version number, so a commit
  between releases is handled the same way.
- **Shims.** [../src/compat.rs](../src/compat.rs) calls an older API that does the same work, such as hit
  testing and `set_hovered` instead of `Document::input`, or the free CPU `render` function instead of the
  retained renderer. A shim never makes a scene do less.
- **Unavailable scenes.** Where no older API does the same work, the scene or library is marked unavailable for
  that version, with the reason. Examples are Ruin's immediate mode before it existed, or the scrolling scenes
  before virtual lists. A page that an older version can't read whole (any diagnostic) is unavailable too.
  The record keeps these as `unavailable`, and the history page shows a gap there with the reason.
- **Adapted scenes.** A scene a version ran another way, but with the same work, says so in `adapted`. An
  example is Feed before `VirtualList::insert`, which adds and removes row elements instead.
- **Build fixes.** A release that doesn't build as it stands gets the fix it needs from [fixes.py](fixes.py).
  Some fixes run before every build, when a check on the sources says they're needed. Others run only after a
  failed build. An example is raising Glyphux to the harness's version when the release named a Glyphux that
  was never published. Each fix used is in the record's `harness.build_fixes`, with why.
- **Panics.** While overlaid, a scene that panics in an older version is recorded as unavailable with the panic
  message, and the other scenes still run.

To make the harness work with an older version, add a cfg to `build.rs` and a shim or an availability check in
`compat.rs`, or a fix in `fixes.py`, not a version check.

## Where main is

The workflow also runs on `main` once a day, and **store** keeps those numbers as one point, `main/<platform>.json`, which the
next day's run replaces. The charts and the page show it as a ring at the end of each line, apart from the releases: the
numbers in the README's charts stay the newest release's. To move it now:

```sh
gh workflow run bench.yml -f store=true   # with no ref, on main
```

A run of an earlier commit than the one stored doesn't move it back. When a release's commit is later than main's point, the
index leaves the point out until the next run, as it would be behind the release. Its video isn't stored. Each day's run is
on whichever machine GitHub picks, so on the page it's always on **Every machine**, and on a hardware setup only when
it was measured there.

## Same machine: comparing refs, and commits between releases

A release's record and the next one's usually come from different machines: hosted runners change CPU model
from run to run, so a change in raw time between them can be the machine. To see what the code did, measure the
refs **in one job**: [compare.sh](compare.sh) builds each ref with the current harness laid over it, then runs
the preparation suite for all of them in interleaved rounds (the anchor first, the order reversed every other
round), so each round's numbers sit side by side on one machine. [batch.py](batch.py) turns that into a batch:
every ref's results, and per scene and library its change against the anchor, the median of the rounds' paired
ratios with the lowest and highest of them.

```sh
# v0.99.0 against v0.98.0, on one machine, Ruin and its immediate mode only
gh workflow run bench.yml -f compare=true -f anchor=v0.98.0 -f ref=v0.99.0 -f windows=false -f store=true
```

`ref` takes tags or commits; each job measures `batch` of them (default 8) next to the anchor, over `rounds`
rounds (default 7), and jobs run in parallel. `libraries` picks what runs (default `ruin,ruin-im`; empty for
all). A ref that doesn't build or run is recorded as skipped, with why, and the rest are still measured. A
ref that needed a build fix from [fixes.py](fixes.py) is built with it, and its batch entry says which
(`build_fixes`). An example is a commit written against a Glyphux that wasn't published yet, which is built with
the harness's Glyphux instead. With `store`, the batches go to `bench-data` (commits as well as tags).
If a run's store job failed, store its batches again without measuring:
`gh workflow run bench.yml -f from_run=<run id>`.

To find which commits between two releases moved a scene, [commits.py](commits.py) drives the same comparisons
over a span, every batch anchored on the span's first release:

```sh
python bench/history/commits.py sample v0.98.0..v0.99.0 --every 10 --dispatch   # every 10th first-parent commit
python bench/history/commits.py narrow v0.98.0..v0.99.0 --dispatch              # once those are stored
```

`narrow` reads the stored batches, finds neighbors measured where Ruin or its immediate mode moved more than
`--threshold` (5%) with rounds that don't overlap, and measures the commits between them; repeat it until it
prints each move pinned to one commit. Batches from different machines compare through their shared anchor. Any
span works the same way, and `--workflow-ref` measures with a branch's harness.

The history page's **Show commits** button zooms the charts to the releases with commits measured between them
and charts each commit at the release's value times its change on the shared machine; hovering gives the commit's
subject and the change's range, and clicking gives every scene.

## One history per hardware setup

GitHub's runners of one label don't share a CPU: each run gets whichever machine is free (Xeon 8573C, 8370C or
6975P-C, EPYC 7763, 9V45 or 9V74, so far). A ratio cancels most of that, not all of it: Dear ImGui got faster on
AMD than Ruin did, so 0.98.0 (Xeon) and 0.99.0 (EPYC) differ partly by machine. So records are kept, and charted,
per **hardware setup**: the CPU model plus the graphics device the completed-frame suites drew through.

- **The key** (record.py's `hardware`, in each record as `hardware`): the CPU's model, without the parts that
  differ between reports of one model (trademarks, base clock, core count, case), and the device's name, without
  its driver details, joined by `+`: `amd-epyc-9v74+llvmpipe`, `intel-xeon-platinum-8370c+warp`. A software
  rasterizer is labeled with the CPU it ran on, `llvmpipe (on AMD EPYC 9V74)`; a machine with a real GPU gets a
  key like `amd-ryzen-9-7950x+nvidia-geforce-rtx-4090`, a setup of its own, with no change to the schema. The
  device's type (`Cpu`, `DiscreteGpu`, `IntegratedGpu`...), backend (Vulkan, Dx12, Metal, Gl), driver and driver
  info are recorded with it, and `software.<scale>.devices` says which device each library drew through
  (Ruin's CPU renderer and ThorVG none, the wgpu renderers the adapter, RmlUi its GL renderer). Driver versions don't
  split a setup.
- **Storing**: a record goes to `runs/<version>/<platform>@<key>.json`. Measuring a release again on a setup it
  has replaces that file; on another setup it adds one, so a release can be a point in several setups' histories.
  Records of the older layout (`runs/<version>/<platform>.json`) are moved to theirs whenever store.py runs
  (`--migrate` does only that).
- **The page** has a **Hardware** picker: each setup with how many releases (and commit batches) it has, and
  **Every machine**, each release as first measured on a GitHub-hosted runner, whatever its CPU. It opens on the
  setup with the most releases. Commit batches have no graphics device (the preparation suite draws nothing), so
  they're keyed by CPU (`+none`) and show on the setups with their CPU, against the release they were measured
  with, when that setup has it, and on Every machine.
- **GPU numbers stay apart**: a GPU timestamp is labeled by its device type (`gpu_kind`: `cpu-rasterizer`,
  `discrete-gpu`, `integrated-gpu`...), and a hardware adapter's frames are a suite of their own (`rendered`),
  charted one setup at a time, so a real GPU's numbers and a software rasterizer's are never on one chart.

### Filling in a setup

GitHub picks the CPU, so there's no asking for one. What the workflow offers instead is cheap to try again: with
`cpu` set, a job checks the runner's CPU first and, on any other, stops within a minute, measuring and storing
nothing. To give a setup the release a batch is anchored on, say, dispatch until a run gets it:

```sh
gh workflow run bench.yml -f ref=v0.98.0 -f store=true -f windows=false -f cpu=9V74
```

Each attempt is one dispatch by hand; nothing retries on its own, so minutes aren't spent waiting for a CPU that
may not come. A same-machine comparison takes `cpu` too.

### A machine of your own

**Don't register a self-hosted runner with this repository.** It's public, so a stranger's pull request could bring
a workflow that runs on that machine ([GitHub's advice](https://docs.github.com/en/actions/reference/security/secure-use)).
Ruin’s [planned profiling PC](../README.md#gpu-mode) will use a private repository, `Azazel-Labs/ruin-profiling`,
to measure only commits on this repository’s own branches. The PC hasn’t been built yet. The current build
and runner scripts target Windows x64. The Linux plan needs a Linux benchmark build and a private Linux
runner that records the platform as `linux-x64`. Private runs stay separate until their release records
are published to `bench-data`.

The plan is to measure the newest release and `main` each night, and any branch when asked. Main's commits
are built as they land. A branch is built first, on GitHub, measuring nothing there:

```sh
gh workflow run profiling-build.yml -f ref=my-branch   # with --ref my-branch instead when the branch changes the bench
gh workflow run profile.yml --repo Azazel-Labs/ruin-profiling -f refs="main my-branch"   # once that's built
```

In a private copy of this repository, `runner` runs the measuring on another runner, such as a self-hosted one with a
GPU, as `platform=labels`:

```sh
gh workflow run bench.yml -f ref=v0.99.0 -f store=true -f runner=linux-x64=self-hosted,linux,gpu
```

Nothing assumes a GitHub-hosted runner: its record gets its own key from its CPU and device, and
`machine.runner_environment` says it's self-hosted. On such a runner the workflow doesn't install packages
(lavapipe, RmlUi's GL and X libraries, xvfb), so the machine brings what it should measure with: Rust (rustup),
Python 3, CMake for RmlUi, Meson and Ninja for ThorVG. The software-adapter suite, RmlUi and ThorVG are kept if they
run and skipped if they can't;
the hardware adapter's frames (`--rendered`) are measured too, at 1x and 2x and stage by stage, and stored as
`rendered`. The bench refuses a CPU adapter for `--rendered`, so a machine without a GPU just has none.

## Where a frame's time goes

Each release is also run with `--stages` ([../README.md](../README.md#where-a-frames-time-goes---stages)): the
mean time per frame of each stage, the thread it runs on, and in completed frames the GPU's own time from
timestamp queries. The page shows the selected version's stages as one bar per library, colored by thread, with
the pipelined frame (the longer of Ruin's page and render threads) marked. Releases measured before the bench
timed stages have none, and releases from before `Document::update_timings` have Ruin's update as one stage.

## The data

`bench-data` is a single commit, replaced on each store, so also once a day for main:

- `frames.svg`, `completed.svg` and `gpu.svg`, each with a `-dark.svg` version. [The charts](src/chart.rs) separate
  frame preparation, CPU mode and GPU mode. The first two use the
  [history page's Every machine selection](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&measure=median_us).
  GPU mode previews the planned tests until a published self-hosted Linux x64 record matches the Core i5-14400F
  and discrete GeForce GTX 1650 and has a shared scene in `rendered.1x`. CPU mode uses `software.1x`. Each step right is one
  release measured on Linux x64 from 0.219.0 onward, in version order.
  The bold numbers are the latest medians in microseconds. Beside each is its time divided by the fastest
  time in the same scene and release, before rounding. Only the fastest results get a **1×** badge, including
  ties. Multipliers go from green near 1× to yellow at 10× and bold gold at 100× and above. The colors mean
  the same thing in every row. A row with fewer than two results or a zero minimum shows times alone.
  Each line tracks a library's frame time relative to its
  first nonzero result, marked by the horizontal guide. These changes share a linear scale within each row.
  Gaps mean a measurement is missing. New completed-frame scenes appear with their first results in a release.
  A ring past the newest release is [main](#where-main-is), and its commit is under the title.
  To redraw the images from stored records, run
  `cargo run --locked -p ruin-charts -- bench-data` with the data branch in `bench-data/`. This reads
  `index.json` and the records it names and writes only the eight SVGs.
- `drawing.svg` and `drawing-dark.svg`: [drawing alone](../README.md#drawing-alone-against-thorvg) in Ruin and ThorVG, the
  newest release's times at both scales. `drawing/<scene>.png` has what each of them drew and where they differ.
- `index.json`: every version measured, oldest first, with its `records` (each one's platform, hardware key,
  file, harness, CPU, device label and type, and when it was measured) and `platforms` (each platform's first
  record on a GitHub-hosted runner, for Every machine and for pages from before setups); `setups`, every hardware
  setup with its platform, CPU, device label and type, versions and number of commit batches, the most versions
  first; `batches`; and `main`, null or its `platforms`, each with the file, harness, CPU, hardware key, commit and date.
- `main/<platform>.json`: main as last measured there, a record like a release's. Its `version` is the one in the
  workspace, which is the last release's.
- `runs/<version>/<platform>@<hardware>.json`: one record (schema 1):
  - `version`, `tag`, `commit`, `date` (the commit's), `measured`, `run` (the workflow run);
  - `harness`: the harness commit, `tree` (the identity of the bench's code, manifest, assets and RmlUi and ThorVG runners),
    `lock_adjusted`, and `build_fixes` (each fix from [fixes.py](fixes.py) the release needed to build, as `name`
    and `why`), where there were any;
  - `machine`: CPU model, cores, memory, OS, runner image, `runner_environment` (`github-hosted` or
    `self-hosted`), rustc;
  - `hardware`: `key`, `cpu_key`, `cpu` and `gpu` (`name`, `device_type`, `backend`, `driver`, `driver_info`,
    `key` and `label`, or null with no device), as in [One history per hardware setup](#one-history-per-hardware-setup);
  - `libraries`: the versions of egui, Dear ImGui, wgpu and Glyphux the bench was built with;
  - `prepare`: per scene and library, the median of three rounds' medians and p99s (µs), each round's median,
    allocations and bytes per frame, memory held, and the overall peak. Where measured, `starting` and
    `running` split the peak by phase (see below). Also `ratios` of Ruin's median to each other
    library's; `unavailable`, each scene and library this version can't run, with `why`; and `adapted` on a
    scene it ran another way;
  - `software`: per scale (`1x`, `2x`), the adapter (`environment`, with the device's fields), `devices` (which
    device each library drew through), per scene and backend the completed-frame times (`complete_us`,
    `update_us`, `render_us`, `p99_us`) and allocations, `ratios`, and `unavailable` and `adapted` as in
    `prepare`, by backend;
  - `rendered`: the same on a hardware adapter (a GPU), where the machine has one;
  - `prepare.stages` and `software.<scale>.stages` (with `stages_environment`), where measured: per scene and
    library (or backend), `stages` (each stage's mean µs per frame, in the order they run), `threads` (each
    stage's thread: `page`, `render` or `app`), and in completed frames `gpu_us` with `gpu_kind`, by the device's
    type: `cpu-rasterizer` for lavapipe and WARP, `discrete-gpu`, `integrated-gpu`, `virtual-gpu`, or `gpu`.
- `replaced/<version>/`: records the bench got wrong, moved here when the version was measured again, and in no chart. From
  0.214.0 to 0.218.1 it timed a stand-in for Ruin's CPU renderer that draws every frame whole.
- `batches/<id>/<platform>.json`: one same-machine batch (schema 1): `id` (the run, attempt and job), `run`,
  `measured`, `machine`, `hardware` (its CPU's key, `+none`), `harness`, `rounds`, `order` (how the rounds ran), `anchor` (its commit) and `refs`. Each
  ref has `ref`, `commit`, `status` (`measured`, or why it was skipped), `subject`, `date`, `after` (the release
  it follows on main), `position` (commits after it), `before` (the first release containing it), `version` and
  `tag` for releases, `lock_adjusted`, `build_fixes` (as in a record), `build_assist` in batches from before
  fixes.py (Glyphux crates raised to build it), `libraries`,
  `prepare` (as in a record, each round's median included) and `relative`: per scene and library, `ratio`, `lo`
  and `hi` against the anchor. `index.json`'s `batches` lists
  every batch with its refs, oldest first.
- `video/scenes.mp4`: what every scene draws in the newest release stored (H.264, 1280 wide, about 30 seconds
  and a few MB), and `video/scenes.json`: its version and each scene's suite, key, title and `start` and `end` in
  seconds. `index.json`'s `video` names both. There's one video, replaced only when a release later than every
  stored one is stored: it explains what the scenes are, it isn't for comparing releases, and storing an earlier
  release (back-filling) leaves it as it is. Numbers are kept for every release.

## What's comparable

- **Ratios** divide Ruin's time by another library's from the same job on the same machine. Most of the
  runner's speed cancels out, so they're the numbers to follow from release to release.
- **Raw times** move with the runner. Hosted runners are shared virtual machines and their CPU model varies
  from run to run (it's in each record). The other libraries, which don't change between Ruin releases, show
  how much a given run's machine moved.
- **Allocations** and **memory held** are counted, not timed, so they're exact and don't depend on the machine
  (memory held depends on the platform's allocator).
- **Peak memory** includes renderer creation. For Ruin, `starting` counts the most heap bytes held while
  making the renderer. Shader compiles overlap differently from run to run. `running` counts the most held
  from then on, including the renderer, opening the page and updating it. Both use the same starting point,
  so the larger of the two is `peak`. With no separate renderer setup, `starting` is zero.
- **Harness changes** reset the comparison. When the harness `tree` changes between two versions, or the
  versions of the libraries compared (or of wgpu, which both sides use), the page marks the boundary with a
  dashed line: numbers on either side may differ because the test changed.
- **Runners aren't comparable with each other**: Linux and Windows differ in CPU, OS and software adapter
  (lavapipe and WARP), and runners of one label differ in CPU. Compare versions on one hardware setup.
- **The video** shows what was drawn, not how fast: it's recorded in a separate, untimed run, by Ruin's CPU
  renderer, for the newest release only. The other libraries draw the same scenes.

## Locally

The page reads `bench-data` from raw.githubusercontent.com. To try it on other data, serve a directory laid out
like the branch and open `page/index.html?data=<its URL>`. Nothing here times anything locally.
