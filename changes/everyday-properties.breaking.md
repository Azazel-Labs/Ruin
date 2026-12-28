Breaking: `Size` has a `Size::TwoRows`, the height of a `<textarea>` that's given none, `ComputedStyle` a `will_change`,
a `scrollbar_gutter` and a `field_fits`, and `Decl` a declaration for each. A `match` on `Size` or `Decl` needs arms for
them, or a `_`: `TwoRows` is `Size::TWO_ROWS`, or `auto` where `field_fits` is set.
