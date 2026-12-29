Breaking: `ruin::layout::font_features` takes the text engine and the font too, as a font's `@font-face` rule has a say in
its features. `Decl::FontVariantAlternates` has the names as well, `FontFaceRule` has `features` (give it `None` where you
make one), and `StyleSheet` has `font_values`.

<!-- upgrade: none, a compiler finds it -->
