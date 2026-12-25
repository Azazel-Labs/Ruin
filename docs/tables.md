# Tables

`<table>` lays rows of cells out in columns, each as wide as what's in it needs, as
[CSS Tables 3](https://drafts.csswg.org/css-tables/) says and browsers do. Use one for data. For a layout, use
`display: grid`: it's quicker, and sizes its columns by what you say rather than by what's in every cell.

[`tables.html`](../examples/tables.html) has two: a season's results and a week's plan.

```html
<table>
  <caption>Runs today</caption>
  <colgroup><col><col class="time"></colgroup>
  <thead><tr><th>Map</th><th>Time</th></tr></thead>
  <tbody>
    <tr><td>Harbor</td><td>1:02</td></tr>
    <tr><td colspan="2">No others</td></tr>
  </tbody>
</table>
```

```css
table { border-collapse: collapse }
td, th { border: 1px solid #444; padding: 4px 8px }
.time { width: 5em }
tbody tr:nth-child(even) { background: #0002 }
```

- **Any element can be one:** `display: table`, `inline-table`, `table-row`, `table-cell`, `table-caption` and the rest.
  A cell with no row around it, or a row with no table, gets the one it needs, as in browsers.
- **Columns** take the width of their widest cell, or the `width` of a cell or a `col`: a length is a least width, and a
  percentage is of the table. A table with a width shares what's left among its columns. With `table-layout: fixed` and a
  width, the first row and the `col`s say it all, and no other cell is measured: the quickest for long tables.
- **Rows** are as tall as their tallest cell. `vertical-align` puts a cell's content at the `top`, `middle` (what a `td`
  has unless you say otherwise), `bottom` or on the row's `baseline`. A table's `height` is shared among its rows.
- **Borders** are each cell's own, `border-spacing` apart (2 pixels, or none, one or two lengths), or shared:
  `border-collapse: collapse` draws one line between two cells, the widest of those that meet there (then by style, then
  the cell's over its row's, row group's, column's and table's). `border-style: hidden` on any of them draws none.
- **Backgrounds** of rows, columns and groups of them are drawn behind their cells, and not in the gaps between.
- **`caption-side: bottom`** puts the caption under the table, **`empty-cells: hide`** leaves out the border and
  background of a cell with nothing in it, and **`visibility: collapse`** takes a row or a column away without measuring
  the other columns again.
- **HTML's own attributes** (`colspan`, `rowspan`, `span`, `border`, `cellpadding`, `cellspacing`, `width`, `height`,
  `align`, `valign`, `bgcolor`, `nowrap`) work, and any rule in a stylesheet overrides those that style.
- **Screen readers** get each cell's row and column and how many it covers (`AccessNode::table`). A `th` beside data names
  its row, and any other its column, unless its `scope` says. A table with `role="none"` is there for its layout alone.

Ruin adds no `<tbody>` around rows put straight in a `<table>`, as an HTML parser does: write `table tr`, not
`table > tbody > tr`, or write the `<tbody>`. The other differences from browsers are under Status in
[design.md](design.md#status).
