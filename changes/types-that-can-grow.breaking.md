Breaking: in Rust, the types that grow with CSS and with what a screen reader is told can gain parts without breaking
your code again. A `match` on a `Decl`, `Pseudo`, `PseudoElement`, `CssWide`, `TransitionProperty`, `Live` or
`AccessAction` needs a `_` arm now; `Live::ALL` and `PseudoElement::ALL` list them all, for a test that you handle each.
`ComputedStyle`, `TextDecor`, `Timelines`, `Generated`, `ScrollSnap`, `TextSpacing`, `Columns`, `Media`, `Frame3d`,
`StyleSheet`, `Rule`, `FontFaceRule`, `FontDetails`, `AnimatedValues`, `Own`, `InlineText` and `AccessNode` can't be
built with a literal outside Ruin, and a pattern that takes one apart ends in `..`. Where you built a style, start from
`ComputedStyle::initial()` and set the fields you want. `Own` is no longer `Copy`: clone it.

<!-- upgrade: none, a compiler finds it -->
