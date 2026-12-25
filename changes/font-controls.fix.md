- A family's nearest face is chosen by CSS's rule, by width, then style, then weight: `font-weight: 600` takes the 900 of a
  family of 500 and 900, and 300 its 100 before its 400.
- An `@font-face` rule that says no `font-weight` for a variable font draws every weight its axis has, not 400 alone.
- A character that U+FE0E says is text is drawn in a plain font, not as an emoji font's picture.
- An installed font drawn for its size (with an `opsz` axis, as Apple's are) is drawn for the size of the text, not for 17
  pixels always.
