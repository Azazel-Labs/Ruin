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

Per view, into a multisampled color target (1, 2, 4 or 8 samples, set per view with a document default of 1,
held to what the device supports) with a depth buffer the size of the part of the view its shapes can cover, out to a 128-pixel grid
(so most camera moves keep its targets and textures), resolved into the view's texture and composited as any image:

1. Opaque solids, depth written (reversed-Z, `Depth32Float`, an infinite far plane), instanced from the shared
   meshes, lit per pixel (ambient, Lambert, Blinn): blocks, then spheres and capsules. Fixed-function
   depth, so early-z works.
2. Lines with the depth test reversed, at their stroke's hidden share: the faded parts behind solids.
3. Every chunk in recorded order (fills, lines, heads, text, translucent solids with their back faces left out),
   depth tested a hair nearer than it is so lines on a surface show, not written, alpha blended. Round caps and
   joins and dashes are cut per fragment.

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

**A view doesn't test against a game's own depth.** A host that draws its own 3D could give a view its depth buffer and
the camera it was drawn with, so that a marker in the view hides behind a wall. Nothing does this yet; [pages in a 3D
world](world.md) have it for whole pages.

## What it means for apps

- Shapes hide each other by depth: a flat shape (a polygon, a ring, text) behind a solid is hidden by it even when
  recorded after it.
- Pixel dashes are measured in the scene at the shape's middle depth, so they shorten where the line runs away
  from the eye, as the line does. Line widths are measured at the shape's middle.
- Spheres and capsules are tessellated: their silhouettes are polygons fine enough not to show at the sizes views
  draw them.
