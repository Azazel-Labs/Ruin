# Drawing 3D views the way GPUs do

Status: being built (December 2026). It replaces how a 3D view is drawn: the 2D projection of its shapes into
page paths, and the ray-cast solids image described in [depth3d.md](depth3d.md). The API (`Draw3d`, scenes,
`ruin_view3d_*`) stays as it is.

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

Per view, into a multisampled color target (1, 2, 4 or 8 samples, set per view with a document default of 4,
held to what the device supports) with a depth buffer the size of the part of the view its shapes can cover, out to a 128-pixel grid
(so most camera moves keep its targets and textures), resolved into the view's texture and composited as any image:

1. Opaque solids, depth written (reversed-Z, `Depth32Float`, an infinite far plane), instanced from the shared
   meshes, lit per pixel (ambient, Lambert, Blinn, as before). Fixed-function depth, so early-z works.
2. Flat shapes in recorded order, depth tested against the solids, not written, alpha blended.
3. Lines again with the depth test reversed, at their stroke's hidden share: the faded parts behind solids.
4. Translucent solids, depth tested, not written, back faces culled.

**The CPU draws the same geometry with a z-buffer.** A triangle rasterizer with the same vertex math ported to
Rust, spheres and capsules tessellated by their projected size, lit per vertex; no supersampling at 1 sample,
2x2 at 4 and up (2 samples: 2x1). It matches the GPU within a tolerance, not exactly: 3D parity tests compare
per channel and by how many pixels differ, and 2D parity stays exact.

**Picking** tests the pointer's ray against the same shapes on the CPU (spheres, capsules and blocks exactly,
lines by their projected distance, fills and text by their triangles), picking the nearest solid unless a picked
flat shape is drawn over it, as it is on screen.

## What changes for apps

- Shapes hide each other by depth: a flat shape (a polygon, a ring, text) behind a solid is hidden by it even when
  recorded after it, as lines already were.
- World line widths and dashes follow perspective along a line (thinner where it's farther), rather than being
  measured once at its middle; pixel dashes are measured at the shape's middle depth along the line in the scene.
- Spheres and capsules are tessellated: their silhouettes are polygons fine enough not to show at the sizes views
  draw them.

## Steps (each a commit with before and after numbers)

1. `ruin capture --orbit`: turns every view's camera each frame and times update, prepare and draw. Before numbers.
2. Per-shape geometry and the GPU path for solids: instanced spheres, capsules and blocks in stable slots, MSAA
   and depth; and the CPU rasterizer for them. The ray-cast solids go.
3. Lines, polygons, discs, sectors, grids, arrows and translucent shapes as chunks in the arena, hidden lines.
4. Text as glyph trapezoids in the mesh, on both.
5. Deletion of the 2D projection (`project.rs` and its parts), `Solids`, `solids.wgsl` and exact-parity code;
   3D tests become tolerance tests; depth3d.md updated.
