# Drawing 3D views the way GPUs do

Status: built (December 2026). It replaced how a 3D view was drawn: the 2D projection of its shapes into page
paths, and the ray-cast solids image described in [depth3d.md](depth3d.md). The API (`Draw3d`, scenes,
`ruin_view3d_*`) stays as it was, but for the modules that drew the old way (below).

## Why

A view's lines, polygons, translucent blocks and text were projected on the CPU into 2D paths, and its opaque
solids were ray-cast per sample into an image twice the view's size on each axis. Every camera move projected
everything again and rebuilt the view's paint commands: the city map's first frame was 23,305 draws and a 353 ms
update, and paths took more than half of the GPU frame. A GPU draws a 3D scene cheaply when the geometry stays on
it and only the camera changes, so that's what this does.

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
   meshes, lit per pixel (ambient, Lambert, Blinn, as before): blocks, then spheres and capsules. Fixed-function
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
box round its letters. As before, the last shape recorded with a pick id that the point hits is picked.

**An engine's own renderer draws the same passes.** Everything above but the GPU calls is in `ruin::render::Passes3d`: which
views to draw again, the bytes to write into which buffer, the draws and their uniforms. `ruin::gpu` replays it with wgpu,
and a backend over the C API does with `ruin_core_set_draws_3d` and `ruin_core_passes3d` (`ruin.h` has the steps under "3D
views on the backend's GPU"), with the shader as WGSL or HLSL. [`examples/backend3d`](../examples/backend3d/README.md) is
such a backend. A backend that doesn't ask for it is given each view's picture, drawn on the CPU.

A faded model's solids aren't sorted: its blocks leave out the faces turned from the eye, as its spheres and capsules
do, so what shows is the near side alone.

## What changes for apps

- Shapes hide each other by depth: a flat shape (a polygon, a ring, text) behind a solid is hidden by it even when
  recorded after it, as lines already were.
- Pixel dashes are measured in the scene at the shape's middle depth, so they shorten where the line runs away
  from the eye, as the line does, rather than staying the same on the screen. Line widths are still measured at
  the shape's middle.
- The modules that drew the old way are gone: `view3d::solids` (`Solids`, the ray tests) and the projection.
  `View3d::paint` draws one `Render3d` for the whole view.
- Spheres and capsules are tessellated: their silhouettes are polygons fine enough not to show at the sizes views
  draw them.

## Steps (each a commit with before and after numbers, all done)

1. `ruin capture --orbit`: turns every view's camera each frame and times update, prepare and draw. Before numbers.
2. Per-shape geometry and the GPU path for solids: instanced spheres, capsules and blocks in stable slots, MSAA
   and depth; and the CPU rasterizer for them. The ray-cast solids go.
3. Lines, polygons, discs, sectors, grids, arrows, text and translucent shapes as chunks in the arena, hidden
   lines, on both; picking by rays and triangles. The 2D projection (`project.rs` and its parts) and `Solids` are
   deleted, and the 3D tests check pixels within a tolerance.
