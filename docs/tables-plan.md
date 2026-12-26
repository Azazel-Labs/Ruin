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

## How fast it is

Measured on GitHub's Linux runners on December 25, 2026, the branch against the commit of main it had (cddb57b), by turns
on one machine, in microseconds a frame. The runs: [every
scene](https://github.com/Azazel-Labs/Ruin/actions/runs/51881886499), [page starts and
lists](https://github.com/Azazel-Labs/Ruin/actions/runs/51885726194), [tables
alone](https://github.com/Azazel-Labs/Ruin/actions/runs/51878644923), and [Linux and Windows, in its
summary](https://github.com/Azazel-Labs/Ruin/actions/runs/51878642792), which these numbers don't include.

Pages without tables, the medians of seven rounds each, and of twenty for the last three:

| Scene | Main | Branch |
|---|--:|--:|
| Hover | 34.2 | 34.9 |
| Live numbers | 424.3 | 426.9 |
| Restyle | 1,664.5 | 1,669.9 |
| Resize | 3,429.1 | 3,442.7 |
| Spinners | 54.5 | 53.9 |
| Scrolling | 24.6 | 24.3 |
| Startup | 27,153.4 | 27,295.9 |
| Long list | 30.2 | 30.4 |
| Feed | 29.9 | 30.4 |

The bytes sent to the GPU are the same in each, and so are the allocations but for a start's, 23,850 against 23,784. A
start also runs 1.3% more instructions, counted with callgrind.

A table of 200 rows of 8 numbers that share their lines, against the same cells in a grid with automatic columns, the
medians of three rounds:

| | Table | Grid |
|---|--:|--:|
| Opening the page | 8,852 | 9,744 |
| Changing one cell | 1,148 | 2,841 |

Changing a cell measures its whole table again: about a third of that time asks each cell for its least and most width,
and about a fifth works out the shared lines. Keeping both for the cells that didn't change would be the next thing to
make faster.

## Untested

- **Tables' own frames on a graphics card.** The bench's completed frames have no table in them. See below for what was
  checked on one.
- Windows and macOS: CI only compiles for them. The whole suite there is the Nightly's.

## On a graphics card

Checked on December 26, 2026 on Windows with an Intel Arc integrated GPU (Vulkan), the branch at 03e8449 against main at
cddb57b. On a software Vulkan driver (lavapipe) every GPU test passes too, and 1,088 table pages of web-platform-tests come
out as the CPU draws them.

- **Drawing:** `examples/tables.html` is what the CPU draws, at 1x and 2x. Of six runs of the GPU tests, five passed all
  178. One failed `kept_examples_match_fresh_frames` by one pixel of `blend`, which has no table: [1, 60, 95] against [1,
  58, 98] at (204, 336). It passed whenever it ran again, and main's six runs never failed it, so whose it is isn't known.
  Main failed `timed_frames_draw_the_same_and_say_what_they_took` in two of its six, which reads the card's clock.
- **Whole frames:** each scene's GPU time is within 1% of main's. Their medians are from 8.8% quicker to 1.6% slower, and
  as much as that between rounds of the same build: nothing is slower by more than noise.

## What to run on a PC with a graphics card

On a quiet machine: nothing else building, testing or drawing. In PowerShell, from a clone of Ruin (about half an hour,
most of it building):

```powershell
git fetch origin
git worktree add ..\ruin-tables origin/claude/project-thread-jvohej
git worktree add ..\ruin-main (git merge-base origin/main origin/claude/project-thread-jvohej)   # so only tables differ

# 1. The card draws what the CPU draws: each line says "ok", and none says it was skipped for want of a GPU.
cd ..\ruin-tables
cargo test --release -p ruin --features wgpu,im,bind --test gpu --test gpu_smoke -- --nocapture

# 2. Whole frames on the card, the branch and main by turns.
cd bench; cargo build --release; cd ..\..\ruin-main\bench; cargo build --release; cd ..\..
foreach ($round in 1..3) {
  foreach ($side in "ruin-main", "ruin-tables") {
    Push-Location "$side\bench"
    .\target\release\ruin-bench.exe --rendered --local --library ruin-gpu --frames 600 --out "..\..\gpu\$side-$round"
    .\target\release\ruin-bench.exe --rendered --local --library ruin-gpu --stages --out "..\..\gpu\$side-$round-stages"
    Pop-Location
  }
}
Get-Content gpu\*\environment.txt | Select-String "^adapter" | Select-Object -Unique   # the card, not "Basic Render Driver"
Get-Content gpu\*\results.md
```

A failing test in step 1 names the folder its two drawings are in. In step 2, tables are
fine when each scene's "Complete median us" on the branch is within main's own spread over its three rounds. The scenes
have no tables in them: a table adds no drawing command, so what can cost a card more is only what it does to every
page. Afterwards: `git worktree remove ..\ruin-main` and `..\ruin-tables`.

## Next

1. Nick has said that tables can land once 0.219.0 is out, and the checks on a graphics card have run. They
   break the Rust API (`changes/tables.breaking.md`, `changes/table-access.breaking.md`), not the C API.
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
