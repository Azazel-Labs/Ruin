**Godot: your first page is there when the setup is done.** It adds a small one to a new project, with its script beside it:
open the scene, press F6, and change the HTML while the game runs. A page that nobody sized now fills the screen wherever you
add it, under a `Node2D` too, where it showed its corner. `hud.gd` finds `hud.html` by its name, as C# classes do. The inspector
is in the library the setup builds, and Ctrl+Shift+W opens it in a game run from the editor.

**Godot: clicks go through a page where it shows nothing,** to the controls and the game behind it, with no `mouse_filter` to
set. `takes_input` (`TakesInput` in C#) has the page keep all of them, as a window does, or none.
