<!-- allow: web -->
**CSS tables.** `<table>` and `display: table` lay rows out in columns as wide as what's in them needs, with captions,
`colspan` and `rowspan`, `table-layout: fixed`, `border-collapse`, `border-spacing`, `caption-side`, `empty-cells`,
`visibility: collapse` and the rest, as CSS says: 280 of web-platform-tests' 396 for tables pass. See
[tables](https://github.com/Azazel-Labs/Ruin/blob/main/docs/tables.md).

**Tables for screen readers.** A table in `Document::access_tree` says how many rows and columns it has, and each cell
which it's in and how many it covers, from the page or from `aria-rowindex`, `aria-colindex`, `aria-rowspan`,
`aria-colspan`, `aria-rowcount` and `aria-colcount`. A `th` beside data, or with `scope="row"`, is a row's header.
