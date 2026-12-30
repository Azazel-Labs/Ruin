**Grids, flex boxes and columns draw lines in their gaps.** `column-rule` and `row-rule` (or `rule` for both) put a divider
between items with no elements or borders of its own, and it moves as the gaps do:
`.inventory { display: grid; gap: 12px; rule: 1px solid #ffffff30 }`. A list gives each gap its own line, `repeat()` fills
one in, `rule-inset` stops lines short of the edges or joins them where they meet, and `rule-break` and
`rule-visibility-items` say where they leave off around items that span and cells that are empty.
- A page's lines go between up to 262,144 cells, empty ones too. A box past that has none, and `ruin check` says so
  (`too-many-lines`).
- `grid-gap`, `grid-row-gap` and `grid-column-gap`, the old names of `gap` and its longhands, are read too.
