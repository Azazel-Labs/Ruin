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

## What works

Everything in [tables.md](tables.md), and a page changed while it's open lays out and draws as a fresh one does. Of the
standard's own tests, `css/css-tables` went from 46 to 115 passing of 146, and `css/CSS2/tables` from 64 to 167 of 250.
In all, 613 more pass and 23 fewer. The pages Chrome measured pass as they did.

`document::tests::tables` makes random changes to five pages and compares them with fresh ones: `RUIN_TABLES=80 cargo
test -p ruin --lib document::tests::tables` tries 80 seeds a page (a minute), and says the fewest changes that fail.
`layout::tests::tables` has sizes worked out by hand, and the smoke test has two tiles.

## What fails, and why

- About 57 `fixed-table-layout-003*` and 25 `table-anonymous-objects-*` tests have every box in its place, and differ
  from their references by a few pixels at the edges of letters. 13 of the 23 tests that passed before and don't now are
  these.
- Shared borders are drawn over the cells' content (`collapsed-borders-painting-order-*`,
  `collapsed-border-paint-phase-001`). The standard has them under it. Ruin draws a box and all it holds before the
  next, so this needs the cells' backgrounds drawn before any of their content: a change to `Builder` for tables alone.
- `rules` and `frame` (`rules-groups`), a caption outside its table's `overflow` (`overflow-hidden-table`), and
  `display: contents` in a table (Ruin has none).
- Shared borders and column backgrounds in vertical writing modes (`collapsed-border-overflow-005`, `col-paint-vrl-rtl`).
- Widths that browsers round to whole pixels (`subpixel-*`, `table-cell-width-0-*`).

## Untested

- **On a GPU.** The machine this was written on has none: the smoke test ran on the CPU alone. No new kind of drawing
  command was added, so the parity test should pass, but it hasn't run.
- **Speed.** Nothing was measured. A table lays each cell out once to size its columns and once for its rows, and most
  cells need no third time. A change in one cell measures its whole table again. With no tables on a page the added
  checks are an empty map's, but the benches should say so.
- Windows, macOS, and the C API's own tests. `cargo semver-checks` for the breaking note (`changes/tables.breaking.md`).
- Tables inside multi-column boxes, and broken across columns.

## Next

1. Run CI on this branch, with the GPU parity test and the speed checks.
2. Draw shared borders under content.
3. `rules` and `frame`, then captions outside `overflow`.
4. An example page with a table, and one in the playground.

## Choices made on the way, all easy to change

- `<table>` gets no `<tbody>` its author didn't write, so selectors match what's in the file.
- An anonymous table (cells straight in a block) never shares borders, as it has no box to draw them.
- HTML's attributes that style (`border`, `cellpadding`, `bgcolor` and the rest) are taken rather than reported, as much
  HTML with tables in it has them.
- A transition of a shared border's color jumps to its end.
- `calc()` that mixes a percentage and a length counts as `auto` for a cell's or a column's size, as browsers have it.
