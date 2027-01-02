- Breaking: in Rust, `ruin::style::computed::Display` has new variants, `GridLanes` and `InlineGridLanes`, and `ruin::flow::Display` has
  `GridLanes`. A `match` on every one of them needs an arm for those: treat them as `Grid` and `InlineGrid` where you don't care which.
- Breaking: `ruin::flow::Style` has new fields, `fit_tolerance` and `lanes_direction`. Code that names every field needs them:
  `LengthPercentage::length(0.0)` and `LanesDirection::DEFAULT`, or end with `..Default::default()`. It no longer has `item_stretches_auto_width`: set
  `Contain::STRETCHES_WIDTH` in `contain` instead.
<!-- upgrade: none, a compiler finds it -->
