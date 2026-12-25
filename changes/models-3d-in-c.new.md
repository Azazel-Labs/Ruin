**Models, meshes and voxel terrain from C.** A game engine can fill a 3D view as Rust does: `ruin_model3d_begin` records shapes once to draw anywhere from then on (`ruin_view3d_model`, `ruin_scene_add_model`), `ruin_mesh3d_new` takes triangles, and `ruin_voxels_new` makes ground to dig, build on and smooth. `examples/c/world.c` is a village with all three.

- `ruin_view3d_ray` gives the ray under the pointer, `ruin_view3d_least_width` keeps far roads visible, `ruin_view3d_set_samples` smooths a view's edges and `ruin_view3d_rank_pin` has pinned labels make room for each other, as their Rust counterparts do.
- `Added::placed` places a model by a `Transform`, with the quaternion an engine has.
- The C# bindings have classes for them, in `View3D.cs`: `View3D`, `Mesh3D`, `Model3D` and `Voxels`.
