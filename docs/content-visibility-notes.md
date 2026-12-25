# Working notes: `content-visibility` and scroll anchoring

For whoever picks this branch up (`claude/project-thread-8iuaz4`). Delete this file before it lands on main: what users
and maintainers need is in the guide ([Long pages](guide.md#long-pages)) and in [design.md](design.md) ("Content left
out", "Scroll anchoring", and their limits under Status).

## The plan

1. **Styles** know the seven properties and which boxes' content is out (`Styles::skips`).
2. **Layout** makes such a box with no children, and makes it again in place when that changes.
3. **The document** decides which: it looks before a layout, by the last one and the scrolling since, and after it for
   what more to show (`crates/ruin/src/document/skip.rs`).
4. **Paint** needed nothing new: a box whose children changed is already spliced into the draw list.
5. **Scroll anchoring** holds what's in view still as guesses at sizes turn out wrong (`document/anchoring.rs`).

## What it saves

Counts, not times: `cargo run -p ruin --example document_long_page`, a page of sections that aren't alike, in a 900 by
700 window that scrolls it.

| Sections | Skipping | Boxes | Texts laid out | Draws | Most texts while scrolling |
|---:|---|---:|---:|---:|---:|
| 100 | no | 1,335 | 940 | 1,540 | 940 |
| 100 | yes | 146 | 36 | 158 | 96 |
| 1,000 | no | 13,491 | 9,494 | 15,494 | 9,494 |
| 1,000 | yes | 1,046 | 36 | 1,058 | 96 |
| 3,000 | no | 40,482 | 28,488 | 46,488 | 28,488 |
| 3,000 | yes | 3,046 | 36 | 3,058 | 96 |

The boxes and draws left are the sections' own (each has a border). What it costs: scrolling now lays out what comes
near, where it only moved a transform before, and each section that turns out another size than was guessed moves all
those below it.

## What works, and how it's tested

- `document/tests/skipping.rs`: lists and pages scrolled by hand and at random with edits, each frame compared with one
  made afresh; panned and nested boxes; focus and Tab, selection, screen readers; `hidden`; sizes and scroll offsets
  kept; no draw list built whole while scrolling.
- `document/tests/scroll_anchoring.rs`: rows added, removed and resized above the view; `overflow-anchor: none`; a
  smooth scroll on its way; a host that scrolls the page. Rows of unknown height scrolled up a notch at a time jump by
  0 pixels, and by up to 265 with `overflow-anchor: none`.
- The web build: `ruin-web`'s session tests, with a pane that hears of shifts late, and `scripts/web-input.mjs`, which
  scrolls a long page up with the wheel in Chrome, in the worker and on the page's thread.
- `tests/gpu/left_out.rs`: a kept GPU renderer draws what the CPU draws as sections come and go. And a smoke test tile.

## Choices that are easy to change

- **Half a view near, a whole view far.** `NEAR` and `FAR` in `skip.rs`.
- **Anchoring is on by default,** as in browsers, so a list whose rows above the view change now keeps what's in view
  still. One old test expected the offset to stay (`scrolling_rewrites_one_transform`), and says otherwise now.
- **A page drawn whole is laid out whole.** A host that updates with `auto_height` and never calls `set_page_scroll`
  sees all of its page, so only the scroll containers in it leave anything out.
- **The host is told of the page's own shift** only once it has asked (`Document::take_page_shift`, a new method). The
  window, the terminal and the web build ask.

## Untested, or left out

- No timing: it has to run on CI. The bench has no scene for it.
- The window and terminal hosts compile with the page's shift, but nobody has scrolled a real window with it.
- The C API doesn't pass the page's shift on. In a headset (`vr.js`) nobody has tried it: `web-vr.mjs` runs on CI.
- Columns, vertical writing and `im` with skipped content have no tests of their own.
- The limits listed in design.md's Status: replaced elements with `hidden`, Ctrl+A, animations in what's left out.

## Next

1. A bench scene (a long feed, scrolled) and a CI run for its times.
2. Not drawing the sections of a host-scrolled page that are far from its view: their borders and backgrounds are still
   in the draw list, and are moved each time one above them changes size. In a scroll container they aren't drawn.
   Leaving out a skipped box's own decor alone (`Builder::box_decor`) looks simple and isn't: recoloring, resizing and
   moving in place each take a box's decor to follow from its style. Giving the page the units a scroll container's
   children are drawn in (`draw.rs`, `mark_culled`) fits better.
3. Not computing styles for what's left out, as browsers don't. This is the largest cost left, and the hardest: the
   styles are what say which boxes are out, and `:has()`, counters and focus read them.
