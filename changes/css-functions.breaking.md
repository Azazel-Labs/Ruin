Breaking: in Rust, `StyleSheet` gains `functions`, `scopes` and `owner`, `Rule` gains `scope`, `Pseudo` gains `ScopeRoot`, which `:scope` is parsed to, `CssWide` gains `RevertRule`, `Component` and `Item` in `style::property` gain `String`, and `Track` there gains `told`. Code that builds a sheet or a rule by its fields names the new ones (`Vec::new()` or `None`), and a `match` on every variant of these enums needs an arm.

<!-- upgrade: none, a compiler finds it -->
