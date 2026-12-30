# Emoji test font

`Emoji.ttf` is an original, synthetic color font (`COLR` and `CPAL`) under the
repository's MIT-0 license. Each glyph is a square 0.8 em on a side standing on the
baseline. An emoji drawn right is green, or blue for the heart; its parts are red
on their own, so a sequence that isn't joined (a flag, a keycap, a skin tone, a
family) shows red, and so does any of them drawn as plain text in a page whose
text is red. The black circle draws in the text's own color.

Run `python crates/ruin/fonts/emoji/build.py` with fontTools installed to
regenerate it. Cargo and CI tests read the checked-in font.
