What's typed in an item of a list inside another list is set on that item in Python and Godot, also when your program sorted or
shortened the inner list in the same frame, and a press there gives its handler the item itself. Only `on:edited` takes over what's
typed in a list's item, so a row with `on:activated` can have fields in it. In a Rust struct, an `Option` that's `None` can be typed
in, and two fields of one item are both kept when the list is reordered as they're typed.
