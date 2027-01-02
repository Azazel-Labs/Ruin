**A 3D editor's boxes, cylinders and perimeter volumes have handles for their whole shape.** `GizmoFrame::prism` shapes a
perimeter volume: drag its corners along the floor, its walls in and out and its top and bottom up and down, drag from
an edge to add a corner, and drag a corner onto the next, or pick it and call `Prism::remove`, to take it out. `bounds_by`
adds handles on a box's corners, and `cylinder`, `capsule` and `cut_cone` have them at their ends and round them. With Alt held,
a shape grows from its middle.

Handles can be limited: `locked` in `HandleStyle` and `TransformGizmo` keeps axes or single sides as they are (`Locked::Y`,
`Locked::all_but(Locked::X)`), and `PrismGizmo` turns moving, adding and removing corners, walls, top and bottom off one by one.
C has all of it as `ruin_gizmos_*`, and C# in `Gizmos3D`.
