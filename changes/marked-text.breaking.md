- Breaking: `PseudoElement` gains `Highlight`, `TargetText`, `SpellingError` and `GrammarError`. A `match` on it needs an
  arm for each; none of them is ever a box.
- Breaking: `paint::Highlight` has a `style`, a `HighlightStyle`, in place of `color`, `ink` and `field`: its
  `background`, `ink`, `lines` and `shadow` are what's drawn. List only the text that shows it, as the painter no longer
  looks at `user-select`.
- Breaking: `SelectionColors` is now `HighlightStyle`, and `selection_colors` is `highlight_styles`, which takes which
  kind of highlight is asked for with each element.

<!-- upgrade: none, a compiler finds it -->
