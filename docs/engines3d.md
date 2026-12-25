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
- **Scene files:** `SceneFile`, `Document::load_scene3d`, `ruin_scene_load`.
- **A fix:** faded models no longer show the far sides of their blocks on the GPU.

## What was tested, and what wasn't

Tested on x86-64 Linux, the GPU's parts on Mesa's lavapipe (Vulkan on the CPU): the library's tests, the C API's, the C# and Lua
bindings', the C sample, `examples/backend3d`, the smoke test and the GPU suite. One GPU test fails there, with or without this
branch: `examples_match_the_cpu_reference` stops at `blend.html` (0.12% of its pixels), a page with no 3D view. The pages after
it were run by themselves and match.

Not tested:

- Any engine itself. Unity's part is written but hasn't been opened in Unity: what that has to show is listed under "Without
  Unity" in [its README](../examples/unity/README.md#without-unity). Unreal and Godot still get each view's picture from the CPU.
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
- The sample backend is a workspace of its own, so the C API never depends on a GPU API.
- Scene files are markup, not JSON ([why](scene3d.md#questions-and-what-settled-them)).

## Next

1. **Open the Unity sample and run its tests.** `python examples/unity/sync.py`, then the Test Runner's
   `ViewsInThreeDimensionsAreDrawnTheSame`, on Direct3D 11, 12 and Vulkan.
2. **Unreal and Godot draw the passes.** Each needs the eight pipelines and a pass a view: Godot in `pictures.rs`, Unreal beside
   its paint shader.
3. **Timelines** in the scene model, then in files, then `<scene>` in a page.
4. **glTF models** read into scene nodes, and textures on meshes.
5. **Smaller gaps in C:** where a scene point lands on the view (`project3d`), reading a scene node's values back, a brush for
   voxels of the host's own, one call for many places of a model, and classes for Lua and Python.
