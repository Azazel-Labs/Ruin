Breaking: two things in 3D views look different. The outline of text (`Draw3d::text` with a stroke) is behind its letters, as a
map's labels have it, so it no longer eats into them. It reaches as far out as it did; write `.no_fill()` before the text for letters that
are lines alone. And the lines of a `Draw3d::grid` aren't seen through what stands on it. Write `.hidden(0.3)` on the grid for how it was, or
`ruin_view3d_hidden_lines(doc, RUIN_HIDDEN_LINES)` before it in C.

<!-- upgrade: none, only its author knows which look was meant -->
