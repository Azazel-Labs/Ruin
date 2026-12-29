- Breaking: `PseudoElement`, `Pseudo`, `Decl`, `ContentPart` and `Overflow` gain the variants that scroll buttons, markers and
  animation triggers need. A `match` on one needs an arm for them, or `_`. The parts of a `content` after
  `ContentPart::Alt` are its alternative text, not shown,
  and `Overflow::Held` is a `hidden` that its style scrolls, which clips as `Hidden` does.
- Breaking: `Generated`, `ScrollSnap`, `Animations`, `Timing`, `Timelines` and `Selector` gain fields. Where you write one
  out, add them: empty lists, `None`, or the type's `Default` leave everything as it was.

<!-- upgrade: none, a compiler finds it -->
