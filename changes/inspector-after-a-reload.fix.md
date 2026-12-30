In `ruin view`, Bevy, macroquad and the playground, the inspector keeps its place when the page is loaded again, as it is each
time you save its HTML or CSS. What you picked in `ruin view` stays picked, and a row you folded in the outline stays folded
with its element when others are added before it. In Unity, Godot, Unreal and over the C API, the inspector closes when the
page is loaded again: open it again after.
