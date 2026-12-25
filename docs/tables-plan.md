# Tables: where the work stands

A note for whoever picks this branch up. [tables.md](tables.md) is for those who use tables; this goes when the branch
lands.

## The plan

Tables as CSS Tables 3 and CSS 2.2 chapter 17 have them, checked with the web-platform-tests in `css/css-tables` and
`css/CSS2/tables`, not by copying Chrome alone: the properties, then the layout under them, then borders and backgrounds,
then HTML's attributes.

## How it's built

- **Style:** `ruin-css`'s `style/computed/table.rs` holds the properties in one group that only a style that sets one
  has. `style/table_hints.rs` turns HTML's attributes into declarations.
- **Boxes:** `ruin-layout`'s `layout/table.rs` finds which boxes are parts of a table, and makes the anonymous cells, rows
  and tables CSS asks for. An anonymous row isn't a box: its cells are put in the table's grid as if it were there.
- **Layout:** `layout/boxes/table.rs` and `table/`: `grid` (which cell is where), `columns` (widths), `rows` (heights),
  `collapse` (which border wins) and `place`.
- **Paint:** `ruin-paint`'s `paint/tables.rs`. A table's part has a `TableMark` that says where its background goes, and a
  table whose borders collapse has the lines to draw. They're drawn with commands there were, so the CPU and the GPU
  draw them alike.
