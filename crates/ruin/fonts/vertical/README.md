# Vertical text test font

`Vertical.ttf` is an original, synthetic font under the repository's MIT license, for tests of `writing-mode`. Its
glyphs are rectangles. It has vertical metrics (`vhea`, `vmtx`), forms for vertical lines (`vert`) of a small kana, a
full stop, a corner bracket half as tall as the rest and a long vowel mark, none for a parenthesis, digits two to a cell
(`hwid`), and a kerning pair, `AV`, that text standing upright has to leave alone.

Run `python crates/ruin/fonts/vertical/build.py` with fontTools installed to regenerate it. Cargo and CI read the
checked-in font and need neither.
