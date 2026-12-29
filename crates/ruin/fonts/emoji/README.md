# Emoji test font

`Emoji.ttf` is an original, synthetic color font (`COLR` and `CPAL`) under the
repository's MIT-0 license. Each glyph is a square 0.8 em on a side standing on the
baseline. An emoji drawn right is green, or blue for the heart; its parts are red
on their own, so a sequence that isn't joined (a flag, a keycap, a skin tone, a
family) shows red, and so does any of them drawn as plain text in a page whose
text is red. The black circle draws in the text's own color.

`Plain.ttf` has the same squares without color, for characters that are said to be
text. `cases.txt` lists what Chrome draws of `Emoji.ttf` by `font-variant-emoji`; add
a line and run `node scripts/measure-fonts.mjs` to have it measured.

Run `python crates/ruin/fonts/emoji/build.py` with fontTools installed to
regenerate them. Cargo and CI tests read the checked-in fonts.
