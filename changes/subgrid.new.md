**Subgrid.** A grid in a grid can share its rows or columns, so that the parts of cards side by side line up however long
each one's text is: `display: grid; grid-row: span 3; grid-template-rows: subgrid`.
- It works for rows, columns or both, in subgrids of subgrids, in masonry (`display: grid-lanes`), and where the text runs the other way.
- A subgrid can have a `gap`, padding and borders of its own, and place its items by the outer grid's line names or its own
  (`subgrid [start] [middle] [end]`).
- `column-rule` and `row-rule` draw lines in its gaps.
