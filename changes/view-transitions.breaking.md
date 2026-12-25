Breaking: `BlendMode` gains `PlusLighter`, `Decl` gains `ViewTransitionName` and `ViewTransitionClass`, and `Fallback` gains `ViewTransition`: code that matches on
every one needs an arm for it. A renderer's `PlusLighter` is the sum of what's drawn and what's under it, clamped.
`ComputedStyle` and `Media` gain `view_transition`, `Rule` gains `starting` and `Styles` gains `generated_from`: what builds one
by its fields gives them `None`, `false` or an empty `Vec`.
