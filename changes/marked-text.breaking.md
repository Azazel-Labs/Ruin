- Breaking: `PseudoElement` gains `Highlight`, `TargetText`, `SpellingError` and `GrammarError`. A `match` on it needs an
  arm for each; none of them is ever a box.
- Breaking: `paint::Highlight` has a `style`, a `HighlightStyle`, in place of `color`: its
  `background`, `ink`, `lines` and `shadow` are what's drawn. List only the text that shows it, as the painter no longer
  looks at `user-select`.

<!-- upgrade: none, a compiler finds it -->
