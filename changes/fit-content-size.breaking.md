In Rust, add an arm for `Size::FitContentLimit(limit)` to exhaustive matches on `ruin::style::values::Size`.
Read the available space as a length or percentage with `limit.length()`. The keyword alone still yields `Size::FitContent`.
<!-- upgrade: none, the Rust compiler identifies exhaustive matches -->
