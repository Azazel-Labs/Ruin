Breaking: in `ruin::widgets`, `Ui::prop`, `Ui::prop_or`, `Ui::prop_when` and `Ui::prop_node` take `impl Into<Prop>` where
they took a `&str`. A `&str`, a `&String` or a `String` still goes there as it is. A name of another type, such as
`&Box<str>`, needs `&*name`.

<!-- upgrade: none, a compiler finds it -->
