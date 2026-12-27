**Pages in the world, with depth.** Unreal's panels are drawn straight into the frame now, with no texture between. Their
text is as sharp as the screen from any distance and side, what a page lifts with `translateZ` stands off the panel, and
`Ghost` lets text show faintly through what hides it. `bDirect` or the console variable `ruin.DirectPanels` brings the
texture back.

**Pages in the world of Unity, Godot, Bevy and Lumina too.** `RuinPanel` in Unity (all three of its render pipelines) and
Bevy, `RuinPanel3D` in Godot and `FRuinWorldPanel` in Lumina stand a page in the scene, flat or curved, and the mouse,
fingers or a ray use it there. Lumina has [a sample](examples/lumina/README.md#a-page-in-a-world) of it, a brass orrery with
an almanac bent around it. With wgpu, `Renderer::render_in_world` draws any page into your scene the same way, other
renderers get the shader for it, and `WorldPanel`, or `ruin_world_trace` in C, finds the point of a page that a ray meets
([docs/world.md](docs/world.md)).

`:root { -ruin-bend: y 40deg }` has a page bend the panel it's on, and it transitions and animates.
