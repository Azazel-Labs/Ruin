Breaking: in Rust, `ItemAlign` and `ruin::flow::AlignItemsKeyword` have a new variant, `LastBaseline`, and `ruin::flow::LineBaseline` has
`First` and `Last`. A `match` on every one of them needs an arm for those: treat `LastBaseline` as `End` where you don't line boxes up by
their text. `Decl` gains `BaselineSource`, and `ComputedStyle` the field `baseline_source`.
<!-- upgrade: none, a compiler finds it -->
