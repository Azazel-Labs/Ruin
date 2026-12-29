- Breaking: `PseudoElement` gains `Selection` and `Placeholder`. A `match` on it needs an arm for each; neither is ever a
  box of its own.
- Breaking: `paint::Highlight` gains `ink`, the color of the text it covers (`None` keeps the text's own), and `field`,
  whether it's in a text field (`false` for text on the page). Code that makes one sets both.
- Breaking: `sheet::Rule` gains `starting`, whether the rule is in `@starting-style`. Code that makes a `Rule` sets it to
  `false`.

<!-- upgrade: none, a compiler finds it -->
