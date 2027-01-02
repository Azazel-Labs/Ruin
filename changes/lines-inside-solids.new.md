**A line behind a solid in a 3D view is dashed, and one inside it isn't.** Both were only drawn faint, so a wireframe in a ball looked like one behind it. They're as faint as before, and `Stroke::hidden` still sets how faint: 0 leaves them out and 1 draws them as if in sight, unbroken. On OpenGL and WebGL 2 both are dashed.

A backend that draws 3D views on its own GPU gets the same with `ruin_core_far_calls3d`: what to draw into a depth texture first, for `fs_hidden` to look up (`ruin.h` has the steps). One that goes on using `fs_flat` for hidden lines dashes them inside solids too.
