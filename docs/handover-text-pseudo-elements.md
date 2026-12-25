# Handover: styling parts of text

Branch `claude/project-thread-1ylkj6`, off main at 0.219.0. Delete this file before landing.

## What works

- `::selection` (page and text fields), `::highlight(name)`, `::spelling-error`, `::grammar-error`, `::target-text`:
  `Document::highlight`, `highlight_over`, `mark_text`. Code: `ruin-css` `style/cascade/highlights.rs`, `ruin`
  `document/highlight.rs`, `ruin-paint` `paint/text_highlight.rs`.
- `Document::follow_fragment` finds an element or a `#:~:text=` quotation, marks it and scrolls to it; the browser
  component's links use it. Code: `document/fragment.rs`.
- `::first-letter`, in line or as a drop cap: a node of its own, made by `document/generated/letters.rs`.
- `::first-line`: `document/generated/lines.rs` gives each element in the line a node that only holds its style there
  (`Tree::generated(..)[LINE]`, never rendered). `ruin-layout` `layout/first_line.rs` lays the text out in those styles,
  keeps the first line, and lays out what's after it in the text's own.
- The caret, clicks, Delete and password dots go by whole characters (grapheme clusters); Backspace takes an emoji whole
  and a letter's accents one by one, as Chrome does.
- C has all of it: `ruin_document_find_text`, `_highlight`, `_mark_text`, `_follow_fragment` and
  `_scroll_text_into_view` (`ruin-capi` `marks.rs`), with the C# and Lua bindings made of the header.
- `font-variant-caps` makes small capitals of a font's capitals when it has none (`ruin-layout` `text/small_caps.rs`).
  The text itself stays as written, for selection, find and copying.
- `@counter-style` takes `pad`, counted in whole characters; `decimal-leading-zero` is now defined with it.
- `text-indent` applies to a first line that starts with a floated or absolute box.
- A fix found on the way: an inline element's background shows over that of the inline element it's in.

## Choices to look at

- `unicode-segmentation` is a new direct dependency of `ruin-css` (Nick approved it; it was in the tree through winit).
- When nested blocks both have a `::first-letter` or `::first-line` rule, the innermost applies alone. CSS nests them.
- In a first line or letter, a value an element sets to exactly its block's counts as inherited.
- Dutch `IJ` is two letters in a `::first-letter`, as in Chrome.
- Made small capitals are 0.7 of the font's size, as in Chrome. A letter whose capital takes a different number of bytes
  (`ß`) stays small, so that places in the text stay the same.
- A `pad` that would make a number longer than 256 code points gives the fallback's number instead.
- `::target-text` is a lilac mark by default. The selection keeps each user's color until the page styles it.

## Checked

Unit tests of `ruin`, `ruin-css`, `ruin-layout`, `ruin-paint` and `ruin-capi`, doc tests, layout against Chrome's
measurements, clippy with all features, and the smoke test, which has a new tile (`#parts`) drawn on the CPU and on a
software GPU. Pages of drop caps and first lines were looked at beside Chromium's. Each of
`ruin`'s features builds alone. On the software GPU every example matches the CPU's drawing but `examples/blend.html`, which
differs by as much on main too.

## Not checked

- A real GPU, Windows, macOS, phones, 32-bit ARM and the web build (clippy checks its Rust, nothing ran in a browser).
- Speed. A block with a `::first-line` shapes its text about twice each time it's laid out at a new width, and skips the
  engine's paragraph cache. Pages without one only pay for a lookup per inline element while a tree is built.
- Another branch changes how floats sit beside text. `first_line.rs` calls `layout_around` with the bands beside the
  text, moved up by the first line's height: check that the two still agree when they meet.

## Next

- Compare a real GPU's drawing, and run the Nightly for Windows, macOS and 32-bit ARM, before landing.
- Measure `::first-line` on long paragraphs that change width, on a CI runner.
- `ß` and the few letters like it in made small capitals.
- `@counter-style`'s `speak-as`, once there's something that reads it.
