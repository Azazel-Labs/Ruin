**3D views on an engine's own GPU.** A game engine that draws Ruin through its C API got each 3D view as pixels the CPU drew, all of them again whenever the camera moved. With `ruin_core_set_draws_3d` it gets what Ruin's own renderer draws from: buffers that change only where a shape did, a short list of draws and a shader, in WGSL and HLSL. A camera that moves sends a kilobyte or two. `examples/backend3d` is an engine's side of it, in 300 lines.

- From Rust, `ruin::render::Passes3d` lists the same for a renderer of your own.
- The Unity package draws them this way, with `RuinViews`. It's new and hasn't been played in Unity itself yet.
- The Godot extension draws them this way too, and a page in Godot can now show a 3D scene: `set_element_scene` puts one in an element, `set_element_camera`, `set_scene_property` and `set_scene_transform` move and change it, and `scene_clicked` says what was clicked, from GDScript and C#. `scene3d.tscn` in `examples/godot` shows it.
