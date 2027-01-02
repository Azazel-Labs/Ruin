- `align-items` and `align-self` take `last baseline`: a row's boxes line up by their last lines of text, in flex boxes, grids and
  masonry. So the price under a two-line title and the one under a title of three sit on one line. (`first baseline` is `baseline`.)
- `baseline-source` (`first` or `last`) says which of its own lines an inline block, flex box, grid or table sits on in a line of
  text. `vertical-align` takes `first` and `last` too: `vertical-align: last baseline`.
- `align-content` takes `baseline` and `last baseline`, which put what's in a box at its start and its end.
