# Retained 3D scenes and motion graphics

Status: partly built (December 2026). The scene model and its API ship (step 1), as do meshes in 3D views, kept models
and voxel terrain (part of step 9). Scene files are read from Rust and C, without timelines (part of step 3). The rest is
a plan. It adds a retained 3D scene (nodes, materials and a timeline) that an app builds through an API or loads from a
scene file, and grows the 3D primitives and their styling toward motion graphics. The immediate API (`Document::draw3d`) stays as it is, and both draw into the same view.

## The problem

A 3D view today is immediate: an app calls `Document::draw3d` and records every shape again whenever anything
moves. That suits a game's tools, a molecule viewer and a map that an app already drives. It doesn't suit the
other half of what 3D views are for in a UI: a lower third that flies in, a scoreboard that turns to face the
camera, a stat ring that fills as a number counts up, a holographic panel in a game world. That kind of work is
authored more than it's programmed. It's laid out once, given a look, timed on a timeline, and its numbers and
text come from data. Today every one of those needs Rust code that redraws each frame, and a page author can't
make one at all.

The 3D primitives are also plainer than motion graphics needs. A line is a flat stroke of one color, sizes are
pixels or world units, and the shapes stop at spheres, capsules, blocks, discs, rings, arcs, grids, arrows and
text.

## Why CSS isn't the core

The first draft styled scene shapes with CSS and animated them with keyframes. It reused a lot, but it's the
wrong model to build the scene on, though it stays a way in (see "Room for CSS" below):

- **Selectors and the cascade answer a page's question,** "which of many boxes gets this look", for content that
  reflows. A scene is a handful of named objects placed by hand, and what one looks like is a property of that
  object, as it is in every 3D and motion tool. A cascade adds a way for a look to come from somewhere
  surprising, and a restyle pass to pay for it.
- **CSS animation is a property and a duration.** Motion graphics is a timeline: many tracks on one clock, keys
  with their own easing, markers, sequences nested in sequences, seeking, scrubbing, reversing and playing to a
  marker. Keyframes with delays fake some of that and none of it can be scrubbed as a whole.
- **CSS's 3D words mean other things.** `transform` on a box flattens unless `preserve-3d` says otherwise,
  `perspective` is a property of the parent, and `fill` and `stroke` come from SVG's 2D model. Bending them to
  mean lit solids, billboards and tubes makes a dialect that looks like CSS and doesn't act like it.
- **A scene should mean the same from Rust, C, an engine and a page.** If its model is CSS, only pages get the
  whole of it.

CSS stays where it already works: the view is an HTML box, laid out, clipped, faded and blended by the page like
any other, and HTML labels pinned to the scene are styled as HTML. And nothing in the scene model may rule out
styling scenes with CSS later, so the design keeps that door open on purpose.

## The design

### One scene model in the core

A scene is a tree of **nodes** and a set of **materials**, owned by the document and drawn into a view:

- **Nodes.** A group, or one of the shapes `Draw3d` draws (and the new ones below), each with a local transform
  (position, rotation as a quaternion or Euler angles, scale, and a pivot), its shape's parameters (radius, size,
  ends, points, text), a material, visibility, and a pick flag. Transforms compose down the tree, as in any scene
  graph. A node has a handle the app keeps (`SceneNode`), and optionally a name to find it by.
- **Materials.** A named look: fill (a color or a gradient), stroke (width, unit, color, dashes, line mode), light
  response (lit, flat or unlit, and how glossy), opacity and blend mode. Nodes refer to a material by name, so a
  theme is a set of materials swapped as a whole; a node can override a field of its material. No selectors: a
  look comes from the node's material and the node, nowhere else.
- **Camera and light** are nodes too, so they can be parented and animated like anything else.
- **Names and classes.** Besides its name, a node can carry class names, as an element does. The scene itself
  gives them no meaning; they are there for whatever styles a scene by matching nodes, CSS included.

**Where a property's value comes from.** Every property of a node is resolved from layers, each overriding the
one before:

1. the property's default;
2. the node's material;
3. **styles**: values that a style source matched to the node (empty until a style source exists);
4. the node's own values (from the API or the scene file);
5. the timelines' tracks;
6. values the app set as overrides.

The styles layer is the door left open for CSS. It's part of the model from the first step, even while nothing
fills it, so adding a style source later changes no API and no file.

Each frame the scene is drawn, it records into the view's `View3d` as an app's `draw3d` would, so there is no new
drawing path: projection, solids with depth, picking and the GPU all stay as they are. A scene that doesn't change
records nothing.

### Timelines

Animation is a **timeline**, the model motion graphics tools share:

- A timeline has **tracks**, each driving one property of one node or material (a node's position, a ring's
  sweep, a material's color, the camera's field of view).
- A track has **keys**: a time, a value, and the easing out of it (hold, linear, or a cubic Bézier, as After
  Effects and Lottie keys have). Values are numbers, vectors, colors or rotations, each interpolated in its own
  way (colors in Oklab, rotations by slerp).
- **Markers** name times ("in", "hold", "out"), and a timeline can **nest** another, offset and time-stretched,
  so a lower third is one sequence placed three times in a show.
- **Playback** is per timeline: play, pause, seek, rate (negative plays it backward), loop, and play to a
  marker. A seek draws exactly the frame at that time, so scrubbing and `ruin record` see the same thing.
- **Data.** An app sets a property directly, or sets a track's value at a key, so a score that counts up is a
  track whose last key the app moves. Text is set on its node. No binding language is added.

Timelines run on the document's clock, as CSS animations and Lottie do, and end or loop with events (`Marker`,
`Ended`) the app reads from its event cursor.

### Room for CSS

So that CSS can style scenes later without a second model, three rules hold from the start:

- **Property names and values follow CSS where CSS has a word for it.** `fill`, `stroke`, `stroke-width`,
  `stroke-dasharray`, `opacity`, `mix-blend-mode`, `visibility`; colors, lengths, angles and easing written and
  parsed as CSS writes them (`oklch()`, `px`, `deg`, `cubic-bezier()`), by the same parsers. Properties CSS has no
  word for (`light`, `line`, `trim`, `sweep`) get names that would read naturally as CSS properties.
- **Nodes are matchable**, by type (`ring`), name and classes, so a selector has something to match.
- **The styles layer is real** (above), and a change to it marks only the nodes it touches.

A CSS style source would then be a small step of its own: a page's style sheet (or one linked from the scene
file) matched against the scene's nodes, with the cascade's usual order, filling the styles layer, and CSS
transitions and animations driving properties as tracks do. Materials can already read the page's custom
properties (`fill="var(--accent)"`), resolved on the view's element, so a scene follows the page's theme from
the first step; that's the smallest piece of the same door.

### Three ways in, one model

- **Rust and C API.** `Document::scene(view)` returns the view's scene; nodes, materials and timelines are
  created, changed and removed through handles. C gets the same through `ruin_scene_*`, and engines through it.
- **Scene files.** A scene, its materials and its timelines can be written as a document of their own and
  loaded into a view, from Rust, C or a page (`<scene src="intro.scene">` in a 3D view's element, or inline). The
  format is plain markup with attributes, no style sheet and no selectors:

  ```xml
  <scene light="0.4 1 0.8">
    <camera eye="0 0 8" target="0 0 0" fov="40deg" />
    <material name="panel" fill="oklch(25% 0.03 250)" stroke="white" stroke-width="1px" />
    <material name="gold" stroke="gold" stroke-width="0.06" />
    <group name="score" rotate="y -12deg">
      <block center="0 0 0" size="4 1 0.2" material="panel" />
      <text name="home" at="-1.8 0 0.11" size="0.4" fill="white">HOME 3</text>
      <arc name="clock" center="1.4 0 0.11" radius="0.35" from="90" sweep="270" normal="0 0 1" material="gold" />
    </group>
    <timeline name="in" length="1.2s">
      <track node="score" property="position">
        <key at="0s" value="0 -3 0" ease="0.2 0.8 0.2 1" />
        <key at="0.6s" value="0 0 0" />
      </track>
      <track node="clock" property="sweep"><key at="0.4s" value="0" /><key at="1.2s" value="270" /></track>
      <marker name="hold" at="1.2s" />
    </timeline>
  </scene>
  ```

  It's what the API builds, written down: loading a file and building the same scene by hand give the same
  frame, which is how it's tested. Agents can write it as easily as a page, and diagnostics name its errors with
  spans, as everywhere else.

  Built so far: `SceneFile::read`, `Document::load_scene3d` and `ruin_scene_load` read all of this but the timeline. An
  element is a shape by its constructor's name, its attributes the constructor's arguments by theirs, then `translate`,
  `rotate` and `scale` as CSS writes them, `name`, `class`, `material`, and the properties, with `hover:` or `active:`
  before one for its value then. `<timeline>`, `<model>` and `<mesh>` are read past with a warning that they're planned.
  `<scene>` in a page isn't read yet: the page's parser knows `track` as an HTML element that holds nothing, so an inline
  timeline needs the parser to have a mode for scenes, as it has for SVG.
- **`scene!` in Rust.** The same tree written in the app's code, as `ui!` writes a page: a shape by its name,
  classes after a dot, its arguments, then its properties by their CSS names, a value written as text checked as
  it compiles by the parser `set_property` uses, and `for`, `if` and `let` between nodes. It's the API's calls
  written as a tree, with the shapes and properties the file format names the same way, so a scene moves from
  one to the other by hand without renaming anything.
- **Immediate drawing** into the same view still works, drawn after the scene's nodes, so an app can keep
  drawing a live plot into a scene laid out in a file.

**Picking and labels.** A view's pointer events go to the node under the pointer, and up its groups to handlers
on them, as an element's go up the page: a press, a drag, a release, a click, a context menu and the wheel, with
`hover` and `active` value layers for what a node looks like under the pointer and pressed. (Shipped in 0.171.0;
`pick_scene3d` still gives the node at any point.) An HTML element pinned to a node (`pin3d` taking a node) follows it with no code, so cards
and name tags stay HTML and are styled with CSS.

### Richer primitives and styling

These apply to scenes and immediate drawing alike, since both record the same shapes:

- **A third size unit.** Besides pixels and world units, a share of the view's smaller side, so a line or a
  label keeps its weight relative to the view when the view is resized, and a scene made at one size reads the
  same at another.
- **Line modes.** A line drawn flat in its plane (as now), as a billboard that always faces the camera with a
  constant width, or as a tube with round ends, lit like a capsule. Billboards are what most motion graphics
  lines are; tubes read as solid objects.
- **Richer dashes.** Dash lengths relative to the line's width or as a fixed count along its length, dashes
  snapped so a ring's dashes meet evenly at its seam, and dash ends that are flat, round, angled or chevrons.
- **Per-point colors.** A polyline or polygon outline whose color is given at each point and blended along it,
  for heat trails and data lines.
- **Gradients on discs and sectors.** Radial and angular gradients, filling a gauge's ring from cold to hot.
- **Additive and screen blending** on materials, for glows and holograms.
- **More shapes.** Cone, torus, quad, triangle, regular polygon (any count of sides, flat or as a prism) and a
  rounded rectangle in 3D. Cones and tori join spheres and capsules as solids, hit exactly per pixel; the flat
  ones are paths.
- **Trim** on any line or outline (draw from 0% to 100% of it), the most animated property in motion graphics.

### Motion graphics beyond the scene

- **Text animated by letter.** A text node can expose its letters (or words) as a range a track drives with a
  stagger: each letter's offset, rotation, scale and opacity are the track's value at time minus index ×
  stagger. A letter isn't a node, so it costs nothing until it's animated.
- **Mattes.** A group drawn only where another group (or an HTML element) is, as boxes are masked now.
- **Extruded text and shapes.** Text or a path given depth, as a prism of its outline. This needs the outline
  triangulated and lit by face, and comes after the rest.
- **Export with alpha.** `ruin record` writing frames or a clip with a transparent background, so a graphic can
  be keyed over video in an editor or a broadcast switcher.

Lottie stays the way to bring in animation made in After Effects. Its 3D layers are flat layers placed in space,
which most players leave out and Ruin does too. Its keys and easing are the same model as a scene's tracks, so
importing a Lottie's 2D layers as flat nodes in a scene is a possible later step, not part of this one.

### Meshes and models

Primitives cover gizmos, charts, radars and motion graphics, but a 3D map wants buildings and terrain someone
modeled, and a 2D page can do a lot with an image bent over a mesh: a map tile draped on hills, a card that
curls, a sprite that squashes, a texture warped to fit a shape. So Ruin gets one new primitive, the mesh, and
reads models into it.

- **The mesh primitive.** Triangles with positions, optional UVs, normals and per-vertex colors, and one
  texture: an image, or a texture the host owns. It's a paint command both renderers draw, the GPU as triangles
  and the CPU with the same coverage rules, so they match as paths do.
- **2D meshes.** In a page, a mesh is drawn in its box like an image, in order, with no depth: an image's
  corners pinned to points, or a grid of points the app or a track moves. Custom UVs are what make it useful:
  any part of the texture can go on any triangle.
- **3D meshes.** In a scene, a mesh is a node like any other: placed by its transform, picked as itself, its
  color and texture from its material, lit by the scene's one light (or unlit). It joins the view's depth, so
  meshes and the solids hide each other right where they cross; that is the main work of the step.
- **Models.** glTF 2.0 (`.glb` and `.gltf`), read into scene nodes: its node tree and transforms, its meshes
  (positions, normals, UVs, colors, indices), and each material's base color and base color texture. Its
  animations of transforms become timeline tracks. Everything else in a glTF file is reported, not silently
  dropped: a diagnostic names each part left out (skins, morph targets, cameras, lights, the rest of PBR) and
  the file still loads.
- **Budgets.** A view has a triangle budget, as it has a pixel budget, and a model over it is a diagnostic,
  not a slow frame. Large models are the host's to split or simplify.

### Where the line is

Ruin's 3D is for interfaces: views inside a page that show a map, a model to inspect, a gizmo, a chart, a
scoreboard or a broadcast graphic, styled and laid out with the rest of the page. It isn't a game engine or a
general 3D renderer, and it won't grow toward one. It will not have:

- lighting past one far light and a flat ambient: no shadows, no light probes, no global illumination, no
  physically based materials past a base color and a texture;
- custom shaders, post-processing (bloom, depth of field, tone mapping), or a render graph to configure;
- skinned characters, morph targets, physics, collision, or a character controller;
- level streaming, levels of detail or occlusion culling, and terrain past a box of voxels (a host that needs them
  builds them and hands Ruin what's in view);
- its own asset pipeline: glTF is the one model format, read as it is.

What comes close to the line is weighed by one question: does an interface need it to show something clearly?
Picking, labels, hidden lines, outlines and a readable look are in; realism for its own sake is out. A host that
needs more draws its own 3D (a game's renderer) and shows it in a page as a texture, as engines embed Ruin now.

## Many views and cost

Nothing here changes the rules in [depth3d.md](depth3d.md): solids of every view share one depth pass, views
never share depth, and each view's cost is the pixels and primitives it draws. A scene that is still costs
nothing to update. An animating scene evaluates its tracks (a binary search and one interpolation each) and
records its shapes each frame on the CPU, the same cost as an app drawing them; recording only the subtrees whose
values changed comes later if a sample needs it.

## Steps

1. **The scene model and API for today's shapes** (done). Nodes, groups and transforms, materials, the value layers
   (styles layer included), names and classes, `var()` from the view's element, picking by node, pinning HTML to
   nodes; Rust and C. A sample rebuilt from an app-driven one on the scene API, with a test that
   it draws the same frame.
2. **Timelines.** Tracks, keys, easing, markers, nesting, playback and events; seek-exact frames.
3. **Scene files** (read from Rust and C; timelines and `<scene>` in pages are left). The format, its diagnostics, `<scene>` in pages, and a broadcast-style sample with a lower
   third and a scoreboard that animate in, made as a file alone.
4. **The size unit, line modes and trim.**
5. **New shapes:** cone and torus as solids, then quads, triangles, polygons and 3D rounded rectangles.
6. **Dashes, per-point colors, disc gradients and blending.**
7. **Text by letter and alpha export.**
8. **Extrusion.**
9. **Meshes:** the mesh primitive, in 2D and in 3D views, with its depth and its triangle budget. (Done in 3D views, with
   colors at each vertex and no textures; textures and 2D meshes are left.)
10. **glTF models** read into scene nodes, their animations into tracks, and a 3D map sample that loads one.

Each step is a release, with its diagnostics, its rows in the element tables (for the file format) and the guide.

## Questions, and what settled them

- **The file format is markup,** not JSON. Read with the page's own parser, a scene gets a line and column for each
  mistake and "did you mean" for a misspelled name with no new code; Ruin's JSON reader keeps no positions, so every
  diagnostic would have needed that first. Text with an entity in it, comments and `fill="var(--accent)"` read as they
  do in a page, and the same scene as JSON is longer, with an array to hold the children of each node. The cost is one: a
  timeline inline in a page needs the parser's scene mode (above).
- **The CSS style source waits for a sample that wants it.** Materials, classes with no meaning yet and `var()` have
  covered every sample so far, a file's included, and the styles layer keeps the place.
- **Solids are triangles too.** The solids that were hit per pixel are gone: [render3d.md](render3d.md) draws them and meshes
  as triangles into one depth buffer a view, on the GPU and the CPU.

Still open: whether a timeline belongs to its scene file or can drive several, and whether a glTF model's node names
become the scene's names or live under the model's.
