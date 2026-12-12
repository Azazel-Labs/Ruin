# Existing preparation-only baseline

Source: [Bench run 48715280280](https://github.com/Azazel-Labs/Sprig/actions/runs/48715280280),
commit `24044288e44fde69c5957604905cd87423a2fd7c` (0.98.0), Ubuntu hosted runner.
These are historical CI results, **not the current development worktree or completed-render suite**.
No local timing was used. The job succeeded; its preparation and memory tables were read from its job log.

Median CPU microseconds per forced frame, including UI work and staging/uploads, excluding actual drawing,
submission/completion, presentation and the new software fallback measurement:

| Scene | Sprig markup | Sprig immediate | Dear ImGui | egui |
|---|--:|--:|--:|--:|
| Hover, 1,000 buttons | 19.7 | 195.4 | 255.1 | 1,710.5 |
| Live numbers, 1,000 values | 305.4 | 688.7 | 280.7 | 6,166.8 |
| Restyle, 1,500 cards | 1,053.1 | 15,017.4 | 1,482.7 | 33,818.7 |
| Resize, 1,500 cards | 1,262.1 | 3,990.9 | 1,538.3 | 15,550.0 |
| Startup preparation, 1,500 cards | 11,707.6 | 18,805.5 | 2,505.6 | 35,231.8 |
| Scrolling, 10,000 rows | 9.3 | 115.0 | 22.2 | 93.0 |
| Virtual list, 1,000,000 rows | 9.3 | 105.9 | 30.0 | 108.2 |

Sprig markup has lower preparation costs than egui in these recorded cases, but Dear ImGui has lower costs
for live numbers and startup. Sprig immediate mode also has notable restyle/scrolling costs. This identifies
work to investigate; it is not a general performance ranking. Workload construction, default widget geometry,
font selection, virtualization and renderer preparation differ; inspect the source before interpreting ratios.
The original dashboard uses a 1600x12000 logical viewport, a preparation stress case rather than a desktop window.

The old idle test forces rebuilding/tessellation/upload even though an event-driven egui app can sleep when
nothing changes. Do not quote that result as an idle CPU or battery advantage. The new suite reports settled
event-driven idle separately from forced redraw and captures the actual rasterized result.

Full software/GPU rendering results remain pending CI execution of the new harness. The existing table cannot
prove that Sprig's native CPU renderer is as cheap as egui's software or hardware rendering path.
