# Performance history

Every release of Sprig is measured by the bench on GitHub's runners, and the results are kept on the
`bench-data` branch. The [history page](https://azazel-labs.github.io/Sprig/history/) charts them: each scene
over versions, Sprig against Dear ImGui, egui and RmlUi, as ratios, times, allocations and memory, with clips of
what each test draws.

## How a release gets measured

When Auto release tags `vX.Y.Z`, the [Bench workflow](../../.github/workflows/bench.yml) runs on that tag:

1. **measure** (Linux and Windows): three rounds of the preparation suite and a memory run (Linux), the
   completed-frame suite on the software adapter at 1x and 2x, and RmlUi (Linux). [record.py](record.py) turns
   each runner's results into one record.
2. **clips** (Linux): `--clips` and `--software --clips`, untimed, as animated WebP.
3. **store**: [store.py](store.py) writes the records and clips to `bench-data`. This is the only job with write
   access (`contents: write`). Every other job reads only.

To measure an earlier release, or measure one again, dispatch the workflow with `ref` set to its tag and
`store` ticked:

```sh
gh workflow run bench.yml -f ref=v0.98.0 -f store=true
gh workflow run bench.yml -f ref=v0.90.2 -f store=true -f windows=false   # Linux only: a quarter of the time
```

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
- `runs/<version>/clips.json` and `clips/<hash>.webp`: the clips, by suite, scene and library. Each clip is
  stored once by content, so the other libraries' clips, which don't change between releases, are shared.
  Clips are kept for the newest 12 releases (`store.py --keep-clips`), so the branch stays small for everyone
  who clones Sprig; numbers are kept for every release.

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
- **Clips** show what was drawn, not how fast; they're recorded in a separate, untimed run.

## Locally

The page reads `bench-data` from raw.githubusercontent.com. To try it on other data, serve a directory laid out
like the branch and open `page/index.html?data=<its URL>`. Nothing here times anything locally.
