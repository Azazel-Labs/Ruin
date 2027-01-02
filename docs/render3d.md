# Drawing 3D views the way GPUs do

How a 3D view's shapes (`Draw3d`, scenes, `ruin_view3d_*`) get to the screen. [3D views](guide.md#3d-views) in the guide
says how to draw them.

## Why

Projecting a view's shapes into 2D paths on the CPU costs a rebuild at every camera move: drawn that way, a map of a
city took 23,305 draws and a 353 ms update for its first frame. A GPU draws a 3D scene cheaply when the geometry stays
on it and only the camera changes, so that's what this does.

## The design

**Geometry is made per shape, once, and kept by its content.** Each shape becomes a small piece of geometry in
the scene's own units, keyed by a hash of the shape: an instance record for an opaque sphere, capsule or block
(its ends or center and axes, radius or taper, color, light), or a chunk of vertices and indices for everything
else (polygon, disc and sector fills cut into trapezoids by the nonzero rule, lines as quads, text as its glyphs'
trapezoids, arrow heads, translucent solids as triangles). What depends on the camera is left to the vertex
stage: a facing ring's or text's plane, pixel lengths, line widths, joins and caps, a sphere's outline. A view
keeps its shapes' pieces by hash, so `draw3d` recording the same shapes every frame rebuilds nothing; a changed
shape rebuilds only its own piece.

**One command per view.** A view paints a single image command: a `Render3d` holding its pieces in recorded
order, the camera and the view's pixel box. A camera move paints that one command again; nothing is projected
on the CPU and no paths are built.

**The GPU keeps the geometry and only patches it.** Shared unit meshes (a capsule at a few levels of detail,
whose ends meet for a sphere; a cube whose top narrows by a taper) are uploaded once per device. Each view keeps
an instance buffer with stable slots, matched to shapes by hash: an unchanged shape keeps its slot, a changed one
writes only its slot, a removed one frees it for the next. Flat shapes' chunks live in a pooled vertex and index
arena the same way; they're drawn in recorded order as runs of chunks that sit in order in the arena, and the
arena is compacted when changes have broken it into too many runs. A camera move is one uniform write.

An orthographic camera is the same shader and passes: it divides by 1 where a perspective one divides by the depth, and
its depth is linear, from its near plane to a thousand of its heights past it (and twice the way to its target), where
what's farther is cut.

Per view, into a multisampled color target (1, 2, 4 or 8 samples, set per view with a document default of 1,
held to what the device supports) with a depth buffer the size of the part of the view its shapes can cover, out to a 128-pixel grid
(so most camera moves keep its targets and textures), resolved into the view's texture and composited as any image:

1. Opaque solids, depth written (reversed-Z, `Depth32Float`, an infinite far plane), instanced from the shared
   meshes, lit per pixel (ambient, Lambert, Blinn): blocks, then spheres and capsules. Fixed-function
   depth, so early-z works.
2. Lines with the depth test reversed, at their stroke's hidden share: the faded parts behind solids, dashed.
3. Every chunk in recorded order (fills, lines, heads, text, translucent solids with their back faces left out),
   depth tested a hair nearer than it is so lines on a surface show, not written, alpha blended. Round caps and
   joins and dashes are cut per fragment.

**A line inside a solid isn't dashed**, only one behind it. A depth buffer holds where solids begin, not where they end,
so a view with hidden lines draws its solids once more, first and into a depth texture of its own without multisampling:
the sides turned away, keeping the nearest. A line that a solid hides and that's nearer than that is inside it. A mesh that
isn't closed has no inside, so a line behind any of it is dashed, and so is one that's inside a solid but behind another. A
view without hidden lines or without solids skips that pass, and OpenGL, whose shaders can't look depth up as wgpu writes
them, dashes both.

**The CPU draws the same geometry with a z-buffer.** A triangle rasterizer with the same vertex math ported to
Rust, spheres and capsules tessellated by their projected size, lit per vertex; no supersampling at 1 sample,
2x2 at 4 and up (2 samples: 2x1). It matches the GPU within a tolerance, not exactly: 3D parity tests compare
per channel and by how many pixels differ, and 2D parity stays exact.

**Picking** tests the pointer against the same shapes on the CPU: spheres, capsules and blocks by a ray from the
eye, exactly; lines, fills and heads by their triangles as the CPU places them, lines within the slop; text by the
box round its letters. The last shape recorded with a pick id that the point hits is picked.

**An engine's own renderer draws the same passes.** Everything above but the GPU calls is in `ruin::render::Passes3d`: which
views to draw again, the bytes to write into which buffer, the draws and their uniforms. `ruin::gpu` replays it with wgpu,
and a backend over the C API does with `ruin_core_set_draws_3d` and `ruin_core_passes3d` (`ruin.h` has the steps under "3D
views on the backend's GPU"), with the shader as WGSL or HLSL. [`examples/backend3d`](../examples/backend3d/README.md) is
such a backend. A backend that doesn't ask for it is given each view's picture, drawn on the CPU.

A faded model's solids aren't sorted: they're drawn twice, first clear and a hair farther than they are, for their depth
alone, then blended where nothing of the model is nearer. So what shows is the near side alone, whichever of its shapes
that is, and everything behind the model through it. That hair is a two-thousandth of the distance to the camera, so a
surface closer behind another than that shows through it a little: 7 mm at 14 m, and 45 cm at 900 m, which shows when a far
model is looked at through a narrow field of view. Faded models don't hide what was drawn before them, other faded ones among
it.

## Over a game's own scene

A level editor lays a view over the game's viewport, with the game's camera, and draws its handles there. The game's depth
buffer can hide what's behind its walls: `Renderer::set_view3d_depth` takes it, where the view's box is in it
(`SceneDepth`, as [pages in a 3D world](world.md) have it), and how much of what's hidden still shows. The view is then
drawn with the page's own encoder, after the scene, each time the page is. A flat shape on a wall counts as on it, not
behind it, up to a thousandth of its distance. What's drawn `on_top()` is a picture of its own and always shows whole.

A backend of your own does the same with `VIEW3D_SCENE_SHADER`, whose `fs_lit_in_scene` and `fs_flat_in_scene` take the
place of `fs_lit` and `fs_flat`. They read `SceneDepth::view3d_uniforms` and the depth texture. The view's `Pass3d`, found by
`Document::view3d_key`, has to be drawn after the scene's depth and before the page, again in each frame that the scene
changes in.

The engine plugins don't do this yet: in them nothing of a view is hidden by the game. Each already finds the depth it
needs, for panels in the world:

| Engine | The depth | What's left to do |
|---|---|---|
| Bevy | `ViewDepthStencilTexture`, with `TEXTURE_BINDING` asked for | Call `set_view3d_depth` before the page is drawn |
| Unreal | The scene textures' `SceneDepthTexture` | Draw the view's pass after the base pass, with the shader in HLSL |
| Unity | `cameraDepthTexture` (Universal), `cameraDepthBuffer` (High Definition) | The same, in the pass that panels have |
| Godot | The render buffers' depth, in a compositor effect | The same, in that effect |

OpenGL and WebGL 2 can't look a depth up as this does, and the CPU renderer has no scene: there the whole view shows.

## What it means for apps

- Shapes hide each other by depth: a flat shape (a polygon, a ring, text) behind a solid is hidden by it even when
  recorded after it.
- Pixel dashes are measured in the scene at the shape's middle depth, so they shorten where the line runs away
  from the eye, as the line does. Line widths are measured at the shape's middle.
- Spheres and capsules are tessellated: their silhouettes are polygons fine enough not to show at the sizes views
  draw them.
