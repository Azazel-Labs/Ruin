# Performance history

Every release of Sprig is measured by the bench on GitHub's runners, and the results are kept on the
`bench-data` branch. The [history page](https://azazel-labs.github.io/Sprig/history/) charts them: each scene
over versions, Sprig against Dear ImGui, egui and RmlUi, as ratios, times, allocations and memory, under a video
of what every scene draws, so each number can be tied to the picture that cost it.

## How a release gets measured

When Auto release tags `vX.Y.Z`, the [Bench workflow](../../.github/workflows/bench.yml) runs on that tag:

1. **measure** (Linux and Windows): three rounds of the preparation suite and a memory run (Linux), the
   completed-frame suite on the software adapter at 1x and 2x, and RmlUi (Linux). [record.py](record.py) turns
   each runner's results into one record.
2. **video** (Linux): `--video`, untimed: every scene's first frames in Sprig, one after another, each under a
   caption naming it. Skipped when a later release is stored already, as only the newest release's video is kept.
3. **store**: [store.py](store.py) writes the records, and the video if it's the newest release, to `bench-data`. This is the only job with write
   access (`contents: write`). Every other job reads only.

To measure an earlier release, or measure one again, dispatch the workflow with `ref` set to its tag and
`store` ticked. Several tags, separated by spaces, are measured in parallel and stored together by the run's one
store job, so a back-fill is one run and its writes to `bench-data` don't race:

```sh
gh workflow run bench.yml -f ref=v0.98.0 -f store=true
gh workflow run bench.yml -f ref="v0.90.2 v0.89.0 v0.88.0" -f store=true -f windows=false   # Linux only: a quarter of the time
```

A tag that doesn't build or measure is left out; the others are still stored.

An earlier release is measured with today's harness: [overlay.sh](overlay.sh) lays the current `bench/`
directory and `rust-toolchain.toml` over the release's sources, so every version runs the same scenes. The
bench's lockfile names the Sprig version it was written for, so an earlier release is built without `--locked`:
Cargo changes only what it must, and the record says so (`harness.lock_adjusted`) and lists the compared
libraries' versions it built with. A release whose public API the harness no longer matches doesn't build, and isn't
stored.

## The data

`bench-data` is a single commit, replaced on each store:

- `index.json`: every version measured, oldest first, with each runner's record file, its harness and CPU.
- `runs/<version>/<platform>.json`: one record (schema 1):
  - `version`, `tag`, `commit`, `date` (the commit's), `measured`, `run` (the workflow run);
  - `harness`: the harness commit, `tree` (the identity of the bench's code, manifest and RmlUi runner) and
    `lock_adjusted`;
  - `machine`: CPU model, cores, memory, OS, runner image, rustc;
  - `libraries`: the versions of egui, Dear ImGui, wgpu and Glyphux the bench was built with;
  - `prepare`: per scene and library, the median of three rounds' medians and p99s (µs), each round's median,
    allocations and bytes per frame, and memory held and at peak; `ratios` of Sprig's median to each other
    library's;
  - `software`: per scale (`1x`, `2x`), the adapter, per scene and backend the completed-frame times
    (`complete_us`, `update_us`, `render_us`, `p99_us`) and allocations, and `ratios`.
- `video/scenes.mp4`: what every scene draws in the newest release stored (H.264, 1280 wide, about 30 seconds
  and a few MB), and `video/scenes.json`: its version and each scene's suite, key, title and `start` and `end` in
  seconds. `index.json`'s `video` names both. There's one video, replaced only when a release later than every
  stored one is stored: it explains what the scenes are, it isn't for comparing releases, and storing an earlier
  release (back-filling) leaves it as it is. Numbers are kept for every release.

## What's comparable

- **Ratios** divide Sprig's time by another library's from the same job on the same machine. Most of the
  runner's speed cancels out, so they're the numbers to follow from release to release.
- **Raw times** move with the runner. Hosted runners are shared virtual machines and their CPU model varies
  from run to run (it's in each record). The other libraries, which don't change between Sprig releases, show
  how much a given run's machine moved.
- **Allocations** and **memory held** are counted, not timed, so they're exact and don't depend on the machine
  (memory held depends on the platform's allocator).
- **Harness changes** reset the comparison. When the harness `tree` changes between two versions, or the
  versions of the libraries compared (or of wgpu, which both sides use), the page marks the boundary with a
  dashed line: numbers on either side may differ because the test changed.
- **Runners aren't comparable with each other**: Linux and Windows differ in CPU, OS and software adapter
  (lavapipe and WARP). Compare versions on one runner.
- **The video** shows what was drawn, not how fast: it's recorded in a separate, untimed run, by Sprig's CPU
  renderer, for the newest release only. The other libraries draw the same scenes.

## Locally

The page reads `bench-data` from raw.githubusercontent.com. To try it on other data, serve a directory laid out
like the branch and open `page/index.html?data=<its URL>`. Nothing here times anything locally.
