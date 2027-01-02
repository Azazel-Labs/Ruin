# Property grids

A property grid is an inspector's rows: names in one column, what edits them in the other. `ruin::im`, the retained
widgets and the C immediate API share one, with the `.ru-props` theme.

- **One divider.** It parts every row at the same place, however deep the row is, and dragging it on any row moves all
  of them. A deeper row indents its name inside the name's column, so the values stay in line.
- **Stripes.** Every other row shown is striped, counted through groups and nested rows, and past what's closed or
  filtered out.
- **Rows** with a name and a value, rows as wide as the grid, rows that open to show rows of their own, and groups under
  a header.

## Immediate mode

```rust
ui.props(|ui| {
    ui.prop("Name", |ui| ui.input_text("##name", &mut e.name));
    ui.prop_group("Transform", |ui| {
        ui.prop_or("Speed", &mut e.speed, &1.0, |ui, v| ui.drag("##speed", v, DragSpec::default()));
        ui.prop_wide(|ui| ui.button("Reset transform"));
    });
});
```

| | |
|---|---|
| `prop(name, value)` | A row. The value's own label is `"##"` and something, since the row names it. |
| `prop_row(Prop::new(name)...)` | A row with more to it: `.tip("...")`, `.modified(bool)` (an arrow that asks for the default), `.when(&mut on)` (the name is a checkbox that turns the property on), `.enabled(bool)`, `.mixed(bool)`. Every row method takes a `Prop` where it takes a name. |
| `prop_or(name, &mut value, &default, ..)` | A row with an arrow back to `default`. |
| `prop_many(name, &mut [&mut a, &mut b], ..)` | The same property of several objects: "Multiple values" while they differ, and a change goes to all. |
| `prop_wide(..)` | A row with no name, as wide as the grid. |
| `prop_node(name, &mut state, value, rows)` | A row that opens to show rows of its own. |
| `prop_list(name, &mut vec, new, item)` | A list: add, remove, duplicate, clear, and drag an item by its grip to move it. `prop_list_nodes` is for items with rows of their own. |
| `prop_group(name, ..)`, `prop_group_closed` | Rows under a header, open or closed at first. |

A right click on a row copies and pastes its value, resets it, does what a list's item can, and opens or closes every row
in the grid. Shift and a click on an arrow opens or closes everything inside.

`props` remembers its divider by itself. To save it, share it between grids, or search the rows, keep a `PropsView`:

```rust
ui.props_bar(&mut view); // a search box, and a button that leaves only what's changed from its default
ui.props_with(&mut view, |ui| { .. });
```

A search opens the groups that hold what it finds, and closes them again when it's cleared.

### From a struct

`#[derive(Inspect)]` builds the rows from a struct's fields and a picker from an enum's variants. A doc comment is the
row's tooltip:

```rust
#[derive(Inspect, Clone, PartialEq)]
#[inspect(default)] // arrows back to what `Light::default()` has
struct Light {
    /// How bright it is, in lux.
    #[inspect(range = 0.0..=10.0, slider)]
    intensity: f32,
    #[inspect(color)]
    tint: [f32; 3],
    casts_shadows: bool,
    #[inspect(when = casts_shadows, group = "Shadows")]
    shadow_bias: f32,
    layers: Vec<Layer>, // a list, whose items are `Layer`'s rows
}

ui.props(|ui| {
    ui.inspect("Speed", &mut speed); // any type with `Inspect`
    if ui.inspect_rows(&mut light) { /* something changed */ }
});
```

`ruin::im::Inspect`'s documentation lists what `#[inspect(..)]` takes. Write the trait by hand for a type that needs an
editor of its own.

## Retained widgets

The same grid with values in `Var`s, in `ui!` or with calls to `Ui`:

```rust
ui! { ui, doc, root; [speed, fog, density, open, waves]
    props() {
        prop_or("Speed", speed, 1.0, tip = "In meters a second") { drag("", speed, DragSpec::default()) }
        prop_when("Fog", fog) { drag("", density, DragSpec::default()) }
        prop_many("Mass", [a, b]) { mass => { drag("", mass, DragSpec::default()) } }
        prop_node("Body", open) { value() { label("2 parts") } rows() { prop("Name") { field("", name) } } }
        prop_list("Waves", waves, || 1) { wave => { drag_int("", wave, DragSpec::int()) } }
    }
}
```

`props_with(view)` and `props_bar(view)` take a `Var<PropsView>`, and there are `prop`, `prop_wide()` and
`prop_group(name, open)` too. A list's items with rows of their own hold `value() { .. } rows() { .. }`, as `prop_node`
does. In `ui!`, a row takes `tip = "..."`, `enabled = cond` and `mixed = cond` after its arguments. Outside it, every row
method takes a `ruin::widgets::Prop` where it takes a name: `Prop::new("Speed").tip("..").enabled(|| ..)`, with `.mixed`,
`.modified(is, reset)` and `.when(&on)`.

`Inspect`, and the menu of a right click on a row that's no list's, are immediate mode's alone. A list's row keeps the
focus, and stays open, wherever its item is moved to. Immediate mode knows an item by its place, so there both stay at
the place.

## C

`ruin_ui_props`, `ruin_ui_prop`, `ruin_ui_prop_group` and `ruin_ui_prop_group_closed` build a plain grid.
`ruin_ui_props_view` keeps the divider and the search in a `RuinPropsView`, which `ruin_ui_props_bar` edits.
`ruin_ui_prop_row` and `ruin_ui_prop_node` take a `RuinProp` (a tooltip, a checkbox, whether it's changed from its
default) and say when to reset, and `ruin_ui_prop_wide` is a row across the grid. They're C's `prop_or` and `prop_many`
too: set `has_default` and `modified` for a row with a default, and `mixed` when the objects a row edits differ.

```c
RuinProp prop = {0};
prop.name = ruin_str("Speed");
prop.has_default = true;
prop.modified = speed != 1.0f;
bool reset = false;
ruin_ui_prop_row(ui, &prop, build_speed, data, &reset);
if (reset) speed = 1.0f;
```

`ruin_ui_prop_list` is a list of items the program keeps. It changes nothing itself: it says in a `RuinListEdit` what the
user asked for, and `ruin_list_edit_apply` does that to an array. A program whose items own something, or whose list has
a default to go back to, reads the edit's `action` itself.

```c
RuinProp prop = {0};
prop.name = ruin_str("Waves");
RuinListEdit edit;
ruin_ui_prop_list(ui, &prop, wave_count, build_wave, NULL, waves, &edit);
ruin_list_edit_apply(&edit, waves, &wave_count, sizeof waves / sizeof *waves, sizeof *waves, &new_wave);
```

Its `NULL` is for the rows of an item's own: give a second function there, and each item opens to show what it builds.

## Look

A row's name takes `--ru-key-width` of the grid until the divider is dragged, a level indents by `--ru-indent`, and the
stripes are `--ru-stripe`.
