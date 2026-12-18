# Depth in 3D views

Status: approved design, not built yet. It replaces how 3D views draw solids (spheres, capsules, and the prisms
and triangles that come next); lines, rings, text and the rest stay as they are (see "3D views are paths on the
page" in [design.md](design.md)).

## The problem

Today a solid is projected into a 2D path with a lit gradient, and solids are drawn in the order they were
recorded. An app that wants them to hide each other sorts them first, and a sort by any one point per shape is
wrong somewhere: the molecule sample sorts balls and rods by their middles, so when a rod's middle passes a
ball's, the rod jumps from behind the ball to in front of it. Shapes that cross each other (a rod going into a
ball) can't be ordered at all. Only depth per pixel draws them right.

## The design

**Solids are primitives, hit exactly per pixel.** A view's solids are recorded in camera space, as they are now,
but painted as a `Cmd::Solids` (one per view): its camera, its content box, its light, and a list of primitives
(sphere: center and radius; capsule: two ends and a radius; later convex prisms and triangles), each with its
color and pick id. A pixel's ray is intersected with each primitive that covers it (a sphere and a capsule in
closed form, a prism by its planes): the nearest hit gives the depth, the normal and so the light (the same
ambient, Lambert and Blinn terms the gradients use now). The order solids were recorded in stops mattering, and
apps drop their sorting.

**Four samples a pixel, on both renderers.** Each pixel is sampled at the four points of the standard 4x MSAA
pattern (the one D3D, Vulkan and Metal share), each with its own depth. Where solids cross, the line is as smooth
as a silhouette. The CPU renderer takes the same four points, does the same math in `f32` and resolves them the
same way, so the GPU parity test covers solids within rounding like everything else.

**GPU: one depth pass for every view.** Solids of every view in a frame are drawn into one shared offscreen color
and depth target (4x MSAA), each view in its own rectangle of it, packed as the atlas packs masks. A primitive is
an instance: a quad around its projection, whose fragment shader intersects the ray, writes the color and the
depth (`frag_depth`), and discards what misses. The target is resolved and each view's rectangle is drawn into the
page as an image where the view's box is, in its place in the paint order, under its clip, opacity and blend mode.
So a page with ten views has one more pass, not ten, and the pass's cost is the pixels and primitives drawn.

**Views never share depth.** Each view's rectangle in the target is cleared to the far depth (and transparent)
before its solids are drawn, so a view's depth only ever tests against its own solids. Views that overlap on the
page, one over another or nested, are composited in page order like any two elements: the later one (by z-index and
document order) is drawn over the earlier one wherever it has something drawn, and shows the earlier one through
where it has nothing. A view with rounded corners or under a clip is cut by its clip when composited, as an image
is. (Depth given by the host, below, is the one exception: there the view tests against the game's depth too.)

**CPU: a z-buffer over the view's box.** The CPU renderer keeps one scratch buffer (four depths and colors a pixel)
the size of the largest view it draws, and fills each view's solids through it, bounded by each primitive's
projected box, before compositing the view into the page.

**Lines, rings and text stay vector paths.** They're drawn after the view's solids, over them, and the
hidden-line modes keep cutting them against the solids as now, so they stay sharp at any depth.

**Translucent solids** (a fill with alpha below 1) are drawn after the opaque ones, sorted back to front by their
nearest point, with depth tested but not written, as engines do. Their order can still be wrong where two cross;
opaque solids never are.

**Picking** tests the same rays: the nearest hit at the pointer's pixel center picks its solid.

## Many views at once

A page may put any number of 3D views on screen, so the cost must stay bounded:

- **One pass, one target.** All views' solids share the one MSAA target and the one instanced draw, so draw calls
  and passes don't grow with the number of views. The target is pooled across frames and only grows (up to the
  frame's size), so ten views allocate nothing after the first frame.
- **Only what's seen.** A view's rectangle is its visible part, clipped to the frame and its scroll containers; a
  view out of sight draws nothing, and a primitive outside its view's rectangle isn't drawn.
- **Unchanged views aren't drawn again.** A view whose camera, solids and size didn't change keeps its rectangle
  in the target from the last frame (the target is retained, like the atlas), so a page of still views costs one
  copy each.
- **A budget.** The total area of the views' rectangles is held to the frame's area times four (the samples): past
  it, the views drawn last fall back to their solids as paths, the current route, with a diagnostic saying so. A
  page can't make the pass bigger than one full-screen view.
- **A stress test.** The bench gets a page of twelve views, each of a hundred solids, turning every frame, and
  checks that passes and draw calls don't grow with the number of views, and its timing runs on CI.

## As built (steps 1 and 2)

The first cut is simpler than the design above, and keeps the display list as it was:

- **Solids are an image.** A view's opaque filled spheres and capsules (`view3d::solids::Solids`) become one
  `Cmd::Image` the size of the view's box at twice its resolution on each axis (2x2 samples a pixel, on a regular
  grid rather than the MSAA pattern), halved smoothly where it's drawn. It takes the place of the first solid in
  the view's recorded order, so lines and text recorded after the solids are drawn over them and the hidden-line
  modes work as before. No new command: every renderer draws it as it draws an image, and scaling the list
  scales the solids, not their pixels.
- **The CPU draws the image when it's first needed** (`sprig_image::Image::drawn`): a ray per sample, the nearest
  hit kept. Nothing else ever reads its pixels unless a backend uploads them.
- **The GPU draws it instead**: `sprig_render::solids_job` gives a view's uniforms and instances, and
  `sprig-wgpu` draws them into the image's texture with a depth buffer (`solids.wgsl`, the same math), one quad an
  instance. Views don't share depth because each has its own texture. A backend without the pass uploads the
  CPU's pixels, which are the same to rounding.
- **Translucent solids, dashed outlines and other shapes stay paths**; a translucent block is its faces in sight, in recorded order, as before.

What's left from the design: one shared target for every view (now each changed view allocates its own texture),
keeping a still view's texture across frames without a rebuild, the budget, and the twelve-view bench page.

## Depth from the engine

Later, a host that draws its own 3D (Unreal, a game's renderer) can give a view its depth buffer and the camera
it was drawn with: solids, lines and labels in the view are then tested against the game's depth, so a marker
hides behind a wall. The view's camera must be the game's (same projection and depth range, reversed-Z or not);
the depth comes in as a texture the pass samples, so nothing is copied.

## Steps

1. Done (0.158.0). Spheres and capsules drawn with depth on the CPU, with four samples a pixel; tests that
   crossing solids draw the same in any recorded order and that two overlapping views draw the later one over the
   earlier one without either's depth reaching the other.
2. Done (0.158.0). The GPU draws them, matching the CPU in the parity test.
3. Translucent solids, picking, the budget and the bench's many-views page.
4. Blocks done (0.165.0): boxes on three axes whose top narrows by a taper, down to a ridge, so they draw the
   city map's towers, houses and gable roofs, hit by six planes on the CPU and in `solids.wgsl`. Other prisms and
   triangles wait for a sample that needs them.
5. Depth given by the host.
