Breaking: `ComputedStyle` gains `font_control` and loses `font_variant_alternates`, which is `font_controls().alternates` now,
a `FontAlternates` in the place of `FontVariantAlternates`. `Decl` gains `FontControl` and loses `FontVariantAlternates`,
`FontStyle` gains `Oblique`, `FontFaceRule` gains `settings`, `StyleSheet` gains `font_palettes` and `font_features`, and
`RunSpacing` gains `line_size` and `TextRun` gains `emoji` and `later`, as `FontChoice` does. `ruin::layout::font_features` takes the font and the text engine too. Add an arm or a field
for each where your code matches on or makes one.
