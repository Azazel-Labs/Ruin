**More of what everyday style sheets have.**
- `field-sizing: content` makes a text field or a `<textarea>` as big as its text, growing as someone types, between its
  `min-*` and `max-*` sizes.
- `scrollbar-gutter: stable` keeps room for a classic scrollbar (`Document::set_scrollbar_width`) before there is one, so
  nothing moves when it comes, and `stable both-edges` keeps the same on the other side.
- `will-change` makes the stacking context and the containing block that the properties it names would. Ruin needs no
  hint to draw them quickly.
- The `grid` shorthand, as in `grid: auto-flow / 1fr 2fr`, and `overflow-inline` and `overflow-block`.
