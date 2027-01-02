# Ruin in a foreign engine

How an engine with its own renderer draws Ruin, and what integrating it into one taught us. The worked example
is [examples/lumina](../examples/lumina): Lumina is C++23 on Vulkan, its shaders are Slang, and its RHI has no
vertex buffers or descriptor sets. Every draw gets one root pointer through a push constant, and every texture is
a slot in one bindless heap. That's the far end from wgpu, which Ruin's own backend uses. If Ruin fits Lumina,
it fits most engines.

## The shape of it

Ruin's C API (`ruin.h`) splits the work like this:

- **Ruin owns:** markup, style, layout, text, input, animation clocks, and the draw data: nine buffers of
  records, a mask atlas, an atlas of small images, a texture for each bigger picture, the sizes of the layer targets, and
  the list of passes and their items.
- **The engine owns:** every GPU object. Each frame it copies the writes Ruin lists into its buffers and
  textures, then draws the passes with Ruin's paint shader, in its own render passes, between its own.

Lumina's backend, [`RuinBackend.h`](../examples/lumina/Source/RuinBackend.h), uploads Ruin's buffers, manages targets and
replays paint, effect and host-canvas draws. The `RuinDemo` program around it has the demo's scene, input, the density
query and a self-test against Ruin's CPU renderer. [`World`](../examples/lumina/README.md#a-page-in-a-world) uses the same
backend for a page that stands in a 3D scene ([world.md](world.md)).
Its shader is Ruin's own paint math, from the C API, with 80 lines of Slang that bind it.

### From C# and Unity

The same API is there for C#: `cargo run -p ruin-capi-gen` writes P/Invoke bindings of everything in `ruin.h`,
`crates/ruin-capi/bindings/csharp/Ruin.g.cs`, beside the header, and a type for an element of a page, and CI tests them against
the library. See
[csharp.md](csharp.md), and [examples/unity](../examples/unity/README.md) for a Unity component that shows a page.
There's [Lua](lua.md) too, [Python](python.md) for apps, and [a JSON description](other-languages.md) to make a wrapper for any other language from.

## The four steps, in an engine's terms

1. **Size.** Make each buffer at least `ruin_core_capacity` bytes. A grown buffer is written again whole, so the
   old one can be freed: in Lumina, `RHI::Retire` then `RHI::Malloc(GPUOnly)`. Make the atlas
   a 2D array of `ruin_core_atlas_layers` layers, each `ruin_core_atlas_size` square (R8 unorm), and the image atlas
   `ruin_core_image_atlas_size` square (RGBA8 unorm, no array). Clear a new atlas to zero: wgpu zero-fills new
   textures, but Vulkan, D3D12 and Metal don't. The atlas grows a layer at a time: when there are more layers of the
   size it had, copy the old texture's into the new one's first, as the core sends only what's new. A new size, or
   fewer layers, starts empty.

   Only pictures of 64 texels or less a side share the image atlas. Any other has a texture of its own: free those
   `ruin_core_texture_drops` names once the GPU is done with them, then make one for each of `ruin_core_texture_writes`, of
   its size and format, and fill it with its pixels. Keep them by their ids. A write with a `key` is one of the engine's own
   textures ([below](#engine-textures-as-images)). When the GPU reads BC1 to BC7, say so with
   `ruin_core_set_reads_blocks`, and DDS and KTX2 files of them stay compressed there, an eighth or a quarter of the size.
   BC6H is the kind with no colors below 0.
2. **Copy.** Copy the buffer writes, the atlas writes (each into its `layer`) and the image writes, then call
   `ruin_core_clear_writes`.
   With frames in flight, the GPU may still be reading last frame's records, so stage the bytes and copy them on
   the GPU timeline (Lumina: one transient block plus `CmdMemcpyBatch` and `CmdCopyMemoryToTexture`). Don't
   write into memory a frame in flight is drawing from.
3. **Targets.** Keep a texture of each `ruin_core_targets` size: RGBA8 unorm, sampled and renderable.
4. **Draw.** Draw the targets from last to first, then the root. In each, draw the passes whose `target` it is,
   from last to first (pass 0 is the root's only pass). Each drawn pass begins by opening the target, which
   clears it the first time, even when its only item is a canvas the host draws. Within a pass, draw its items
   in order.

A pass's globals are the 32 bytes at `globals_offset` in `RUIN_BUFFER_GLOBALS`. In wgpu that's a dynamic offset.
In a pointer-based engine it's the buffer's address plus the offset. An instance draw is four vertices as a
triangle strip with `instanceCount = end - first` and `firstInstance = first`. Better, draw `RUIN_RING_VERTICES`
(10) from `firstVertex = RUIN_RING_FIRST_VERTEX` (4): the same pixels, but borders and box shadows are drawn as a
ring around their inside, which they leave untouched, so a big panel's border or shadow doesn't shade the whole
panel. The shader indexes records by
instance index, so the engine's instance index has to include `firstInstance`: `SV_VulkanInstanceID` in Slang,
`instance_index` in WGSL, `[[instance_id]]` plus base instance in Metal. D3D12's `SV_InstanceID` doesn't
include it, so pass `first` in a root constant there.

### Checking what you draw

Ruin's CPU renderer is the reference: draw a page with yours, read the pixels back, and compare them with
`ruin_document_render_cpu`'s of the same frame.

```c
RuinImage cpu;
ruin_document_render_cpu(doc, &cpu);
RuinComparison c;
ruin_image_compare(&cpu, pixels, len, width, height, RUIN_PIXELS_RGBA_PREMULTIPLIED, &c);
ruin_image_free(&cpu);
if (!c.matches) printf("%llu pixels are off, the worst at %u, %u\n", (unsigned long long)c.off, c.x, c.y);
```

Pixels are compared as they reach the screen, over black and over white. A difference of up to 3 in 255 is rounding, and one
pixel in a thousand may differ by more, as edges fall a little differently on each GPU. Ruin's own renderer is held to that,
and so are the ones for Unreal, Unity, Godot and Lumina. A frame that's blank where the CPU drew something never passes.
In C# it's `Drawing.Compare`.

From Rust, `ruin::test::Drawing` does the same and saves pictures of both and of the difference, and `ruin::test::PAGES` has pages to
try: every kind of thing Ruin draws, filters, backdrops, a page changed step by step, which finds a patch gone wrong, and one
whose atlas grows. Godot's and Unreal's self-tests walk them.

### When the GPU is lost

A driver that crashes, updates or is reset takes the device with it, and what Ruin's core sent is gone. If the engine
gets a new device, the page is as it was, as it was never on the GPU: only the core is out of date, as it sends what
changed. Free it, make another with `ruin_core_new`, whose first `ruin_core_update` sends the whole page (with frames handed
between threads, ask for a full one), make the buffers and textures anew as in step 1, and bind the engine's textures
that the page shows again. In Rust, make a new `ruin::gpu::Renderer`.

Until there's a device, `ruin_document_render_cpu` draws the page on the CPU, for an engine that has a way to show it.
Ruin's own window does both by itself, and so does the web playground. The Unity package makes a new painter when Unity has lost the
old one's buffers, and `bevy_ruin` draws again after Bevy has made a new device. Unreal ends the game when it loses the
GPU, and Godot doesn't make a new device, so there's nothing for a page to come back to there.

## The shader

Each of Ruin's two shaders (paint and effects) is its math and its bindings. The math reads every record
through a function it declares and leaves undefined:

| Accessor | Reads |
|---|---|
| `ruin_globals()` | the pass's `RuinGlobals`, 32 bytes at `globals_offset` in `RUIN_BUFFER_GLOBALS` |
| `ruin_clip(i)`, `ruin_stop(i)`, `ruin_xform(i)`, `ruin_cold(i)` | record `i` of the clip, stop, transform and cold buffers |
| `ruin_atlas(p)`, `ruin_image(p, source)` | the red of the mask atlas at (`p.x`, `p.y & 4095`) in layer `p.y >> 12`, and texel `p` of the image atlas when `source` is 0, else of the picture the draw has bound. With a selector for each instance, `source` is what you wrote to it |
| `ruin_picture(p, source)` | the same picture at `p`, in texels, blended between the four around: one linear sample, clamped, where `source` isn't 0. HLSL has it already, made of `ruin_image`: define `RUIN_PICTURE` and your own to sample once, which draws big pictures faster. WGSL bindings define it |
| `ruin_layer(p, source)`, `ruin_mask_layer(p)` | texel `p` of the selected layer and per-draw mask textures; uniform bindings ignore `source` |
| `ruin_linear_blend()` | nothing: a constant that says whether the target blends in linear light. HLSL has it already, false unless `RUIN_LINEAR_BLEND` is defined as 1; WGSL bindings define it |

A core that keeps [colors past white](hdr.md) (`ruin_core_set_keeps_light`) has one accessor more, `ruin_light(i)`: color `i`
of `ruin_core_lights`, which the reference bindings read from a texture 256 wide at `RUIN_BINDING_LIGHTS`. The HLSL
declares it, and calls it, when `RUIN_HDR` is defined as 1. For WGSL, `ruin_shader_wgsl_hdr()` and
`ruin_fx_shader_wgsl_hdr()` are whole shaders. The target and the layer textures are then float ones.

The math is entered through `ruin_vertex(vertex, instance)` and `ruin_fragment(varyings)`. The bindings define
the accessors in the engine's binding model, and add two entry points that build an `Instance` and call the math.

`ruin_fragment` draws every instance, and is big: Microsoft's FXC was still compiling it after ten minutes. The math has
smaller fragment functions beside it, `ruin_plain_fragment` (fills, text and gradients, most of a page),
`ruin_page_fragment`, `ruin_path_fragment` and `ruin_filter_fragment`, and `ruin_clipped_fragment` and
`ruin_clipped_filter_fragment` for what's in a `clip-path` that curves, which compile and run faster. To use them, make
a pipeline of each with the same vertex function and bindings, and draw a pass item's instances as the runs
`ruin_core_runs(core, first, end, &count)` cuts them into, each with the function its `shading` names. The Unity package's
[`RuinPainter.cs`](../examples/unity/Packages/com.azazel-labs.ruin/Runtime/RuinPainter.cs) draws this way.

On a Windows PC without a graphics driver, Direct3D's only adapter is WARP ("Microsoft Basic Render Driver"), the CPU
standing in for a GPU, whose shader compiler crashes on the paint shader and takes your program with it. Ruin's C API never
sees your device, so it can't tell you: look for `DXGI_ADAPTER_FLAG_SOFTWARE` in the adapter's `DXGI_ADAPTER_DESC1`, and
draw with `ruin_document_render_cpu` there. The WARP in Microsoft's NuGet package `Microsoft.Direct3D.WARP`, from 1.0.23,
compiles it: an engine that ships that one, and loads it by its full path before Direct3D starts, can draw on it.

For optional mixed-image batching, resolve `ruin_core_image_sources` into a backend-owned table indexed by
global instance index, use `ruin_core_pass_items_batched`, and write the selected image slot to the reserved
flat `Varyings.tail.z` after the vertex math. IMAGE instances it lists select their picture's texture; other IMAGE
instances and FIELD glyphs select the atlas. Enable the device's non-uniform sampled-image feature and annotate
descriptor accesses accordingly. Keep the ordinary getter and a uniform shader variant as the fallback.

A backend that blends in linear light makes its targets and layer textures of an sRGB format, or a float one, and has
`ruin_linear_blend()` return true in both shaders. The math converts each color as it's drawn, and reads layers as
linear. Images, the atlases and engine textures stay sRGB-encoded behind non-sRGB views. A root color the core gives to
clear to is sRGB, so convert it.

For images plus unmasked composites, use `ruin_core_pass_items_bindless` and resolve
`ruin_core_texture_sources` instead. An entry with `pass == RUIN_NO_PASS` supplies a picture's texture id;
otherwise resolve that pass's `target`, including late backdrop passes. LAYER, BLUR and HOST instances select
that primary texture in `tail.z`. MASKED keeps the draw's layer slot and separate mask binding; FIELD always
uses the image atlas. Annotate the layer accessor's non-uniform access too. Only contiguous global instance
ranges merge; masks, host callbacks, effects, backdrop copies and pass boundaries preserve their positions.
Preparing a late pass's selector does not permit drawing that pass early.
All three pass-item getters share scratch storage; copy an outer list before reading a nested backdrop's list.

A shader or a backend of your own has these to follow, too. `ruin.h` has each in full:

- **Bindings are linked.** Track headers carry the four border-color sides apart, and radius bindings lead to the tracks of
  single corners. Follow the linked indices: a skipped slot isn't another draw.
- **Transforms seen in perspective** (`t[3]` is 2, see `RuinXform`) hold a projective inverse. The vertex stage outputs
  homogeneous positions for their instances (`w` may be other than 1: keep the hardware's near clipping, and don't cull back
  faces), and the fragment stage takes each pixel back through the inverse. A backend that ports part of the shader must
  port this too, or draw the pages it shows without 3D transforms in perspective.
- **Fill gradients' colors** are baked into ramps after their stops (`RUIN_GRADIENT_RAMP` in `aux1[0]`). Upload the stops
  buffer as the core writes it.
- **`RUIN_LAYER_TRITONE`** is a layer composite through a tritone (a Lottie effect), whose cold record follows its matrix's.
- **The mask atlas is a texture array,** even while it has one layer: `ruin_atlas(p)` reads layer `p.y >> 12`
  (`RUIN_ATLAS_LAYER_ROWS` is 4096).
- **A picture bigger than an icon has a texture of its own.** `RuinPassItem.texture` is its id, to bind beside the image atlas
  (`RUIN_GROUP_PICTURE`) for a `RUIN_ITEM_IMAGE`; `ruin_image` reads it when `source` isn't 0. `RUIN_BINDING_PICTURE_SAMPLER`
  beside it is a linear, clamping sampler, which the shader of `ruin_shader_wgsl` reads it with. With
  `ruin_paint_bindings.hlsl`, define `RUIN_PICTURE` and bind the sampler at `s1, space2` for the same, or do neither.

When `RUIN_ABI_VERSION` changes, rebuild the header, the shaders, the C library and your backend together: the changelog's
`Breaking:` lines say what changed.

Lumina retains immutable selector allocations across invocations. It compares the complete resolved table,
including its length, and allocates a replacement when instance placement, target allocation or resolved slots change. Old
allocations retire after queued readers finish; borrowed texture slots must obey the same lifetime contract.
See [Bindless Advantage](design.md#bindless-advantage) and the Lumina example for costs and lifetime rules.
The C API hands over both parts:

- `ruin_shader_hlsl()` is the math as HLSL. naga translates it from the WGSL that the wgpu renderer runs, so the
  two can't drift. `ruin-capi-gen` writes it as `crates/ruin-capi/shaders/ruin_paint.hlsl`, and CI checks it
  with dxc (HLSL 2018 and 2021). It compiles with Slang too.
- `ruin_shader_hlsl_bindings()` binds the math as wgpu does: one register per buffer and texture. It's a
  starting point. Lumina's bindings ([RuinPaint.slang](../examples/lumina/Source/RuinPaint.slang)) fetch
  records through device addresses and a bindless heap instead, in about 80 lines.
- `ruin_shader_wgsl()` is the WGSL whole, with wgpu's bindings, and `ruin_shader_wgsl_core()` is its math alone.
- `ruin_world_shader_hlsl()` is what the math has more to draw a page straight into a 3D scene, with `ruin_world_record`
  for its uniform and `ruin_core_world_runs` for the shader that draws each run ([world.md](world.md)).
- `ruin_fx_shader_*` are the same four for the effect shader.
- `ruin_view3d_shader_wgsl()` and `ruin_view3d_shader_hlsl()` draw 3D views, whole, for an engine that draws them itself
  (`ruin_core_set_draws_3d`). One that doesn't gets each view's picture among the texture writes, drawn on the CPU and
  sent again whenever its camera moves. [`examples/backend3d`](../examples/backend3d/README.md) draws them, in 400 lines.

The vertex math gives clip space with +y up, as Direct3D, Metal and wgpu take it. Vulkan's has +y down, so
negate y in the entry point (the reference bindings do when `RUIN_CLIP_Y_DOWN` is defined), or flip the
viewport.

## Building and reading the page

### C API coverage

| Area | Available to C and C++ |
|---|---|
| Markup | HTML/CSS loading, named style sheets, diagnostics, live-reload state transfer, images and fonts |
| Tree and values | Create, insert, clone, template, move and remove nodes; traverse; read attributes/text; edit live field values |
| Reactive markup | `RuinModel`: values, records and lists, text/attribute/class/field bindings, two-way events, the host's functions and handlers, typed named translation arguments and locale invalidation ([binding.md](binding.md)) |
| Interaction | Pointer, wheel, key, gamepad, IME, focus domains, control state, event and animation logs, hit tests and scrolling |
| Immediate mode | `RuinIm` and scoped `RuinUi` callbacks: text, buttons, checkboxes, radio/toggle, sliders, text/search fields, numeric/vector/color fields, lists, tables, logs, menus, trees, layouts and markup islands |
| Rendering | Incremental core uploads and passes, CPU images, shaders and host canvases, including rounded-layer compositing |
| Accessibility | The tree a screen reader reads, what changed in it, live regions' announcements, and the reader's actions ([Screen readers](#screen-readers)), or lines for [a voice of the game's own](#a-voice-of-the-games-own) |
| Effects | Register custom C/C++ callbacks with typed CSS inputs; emit antialiased shapes with gradients, dashes and glow; register built-in lightning |

Both front ends share one document, CSS, input and renderer. No Dear ImGui dependency is needed. Rust's typed
`Inspect` helpers, declarative widget macros and data-binding closures are not C abstractions; C hosts use
explicit widgets, markup models, node edits and event handling. Custom effects can be authored in either language.

### Immediate mode from C

Create a dedicated markup element for the immediate UI, then mount it with `ruin_im_new(doc, root)`.
Mounting takes over that element's children; the rest of the markup is preserved. A zero root takes over
the body's children. `ruin_document_set_theme` installs the shared component theme and a named flavor.

```c
static void controls(RuinUi *ui, void *data) {
    bool *enabled = (bool *)data;
    ruin_ui_checkbox(ui, RUIN_STR("Enabled"), enabled);
}

/* Once: im = ruin_im_new(doc, ruin_document_element(doc, RUIN_STR("tools"))); */
/* Each frame: send input first, build, then update the document and render core. */
ruin_im_frame(im, doc, controls, &enabled);
ruin_document_update(doc, width, height, scale);
ruin_core_update(core, doc);
```

Container functions (`ruin_ui_panel`, `window`, `modal`, `row`, `grid`, `menu`, `split_h`, etc.) invoke nested callbacks
synchronously. A builder is valid only in the callback receiving it. Inside callbacks use `ruin_ui_*`;
do not re-enter document/context/core functions on the borrowed page, retain the builder, throw an exception,
or longjmp across Rust. Values and strings are borrowed only for each call. Text fields take `RuinString`,
a growable UTF-8 buffer owned by the host, so typing cannot overflow or truncate a fixed C buffer.

`RUIN_UI_SITE(ui);` before a widget tells the inspector which line of C built it (`__FILE__`, `__LINE__`,
`__func__`); C++20 can pass `ruin_site()` for the column too. When the developer clicks that line in the
inspector, `ruin_document_inspector_take_source` returns its file, line and column after the next update, for
the engine to open in their editor. See [the inspector](inspector.md#where-code-built-a-widget).

Widget responses carry their node and clicked/changed/hovered/held/submitted flags. Labels support `##` and
`###` IDs; `ruin_ui_id` and `scope` identify changing/reordered content. Unchanged frames make no document
edits; omitted widgets disappear. `ruin_im_problems` reports duplicate IDs. A failed widget stops further
widget work in that frame and `ruin_im_frame` returns the failure. Edits already made remain; rebuild on the
next frame. A panic poisons both context and document. Recreate the context after replacing its document or
removing its root; a context is deliberately tied to the original document.

[`examples/c/immediate.c`](../examples/c/immediate.c) is an executable mixed markup/immediate-mode example,
compiled and run in C99 and C23 modes with gcc and clang in CI (older compilers spell C23 `c2x`), and
syntax-checked as C++11. The public header remains usable by all three. The
[Lumina demo](../examples/lumina/README.md) uses the same API to control host triangle AA alongside markup.

### Reactive markup and localization from C

`ruin_model_new(doc)` creates a model on the page thread. Register boolean, f64 or UTF-8 values with
`ruin_model_set`, optionally install `ruin_model_set_translator`, then bind a subtree once using
`ruin_model_bind`. Set values or call `ruin_model_locale_changed`, flush, then update the document.
For two-way fields and handlers, call `ruin_model_take_events` after input and before flush/update.
The callback receives typed named arguments and writes opaque UTF-8 output; missing and empty messages differ.
See [localization](localization.md) and [the C example](../examples/c/localization.c). Models stay on their owning
thread and reject a different document. Recreate/rebind for replacement markup or a reloaded document.
[binding.md](binding.md) has all of it, with lists, functions and handlers. Direct node setters remain available without a model.

### Retained markup from C

A C host isn't limited to markup. `ruin_document_create_element`, `ruin_document_create_text`,
`ruin_document_insert_html`, `ruin_document_move` and `ruin_document_remove` build and change the tree;
`ruin_document_template` and `ruin_document_insert_template` copy a parsed element in with no parsing, for
lists. `ruin_document_parent`, `first_child`, `next_sibling` and `tag` walk it. A `RuinNode` is a 64-bit
handle: it stays its node's while the node is in the page, and a removed node's handle fails with
`RUIN_ERROR_RANGE`, even after its slot is reused.

The page keeps what input did, to read once a frame with `ruin_document_event_count` and `ruin_document_event` instead of
acting on each `RuinResponse`:

```c
for (size_t i = 0; i < ruin_document_event_count(doc); i++) {
    RuinEvent e;
    if (!ruin_document_event(doc, i, &e, sizeof e)) continue; /* its size, as a later release may add to it */
    if (e.kind == RUIN_EVENT_ACTIVATED && ruin_str_is(e.id, "buy")) buy(e.mods & RUIN_MOD_SHIFT ? 10 : 1);
}
```

`ruin_document_animation_event` gives where keyframe animations got to. For typing, `ruin_document_text_input`
says which field is being edited, where its caret is and what keyboard it wants (for a system keyboard or an
input method's candidate window; `ruin_document_input_hints` gives any player's, and docs/guide.md maps the
modes to Steam, Xbox, iOS and Android keyboard types), `ruin_document_compose` shows an input method's
composition, and `ruin_document_commit_text` takes a console's text prompt or what a phone's keyboard typed.
`ruin_document_set_keyboard_mode` gives a user Ruin's own on-screen keyboard instead (`RUIN_KEYBOARD_ON_SCREEN`), which a
gamepad types on, as suits a console. `ruin_document_set_pad` says which gamepad a user has (`ruin_pad_identify` tells its
kind from its USB ids or name), for [the pictures of its buttons](input.md#pictures-of-the-buttons), and
`ruin_document_playing_with` whether they play with it or the keyboard and mouse. For split-screen UI (elements with
a `player` attribute), `ruin_document_set_player_input` chooses what other players' mouse, touch and keyboard may
do there (`RUIN_PLAYER_INPUT_SHARED`, `_FOLLOW` or `_OWNER`), `ruin_document_acting_as` and
`ruin_document_set_acting_as` read and set whom a user's input plays as, and `ruin_document_player_of` says whose
an element is. `ruin_document_add_font` adds a face from memory, and `ruin_document_cursor` names the
mouse pointer to show.

To see where a frame's time goes, `ruin_document_set_update_timing` has each update time its stages, and
`ruin_document_update_timings` fills a `RuinUpdateTimings` with the last one's style, animate, layout, paint and
other nanoseconds. They all run on the thread that calls `ruin_document_update`; what the renderer does after, the
host times itself. It's always built in and off until turned on.

To see why, capture a frame: `ruin_document_capture_next_frame` has the next update record what it touched, and
`ruin_document_save_frame_capture(doc, path)` after it writes the frame to a `.ruincap` file, by value (its
list, the elements it draws for, what the update did and why, every draw in order). `ruin capture frame.ruincap`
prints what it cost and the findings, and replays it draw by draw; see [inspection](inspector.md#why-a-frame-cost-what-it-did).

### Custom effects from C and C++

`ruin_document_register_effect` registers a name, typed parameters, a reach callback and a paint callback.
An element styled `effect: orbit` invokes the effect registered as `orbit`; a parameter called `speed` reads
`--orbit-speed`. Number, CSS length and color inputs support cascading and transitions, with defaults copied
from registration. Inputs arrive in registration order. Colors are straight-alpha RGBA8, red in the low byte.

Hosts can set inputs directly with `ruin_document_set_effect_input(doc, node, effect, param, kind, value)`.
Kinds must match registration; lengths are CSS pixels and nonfinite numbers fail without changing the input.
An override is local to the element, takes precedence over CSS and its transition, and repaints without
restyling or layout. `ruin_document_clear_effect_input` restores the current CSS input, including a running
transition. Rust uses `Document::set_effect_input` with `Value` or `None`. No-op writes do no work. Replacing
or removing a registration clears its overrides; live reload carries compatible inputs to matching elements.

The reach callback declares how far beyond the element's border box the effect may draw, including glow.
The paint callback receives the box, corner radii, time, stable element seed and resolved inputs. It emits
lines, tapered polylines, discs, rings, arcs, pies and rounded rectangles through `ruin_fx_*`. Those shapes
use Ruin's shared CPU/GPU math, with analytic AA, optional feather, gradients, dashes, glow and additive light.
Coordinates are page CSS pixels: add the frame's rectangle origin to local coordinates. The render core
handles target scale, placement, clipping and layers. `ruin_document_register_lightning` also exposes Ruin's
built-in lightning, configured through its CSS parameters.

Callbacks must be deterministic and safe to call concurrently from any thread. They may run more than once
per displayed frame, including CPU rendering. Paint may call `ruin_fx_*`; callbacks must not re-enter a
document or core, retain borrowed frame/builder/input pointers, throw C++ exceptions or longjmp through Rust.
A failed shape, failed paint callback or invalid reach poisons the invoking handle with `RUIN_ERROR_PANIC`.

Registration copies parameter names/defaults and takes ownership of host data on success. Its optional release
callback runs once after the last referencing document or frame lets go, possibly on another thread.
Replacing or unregistering an effect does not invalidate old frames. `ruin_document_keep_state_from` shares
registrations into the replacement page; it replaces any registrations already there. Without a release
callback, keep host data alive until all referencing documents and cores have been freed.

[`examples/c/effects.c`](../examples/c/effects.c) is a standalone C99 example tested in CI.
[`CustomEffect.h`](../examples/lumina/Source/CustomEffect.h) is the Lumina demo's C++ effect, exercising all the
shape functions, typed CSS parameters, animation and a filtered opacity layer.

For CPU thumbnails or comparisons involving additive light, use `ruin_document_render_cpu_over` with an
opaque background. It composes the background before drawing; exporting onto transparent straight-alpha
RGBA8 first loses light brighter than alpha, which cannot be recovered by compositing that image later.

Lumina compiles `ruin_fx_shader_hlsl()` with [`RuinFx.slang`](../examples/lumina/Source/RuinFx.slang).
For each `RUIN_ITEM_EFFECT`, it reads `ruin_core_effect_place`, binds the effect records and that placement's
uniform offset, sets its scissor, then draws six vertices per instance as a triangle list. It restores the
paint pipeline and pass scissor afterwards. The self-test requires root and layered effect draws and compares
their pixels with the CPU renderer. CSS filters use the paint pipeline; they are separate from registered effects.

[Unreal's Rust adapter](../examples/unreal/README.md#custom-effects) also draws registered effects through the
shared generated shader. Its sample registers an `Effect` implementation for each page, with typed CSS/host
inputs. Draw records and placements are copied into the render-thread frame; the render graph keeps effects in
painter order with paint, layer composition and backdrop capture. The game draws `<canvas>` elements there too
([Native canvas drawing](../examples/unreal/README.md#native-canvas-drawing)).

### Custom layouts

An element styled `display: -ruin-layout(name)` has its children placed by a layout the host defines:
`ruin_document_define_layout` takes the layout's parameters (read from the element's `--name-<param>`), its
item parameters (read from each child's), and a callback. The callback gets the items and the room the box has
(its content size where that's known, NaN where the callback's answer sets it), measures items with
`ruin_layout_items_measure`, places each with `ruin_layout_items_place` relative to the content box, and writes
the content's size. It can run more than once a frame, on any thread, so it follows the effect callbacks' rules:
deterministic, thread-safe, no re-entering the document. A failed call on the items, or a failed callback,
poisons the document with `RUIN_ERROR_PANIC`. `ruin_document_define_radial_layout` defines Ruin's own radial
layout, items evenly around a circle, under any name. A page naming a layout that isn't defined gets an
`undefined-layout` warning and lays the element out as `flow-root`.
[`examples/c/layouts.c`](../examples/c/layouts.c) defines both, and is tested in CI.

### Controls the engine draws

An element styled `appearance: host(name)` is drawn by the engine, in its world with its own renderer, once the host claims
the name with `ruin_document_claim_look`. The page keeps everything but the picture: layout, value, states, focus, keys and
gamepad, events, bindings and accessibility. [The guide](guide.md#controls-your-app-draws) says what each side does. In C:

1. After `ruin_document_update`, call `ruin_document_take_look_change` until it returns false. Each `RuinControl` has the
   node, its look, its value from 0 to 1 (-1 for none), its `RUIN_CONTROL_*` states and its box. `RUIN_LOOK_GONE` says to
   take the mesh away. `ruin_document_custom_number` and `ruin_document_custom_color` read its custom properties, part way
   through their transitions: `--lit` becomes a material's parameter.
2. When the engine's own trace hits the control, turn the ray into a fraction with `ruin_control_track_at` (a line, an arc
   about a hinge, a flat pad; or use what the hit says), and send it with `ruin_document_point_on` in place of the
   `ruin_document_pointer_*` calls. Send a held control's moves with its own node until the button comes up.
3. When the camera or the control moves, say where it's seen with `ruin_document_place_control`, for the arrow keys, boxes
   anchored to it and screen readers.

A look nobody claims is drawn by Ruin as any other control, with an `undrawn-look` warning that names it. The claims carry over
to a page that replaces this one with `ruin_document_keep_state_from`. [`examples/c/looks.c`](../examples/c/looks.c) pulls a
lever, clicks a button and reads a gauge, and is tested in CI.

In Unreal, `URuinControlComponent` does all of it from an actor's meshes: [Controls the game draws](../examples/unreal/README.md#controls-the-game-draws).

### A page's shapes

`ruin_document_shapes` lists what the page drew in its last update as shapes: each letter, box, border and vector path, with its
element, its place and its color at that moment of a transition. `ruin_document_shape_outline` has the curves around one. An
engine makes meshes, particles or splines of them that follow the page ([the guide](guide.md#a-pages-shapes) says what's in
them):

```c
size_t count;
const RuinShape *shapes = ruin_document_shapes(doc, &count);
for (size_t i = 0; i < count; i++) {
    // Shapes with the same key have the same outline: make a letter's mesh once, and move it each frame.
    Mesh *mesh = find_mesh(shapes[i].key);
    RuinShapeOutline outline;
    if (!mesh && ruin_document_shape_outline(doc, i, &outline) == RUIN_OK)
        mesh = make_mesh(shapes[i].key, &outline);
    draw_mesh(mesh, shapes[i].to_target, shapes[i].color);
}
```

`ruin_shape_outline_solid` gives such an outline thickness: the corners and triangles of a front, a back and the sides between
them, with the front's edge sloped by as much as you say so that it catches the light. It takes up to a few milliseconds for
a hundred curves and longer for more, and needs no document, so copy the outline and call it on a thread that no frame waits
for. An outline with far more in it than a letter or an icon, such as a line that crosses itself thousands of times,
has no triangles.

### Screen readers

A page drawn into a texture says nothing to a screen reader. Hand it the page's accessibility tree through your engine, or
speak it with a voice of your own. While a reader is on:

1. After each `ruin_document_update`, call `ruin_document_access_update` with the user. Its `RuinAccessUpdate` says how
   many nodes changed and went, and how many announcements there are. The first call has every node; when nothing changed
   the tree isn't built again.
2. `ruin_document_access_changed` gives the nodes that are new or differ, as indexes into `ruin_document_access_nodes`, and
   `ruin_document_access_removed` those that went. Each `RuinAccessNode` has its `role` (`RUIN_ROLE_*`), name, description,
   value, states, range, language, the box it's drawn in and the actions it takes. A node keeps its id while it lives, so your
   engine's object for it stays the same one. Move the boxes to where you draw the page. `ruin_document_access_controls` says
   which nodes change which others (`aria-controls`, and a select's open list).
3. `ruin_document_access_announcements` is what live regions say (`aria-live`, `role="status"`...). Pass each on to the
   platform's announcement, unless the platform follows live regions by itself.
4. What the reader asks for goes to `ruin_document_access_action`: a click, the focus, a slider's step, a field's value.
   The page's events have it as they do a user's own.
5. Call `ruin_document_access_stop` when the reader is off.

What the engines have to hand it to:

| | |
|---|---|
| Unity 6.3 | An [`AccessibilityHierarchy`](https://docs.unity.com/en-us/engine/6000.3/manual/accessibility/module-intro) with an `AccessibilityNode` for each node worth a stop, while `AssistiveSupport` says a reader is on: Narrator, VoiceOver and TalkBack. `invoked`, `incremented` and `decremented` are actions. [The sample](../examples/unity/README.md#screen-readers) does it, from C# |
| Godot 4.5 | [`AccessibilityServer`](https://docs.godotengine.org/en/latest/classes/class_accessibilityserver.html) (`DisplayServer.accessibility_*` before 4.7), with elements under the `Control`'s own. [The sample](../examples/godot/README.md#screen-readers) does it, from Rust |
| Unreal | An `FSlateAccessibleWidget` for each node worth a stop, each of a Slate widget that draws nothing ([experimental](https://dev.epicgames.com/documentation/en-us/unreal-engine/supporting-screen-readers-in-unreal-engine): NVDA and JAWS on Windows, VoiceOver on iOS). [The plugin](../examples/unreal/README.md#screen-readers) does it, from C++ |
| Bevy | An entity with an `AccessibilityNode` for each node, under the page's. [`bevy_ruin`](../examples/bevy/README.md#screen-readers) does it, with the older AccessKit that Bevy has |
| Rust hosts | `AccessTree::to_accesskit` with an AccessKit adapter for the window |

Unity's readers step from node to node, with no structure between, so the sample's
[`PageReader.cs`](../examples/unity/Packages/com.azazel-labs.ruin/Runtime/PageReader.cs) gives them less than the whole tree: a
line of text once, whatever is bold in it, and a group only when it has a name. For an engine whose readers work that way too,
it's the one to start from. The Unreal and macroquad samples don't hand it on yet.

### A voice of the game's own

No screen reader reads a game on a console, some engines don't hand a page to one, and many who could use one have none on.
A narrator says what a screen reader would, as lines of text. What speaks them is yours: the engine's speech, the console's,
or a service's.

1. Make one with `ruin_narrator_new`, for each player who listens.
2. After each `ruin_document_update`, call `ruin_narrator_update` with the document and the user. It gives the lines there are
   to say since the last call, most often none: what the focus came to ("Sound, group, Music, slider, 70"), what the player
   changed ("75", "checked"), the letters they typed, and what the page announces (`aria-live`, `role="alert"`).
3. Say each `RuinSpoken`'s `text`. One whose `interrupts` is true cuts off what's being said, as the player has moved on; the
   others wait for it to end. Its `language` is the page's `lang` there, to pick a voice by.
4. Give the player two buttons, if you have them free: `ruin_narrator_read_focus` says again where they are, and
   `ruin_narrator_read_page` reads the whole page. `ruin_narrator_set_follows_pointer` says what the mouse or a finger is on too.
5. In another language, give it that language's words for its own, such as "button" and "checked", with
   `ruin_narrator_set_word`. `ruin_narrator_words` lists them.

A password's letters are never said. In Rust it's `ruin::Narrator`, and in C# [`Narrator`](csharp.md#a-voice-for-the-page).
Let the player turn it on before anything has to be read, such as with a button that a voice names at the first start.

### Engine textures as images

`ruin_document_set_image_texture` associates an image address with a nonzero 64-bit host key and dimensions.
Markup can use it in `<img src="engine://preview">`, backgrounds, sprite fragments and nine-slice borders.
`ruin_core_texture_writes` gives the key with the id the core draws it by, as it does for any picture with a texture of
its own, and `RUIN_ITEM_IMAGE` gives the id and an instance range. Bind the engine's texture itself, at the write's mip `level`, and draw the range.
All existing image sampling, tinting, clipping, transforms and layer composition still apply.

The host owns the texture and synchronizes writes before Ruin samples it. Supply a single-sample 2D texture
of the declared size; resolve MSAA first. Its colors are premultiplied and sRGB-encoded, read through a non-sRGB view, unless
`ruin_document_set_image_texture_as` says otherwise: straight alpha (`RUIN_TEXTURE_STRAIGHT`), linear light, as an sRGB or a
float format gives (`RUIN_TEXTURE_LINEAR`), alpha that means nothing, as in many render targets (`RUIN_TEXTURE_OPAQUE`), and
how many mip levels it has, of which Ruin draws from the one nearest the size it's shown at. The shader converts, so nothing is copied. Do not
sample the current render target. Contents can change each frame without a document update, atlas copy or
GPU readback. Resize by replacing the image source and backend binding together. Missing keys must produce
a backend diagnostic. Optional RGBA8 reference pixels support CPU rendering; otherwise CPU output is
transparent. Changes to an external image command and
structural splices involving external images rebuild GPU draw data; transform-only patches still work.

Rust constructs `Image::external` or adds a key to a CPU reference with `Image::with_texture`, and says how its texels are
read with `Image::with_texels`; `ruin::gpu::texture_image` makes the image a wgpu texture needs. wgpu's
`Renderer::set_texture` binds the key and retains the texture handle; removing a binding restores the CPU
reference. Lumina uses a key-to-bindless-slot map and demonstrates an animated render target inside markup.
For a wgpu resize, register the new texture under a new key, replace the image source with that key and size,
prepare the updated document, then remove the old binding. This keeps in-flight frames on their old texture.

The engine plugins do all of it, given a name and a texture:

| | |
|---|---|
| Unreal | `SetImageTexture(Src, Texture)` on a view or widget: a `UTexture2D` or a render target |
| Unity | `RuinOverlay.SetImageTexture(src, texture)`: any 2D `Texture`, a `RenderTexture` among them |
| Godot | `set_image_texture(src, texture)`: any `Texture2D`, a `ViewportTexture` among them |
| Bevy | `RuinPage::set_image(src, handle)`: a `Handle<Image>`, a camera's target among them |

## What the player set in their system

Someone whom moving things make ill says so once, in their system, and expects every program to hear of it. A page hears
as it would in a browser: `@media (prefers-reduced-motion: reduce)`, `@media (prefers-contrast: more)`, the text size in
`env(preferred-text-scale)`, and the system's accent color as `AccentColor`. Call `ruin_document_follow_user_settings(doc)`
before each update, or `Document::follow_user_settings` with the feature `settings`. It asks the system once a second, for
all your pages together, and leaves nothing running when they're gone. The integrations here do it by themselves:

| Engine | To turn it off |
|---|---|
| Unreal | `SetFollowUserSettings(false)` on the view |
| Unity | `followUserSettings` on the `RuinOverlay` or `RuinPanel` |
| Godot | `follow_user_settings` on the `RuinView` |
| Bevy | `follow_user_settings` on the `RuinPage` |

| System | Less motion | More contrast | Text size | Accent color | Light or dark |
|---|---|---|---|---|---|
| Windows | yes | no | yes | yes | yes |
| macOS | yes | yes | no | yes | no |
| Linux, with a settings portal | yes | yes | GNOME | yes | yes |
| Phones, consoles and the rest | no | no | no | no | no |

- **Light or dark** reaches only a page with [the native style](guide.md#the-native-style), as a page whose dark look
  nobody tried would come up in half of one. Tell any other with `ruin_document_set_media_preferences`.
- **A game's own settings win.** What you set with `ruin_document_set_media_preferences`, `ruin_document_set_env_variables`
  or `ruin_document_set_system_accent` to something else than the system says stays. A game whose menu has a switch for each
  of these can turn following off and set them all itself. A console's player has only the game's settings, so offer less
  motion there yourself.
- Nothing moves less by itself: the page's CSS says what to do about it.

## What's easy to miss

- **Open each target at its start,** not at its first draw. A pass whose only item is the host's canvas never draws, and
  would show the last frame's pixels.
- **A canvas may go into a layer,** which is RGBA8 when your root may not be. `RuinHostPlace::target` says which target
  it's drawn in, 0 for your own, so pick the pipeline by it.
- **Keys and wheels:** `ruin_key_name_glfw`, `ruin_key_name_sdl` and `ruin_key_name_win32` name keys as Ruin takes them,
  `ruin_key_code_glfw`, `ruin_key_code_sdl` and `ruin_key_code_win32` say where they are, for Ctrl+C on a layout whose letters
  aren't Latin, and `ruin_document_wheel_lines` takes a wheel's notches.
- **A stick's y is down positive.** Unity, Unreal, Bevy and XInput have it up: send `-y` to `ruin_document_pad_axis`.
- **An event's node is the deepest one there,** such as the icon in a button. Its `id` is the nearest one around it, so
  `buy` for all of `<button id=buy><img ...> Buy</button>`; `ruin_document_closest_id` gives any other node's.
- **The screen's density:** `ruin_screen_density_for_window` measures it from a native window handle on Windows. Elsewhere it
  gives unknown.

## Development inspector

Build `ruin-capi` with `--features inspector` and call `ruin_document_enable_inspector(doc, true)`.
`ruin_inspector_available()` reports the build capability. User 1's **Ctrl+Shift+W** opens/closes the panel;
Escape closes it. Keep forwarding normal input to the owner document: the library routes panel input and
consumes the full picking gesture, while other users keep their own focus. The inspector shows the element
tree, attributes, computed properties, diagnostics and selection bounds. It does not edit the inspected tree.

After each owner update, independently of its returned damage:

```c
ruin_document_update(doc, width, height, scale);
RuinDocument *overlay = ruin_document_inspector(doc);
if (overlay) {
    ruin_core_update(inspector_core, overlay);
    /* Upload inspector_core and draw it over the page with separate backend resources. */
} else {
    /* Retire any inspector backend resources using the engine's normal GPU lifetime rules. */
}
```

The overlay is borrowed: never free, update, edit or send input to it. Read queries, CPU rendering and
`ruin_core_update` are allowed. Fetch it again after each owner input/update; closing destroys it and reopening
has a new document identity. The render core notices that identity, but the host must still manage its GPU
resource lifetimes. The overlay has independent fonts, atlas, damage and input state. It is not part of the
owner's display list or CPU image. Its bounds use the same viewport and pixel scale; an engine that applies an
additional whole-page translation must account for that in its overlay placement and input mapping.

When a page is loaded again, `ruin_document_keep_state_from` moves the inspector to the new document: it stays open, with
what was picked and folded, and the overlay is still the same document.

For shipping, omit the `inspector` Cargo feature. The capability query returns false and enabling fails with
`RUIN_ERROR_STATE`; no reflector or inspector widgets are linked. Cargo features are additive, so check that
another dependency does not enable `reflector`. Lumina additionally compiles out its sample adapter when built
with environment variable `RUIN_INSPECTOR=0`. See its [README](../examples/lumina/README.md).

[In a game engine](inspector.md#in-a-game-engine) says how it opens in the Bevy, Godot, macroquad, Unity and Unreal
integrations, and which builds have it.
