Breaking: in Rust, `StyleChange` has a new field, `unanchors`: whether scroll anchoring is to leave what the change moved. Code that
makes one itself calls `StyleChange::of` with what differs between the two styles, or `StyleChange::rendered`.
<!-- upgrade: none, a compiler finds it -->
