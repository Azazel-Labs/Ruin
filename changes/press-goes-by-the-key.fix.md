In Rust, C#, Unity, Godot, Unreal, Lumina and Lua, a press in a list with a `data-key` reaches the item with the same key, whatever
else about it has changed, and nothing is called when that key is gone. It could reach another item in the same row when at least
half of their fields were alike. Have the key read the item's fields, as `item.id` and `slug(item.name)` do: one that a function
makes of the whole item, `slug(item)`, goes by the object itself.
