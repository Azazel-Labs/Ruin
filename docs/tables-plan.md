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
standard's own tests, `css/css-tables` went from 46 to 117 passing of 146, and `css/CSS2/tables` from 64 to 163 of 250.
Of all 21,317 CSS tests, 11,254 pass, up from main's 10,478: 807 more, and 31 that passed before and don't now. The
pages Chrome measured pass as they did. (Main was last merged on December 25, at cddb57b. An earlier merge made the
stand-in for `monospace` wider, so `table-anonymous-objects-081` to `084`, which don't wrap, no longer match their
reference, which does.)

Tables in vertical writing modes share borders and color rows like others, and rows, columns and groups of them leave
out what doesn't apply to them (`overflow`, `writing-mode`, most of `contain`). On the way, `writing-mode`,
`text-orientation` and `text-combine-upright` began to take effect when they change on an open page: nothing had noted
that they change the layout, tables or not.

Screen readers get each cell's row and column (`document/access/table.rs`), from HTML's tables and from ARIA's grids.
AccessKit's own adapters for Windows, macOS and Linux don't pass a table's rows and columns on to the screen reader yet.

`document::tests::tables` makes random changes to six pages and compares them with fresh ones: `RUIN_TABLES=80 cargo
test -p ruin --lib document::tests::tables` tries 80 seeds a page (a minute), and says the fewest changes that fail.
`layout::tests::tables` has sizes worked out by hand, and the smoke test has two tiles.

## What fails, and why

- 52 `fixed-table-layout-003*` and 27 `table-anonymous-objects-*` tests have every box in its place, and differ
  from their references by a few pixels at the edges of letters. 17 of the tests that passed before and don't now are
  these.
- Shared borders are drawn over the cells' content (`collapsed-borders-painting-order-*`,
  `collapsed-border-paint-phase-001`). The standard has them under it. Ruin draws a box and all it holds before the
  next, so this needs a change to `Builder` for tables alone: see Next.
- `rules` and `frame` (`rules-groups`), a caption outside its table's `overflow` (`overflow-hidden-table`), and
  `display: contents` in a table (Ruin has none).
- Seven of `css-break`'s table tests that passed and don't: a table isn't broken across columns, as its borders and its
  rows' backgrounds are drawn as one. It's moved whole, like a grid.
- `t422-rgba-values-meaning-b`, `t425-hsla-values-b` and `position-sticky-table-pixel-rounding`: columns that end between
  pixels.
- Widths that browsers round to whole pixels (`subpixel-*`, `table-cell-width-0-*`).

## Untested

- **On a GPU.** The machine this was written on has none: the smoke test ran on the CPU alone. No new kind of drawing
  command was added, so the parity test should pass, but it hasn't run.
- **Speed.** Nothing was measured. A table lays each cell out once to size its columns and once for its rows, and most
  cells need no third time. A change in one cell measures its whole table again. With no tables on a page the added
  checks are an empty map's, but the benches should say so.
- Windows and macOS: CI only compiles for them. The whole suite there is the Nightly's.

## Next

1. Run the GPU parity test and the speed checks. CI itself has run on this branch.
2. Draw shared borders under content. A way that fits how Ruin draws:
   - Each cell draws, after its background and before its content, the lines beside it that no later cell also touches,
     so no later cell's background covers half a line. `lines()` in `collapse.rs` ends its runs at the corners of cells
     and names the cell that draws each; `TableMark::Cell` carries them.
   - The table still draws, last, the lines no cell can: beside empty slots and collapsed cells, and those whose cell, row
     or group has an opacity, a transform, a filter or a position of its own.
   - A hidden cell draws its lines too, so they can't go through `box_decor`, and `bordered_tables` has to redraw the cell
     that draws a line when the color of the one that owns it changes.
   - Lines that meet at a fraction of a pixel would show a seam, which is why the table merges them now. `Cmd::Fill`'s
     `joins` keeps solid ones from it.

   It would also redraw less when one cell of a large table changes.
3. `rules` and `frame`, then captions outside `overflow`.
4. Break a table between its rows across columns: `TableMark`'s lines and cells would be cut at each column's end.
5. `examples/tables.html` in the playground.

## Choices made on the way, all easy to change

- `<table>` gets no `<tbody>` its author didn't write, so selectors match what's in the file.
- An anonymous table (cells straight in a block) never shares borders, as it has no box to draw them.
- HTML's attributes that style (`border`, `cellpadding`, `bgcolor` and the rest) are taken rather than reported, as much
  HTML with tables in it has them.
- A transition of a shared border's color jumps to its end.
- `calc()` that mixes a percentage and a length counts as `auto` for a cell's or a column's size, as browsers have it.
