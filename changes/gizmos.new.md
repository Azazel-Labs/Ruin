**Gizmos for level editors.** `Gizmos` draws handles in a 3D view that move, rotate and scale what you give it, each frame, in
one call: `g.transform(id, &mut place, &gizmo)`. They work on one thing or several, in world or local axes, snap to steps or
a grid, stay the same size on the screen, and say when a drag ends, for undo. There are handles for gizmos of your own too: a
point along a line, on a plane or across the screen, an angle, a radius, a box's sides, and a rectangle to pick with. Each
writes the amount dragged beside it.
`Document::gizmo_input` gives them the page's pointer. A drag begins where the button went down and ends where it came up, even
when the pointer went on before the frame. The playground's Level editor uses them all. C has them
as `ruin_gizmos_*`, and C# as `Gizmos3D`.
