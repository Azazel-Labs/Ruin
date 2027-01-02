- Breaking: in Rust, `ruin::style::computed::Display` has new variants, `GridLanes` and `InlineGridLanes`, and `ruin::flow::Display` has
  `GridLanes`. A `match` on every one of them needs an arm for those: treat them as `Grid` and `InlineGrid` where you don't care which.
- Breaking: `ruin::flow::Style` has a new field, `fit_tolerance`. Code that names every field needs it: `LengthPercentage::length(0.0)`, or
  end with `..Default::default()`.
<!-- upgrade: none, a compiler finds it -->
