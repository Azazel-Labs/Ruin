# Feature test font

`Features.ttf` is an original, synthetic font under the repository's MIT license.
Its rectangular glyphs have known GSUB substitutions and one GPOS kerning pair.
Each substitution's output also has a private-use character, starting at U+E000
in `build.py`'s table order. Tests render those characters without feature settings
as independent pixel and glyph oracles. Substitutions keep the same advance, so
tests catch visible errors that a layout comparison cannot detect.

The font covers caps, position, numeric, East Asian and historical variants,
the four ligature/contextual controls, explicit stylistic sets, and a two-choice
`cv01` alternate. The `AV` pair kerns by -200 units at 1000 units per em.
It is a plumbing fixture, not a model of real typographic design or browser
small-cap synthesis. Tests using Inter also cover behavior with absent features.

Run `python crates/sprig-text/fonts/features/build.py` with fontTools installed to
regenerate it. FontTools is only a regeneration tool; Cargo and CI tests read the
checked-in font and do not require Python or any additional dependency.
