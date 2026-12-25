# Variable test font

`Axes.ttf` is an original, synthetic variable font under the repository's MIT
license. Every letter is a rectangle whose edges and advance say where on its axes
(`wght`, `wdth`, `opsz`, `slnt` and `TALL`, one of its own) it's drawn; `build.py`
says which edge is which. Its `a` has other forms for the features that
`font-variant-alternates` names.

`cases.txt` and `alternates.txt` list text with an `@font-face` rule's descriptors
or a page's rules and a style, and what Chrome draws of each: its box, where its ink
is and how much. Ruin's tests (`crates/ruin/src/document/tests/font_controls.rs`)
draw every line and compare. After adding one, run
`node scripts/measure-fonts.mjs`, which has Chrome measure them all.

Run `python crates/ruin/fonts/axes/build.py` with fontTools installed to
regenerate the font. Cargo and CI tests read the checked-in font.
