Breaking: `Display`, `BorderStyle` and `Visibility` have a table's values (`Display::Table`, `BorderStyle::Hidden`,
`Visibility::Collapse` and the rest), and `ComputedStyle` a `table_style`. A `match` on one of the three needs arms for
them, or a `_`: a renderer never sees a `Hidden` border, and can take `Collapse` as `Hidden`. `Decl` has the table
properties and `text-align` as a heading's (`Decl::BorderCollapse`, `Decl::TextAlignHeading` and the rest), so a `match`
on it needs arms for those or a `_` too.
