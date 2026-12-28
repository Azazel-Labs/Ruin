**A game's walls can hide what a 3D view draws over them.** With wgpu, `Renderer::set_view3d_depth` lays a view over the game's
scene and takes its depth buffer: lines and shapes behind a wall fade, by as much as you say, or go, and those drawn
`on_top()` always show. It takes a depth of any size, multisampled or not. `Document::view3d_key` says which view is which.
