**Wrappers with no box.** `display: contents` takes an element's own box away and leaves what's in it to the grid, flex row, table or
text around it, so a component or a list can hold several cells of one grid: `.row { display: contents }`.
- What's in it still inherits from it, and its text is clicked and read as its own.
- It works around the shapes in an svg, on `::before` and `::after`, and in live changes.
- `ruin check` says when the rule that takes a box away also gives it a padding, a background or a place in a grid.
