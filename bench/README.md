# ruin-bench

Ruin against the UI libraries it means to beat, scene by scene. The same UI is built in each, and each frame
is timed on the CPU the way an app would run it:

- **Ruin:** change the document, `Document::update`, then upload what changed with the GPU renderer
  (`Renderer::patch` or `Renderer::prepare`).
- **Ruin im** (Ruin's immediate mode, `ruin-im`): build the whole UI with widget calls, which change the
  document only where a widget changed, then update and upload as Ruin does. Its lists build only the rows in
  view, with space for the rest, as a list clipper does.
- **Dear ImGui** (through `dear-imgui-rs`): submit the whole UI, generate the frame's draw data, and upload its
  vertices and indices.
- **egui:** run the whole UI, tessellate its shapes into meshes, and upload their vertices and indices.

Every library uploads the same way, on the same device: written into a wgpu staging belt with the copies into
its GPU buffers recorded, as their wgpu renderers do, and submitted after the timed frame
([`src/upload.rs`](src/upload.rs)). The immediate mode libraries upload their whole frame, as they must; Ruin
uploads what changed. Without a GPU adapter no library uploads, and the run says so. A software driver makes the
copies on threads of its own while the next frame is timed, so on Linux the workflow keeps the bench to a thread of
each of two cores ([`history/two-cores.sh`](history/two-cores.sh)): sharing a core, short frames took twice as long.

This is a workspace of its own, so these libraries never become dependencies of Ruin's crates.

## Frame preparation

The CPU time to prepare a frame and hand it to the GPU is measured separately from the time to
[finish drawing it](#completed-rendering-and-the-software-fallback).

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;measure=median_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/frames-dark.svg"><img alt="Median CPU time to prepare a frame for Ruin, Dear ImGui and egui across Linux releases in seven scenes. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/frames.svg"></picture></a>

| Scene | What changes each frame |
|---|---|
| Idle | Nothing, on a dashboard of 1,500 cards (about 10,500 Ruin nodes). |
| Hover | The pointer moves to the next of 1,000 buttons with hover styles. |
| Live numbers | All 1,000 numbers of a table. |
| Restyle | The dashboard switches between light and dark themes. |
| Resize | The dashboard's window switches between 1,600 and 1,400 pixels wide. |
| Startup | Everything: from nothing to the dashboard's first frame. Held to a 33 ms budget, not raced: the run says whether each library is within it. |
| Spinners | 100 animated spinners (a turning, growing arc and a pulsing dot), a Lottie animation in Ruin. |
| Scrolling | The scroll offset of a list of 10,000 rows. |
| Long list | The scroll offset of a list of 1,000,000 rows, with rows only for what's in view: a `VirtualList` in Ruin, a list clipper in Dear ImGui, `show_rows` in egui. |
| Feed | A list of 200 rows where every frame a new row comes in at the top and the oldest leaves at the bottom, with rows only for what's in view: a `VirtualList` in Ruin, with the item inserted at the top and the oldest removed, the rows' text kept in a ring in Dear ImGui (a list clipper) and egui (`show_rows`). |

For each, the table reports the median and 99th percentile CPU time per frame, heap allocations per frame, and
the bytes the frame hands the GPU (vertices and indices, texture updates, or Ruin's instance records).

Some scenes measure Ruin against itself and run only when asked for by key (`--scene KEY`), Ruin only:
`inline-startup`, `effects` and `stress`, and three for a big application style sheet
([`src/app_sheet.rs`](src/app_sheet.rs), made the same way every run: about 530 KB, 6,800 rules of utility
scales with hover, focus and breakpoint variants, nested components, custom properties, layers, `@media`,
`@container`, `@supports` and `@keyframes`, and some browser-only parts Ruin reports). `parse-sheet` parses it
alone; `parse-frame` goes from nothing to the first frame of a small panel that links it; `parse-many` opens and
updates 30 such panels, as an app that builds many documents does. Four compare a table with a grid of the same cells,
200 rows of 8 numbers: `table-start` and `grid-start` go from nothing to the first frame, `table-cell` and `grid-cell`
change one cell's number every frame. `gizmos` is a level editor's viewport ([`src/gizmos.rs`](src/gizmos.rs)), drawn again each
frame while one of its handles is dragged: 300 handles, 20 gizmos that move, rotate and scale, 50 radii, a grid and 1,000 lines.
`layers` is a clock over 200 see-through cards, each drawn into a layer of its own, where the clock and one card's number
change every frame: what a host does before it draws, up to asking which layers it may keep. `hover-recorded` is Hover while its frames are recorded, as the inspector's Record
does: what it takes over `hover` is what recording costs (with `--stages`, `costs` and `record`). `hover-page`
moves the pointer on and off the dashboard, a page of 6,000 elements with no style for what the pointer is on: what each
move costs there is finding that out. `document` scrolls a
document of 1,000 sections of text whose sections have `content-visibility: auto`, and `open-document` goes from nothing
to its first frame; `document-whole` and `open-document-whole` do the same without it.

## Running it

Timings come from the [Bench workflow](../.github/workflows/bench.yml) on GitHub's runners. A developer
machine's numbers say more about the machine than the code, so locally run it only to check that it works:

```sh
cargo run -- --smoke                 # a few frames of each scene: allocations and bytes, no timings
cargo run -- --smoke --scene hover   # functional check of one scene
cargo run --release -- --video video  # one video of what every scene draws, in Ruin (needs ffmpeg)
```

`--video DIR` draws every scene's first frames in Ruin, untimed, the preparation suite's and then the
completed-frame suite's, and writes them one after another to `DIR/scenes.mp4` through `ffmpeg` (built with
libx264), each under a caption naming it, with `DIR/scenes.json` giving each scene's start and end in seconds (see
[src/video.rs](src/video.rs)). The preparation scenes are drawn by Ruin's CPU renderer from the document each
frame updated; the completed-frame scenes are the CPU backend's own frames.

To see what every library does on your own GPU, run [local.py](local.py) (or the VS Code task "Ruin: benchmark
against everyone on this GPU") on an otherwise idle machine. It builds and times everything the cloud bench does:
Ruin's GPU and CPU renderers, Dear ImGui, egui, RmlUi on the GPU through GL3, and ThorVG's CPU engine. It writes
`bench/results/<time>/summary.md`, which starts with one table of every library's completed frames per scene. RmlUi
needs CMake and a C++ compiler; ThorVG needs Meson, which it installs into `bench/results/meson-venv` when missing.
`--smoke` checks everything builds and draws, with no timings. These numbers stay on the machine; the history is the
cloud's.

Every release is measured and kept: see [history/README.md](history/README.md) and the
[performance history page](https://azazel-labs.github.io/Ruin/history/).

## Where a frame's time goes: `--stages`

`--stages` runs each scene again with a clock read between its stages, and reports each stage's mean time per
frame and the thread it runs on, instead of the usual tables (`--json FILE` writes the rows). It's a separate
run, since reading the clock costs a little; the medians to compare stay the ones without it. The means leave out the
slowest 1% of frames; the log names the slowest six of each scene, with where in the run each was and its own stages. On
Linux it also says how long each one's thread ran and how long it waited for a processor, so that a frame the machine held
up is told from one that had more to do.

- **Ruin**, on its window's two threads. The page thread: `change` (the scene's own DOM changes), then
  `style`, `animate`, `layout`, `paint` and `update` (the rest of `Document::update`), from
  `Document::update_timings`, and in the preparation suite `delta` (`Document::record_delta`, what the render
  thread gets). The render thread: in the preparation suite `apply` (`Mirror::apply`) and `upload` (the
  renderer's prepare, patch and upload); in completed frames, which draw in one process without a delta,
  `prepare`, `encode`, for the CPU renderer `raster`, and `submit + wait` (until the frame is complete). The
  threads work on consecutive frames at once, so a pipelined frame costs about the longer of the two, not their
  sum. The host's submission after a preparation frame isn't in its time, so it isn't a stage either.
- **Dear ImGui and egui** run every stage on the app thread: `build` (the UI code), `draw data` or
  `tessellate`, `upload`, and in completed frames `encode` (Dear ImGui's `upload + encode`) and `submit + wait`.
- **GPU time**, in completed frames (`--software --stages` or `--rendered --stages`), from wgpu timestamp
  queries written before and after each frame's commands, read back after the frame, outside its time. Each row
  gives `gpu_us` and `gpu_kind`, by the adapter's device type: `cpu-rasterizer` when the adapter is a CPU
  standing in for a GPU (lavapipe or WARP), whose "GPU" time is CPU rasterization on other cores, or
  `discrete-gpu`, `integrated-gpu`, `virtual-gpu` or `gpu`. Adapters without timestamp queries give none. Every
  completed-frame run's `environment.txt` names the adapter's `device`, `device type`, `backend`, `driver`,
  `driver info` and PCI ids, which the history keys hardware setups by.

A harness laid over a release from before `Document::update_timings` (see [history/overlay.sh](history/overlay.sh))
still builds: [build.rs](build.rs) checks the Ruin sources for the API, and without it Ruin's update is one
`update` stage. The same goes for every other API the harness uses. A scene whose API a release lacks is
reported as unavailable, with why, instead of failing the build. See
[history/README.md](history/README.md#how-a-release-gets-measured).

## Completed rendering and the software fallback

The **CPU mode** chart shows median time through completion at 1× on Linux x64. Ruin draws on the CPU.
Dear ImGui and egui use wgpu on lavapipe, and RmlUi uses GL3 on llvmpipe. The CPU runs those graphics
drivers too. These times describe the whole rendering path on that runner. Each multiplier divides the latest
median by the fastest median in the same row. **1× is fastest.** The line below each time shows how that
library’s frame time changed from its first result. The ring at its end is
[main](history/README.md#where-main-is), which isn’t released yet. A dash means the runner has no result for that scene.

**Nothing changed** (`redraw`) has times but no multipliers. Each library is asked for the same frame again. Ruin
finds no change and draws nothing, so its time against another's wouldn't compare two drawings.
[ThorVG](thorvg/README.md) is measured beside them, but it draws shapes and text that are already placed and has no
layout or controls. Its times at 1× and 2× are in the performance history, without a place among the UI libraries.
The two are compared fairly in [drawing alone](#drawing-alone-against-thorvg).

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median completed frame times by Ruin release for Ruin, Dear ImGui, egui and RmlUi at 1× on Linux. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Look up a release at [1×](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title)
or [2×](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-2x&measure=complete_us#detail-title)
in the history page's **Version** list.

Egui runs UI construction, layout and tessellation on the CPU, then passes meshes to a renderer. Its official
wgpu backend normally uses a GPU; it is not a native CPU widget rasterizer. See the
[egui architecture](https://github.com/emilk/egui/blob/main/ARCHITECTURE.md) and
[egui-wgpu 0.37](https://docs.rs/egui-wgpu/0.37.0/egui_wgpu/).
The original suite above measures preparation/uploads, not finished pixels. Its forced idle frames measure
the cost of being called, not either library's normal event-driven idle consumption.

The separate completed-frame suite runs actual renderers:

- `ruin-cpu`: Ruin's retained native software renderer; no wgpu instance or graphics device is created when
  this is the only selected backend. Ordinary UI must remain usable without a GPU or working GPU API.
  Every native window can present CPU pixels through softbuffer; `window-software` alone has no wgpu device.
  With `window`, `Options::renderer = Renderer::Auto` tries GPU initialization and falls back to software.
  This benchmark measures offscreen pixel generation; it excludes that host's conversion and presentation.
- `ruin-gpu`: Ruin's actual wgpu renderer on the selected hardware device, enabled by `--rendered`.
- `ruin-gpu-each`: the same, on a device that binds one picture at a time, for the scenes of pictures below.
- `egui-wgpu`: the official renderer, on the same hardware device for `--rendered`, or a required CPU adapter
  for `--software` (WARP/lavapipe). A software-adapter result is not a measurement of a native egui CPU painter.
- `imgui-wgpu`: the maintained `dear-imgui-wgpu` renderer, using that same device and the same completion wait.
  ImGui's native allocations are routed through the counting allocator before any context is created.
- [RmlUi](rmlui/README.md): a separate pinned C++ runner using its supplied GL3 backend, 2x MSAA and FreeType.
  Linux CI runs it on llvmpipe. Its hidden backbuffer, AA and uninstrumented allocations are labeled separately.
- [ThorVG](thorvg/README.md) (`thorvg-sw`): a separate pinned C++ runner drawing through ThorVG's CPU engine with
  partial rendering and its worker threads. ThorVG has no layout, so the runner places each shape and label by hand.

The scene is 1280x720 logical pixels (resize alternates 960/1280 wide), using the same Inter font at 14 points.
It draws 128 native buttons in an eight-column grid, or a virtualized 10,000-row list in a 660-pixel viewport.
Scenes cover settled event-driven idle, forced redraw, pointer hover, changing button labels, scrolling and
resize, and 100 Lottie spinners turning (`spinners`, the same `assets/spinner.json` in Ruin and ThorVG; egui and
Dear ImGui stroke the same arcs). The libraries retain their own layout, text rasterization, AA and control implementations; this is a
shared-task comparison, not pixel-identical rendering between libraries. BMP captures make those differences
reviewable. Neither screenshot similarity nor these workloads proves parity for every desktop application.
Editing/IME, selection, menus, trees, charts and startup-to-first-pixel need additional scenarios.

Three scenes vary how many numbers change each frame. Every runner starts with the same grid of 128 buttons
and writes the same six digits to the same positions on each frame. The other buttons keep their original
labels. Formatting the new values counts toward the time.

| Scene | Buttons updated |
|---|---|
| `counter` | The top left button |
| `column` | The first button in each of the 16 rows |
| `numbers` | All 128 buttons |

Three scenes of pictures compare Ruin with itself, as drawing pictures is nearly all graphics card and what's in question
is how Ruin's shaders reach them. Each fills the window, and every frame draws it whole, as while something moves across:

| Scene | What it draws |
|---|---|
| `photo` | One 2560x1440 photo across the whole window: no draws to save, only what each pixel costs. |
| `thumbnails` | 80 photos of 480x360 at 120x90. |
| `covers` | Pictures of 66x66 device pixels, about the smallest that have a texture each: 209 at 1x, 836 at 2x. |

`ruin-gpu` draws them as Ruin's windows do, many textures bound at once and up to 128 pictures in a draw where the device can
choose among them in a shader (bindless). `ruin-gpu-each` has the same adapter without that, so every picture is a draw of its
own. The run checks the number of draws of each, and where the device can't, `ruin-gpu-each` is unavailable, as `ruin-gpu`
does the same work. On a real graphics card, `photo` says what bindless costs a pixel, and `covers` what it saves.

The idle scene simulates host suppression after the initial frame. It does not run a native window event loop
or measure OS wakeups/power. Ruin's host exposes `Options::event_driven` (`--event-driven` in the CLI) in both
threading models; its default remains continuous drawing. Host scheduling needs a separate cloud measurement.
Dear ImGui's idle scene uses the same host suppression; neither immediate-mode API mandates continuous redraw.

Each sample includes UI update and rendering through completion. Report update, rendering, complete-frame
median/p99, allocations and completed-frame count. Rendering includes preparation, uploads, submission and
waiting for completion; it is **not** isolated GPU execution time. Targets are retained between frames except
when their size changes. Readback, verification and image writing occur outside the measured interval. Window
presentation, compositor copies and v-sync are excluded for every backend. Threaded software drivers and ThorVG's
worker threads may use more cores than native Ruin; record the adapter and measure total process CPU separately before drawing power
or CPU-budget conclusions. Native allocations inside drivers are not counted by the Rust allocator.

Every completed-frame runner rejects timing runs without the `CI` environment or `--local`, which `local.py` passes. Do
not set `CI` locally to bypass that. Local functional checks never sample a clock:

```sh
cargo run -- --software --library ruin-cpu --smoke --out rendered-cpu
cargo run -- --software --smoke --out rendered-software
cargo run -- --rendered --smoke --out rendered-hardware
```

`--software --library ruin-cpu` works without any graphics adapter. Other software runs fail if the selected
adapter is not a CPU device, rather than silently timing hardware. `--rendered` requires actual hardware.
`--scale 1`, `1.5` or `2`, `--scene idle|redraw|hover|numbers|scroll|resize|spinners|photo|thumbnails|covers`, and `--library` select the case.
The native CPU images are checked byte-for-byte against fresh renders; Ruin GPU images use the existing
three-channel rounding/0.1% edge allowance. Every scene must produce nonblank opaque pixels.

Scaled Ruin lists and virtual-row formatting buffers are retained. CPU canvas rendering uses the same
incremental scaling helper, including clock-only changes and output extents different from document size.

CI runs `cargo run --release --locked -- --software` on Linux and Windows at 1x and 2x, saving adapter metadata,
revision, timing tables/JSON and captures. Hardware measurements use `--rendered` on a GPU-equipped CI runner;
the current hosted-runner job does not supply that hardware. Use `--frames` to set measured frames (default
120, after 30 warmup frames). Local `--smoke` runs only four warmup and four checked frames with no timing
output. Do not mix the old preparation-only numbers, native CPU results, software GPU-driver results and
hardware completed-frame results into one speed ratio.

### GPU mode

**Coming soon.** We haven’t built the [profiling PC](history/README.md#a-machine-of-your-own) yet.
The plan is Linux x64 on an Intel Core i5-14400F with an NVIDIA GeForce GTX 1650 (4 GB), 16 GB DDR4
and a 512 GB NVMe SSD in a 5.6 L all-aluminum case.

We’ll run the same scenes at 1× and 2× scale. The clock starts with the update and stops when the
GPU finishes drawing offscreen. The README will show the 1× medians. The existing `--rendered` test
uses wgpu for Ruin, Dear ImGui and egui. [RmlUi](rmlui/README.md) needs a run on the card with its
GL3 renderer.

### Drawing alone, against ThorVG

[ThorVG](https://github.com/thorvg/thorvg) is a fast, widely used engine for drawing vector shapes, text and Lottie.
It isn't a UI library, so this test takes the UI away. Ruin and ThorVG are handed the same shapes, lines of text, colors
and places, and the clock covers drawing and nothing else. Ruin has no page, styles or layout here: its CPU renderer gets
a display list made by hand.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=drawing-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/drawing-dark.svg"><img alt="Drawing alone. Median time for Ruin and ThorVG to draw a frame of each scene on the CPU, at 1280 by 720 and 2560 by 1440. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/drawing.svg"></picture></a>

- **The scenes** ([scenes.rs](src/drawing/scenes.rs)) are boxes that drift, one box of a thousand that changes color,
  curved shapes and lines that turn, gradients, a page of text that moves, text that grows and a picture zoomed to fill
  the window. They're made before the clock starts and written to files that ThorVG's runner reads. No two frames are
  alike, so neither side can show a picture it kept.
- **A frame** runs from making its changes until every pixel is drawn: Ruin's `cpu::Renderer::render`, and ThorVG's
  `Canvas::update`, `draw` and `sync`. Both redraw only what changed. Text is shaped before the clock on both sides.
- **Threads.** Each is timed on every thread and on one, three turns each, by turns on the same machine. The chart shows
  each side's faster setting. The run's summary and the records have both.
- **The pictures are compared every time** ([pictures.rs](src/drawing/pictures.rs)). Two engines never smooth an edge in
  quite the same way, so a few pixels along edges may differ. More than that, and the run fails.
- **What still differs.** ThorVG is built with AVX2, its default. Ruin is built for any x86-64 processor. The rest is how
  each of them works, so it's in the times:
  - ThorVG turns every shape into runs of pixels and fills each run at once. Ruin does too, up to a size. It covers a shape
    that's bigger, or zoomed, from its edges, as its GPU shader does, so the picture stays sharp at any zoom and the same on
    both. What's inside is filled in runs, and each pixel along an edge is worked out by itself, which takes longer.
  - Ruin keeps the letters it has drawn at a size and draws them again from memory. ThorVG fills a line's outlines anew
    each frame, as one shape, and a longer line costs it more for each letter. Zoomed text is a new size in every frame,
    so there Ruin has no letters to keep.

What each drew when last measured, with Ruin on the left, ThorVG in the middle and where they differ on the right:
[boxes](https://github.com/Azazel-Labs/Ruin/blob/bench-data/drawing/boxes.png),
[one box](https://github.com/Azazel-Labs/Ruin/blob/bench-data/drawing/one-box.png),
[shapes](https://github.com/Azazel-Labs/Ruin/blob/bench-data/drawing/curves.png),
[lines](https://github.com/Azazel-Labs/Ruin/blob/bench-data/drawing/lines.png),
[gradients](https://github.com/Azazel-Labs/Ruin/blob/bench-data/drawing/gradients.png),
[text](https://github.com/Azazel-Labs/Ruin/blob/bench-data/drawing/text.png),
[zoomed text](https://github.com/Azazel-Labs/Ruin/blob/bench-data/drawing/zoom-text.png) and
[the picture](https://github.com/Azazel-Labs/Ruin/blob/bench-data/drawing/picture.png).

To check the pictures on your own computer, with both built and nothing timed:

```sh
cd bench && cargo run --release -- --drawing --smoke --out results/ruin
target/thorvg/ruin-thorvg-drawing --smoke --scenes results/ruin --font ../crates/ruin/fonts/InterVariable.ttf --out results/thorvg
cargo run --release -- --drawing-pictures results/ruin results/thorvg --out results/pictures
```

### Comparing pages on screen

This is a separate test we plan to build. Start with one local HTML and CSS page that Ruin and Chrome
can both draw. Use the same Inter font, 1280 × 720 viewport, scale, refresh rate and input sequence on
the same machine. Check the captures and the active graphics device before comparing times.

- **Linux browsers** will use that page in Chrome, Firefox and [WebKitGTK](https://webkitgtk.org/).
- **Linux desktop apps** will do the same work with [Flutter widgets and Impeller](https://docs.flutter.dev/perf/impeller#linux)
  and a [Dioxus desktop WebView](https://dioxuslabs.com/learn/0.7/getting_started/). Keep the same visible controls and updates.
- **Safari** needs its own run alongside Ruin [on a Mac](https://developer.apple.com/documentation/safari-developer-tools/macos-enabling-webdriver).

For a click, measure until the button visibly changes color. Report the median and 95th percentile in
milliseconds. For scrolling, report the percentage of refreshes that miss an expected update. Observe the
display the same way for every app, for example with a high-speed camera. Use tools such as
[Chrome’s frame trace](https://developer.chrome.com/docs/devtools/performance/reference#frames) to explain
missed frames. Keep these results separate from the offscreen times above, which exclude presentation.

## Exporting unpublished sources for a cloud run

When testing coordinated Ruin/Glyphux changes before publication, the committed registry dependency may not
describe the local build. `export_cloud.py` exports both **committed HEADs**, substitutes a relative Glyphux
path and includes the two matching local Ruin lockfiles. It does not build, benchmark, upload or modify either
checkout. Python 3.11+ and Git are required. Commit source changes first; untracked files, build outputs and
Git metadata are excluded. Tracked edits other than the three checked dependency overrides are rejected.
The exporter also rejects unrelated manifest/lockfile changes and never overwrites an existing bundle.

```sh
python bench/export_cloud.py create --glyphux /path/to/Glyphux --out /path/to/ruin-cloud.tar.gz
```

The local `glyphux-gpu` dependency must point to that Glyphux checkout. Its only changes must be the path and
version; the root and benchmark lockfiles may change only the `glyphux`/`glyphux-gpu` version and registry
identity. This keeps dependency drift out of comparisons. If a coordinated change needs other dependencies,
review and commit those changes first instead of relaxing these checks.

The command prints an archive SHA-256 and both source commits. `sources.json` inside the bundle records those
commits, the three substituted files and every exported file's checksum. Keep the printed archive hash with
the cloud job record, verify it after transfer, and extract into a new empty directory. The archive contains
source code and pinned manifests, not vendored third-party dependencies; the runner still needs registry/GitHub
access, the repository's Rust toolchain and the platform packages listed in the Bench workflow.

On the **cloud runner**, verify the extracted source, resolve without changing the lockfiles, then use the
existing completed-frame commands. `CI` must be supplied by the cloud execution environment; do not set it on
a developer machine to bypass the timing guard.

```sh
python ruin/bench/export_cloud.py verify .
mkdir results
cp sources.json results/sources.json
cd ruin
rustc -Vv > ../results/toolchain.txt
cargo metadata --manifest-path bench/Cargo.toml --locked --format-version 1 > ../results/dependencies.json
cd bench
cargo run --release --locked -- --software --smoke --out ../../results/check-1x
cargo run --release --locked -- --software --out ../../results/software-1x
cargo run --release --locked -- --software --scale 2 --out ../../results/software-2x
```

For hardware results use `--rendered` on a GPU-equipped cloud runner; it rejects CPU adapters. Follow the
[RmlUi runner instructions](rmlui/README.md) on the same runner for the separately labeled GL3 comparison, and the
[ThorVG runner's](thorvg/README.md) for its CPU engine.
Archive the entire results directory, including source/toolchain/dependency records, adapter metadata,
captures and tables. These steps prepare a reproducible measurement; an exported bundle is not a benchmark
result. The exporter itself is tested with `python -B -m unittest discover -s bench -p test_export_cloud.py`.
