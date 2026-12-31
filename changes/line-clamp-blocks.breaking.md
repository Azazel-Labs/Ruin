- Breaking: `line-clamp` counts the lines of the blocks inside a block, too. In Rust, `ComputedStyle::line_clamp` is a `LineClamp`, with the
  number in its `lines`, and `Decl::LineClamp` is `Decl::Clamp`. `Spacing` has a new variant, `BlockEllipsis`. A `FontUnits` you
  make yourself needs its new field, `line`: how tall the font's lines are, in em. `flow::Style` has a new field, `clamp`, and
  its `item_is_table`, `item_is_replaced` and `item_is_compressible_replaced` are one, `item`: write `item: ItemKind::Table`
  for the first of them.
<!-- upgrade: none, a compiler finds it -->
