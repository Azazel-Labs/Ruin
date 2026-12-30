Blocks that overlap are drawn in CSS's order: where a negative margin pulls one over another, all their backgrounds are drawn
first, then floats, then text and what's in its lines, then what's positioned. A block pulled up over the last line of the one
before it doesn't cover the text any more. A float is drawn over the background of a block after the one it's in.
