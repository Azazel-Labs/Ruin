# RmlUi completed-frame comparison

RmlUi is the requested libRocket-family competitor. This isolated CMake workspace pins [RmlUi 6.3](https://github.com/mikke89/RmlUi/releases/tag/6.3), GLFW 3.4 and FreeType 2.13.3 to exact commits. It compiles RmlUi's supplied GL3 renderer with its default 2x MSAA. None becomes a shipped Ruin dependency.

The workload matches the Rust completed-frame harness: 128 buttons, eight columns, Inter Variable at 14 logical pixels, 1280x720, resize alternating 960/1280, or 10,000 virtual rows at 30 pixels in a 660-pixel viewport. RmlUi uses floats for the grid and a retained 24-element pool for the virtual list. Its own layout, text engine, AA and control implementation remain in use. RCSS `dp` and the context density ratio supply the requested scale; the loaded font's family is `Inter Variable`.

The runner measures update and rendering through `glFinish`. The supplied backend renders into retained layers and resolves into a hidden window backbuffer. It never swaps/presents. Captures, geometry checks and readback are outside the interval. This differs from the Rust harness's texture targets and must remain identified in results. Allocations are **not instrumented** in this runner. Idle is simulated host suppression, not OS sleep/power measurement. Startup, window presentation, editing/IME, trees, menus, images and charts are not covered yet.

The [number scenes](../README.md#completed-rendering-and-the-software-fallback) change one label, the first
column or all 128 labels. They keep the buttons' text nodes and call `SetText` on the ones that change.
Earlier runs of `numbers` parsed each new label with `SetInnerRML`. Smoke runs check every label on every frame.

Build from the Ruin root:

```sh
cmake -S bench/rmlui -B bench/target/rmlui -DCMAKE_BUILD_TYPE=Release
cmake --build bench/target/rmlui --target ruin-rmlui --parallel 2
```

For local correctness only, pass `--smoke` (four warmup and four checked frames, no benchmark clock reads). A Windows multi-configuration build puts the executable under `Release/`:

```sh
bench/target/rmlui/ruin-rmlui --smoke --scale 1.5 --font crates/ruin/fonts/InterVariable.ttf --out rmlui-check
```

Timing runs require the `CI` environment (cloud runners) or `--local`, which [`bench/local.py`](../local.py) passes when a machine's owner times everything on their own GPU. The Linux workflow uses Xvfb and llvmpipe; `--software` verifies the actual GL renderer string. Without that flag the runner rejects known software renderers. Software GPU emulation is a separate category from Ruin's native CPU rasterizer. Hardware measurements require a GPU-equipped cloud runner. Do not set `CI` locally to bypass the timing guard; use `bench/local.py`.

Each run writes adapter/version/AA metadata and nonblank opaque BMP captures. Timed runs also write `results.md` and `results.json`. `--scene`, `--frames`, `--out` and `--scale 1|1.5|2` select workloads. Font or RCSS diagnostics fail the run. Smoke runs check intermediate button positions and visible row counts, including resize frames, so skipped content cannot appear as a speedup.
