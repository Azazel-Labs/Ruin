Breaking: `css!` is a `&'static CompiledSheet`, not a `&'static str`. It still goes where a `&str` does, but a constant
needs its text asked for, `const CSS: &str = css! { .. }.text()`, as does an `if` or `match` whose other arms are strings.
`Document::set_stylesheet` and `Document::set_stylesheet_with_origin` take either, and so are generic:
`set_stylesheet` as a function pointer needs a closure around it.

Breaking: `Keyframes` gains `span`, where the rule is written. Code that makes one gives it `Span::default()`.
