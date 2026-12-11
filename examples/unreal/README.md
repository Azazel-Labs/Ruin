# Sprig in Unreal

An Unreal Engine 5.8 project that shows a page written in HTML and CSS over a game. Sprig lays the page out, and
Sprig's own paint shader draws it on Unreal's GPU. The page comes from `USprigView`, a `UCLASS` written in Rust
with [Ferreal](https://github.com/Azazel-Labs/Ferreal).

The project lives outside Sprig's cargo workspace, as `bench/` does: its crate has a `[workspace]` of its own.

## Layout

- `Plugins/SprigUnreal`: the plugin, in two modules.
  - `Source/SprigRender` is plain C++ and loads at `PostConfigInit`, before the engine compiles its global
    shaders. It holds two things:
    - Sprig's paint and effect shaders as global shaders. `Shaders/Private/SprigPaint.usf` and `SprigFx.usf`
      bind the shared records as byte-address buffers. `SprigPaintMath.ush` and `SprigFxMath.ush` come from
      `crates/sprig-capi/shaders`, copied at build time by `SprigRender.Build.cs`; both are generated from the
      WGSL the wgpu renderer runs. CI compiles both Unreal wrappers against that generated math.
    - `FSprigRenderer`, a render-graph backend for `sprig::render::RenderCore`. It follows the contract in
      `crates/sprig-capi/src/records.rs`. Buffers and atlases stay on the GPU between frames, and each frame copies
      only the byte ranges and atlas rectangles that the core's writes name. Layers, masks and filters each draw
      into their own transient textures and composite back. A backdrop (`backdrop-filter`) splits its pass: the
      target under the box is copied out, filtered in late passes, and composited back over it.
  - `Source/SprigUnreal` holds `USprigViewBase`, the C++ parent of the Rust class, plus `SSprigView`, its Slate
    widget. The widget ticks the view at its size in pixels and draws the render target. It also forwards the
    pointer, wheel, keys, text and focus. Whatever the page doesn't take passes on to the game.
  - `Rust/`: the `sprig-unreal` crate.
    - `src/lib.rs` defines `USprigView`. It owns a `Document`, turns Unreal's input into `sprig::Input`, and runs
      the demo's button.
    - `src/frame.rs` keeps a `RenderCore` up to date with `Damage`: it patches, splices or rebuilds as needed. It
      also hands each frame to the C++. Overlapping writes are merged first, because the render graph may reorder
      copies into the same buffer.
    - `src/keys.rs` maps `FKey` names to UI Events names.
    - `src/effects.rs` registers the sample's custom orbit effect and its typed inputs.
    - `src/selftest.rs` holds the selftest.
- `Source/SprigUnrealGame`: the demo. `USprigDemo` is a world subsystem. It spins a cube and puts `Pages/demo.html`
  over the viewport.

## Building

You need Unreal Engine 5.8, Rust (stable, Sprig's MSRV or newer), and Ferreal checked out next to Sprig, as
`../Ferreal` from the repository root. The plugin's `Build.cs` runs cargo, and cargo's build script writes the
generated C++.

```
"C:\Program Files\Epic Games\UE_5.8\Engine\Build\BatchFiles\Build.bat" SprigUnrealEditor Win64 Development -Project=%CD%\SprigUnreal.uproject
```

To open the project in the editor, run `SprigUnreal.uproject`. To play it without the editor:

```
"C:\Program Files\Epic Games\UE_5.8\Engine\Binaries\Win64\UnrealEditor.exe" %CD%\SprigUnreal.uproject -game -windowed -ResX=1280 -ResY=720
```

## Custom effects

Implement `sprig::fx::effect::Effect` in Rust and register it with `Document::register_effect` for each page
opened. The sample's `Rust/src/effects.rs` is the registration point called by `USprigView::open_page`; its
`Orbit` draws animated discs. CSS selects it with `effect: orbit` and supplies `--orbit-color`, `--orbit-radius`
and `--orbit-count`. The callback declares those input types and its maximum drawing reach. Hosts can change
inputs with `Document::set_effect_input` without rewriting CSS.

Callbacks run on the document/render-core owner and emit Sprig's antialiased shape records. The render thread
reads copied records, never callback pointers. Unreal draws six vertices per shape with the shared effect
shader, using the core's instance range, globals offset and scissor. It preserves painter order with page draws
and backdrop captures; transformed, clipped, masked and filtered effects use the core's layer passes. This is
Sprig shape drawing, not an arbitrary Unreal material or user shader API. Effects remain enabled in Shipping.

The core regenerates animated shapes when the clock advances, even when the document has no style/layout
damage. It uploads changed effect records; there is no CPU pixel rasterization in the GPU path. Empty effects
issue no draw, and buffers grow when callbacks emit more shapes.

## Native canvas drawing

Put a `<canvas id="engine">` in the page and give it a CSS size. On the game thread, resolve its full node ID
with `View->FindElement(TEXT("engine"))`, then install an immutable `ISprigCanvasRenderer` snapshot using
`View->SetCanvasRenderer(0, Renderer)`. Add `SprigRender` to the consuming module's dependencies. The demo's
`MakeSprigDemoCanvasRenderer(Node)` is a small working example with a CPU reference pattern.

`Draw(GraphBuilder, Target, Place)` runs on the render thread during graph construction, at that canvas's
position in the page's drawing order. Add RDG passes loading `Target`, write premultiplied sRGB-encoded color,
and restrict writes to `Place.Scissor`. The placement supplies the full document-scoped node ID, target size,
page origin, content rectangle and corner radii. The host owns its shader, antialiasing, depth and resources;
Sprig composes rounded coverage, transforms, clips, masks, filters and opacity around the result. A transformed
canvas receives a rectangular drawing region; it does not automatically rotate the host's viewport.

Do not read live UObjects or game/document state in the renderer. Snapshot that data before submission and
copy any placement data captured by deferred graph lambdas. Each submitted frame retains its renderer through
graph execution, so replacing or removing it cannot invalidate earlier frames. `ReleaseSlot` removes the
slot's provider; page reload requires resolving IDs again. Return `false` for an unhandled canvas (logged as
a warning), or `true` when handled, including deliberately drawing nothing.

This draws engine content inside a Sprig page. The Slate widget still presents the page through a texture;
direct drawing into Slate's surface is separate integration work. Engine texture registration is also pending.

## Development inspector

In non-Shipping builds, focus the Sprig view (click a page control), then press **Ctrl+Shift+W** to toggle the
inspector. **Escape** closes it. Select an element in its tree or use **Pick** to inspect a page element without
activating it. The panel shows attributes, selected computed styles, diagnostics and box bounds; it is not a
full cascade debugger or GPU capture tool.

The overlay owns a separate document and render target (slot 1; the page uses slot 0), drawn above the page in
Slate at the same DPI scale. Input consumed by the panel or a picking gesture stays out of the page and game.
Closing releases its target through the existing render-thread retirement path. Loading a new page closes the
inspector and clears its selection. No overlay document or GPU surface exists before it is opened.

The plugin's `Build.cs` enables the Rust `inspector` feature and native `SPRIG_INSPECTOR=1` for non-Shipping
configurations. Shipping passes `--no-default-features` and sets `SPRIG_INSPECTOR=0`, excluding the adapter,
shortcut, reflector and inspector widgets. Standalone Cargo builds enable the feature by default; pass
`--no-default-features` to omit it. Features are additive, so other dependencies must not re-enable the reflector.

Unreal builds place Rust libraries in `Rust/target/unreal/inspector` or `Rust/target/unreal/shipping`, followed by
the target triple and profile. `FERREAL_SKIP_CARGO=1` requires the correct flavor already built in that directory;
it does not reuse a development library for Shipping.

## The selftest

```
"C:\Program Files\Epic Games\UE_5.8\Engine\Binaries\Win64\UnrealEditor-Cmd.exe" %CD%\SprigUnreal.uproject -game -RenderOffscreen -ResX=1280 -ResY=720 -unattended -nosplash -nosound -stdout -FullStdOutLogOutput -SprigSelftest
```

The game starts with a real RHI (Direct3D 12) and no window, then draws 40 frames. Next it renders Sprig's test
pages on the GPU through `FSprigRenderer` and compares each frame, pixel by pixel, with Sprig's CPU renderer. The
pages are:

- the feature page from Sprig's wgpu parity test: text, gradients, borders, shadows, opacity, an isolated layer, a
  clip and a transform;
- the filter page: blur, drop-shadow and color matrices under clips, transforms and opacity;
- the backdrop page: `backdrop-filter` blurs, saturate, invert and drop-shadow, turned, faded and clipped;
- a changing page, at 1.5x, edited frame after frame (hover, class changes, text, a backdrop's filter). Each
  change goes through the incremental path: what was uploaded is patched, not sent again;
- custom effects at 1x and 1.5x, including lines, dashes, additive glow, discs, arcs, pies and rounded rectangles;
  transforms, clips, opacity, filters and backdrop ordering; clock-only changes, typed inputs, empty/growing/
  shrinking draw ranges and a fresh-core rebuild (12 CPU/GPU comparisons, plus byte-for-byte retained/fresh checks);
- the live demo page, as the view last drew it;
- native canvases at 1x and 1.5x, with rounded corners, transforms, clipping, masks, opacity, filters and
  backdrop ordering; movement and radius mutations match fresh cores (eight CPU/GPU comparisons). The native
  harness also checks full node IDs and that replaced providers survive exactly their submitted frames;
- in inspector-enabled builds, four overlay frames covering opening, picking, changing/resizing the page and
  reopening. The test also checks shortcut repeats/releases, gesture ownership, selection and resource retirement.
  Before these comparisons, the demo drives the generated C++/Rust input bridge and checks the live overlay target.

Each frame is held to the bar Sprig's own GPU tests use: at most 0.1% of pixels may differ by more than 3 in any
channel. The test logs one line with each frame's numbers, `SPRIG SELFTEST: PASS ...` or `SPRIG SELFTEST: FAIL ...`.
It exits with status 0 when every frame passed and 1 otherwise.

A frame that fails names where its pixels are off and their colors there. `-SprigShot=shot.png` saves a
screenshot of the viewport, page and scene together, after 30 frames; without `-SprigSelftest` the game then quits.

`cargo test` in `Plugins/SprigUnreal/Rust` runs the crate's own tests without Unreal: write merging, pass
encoding, key names, the demo page and inspector input/resource ownership.

Unregistered or declined canvas items log a warning; the rest of the page continues drawing.
