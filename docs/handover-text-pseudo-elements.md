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
- A fix found on the way: an inline element's background shows over that of the inline element it's in.

## Choices to look at

- `unicode-segmentation` is a new direct dependency of `ruin-css` (Nick approved it; it was in the tree through winit).
- When nested blocks both have a `::first-letter` or `::first-line` rule, the innermost applies alone. CSS nests them.
- In a first line or letter, a value an element sets to exactly its block's counts as inherited.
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

- The C API for `highlight`, `mark_text` and `follow_fragment` (and the bindings made from it).
- Small caps made from capitals when a font has none, which first lines often ask for.
- `text-indent` isn't applied to a text that starts with a floated box. That was so before this branch.
- `counter-style`'s `pad` can now count characters (`ruin_css::grapheme`).
- `:first-letter` in Dutch (`IJ`), and nested first lines and letters.
