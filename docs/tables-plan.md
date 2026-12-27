# Tables: how they're built, and what's left

A note for whoever works on tables next. [tables.md](tables.md) is for those who use them.

Tables follow CSS Tables 3 and CSS 2.2 chapter 17, checked with the web-platform-tests in `css/css-tables` and
`css/CSS2/tables`, not by copying one browser.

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
standard's own tests, 117 of the 146 in `css/css-tables` pass, and 163 of the 250 in `css/CSS2/tables`
(`conform/wpt/passing.txt` lists them).

Tables in vertical writing modes share borders and color rows like others, and rows, columns and groups of them leave
out what doesn't apply to them (`overflow`, `writing-mode`, most of `contain`).

Screen readers get each cell's row and column (`document/access/table.rs`), from HTML's tables and from ARIA's grids.
AccessKit's own adapters for Windows, macOS and Linux don't pass a table's rows and columns on to the screen reader yet.

`document::tests::tables` makes random changes to six pages and compares them with fresh ones: `RUIN_TABLES=80 cargo
test -p ruin --lib document::tests::tables` tries 80 seeds a page (a minute), and says the fewest changes that fail.
`layout::tests::tables` has sizes worked out by hand, and the smoke test has two tiles.

## What fails, and why

- 52 `fixed-table-layout-003*` and 27 `table-anonymous-objects-*` tests have every box in its place, and differ
  from their references by a few pixels at the edges of letters.
- Shared borders are drawn over the cells' content (`collapsed-borders-painting-order-*`,
  `collapsed-border-paint-phase-001`). The standard has them under it. Ruin draws a box and all it holds before the
  next, so this needs a change to `Builder` for tables alone: see Next.
- `rules` and `frame` (`rules-groups`), a caption outside its table's `overflow` (`overflow-hidden-table`), and
  `display: contents` in a table (Ruin has none).
- Table tests in `css-break`: a table isn't broken across columns, as its borders and its rows' backgrounds are drawn as
  one. It's moved whole, like a grid.
- `t422-rgba-values-meaning-b`, `t425-hsla-values-b` and `position-sticky-table-pixel-rounding`: columns that end between
  pixels.
- Widths that browsers round to whole pixels (`subpixel-*`, `table-cell-width-0-*`).

## How fast it is

A page without tables pays next to nothing for them. A table of 200 rows of 8 numbers that share their lines, against the same
cells in a grid with automatic columns, in microseconds, the medians of three rounds on [GitHub's Linux
runners](https://github.com/Azazel-Labs/Ruin/actions/runs/51878644923) in December 2026:

| | Table | Grid |
|---|--:|--:|
| Opening the page | 8,852 | 9,744 |
| Changing one cell | 1,148 | 2,841 |

Changing a cell measures its whole table again: about a third of that time asks each cell for its least and most width,
and about a fifth works out the shared lines. Keeping both for the cells that didn't change would be the next thing to
make faster.

The bench's completed frames have no table in them, so a table's own time on a graphics card isn't measured.

## Next

1. Draw shared borders under content. A way that fits how Ruin draws:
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
2. `rules` and `frame`, then captions outside `overflow`.
3. Break a table between its rows across columns: `TableMark`'s lines and cells would be cut at each column's end.
4. `examples/tables.html` in the playground.

## Choices made, all easy to change

- `<table>` gets no `<tbody>` its author didn't write, so selectors match what's in the file.
- An anonymous table (cells straight in a block) never shares borders, as it has no box to draw them.
- HTML's attributes that style (`border`, `cellpadding`, `bgcolor` and the rest) are taken rather than reported, as much
  HTML with tables in it has them.
- A transition of a shared border's color jumps to its end.
- `calc()` that mixes a percentage and a length counts as `auto` for a cell's or a column's size, as browsers have it.
