**`ui!` has every widget**: `split_h`, `split_v` and `pane`, `tree_view` and `tree_item`, `table`, `log`, `dock`,
`tooltip`, `context_menu`, `combo_enum`, `combo_with` and `option`, and `prop_node`, which had to be built with calls
to `Ui` beside the macro.

A widget in `ui!` takes classes of the page's own after its arguments, `button("Save", class = "big", class:busy =
saving.get())`, and some an `icon`, `hints` or `hooks`. `ruin::widgets` has `Ui::class`, as immediate mode does, and
`Ui::class_when` for a class that comes and goes.
