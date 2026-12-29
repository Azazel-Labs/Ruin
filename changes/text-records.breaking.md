Breaking: `RunStyle` keeps only `synthetic_italic`. Its `node` is `TextLayout::node_of(style)` now, or `TextLayout::nodes()`
for all of a text's, as texts that differ only in whose they are share one record. What else it had, a run's `font`,
`letter_spacing`, `line_height`, `align`, `spaces`, `features`, `language` and `spacing`, is in the `TextRun` beside it, but
for `align`, which is gone: `TextRun::vertical_align` says where the run sits. `TextLayout::upright` is an `Uprights`, which
reads as a slice and is made from a `Vec` with `into()`.

<!-- upgrade: none, a compiler finds it -->
