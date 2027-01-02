**Masonry layout.** `display: grid-lanes` stacks cards of any height in columns, each in the column with the most room:
`display: grid-lanes; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 12px`.
- With `grid-template-rows` alone they're stacked in rows, from the side the text starts on.
- A card can span columns or ask for one (`grid-column: span 2`), `grid-auto-flow: dense` fills the holes above wide ones, and
  `auto-fill` and `auto-fit` count columns that are as wide as their content too.
- `fit-tolerance` says how much longer than the shortest a column may be and still take the next card in turn: `normal` (`1em`),
  a length, a percentage, or `infinite` for cards that go strictly from side to side.
- `grid-lanes-direction` picks `row` or `column` itself, stacks from the far end with `fill-reverse` and starts with the last column
  with `track-reverse`. `grid-lanes-pack: dense` is a second way to have holes filled. Both are a proposal that may still change.
- `column-rule` and `row-rule` draw lines between the columns, and between the cards of each.
- `flow-start` and `flow-end` are read wherever things are aligned.
