# Pages in a 3D world

A page can stand in a game's world: a shop's screen on a wall, a counter on a rifle, a hologram around a console. Ruin
draws it straight into the scene's frame, with no texture of the page between. So its text is as sharp as the screen is,
from any distance and any side, what the page lifts off itself stands off it, and what's in front of it hides it.

- In [Unreal](../examples/unreal/README.md#pages-in-the-world), `URuinPanelComponent` does all of this.
- In [Unity](../examples/unity/README.md#pages-in-the-world), `RuinPanel` does, in every render pipeline.
- In [Bevy](../examples/bevy/README.md#pages-in-the-world), a `RuinPanel` beside the page does.
- In [Godot](../examples/godot/README.md#pages-in-the-world), a `RuinPanel3D` around the page's view does.
- In [Lumina](../examples/lumina/README.md#a-page-in-a-world), `FRuinWorldPanel` does, from a render callback.
- With wgpu, `Renderer::render_in_world` draws a page into your scene ([below](#with-wgpu)).
- In a renderer of your own, Ruin's shaders do the math ([below](#in-your-own-renderer)).

## Writing a page for the world

It's a page like any other, with three things more to use.

**Layers with depth.** In `-ruin-spatial: page`, what `translate` or `translateZ` lifts stands that far off the panel, a
CSS pixel for a CSS pixel, and moves against what's behind it as the camera does.

```css
:root { -ruin-spatial: page; }
.price { translate: 0 0 24px; }
```

It does nothing on a page that isn't in a world, so the same page can be shown flat. The property is `spatial` from the
draft of [CSS Spatial Layout](https://www.w3.org/TR/css-spatial-1/), with Ruin's prefix as no browser has it.

What's lifted inside something lifted stands off that. Inside something turned in 3D it needs what CSS always needs, a
`transform-style: preserve-3d` on what's turned. A `perspective` on a parent lets 3D through as well. In the world the
camera is the only eye, so how long the `perspective` is, and where its origin is, make no difference there. A widget
that's turned in 3D stands turned.

An element with a `perspective` also holds the absolute and fixed boxes in it, so `inset: 0` fills that element, not the
page. Give a `body` that has one the page's height (`height: 100vh`), or it's only as high as what's in its flow.
`-ruin-spatial` holds none.

A `filter`, an `opacity` under 1, a clip path or a mask flattens what's in its element, as CSS says. When a layer needs
one and has layers of its own, put it on an element beside them, not around them.

**A bent panel.** `:root { -ruin-host-bend: y 40deg }` bends the panel around its reader, and less than 0 bulges it toward
them. There are three ways to bend it:

- `y`, about the upright axis: its sides come toward the reader, as a curved monitor's do. It's the one to read text on.
- `x`, about the axis from side to side: its top and bottom come toward the reader, as a dashboard's or a drum's do.
- `dome`, both ways, as part of a ball: the inside of a helmet, or a globe with less than 0. The longer side goes as far
  around as the angle says, 180 degrees at most.

`y` and `x` only roll the page up, so all on it keeps its size. No flat page fits a ball: on a dome, distances from the
middle hold, and what's across from it gets narrower toward the edges, by a tenth where the page is 45 degrees around
from its middle and by a third at 90. So keep what has to be read near the middle.

It transitions and animates, so a page can unroll as it opens, from flat to any of them. From one way to another it
changes halfway, so go through `y 0deg`. `auto`, where it starts, leaves the bend to the game. `Document::host_bend` has
it. Layers bend too, each at its own distance.

**Things behind the page.** A `backdrop-filter` blurs the scene behind the panel, and a `mix-blend-mode` blends with it.

## With wgpu

```rust
doc.set_in_world(true);                       // once: the page is going to be in a scene

let pipelines = WorldPipelines::new(&renderer, wgpu::TextureFormat::Rgba16Float);   // once, for the scene's format, as the game loads

// Each frame, after the scene and before bloom and the tonemapper:
renderer.prepare(&device, &queue, &list, doc.engine_mut());
let depth = SceneDepth::reversed([0.0, 0.0, width, height], near);
let mut view = WorldView::new(panel_to_clip, [0.0, 0.0, width, height], page_size, depth);
view.bend = doc.host_bend().unwrap_or_default();
renderer.render_in_world(&mut encoder, &pipelines, WorldScene { color: &hdr, depth: &depth_view }, &view);
```

`panel_to_clip` goes from the panel's own space to the camera's clip space. The panel's space is the page's pixels from
its middle: x right, y down, and z out of the page toward its reader. So it's the camera's matrix, times the panel's
place, times a scale from pixels to your units.

`WorldView` has the rest: how bright the page is, how much of its text shows through what hides it (`ghost`), scan lines,
how it's seen from behind, and a mark where the player points. A page that several cameras see is prepared once and drawn
for each.

`cargo run --release -p ruin --features wgpu --example gpu_world` draws a page in a small scene, and `--page` one of
yours.

`WorldPipelines::new` leaves out one big shader, which only a clip path with curved sides needs, and compiles it when a
page first has one. `WorldPipelines::compile_all` does that as the game loads instead.

## In your own renderer

A panel is the page's root pass, drawn with a different shader into a different target. Everything else a backend does
([engines.md](engines.md)) stays as it is: the records, the atlases, and the passes that a blur or a mask draws first.

1. Tell the page: `Document::set_in_world(true)`.
2. Compile `ruin::render::WORLD_CORE` after the paint shader's math, or `ruin_world.hlsl` after `ruin_paint.hlsl` with
   `RUIN_LINEAR_BLEND` defined as 1. Its bindings define `ruin_xform_record` and `ruin_clip_record` where the paint
   shader's have `ruin_xform` and `ruin_clip`, and two more: `ruin_world`, the uniform, and `ruin_world_depths`, how far
   away the scene is at four texels. `world_wgpu.wgsl` shows them all.
3. Fill the uniform with `WorldView::record`. It's `None` when there's nothing to see.
4. Draw the root pass's items with `ruin_world_vertex` and `ruin_world_fragment`, into the scene's linear light, blending
   premultiplied (one, one minus the source's alpha), with no depth test and no culling: the shader compares each pixel
   with the scene's depth itself, which keeps edges smooth. `RenderCore::world_runs` cuts the items into runs, each with
   a smaller shader that draws it. Make a pipeline of each: most of a page goes to `ruin_world_plain_fragment`, which
   costs about half of what the whole one does, and to `ruin_world_plain_gradients_fragment`. `ruin_world_fragment`,
   which draws anything, takes a driver as long to compile as all the others do, and only what's in a clip path with
   curved sides needs it: compile it when a run first asks for it.
5. For a backdrop, `RenderCore::backdrop_in_world` says which pass gets a copy of the scene and which transform it's seen
   through. `ruin_world_backdrop_pixel` finds the scene's pixel for each of the copy's, and
   `ruin_world_backdrop_color` makes its light a page's color.

## How it's drawn

There's no bent or tilted mesh. The vertex stage places each box of the page where the panel stands, a little roomier
than it is. Then each pixel looks for itself: its ray from the camera meets the layer's plane, or for a bent panel the
cylinder or ball that the layer lies on, and the page is drawn there as on the flat plane that touches it. So a letter's edge is
worked out for the screen's own pixels, on a bend as off it. When the camera moves, one small uniform changes, and none
of the page is sent again.

An emoji is a picture, drawn once at 256 pixels to the em and kept with each smaller size of it. A pixel reads the sizes
nearest to how big it sees the emoji, several times across for one seen from the side. So it's sharp until it's seen bigger
than that, and doesn't shimmer far away. Other pictures are made for the page's own resolution.

Blurs, filters, masks and faded groups are drawn flat into textures first, as on any page, and those stand in the world.
They're as sharp as the page's own resolution, not the screen's.

## What it costs

The work is for each pixel of the screen that the page covers, and for each thing on it that covers the pixel. A texture
costs the same however many of the screen's pixels it's shown on. So up to about 1080p drawing straight into the world is
the cheaper way as well as the sharper one. On a 4K screen with a panel that fills it, the texture is cheaper, and blurry
in comparison: one as sharp would have to grow as the screen did.

## What it doesn't do yet

- A camera with no perspective sees nothing of the page.
- The pointer finds what's under it on the panel itself. A widget lifted far off it is seen a little to the side of where
  it's clicked.
- The CPU renderer draws the page flat.
- A saved capture of a page doesn't say that it was in a world.
- A bend is the whole panel's. To bend one card or dial by itself there's a proposal for CSS,
  [`bend()`](https://github.com/w3c/csswg-drafts/issues/6293), that Ruin would follow rather than make up a name. It's
  still being discussed. The shader would meet the ray with the element's own cylinder, in the element's own space, so
  the element's letters would bend with it.
