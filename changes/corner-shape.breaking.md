- Breaking: `Animatable` gains `CornerTopLeftShape` and the other three corners', `AnimatedValue` gains `CornerShape`, and `AnimatedValues` gains `corner_shape`. A `match` on every one needs an arm for them: a renderer that reads tracks can ignore them, as the display list already has their values.
- Breaking: in ruin-css, `ComputedStyle` gains `corner_shape` and `Decl` gains `CornerShape`. Code that builds a `ComputedStyle` field by field names it too (`None`), and a `match` on every `Decl` needs another arm.

<!-- upgrade: none, a compiler finds it -->
