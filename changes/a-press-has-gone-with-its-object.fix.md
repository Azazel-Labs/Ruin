In C#, Unity, Godot, Unreal, Lumina and Lua, `buy(item)` isn't called when the object that was pressed has gone from its list, even
if a new one that's like it has taken its row. It's told by the object itself, or by the list's `data-key`. In a list whose objects
were all made anew, `buy(item)` gets the one that's in the list now.
