# Ruin performance history

Data for the [performance history page](https://azazel-labs.github.io/Ruin/history/), written by the Bench
workflow (`.github/workflows/bench.yml`) when a release is tagged, and once a day for main. Nothing here is edited by
hand.

- `index.json`: every version measured, oldest first, with its records; every hardware setup measured, with how
  many versions each has; where main is, once it's past the newest release; and which version the video shows.
- `completed.svg` compares four libraries in CPU mode. `gpu.svg` shows the profiling PC plan until its
  hardware results arrive. `frames.svg` shows frame preparation in the bench guide. All three have dark
  versions and use Linux x64 releases from 0.219.0 onward. Choose
  **All releases** in the performance history to include the earlier records.
- `drawing.svg` and `drawing-dark.svg` compare drawing alone in Ruin and ThorVG, and `drawing/` has what each drew when it
  was last measured: Ruin's picture, ThorVG's, and where they differ.
- `runs/<version>/<platform>@<hardware>.json`: one runner's numbers for that version, on one hardware setup: its
  CPU model and graphics device, such as `amd-epyc-9v74+llvmpipe` (see `bench/history/README.md` on `main`).
- `main/<platform>.json`: main as last measured, in the same form. Each day's run replaces it.
- `batches/<id>/<platform>.json`: commits measured back to back on one machine with the release they're compared
  with, for the commit points between releases.
- `video/scenes.mp4`: what every scene draws, in the newest release stored; `video/scenes.json` says where each
  scene starts in it.
- `replaced/<version>/`: records the bench got wrong, kept as they were; the page charts the ones measured since.

The branch is a single commit, replaced each time something is stored, so it stays small to clone.
