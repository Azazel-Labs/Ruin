# ThorVG completed-frame comparison

[ThorVG](https://github.com/thorvg/thorvg) is a vector graphics engine: shapes, text, SVG and Lottie, drawn by its
own CPU rasterizer or a GPU engine. This isolated Meson project builds [ThorVG 1.1.4](https://github.com/thorvg/thorvg/releases/tag/v1.1.4)
from its release tag ([subprojects/thorvg.wrap](subprojects/thorvg.wrap) pins the tarball's hash) with its default
options, except that only the loaders the scenes use are built (Lottie and TrueType) and only the CPU engine. It
never becomes a Ruin dependency.

ThorVG has no layout and no controls, so the runner places every shape and line of text where the Rust harness's
page puts them, and changes them as the scenes do: 128 buttons in eight columns (a white rounded rectangle with a
1px border inside it, and a centered Inter label at 14 pixels) at 1280x720, labels changing, the hovered button's
fill, the 960/1280 resize, or the 24 pooled rows of a 10,000-row list clipped to its 660-pixel box. The
**spinners** scene is ThorVG's own ground: 100 copies of the [same Lottie file](../assets/spinner.json) Ruin plays,
each its own `tvg::Animation`, moved one frame (of 60 a second) per completed frame. Everything sits in one scene
scaled to device pixels, so `--scale` 1.5 and 2 draw the same page sharper.

The canvas is a `SwCanvas` drawing into an ARGB8888 buffer, with `EngineOption::SmartRender` (partial rendering:
only what changed is redrawn, as Ruin's CPU renderer does) and ThorVG's worker threads: one less than the
machine's hardware threads, as ThorVG's examples use. `--full-redraw` turns partial rendering off, and `--threads`
sets the workers. Text is drawn as outlines from the same Inter Variable file. A frame's time runs from changing
the paints through `Canvas::update`, `draw` and `sync`; captures and checks are outside it. Allocations are **not
instrumented** here.

The [number scenes](../README.md#completed-rendering-and-the-software-fallback) change the text of one
button, the first column or all 128 buttons. Smoke runs check each label against the expected text on every
frame, including the buttons that keep their original labels.

[drawing.cpp](drawing.cpp) is a second runner, `ruin-thorvg-drawing`, for
[drawing alone](../README.md#drawing-alone-against-thorvg). It reads scenes that `ruin-bench --drawing` wrote, with every
shape, line of text, color and place in them, so both libraries draw the same things and neither lays anything out.

Build from the Ruin root:

```sh
meson setup bench/target/thorvg bench/thorvg
meson compile -C bench/target/thorvg ruin-thorvg ruin-thorvg-drawing
```

For local correctness only, pass `--smoke` (four warmup and four checked frames, no clock reads):

```sh
bench/target/thorvg/ruin-thorvg --smoke --scale 1.5 --font crates/ruin/fonts/InterVariable.ttf \
    --spinner bench/assets/spinner.json --out thorvg-check
```

A smoke run checks every frame's pixels: each button's fill (and the hovered one's), its border, the gap after it
and ink from its label; the list's rows where the frame's scroll puts them; each spinner's dot and the space around
it. A frame that fails is saved as `<scene>-failed.bmp`. Timing runs require the `CI` environment (cloud runners)
or `--local`, which [`bench/local.py`](../local.py) passes on a machine's owner's request; the Linux workflow builds and measures it at 1x and 2x, and the history records it as
`thorvg-sw`. Each run writes `environment.txt` (version, threads, partial rendering) and a BMP capture per scene;
timed runs also write `results.md` and `results.json`.
