Breaking: `BlendMode` gains `PlusLighter`, `Decl` gains `ViewTransitionName` and `ViewTransitionClass`, and `Fallback` gains `ViewTransition`: code that matches on
every one needs an arm for it. A renderer's `PlusLighter` is the sum of what's drawn and what's under it, clamped.
`ComputedStyle` and `Media` gain `view_transition`, `Media` gains `leaving`, and `Rule` gains
`moment`, which is `Moment::Starting` in `@starting-style`. `Position` gains
`Held`, for boxes of Ruin's own that are out of the flow: lay it out as `Absolute`, always in its parent.

<!-- upgrade: none, a compiler finds it -->
