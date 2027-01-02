# The perf overlay

The perf overlay is a small panel a game draws over its own UI, in its own window, without the inspector. It is
meant for shipped builds too: a game can turn it on from a settings or debug menu, or give testers a key for it.

The panel shows:

- **A frame time graph.** It shows the last 120 frames, one bar each, with a line at the frame budget (a sixtieth
  of a second by default). The bar colors are:
  - purple for a frame the page was built again for;
  - red for a hitch, over two budgets;
  - amber for a slow frame, over a budget and a quarter;
  - gray for a gap while the page was idle.
- **Frames a second and frame times.** The mean and worst frame time, and the page's own update time, refreshed
  four times a second.
- **The costliest elements.** The top three elements and what made each costly (`div#glow box-shadow`). They are
  counted a few times a second, and early after a frame that was built again.
- **The last rebuild.** When the page was last built again and why, naming the element: `Rebuilt 0.4 s ago (frame
  812): a transform was added inside one a transition moves, for div.marker`. A frame paint spliced in a way the
  renderer takes whole counts too, named for the element that opened the layer it couldn't splice in.

Under the graph are its controls:

- **Freeze** stops recording. Click a bar to see that frame's numbers, costs and rebuild reason.
- **<** and **>** step back and forward one frame. **<<** and **>>** jump to the previous or next frame that was
  built again.
- **Live** resumes recording.
- **Save** writes the frames to a `.ruincap` file, in the folder `RUIN_CAPTURE_DIR` names or the working folder. In a
  browser it downloads the file.
  `ruin capture` and the inspector open the file, so a hitch seen in a shipped build can be stepped through later
  on a developer's machine. The file has what the frames drew, so each opens in the inspector's Draw section as if it
  was just recorded.

The overlay is a `FrameRecorder` (the one the inspector's Cost section records with) and a small Ruin document of
its own. The pointer over the panel goes to it, and everything else goes to the game.

## In a Rust game

With `ruin::window`, turn it on from the options or from the app's frame:

```rust
use ruin::window::{FrameFn, Options, run_app};

let options = Options {
    perf_overlay_key: Some("F3".into()), // leave it out of a shipped build, or keep it for testers
    ..Options::default()
};
run_app("game", doc, options, Box::new(|_doc, _frame| -> FrameFn {
    Box::new(move |_doc, frame| {
        if settings.changed() {
            frame.perf_overlay().set_shown(settings.show_perf);
        }
    })
}))?;
```

`Options::perf_overlay` shows it from the start. `ruin view --perf-overlay page.html` does the same, and
Ctrl+Shift+P shows and hides it in `ruin view`.

A game that draws Ruin with its own renderer keeps a `ruin::render::PerfOverlay` beside its document. Each frame,
after updating the page, it records the frame and draws the overlay's document over the page with a renderer of
its own:

```rust
use ruin::render::{CostSource, PerfOverlay};

let mut perf = PerfOverlay::new();
perf.set_shown(true);
// Each frame, after page.update(viewport):
let costs = perf.count_costs(&mut page, scale);
perf.sync(&page, costs.as_ref(), CostSource::List);
if let Some(doc) = perf.document_mut() {
    doc.set_time(page.time());
    let damage = doc.update(viewport); // draw doc's frame over the page's
    doc.give_back_damage(damage);
}
// Input first goes to the overlay: perf.input(input) is true when it took it.
```

A GPU renderer that has drawn the page's update can count the costs as it drew them, with `RenderCore::costs(list)`
and `drawn` set to true. A renderer that tells the page what it did (`Document::note_render`) before `sync` lets the
overlay mark the frames it built again. A renderer on another thread can tell the overlay later instead, with
`PerfOverlay::note_render`.

## From C

```c
ruin_document_show_perf_overlay(doc, true);
ruin_document_set_perf_overlay_key(doc, RUIN_STR("F3")); /* optional */
for (;;) {
    /* input as usual: the overlay takes what's its */
    ruin_document_update(doc, width, height, scale);
    ruin_core_update(page_core, doc);
    RuinDocument *perf = ruin_document_perf_overlay(doc); /* borrowed; null while hidden */
    if (perf) ruin_core_update(perf_core, perf);
    my_backend_draw(page_core);
    if (perf) my_backend_draw_over(perf_core);
}
```

`ruin_document_set_perf_overlay_budget` sets the frame budget. `ruin_document_save_perf_overlay(doc,
path)` saves the recorded frames where the game chooses. The overlay is in every build of the C library, and
`ruin_core_update` tells it which frames the core built again.

## On the web

The playground's **Perf** button shows the overlay over the drawing. The overlay draws in the same canvas as the
inspector, under the inspector's panel.

## What it costs

Hidden, the overlay keeps nothing. Each update and each input costs one check.

Shown, each frame records a report (about 2 µs) and updates the overlay's small document (about 0.05 ms), measured
on the map sample in a release build. Twice a second it also counts the frame's costs, about 1.1 ms on the map, so
it averages about 0.1 ms a frame on the CPU. On the GPU, the overlay's document is one more small render pass over
the page.

A frame that changed what's drawn is also copied, so that it can be opened later
(`overlay.recorder().capture(i, &mut doc, scale)`), in at most 32 MB for all the frames.

Without a GPU renderer that has drawn the page, the costs are counted as the GPU would draw the frame afresh, and
the window host counts them this way. In the window host's threaded mode, the render thread tells the page thread
which frames it built again, a frame or so later.
