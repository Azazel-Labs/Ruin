**A property grid worth building an inspector on**: every row parts at one divider you drag, however deep it is, and the
stripes follow the rows shown, through groups and nested rows. Rows can span the grid, open to show rows of their own, go
back to their default with an arrow, be turned on by a checkbox, and edit several objects at once. Lists are added to,
reordered and trimmed, a search finds a property by name, and a filter leaves only what's changed.
[Property grids](docs/properties.md) has all of it.

- `#[derive(Inspect)]` builds the rows from a struct's fields and a picker from an enum's variants, with ranges, sliders,
  colors, groups and tooltips from attributes and doc comments.
- The retained widgets have `props_with`, `props_bar`, `prop_or`, `prop_when`, `prop_wide` and `prop_node`, and C has
  `ruin_ui_props_view`, `ruin_ui_props_bar`, `ruin_ui_prop_row`, `ruin_ui_prop_node`, `ruin_ui_prop_wide` and
  `ruin_ui_prop_group_closed`.
