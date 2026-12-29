Breaking: `Columns` has no `rule_width`, `rule_style` and `rule_color`, and `ColumnDecl` no `RuleWidth`, `RuleStyle` and
`RuleColor`: a line can be in any box's gaps now, and each gap can have its own. Read `ComputedStyle::gap_rules()`, and
match `Decl::Rule`. `LayoutResult::column_rules` is gone: the display list has the lines, as borders.

<!-- upgrade: none, a compiler finds it -->
