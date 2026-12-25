# Branch note: 3D views from C and in engines

What this branch adds, what was tested and what's left (December 25, 2026). Delete it when the branch lands: the lasting
parts are in [guide.md](guide.md), [render3d.md](render3d.md) and [scene3d.md](scene3d.md).

## What was missing

C and the engines had scenes and the shapes of a frame, but not meshes, kept models or voxels. And an engine drew every 3D view on
the CPU: its picture came as one texture, sent whole each time the camera moved, because the GPU's path was part of the
wgpu renderer alone.

## What works

- **C:** `ruin_mesh3d_*`, `ruin_model3d_*`, `ruin_voxels_*`, drawn by `ruin_view3d_mesh`, `_model` and `_voxels` or put in a scene, with
  `ruin_view3d_ray`, samples, and labels that make room. `examples/c/world.c` uses them.
- **C#:** classes over them (`bindings/csharp/View3D.cs`).
- **Engines on their own GPU:** `ruin_core_set_draws_3d` and `ruin_core_passes3d`, with the shader in WGSL and HLSL.
  `examples/backend3d` draws them knowing the C API alone. A camera move in its village sends 1,760 bytes, where the picture
  was 1,600,000.
- **Unity:** the package's `RuinViews.cs` draws the passes, with `RuinView3D.shader`. It hasn't run in Unity yet, but it has run
  without it: `examples/unity/offline` compiles the package's own C# and shaders and plays what they ask for on a GPU. 27
  frames in three setups match the CPU's.
- **Godot:** the extension's `gpu/views.rs` draws the passes with `RenderingDevice`, and it has run in Godot 4.7.2. `RuinView` has
  methods and a signal for scenes, in GDScript and C#. `examples/godot/project/scene3d.tscn` shows one.
- **Unreal:** the plugin's `RuinViews.cpp` adds a pass a view to the render graph, and a page can show a scene from C++
  (`SetElementScene` and four more). It hasn't been built in Unreal yet. `examples/unreal/offline` runs the plugin's selftest without
  it: the plugin's own Rust, C++ and shaders over a stand-in for the engine. All 59 frames match the CPU's, 7 of them of 3D views
  and the other 52 of what the plugin drew before.
- **Scene files:** `SceneFile`, `Document::load_scene3d`, `ruin_scene_load`.
- **A fix:** faded models no longer show the far sides of their blocks on the GPU.

## What was tested, and what wasn't

Tested on x86-64 Linux, the GPU's parts on Mesa's lavapipe (Vulkan on the CPU): the library's tests, the C API's, the C# and Lua
bindings', the C sample, `examples/backend3d`, the smoke test and the GPU suite. One GPU test fails there, with or without this
branch: `examples_match_the_cpu_reference` stops at `blend.html` (0.12% of its pixels), a page with no 3D view. The pages after
it were run by themselves and match.

Godot 4.7.2 ran on the same lavapipe with Vulkan: all its self-tests pass, with 3D views added to them (eight frames of two views,
with one sample a pixel and with four). Five mistakes made on purpose each fail them: triangles facing the wrong way, no hidden lines,
faded models drawn solid, lines that write depth, and too few samples.

Unreal's stand-in was tried with thirteen mistakes made on purpose, in the views' passes and in how the page reads them. Twelve fail
it. The one that doesn't is a buffer kept after nothing draws from it, which only wastes memory.

Not tested:

- Any engine but Godot. Unity's part and Unreal's are written but haven't been opened in either. What each has to show is listed in
  its README: [without Unity](../examples/unity/README.md#without-unity), [without Unreal](../examples/unreal/README.md#without-unreal).
- Godot on Direct3D 12 and Metal, where the winding, the depth and the resolve go through its other drivers; with 8 samples,
  which lavapipe doesn't have; an exported game; and Godot 4.4 to 4.6. `godot --path project res://selftest.tscn --rendering-driver
  d3d12` checks the first.
- The HLSL with fxc, which Unity uses for Direct3D 11. dxc 1.8 compiles all of it, as HLSL 2018 and 2021, with no warnings
  (`scripts/check-hlsl.sh`).
- A real GPU, and speed on one: only bytes sent were measured.
- macOS, Windows and ARM.

## Choices, all easy to change

- Meshes, models and voxels have functions of their own rather than new fields in `RuinShape3d`, whose size is part of the ABI. All
  of it only adds, so `RUIN_ABI_VERSION` stays 24.
- A model is recorded by the calls that draw a frame, between `ruin_model3d_begin` and `_end`, and can hold other models.
- Voxels are written and read as arrays, not by a callback for each. An index out of a mesh's points is refused, not skipped.
- A backend asks once to draw views itself. One that doesn't is given pictures, so no engine breaks.
- `ruin_core_passes3d` is called before `ruin_core_texture_writes`, which then has no pixels for those views.
- Unity's draws take no vertex buffers, so its shader reads vertices from raw buffers. For that the HLSL lets a wrapper set the
  uniforms itself (`RUIN_OWN_UNIFORMS`).
- Unity culls nothing: which way round a triangle counts as facing depends on the graphics API there. The shader leaves out the
  far sides of faded spheres itself, and depth hides the rest.
- Godot's views have the samples of the project's MSAA 3D setting, which is off by default. Its shader reads the uniforms from a
  storage buffer, as the page's shaders do there, so a view is one draw list with no sets made for each model.
- Unreal's draws take vertex buffers with vertex declarations, not raw buffers as its page does: then one pass names all a view's
  buffers to the render graph. It has views of four samples a pixel, or one, which every graphics card it runs on has.
- In Godot and Unreal a scene comes as markup from the game, not from a file the page names, until pages have `<scene>`.
- The sample backend is a workspace of its own, so the C API never depends on a GPU API.
- Scene files are markup, not JSON ([why](scene3d.md#questions-and-what-settled-them)).

## Next

1. **Run Godot's self-test on Windows with Direct3D 12**, and on a Mac.
2. **Open the Unity sample and run its tests.** `python examples/unity/sync.py`, then the Test Runner's
   `ViewsInThreeDimensionsAreDrawnTheSame`, on Direct3D 11, 12 and Vulkan.
3. **Build the Unreal plugin and run its selftest** (`-RuinSelftest`, in [its README](../examples/unreal/README.md#the-selftest)). If
   something doesn't compile it should be in `RuinViews.cpp`, and the README lists what it relies on.
4. **Run the two offline checks in the nightly.** They need dxc with SPIR-V, .NET 8 and Mesa's lavapipe, and take a few minutes.
5. **Timelines** in the scene model, then in files, then `<scene>` in a page.
6. **glTF models** read into scene nodes, and textures on meshes.
7. **Smaller gaps in C:** where a scene point lands on the view (`project3d`), reading a scene node's values back, a brush for
   voxels of the host's own, one call for many places of a model, and classes for Lua and Python.
