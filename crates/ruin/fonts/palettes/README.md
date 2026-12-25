# Palette test font

`Palettes.ttf` is an original, synthetic color font (`COLR` and `CPAL`) under the
repository's MIT license. Every letter is a square whose left half is painted in
its palette's first color and whose right half in the second, and `build.py` lists
its four palettes: a plain one, one for dark backgrounds, one for light and one for
both.

`cases.txt` lists pages' rules and `font-palette` values with the colors Chrome
paints for each, which Ruin's tests compare with. After adding one, run
`node scripts/measure-fonts.mjs`.

Run `python crates/ruin/fonts/palettes/build.py` with fontTools installed to
regenerate the font. Cargo and CI tests read the checked-in font.
