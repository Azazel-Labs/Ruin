In Rust, add an `ItemAlign::Normal` arm to exhaustive matches on `ItemAlign`. It selects the layout's default
self-alignment. A value of `None` for `align_self` or `justify_self` still means `auto`.
<!-- upgrade: none, the Rust compiler identifies exhaustive matches -->
