Breaking: `RunStyle` keeps only `node` and `synthetic_italic`. What it also had, a run's `font`, `letter_spacing`,
`line_height`, `align`, `spaces`, `features`, `language` and `spacing`, is in the `TextRun` beside it, but for `align`, which
is gone: `TextRun::vertical_align` says where the run sits. `TextLayout::upright` is an `Uprights`, which reads as a slice
and is made from a `Vec` with `into()`.
