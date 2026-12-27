**Grids, flex boxes and columns draw lines in their gaps.** `column-rule` and `row-rule` (or `rule` for both) put a divider
between items with no elements or borders of its own, and it moves as the gaps do:
`.inventory { display: grid; gap: 12px; rule: 1px solid #ffffff30 }`. A list gives each gap its own line, `repeat()` fills
one in, `rule-inset` stops lines short of the edges or joins them where they meet, and `rule-break` and
`rule-visibility-items` say where they leave off around items that span and cells that are empty.
- `grid-gap`, `grid-row-gap` and `grid-column-gap`, the old names of `gap` and its longhands, are read too.
