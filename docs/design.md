# Ruin design

Ruin is a retained UI core with markup, immediate-mode and retained-widget front ends, styled with an HTML/CSS
subset. It runs in native apps, engine integrations and the browser. The public Rust entry point is `ruin`;
engines can use the C API and their own renderer.

This document says how Ruin works and why. [Milestones](#milestones) separates implemented work from partial and
planned work; [Status](#status) records limitations and browser differences. Release history belongs in
[CHANGELOG.md](../CHANGELOG.md). The registries exposed by `ruin spec` and the
[compatibility inventory](../conform/compatibility/README.md) are the detailed support lists.

## Goals

- **One fast rendering core.** Compose markup, immediate widgets, Lottie, procedural shapes and engine 3D
  content without a second UI stack. Capability growth must preserve the common path's cost; optional HDR and
  emissive bloom must be pay-for-use. See [Unified content and rendering direction](#unified-content-and-rendering-direction).
- **Low update cost.** Reuse unchanged style, layout, paint and render data; keep local edits local where the
  incremental paths allow it. Zero steady-state allocations and competitive frame times are targets to verify,
  not guarantees for every page. Input, scheduling, rendering and some animations still use CPU time.
- **Consistent drawing.** Share coverage math and shapes between CPU and GPU renderers, with analytic edges,
  cached glyph/path masks and distance fields where appropriate. Image parity tests allow rounding differences;
  text, masks, filters and transforms have the limits documented below.
- **Clear authoring.** Accept familiar markup and CSS, and diagnose unknown, invalid, planned and deliberately
  unsupported input. Recognized syntax is not a promise of complete browser semantics.
- **Standards where supported.** Implement the selected CSS semantics, record differences explicitly, and test
  layout against browser fixtures. Performance constraints inform the subset; they do not excuse undocumented
  behavior changes.
- **Live editing.** Reload source while carrying matching controls' values, focus and scroll state to a new
  document. Arbitrary application state remains the host's responsibility.
- **Several front ends.** Rust callbacks, bindings, immediate mode, retained widgets and C hosts share the
  document and rendering core. Ruin has no scripting language of its own; a host registers a runtime for the ones it wants.
- **Separate hosts and backends.** The headless core, with its CPU renderer, has no windowing or GPU requirement.
  Features add the window host and the wgpu renderer, and `ruin-capi` is the C API.
- **Usable without a GPU.** Native software rendering is a supported application path, not just a correctness
  reference. Ordinary controls, text/editing, scrolling and other desktop UI tasks must remain practical without
  a hardware GPU or functioning GPU API. Compare completed work with egui/ImGui-class workloads, and validate
  desktop scenarios expected of WPF/wxWidgets; preparation-only wins do not establish fallback performance.

## Non-goals

- Web compatibility. No JavaScript DOM API, no quirks. Ruin follows
  the standards where it implements them, with browser fixtures checking layout and documented exceptions; it is not a browser.
- An editor. Agents and text editors write the source; Ruin renders it and reports what it couldn't use.

## Unified content and rendering direction

**Product goal.** Ruin should provide the UI system an application or game needs:
HTML/CSS authoring, immediate mode, retained widgets, Lottie animation, procedural vector shapes, 3D views and
embedded engine content. They must compose together without requiring a second UI framework.
This is a direction and acceptance contract, not a claim that all these capabilities are complete.

**Performance is a design constraint, not a later optimization.** Expand capability around a fast core;
do not make ordinary UI pay for every supported feature. Make deliberate scope cuts where needed, and isolate
expensive capabilities behind explicit opt-in paths. An enabled feature may require real work; neither a 3D
scene nor bloom is promised to cost the same as a flat rectangle. If a feature cannot meet its intended budget
without burdening the common path, narrow or defer it instead of silently reducing correctness or quality.

### One core, specialized work

All front ends should share node identity, styling, layout, input/focus, inspection and retained invalidation.
Visual content converges on the same ordered rendering system: shared resource ownership, clipping, transforms,
layers, effects and composition. One pipeline means one coordinated rendering architecture, not one universal
shader, one draw call, or a ban on intermediate targets. Use specialized draws/passes where the content requires
them; retain unchanged geometry and upload only changes.

Lottie and procedural vector geometry should emit native Ruin drawing/effect records, using the same
AA and composition rules as other UI. Complete useful Lottie gaps against representative authored assets and
reference output, with explicit unsupported-feature diagnostics. Do not create a separate renderer per format.
Host-rendered 3D retains the engine's camera, materials, lighting and depth ownership; Ruin owns its placement
and composition in the UI. Direct drawing into the current target is preferred where the target, clipping and
ordering permit it. Depth attachments, rounded clipping, isolation and effects may require extra passes or
surfaces. Avoid an obligatory render-to-texture/blit for every embedded view, without removing necessary
composition boundaries. Ruin's own [3D views](render3d.md) and [scenes](scene3d.md) are drawn by the same core.

Playing Speedline's `.pvs` scenes, once milestone M5, is no longer planned. The `scene` element it was for is still
recognized, reported as planned, and draws nothing. Code reused from other projects must reduce maintenance and
satisfy Ruin's contracts, not introduce a parallel stack.

### Optional HDR and emissive bloom

The default is premultiplied sRGB rendering, with 8-bit color/target assumptions in several paths.
Keep SDR a first-class fast path. **Colors above SDR white, HDR presentation and an emissive light buffer are
planned, not implemented.** What's there is blending in linear light (`Blend::Linear`) into an sRGB or
floating-point target, such as an engine's scene, and `RGBA16F` engine textures drawn as pictures.

- Define an explicit working/output color contract: primaries, transfer functions, reference white, exposure,
  alpha and texture metadata. Ordinary CSS colors remain authored as sRGB. The HDR path converts inputs at
  defined boundaries and preserves linear radiance above `1.0` through its intermediate passes; alpha and
  coverage remain bounded. Audit packed colors, atlases, gradients, filters, masks, effects, host callbacks,
  readback and C/backend records. Preserve CSS filter color-space semantics through explicit conversions
  rather than silently reinterpreting all filters as linear operations.
- Add optional floating-point targets and records where needed; `RGBA16F` is a candidate, not a final ABI
  commitment. Do not widen every SDR instance or allocate HDR attachments for ordinary pages. Backends must
  negotiate format/blending/output capabilities and report unsupported requests.
- Give eligible UI, vectors, Lottie and host content an explicit emissive contribution, independently
  controllable from ordinary color/opacity. Accumulate it in a floating-point light buffer that preserves
  values above `1.0`; generate bloom from that emission and combine in linear space before output conversion.
  Specify alpha/coverage weighting, occlusion, masks, group opacity, effect ordering and bloom extent before
  implementation, so hidden or clipped content cannot leak light unintentionally. This is an emission/bloom
  buffer, not a promise that Ruin will light the engine's 3D scene.
- Let the engine own exposure, bloom and tone mapping when Ruin contributes to its HDR composition. Provide
  an explicit choice of host-owned or Ruin-owned bloom; never apply it twice. Standalone Ruin needs its own
  output conversion/tone mapping. Support HDR working content with tone-mapped SDR output as well as negotiated
  HDR display output; these are separate capabilities.
- Expose the same capabilities through Rust, C and engine backends, independent of authoring front end.
  Select public syntax/APIs only after the color/composition contract is settled. Ruin-specific emission
  controls must be documented as additions, not presented as standard CSS or standard Lottie behavior.
- CSS Color HDR's `dynamic-range-limit` (`standard | constrained | no-limit | dynamic-range-limit-mix()`,
  inherited) caps how far an element's HDR content may go above SDR white. Ruin has little for it to
  cap: paint colors are gamut-mapped to sRGB, images decode to 8-bit sRGB (16-bit PNGs reduced, no ICC/cICP,
  gain maps, AVIF, JXL or video), and the window picks an 8-bit swap chain. It lands last, in this order:
  1. Float pipeline: opt-in `RGBA16F` layers and retained textures, shaders and paint colors that
     keep values above one; the CPU renderer gains a float path or stays SDR with SDR parity tests.
  2. HDR output: an `rgba16float` canvas with extended tone mapping on the web; scRGB or HDR10 swap chains
     natively, with the display's headroom from the OS (DXGI on Windows) where wgpu allows it.
  3. HDR sources: `color(rec2100-pq | rec2100-hlg | rec2100-linear ...)` and `hdr-color()`, 16-bit PNG with
     cICP, and gain-map JPEGs; AVIF or JXL only after their crates are approved.
  4. The property: parse it and `@media (dynamic-range)`, compute the mix as stops of headroom, and limit each
     image or HDR color draw to min(element limit, display headroom) in the shader, clamped or soft-knee
     tone mapped. `constrained` needs a chosen headroom, since the spec gives none.

### Pay only for enabled capabilities

Disabled features must introduce no extra render passes, transient targets, steady-state allocations, uploads
or per-item work into an otherwise identical scene. Avoid enlarging the common records or adding universal
shader branches just to carry optional state. Put feature-specific payloads in separate records/resources and
select specialized pipelines when required. Build-time features should remove optional subsystems and their
dependencies for shipping; runtime opt-in must also leave inactive scenes on the baseline path. These are
acceptance requirements to verify, not assertions that the current implementation already meets every one.

Keep work and memory bounded when enabled: reuse targets and geometry, make effect reach/resolution and
resource budgets explicit, and report unsupported or exhausted configurations. Any quality reduction must be
an explicit host policy, not a silent fallback. Do not impose arbitrary feature-count limits as a substitute
for fixing ownership, invalidation or batching. Preserve transparent order and host/effect boundaries even
when bindless access can reduce submission overhead; see [Bindless Advantage](#bindless-advantage).

### Delivery and evidence

This sequence refines the roadmap; it does not close existing standards, controls or inspector gaps.

| Step | Deliverable | Acceptance evidence |
|---|---|---|
| 1. Baseline and contracts | Document common record/pass costs, optional feature boundaries, color/alpha ownership and backend capabilities before changing formats. | Existing SDR scenes with features compiled out and compiled in but disabled have equivalent work counters and output; CI checks CPU/GPU cost and binary-size impact. |
| 2. Mixed content | Close prioritized Lottie/vector gaps and complete shared host-content sizing/input/lifetime contracts. | Representative authored assets, transformed/clipped/filtered composition, input mapping and retained-versus-fresh output; unchanged content stays retained. |
| 3. HDR composition | Add opt-in floating-point layers, colors above one, color conversions and host integration across the core and public APIs. | Float readbacks preserve values above one, alpha/coverage and filter behavior have numeric reference tests, SDR output remains correct, and capability failures are explicit. |
| 4. Emission and bloom | Add optional emission accumulation, bounded bloom passes and host/standalone output ownership. | Test occlusion, clipping, opacity, exposure, bloom extent and host handoff; verify no double tone mapping/bloom and zero emission resources/passes when disabled. |
| 5. Integrated acceptance | Exercise the combined scene on the portable backend and Lumina, including inspector use and shipping builds without it. | Fresh/incremental parity, resource lifetime/validation checks, offscreen HDR and actual HDR presentation tests, and representative CI CPU/GPU measurements with all optional features off and on. |

Performance evidence must separate CPU update/submission, GPU duration, allocations, draw/pass counts, upload
bytes and transient/retained GPU memory. Set workload-specific regression budgets from measured baselines;
fewer bindings alone is not proof of a faster frame. Timing/profiling belongs on CI, not developer machines.
For HDR, an 8-bit screenshot cannot establish preservation of radiance: test floating-point intermediates and
final display conversion separately. Disabled-path regressions fail the feature's acceptance gate.

## Pipeline

<img alt="The viewer separates window events, document updates and render submission. Parse, style, layout and paint retain their outputs, with incremental paths and rebuild fallbacks. Ordered FrameDeltas reach a renderer-owned Mirror; the CPU render core prepares records and uploads for the GPU. The same drawing can be rendered by the CPU reference." src="pipeline.svg" width="100%">

Stages retain their outputs and use invalidation to select work. A class edit can restyle affected subtrees;
geometry changes invalidate layout; moved or restyled boxes can patch paint. Some structural edits, command
changes and complex clipping/layer cases rebuild a larger part of the pipeline. Incremental is not a guarantee
that every edit visits only the changed node.

The CPU owns the document and retained render records. The GPU has uploaded copies, atlases and targets.
Normal drawing needs no GPU readback; screenshots and parity tests do read pixels back. See
[the GPU scene](#the-gpu-scene) for the actual division of work.

### Threads

Ruin does not require a page thread. **The game thread is the thread your engine uses for game logic; the
document owner can be that same thread or a different one.** "Page thread" names the document owner in Ruin's
window host, not another thread that every embedding must start. The pipeline above shows that host's default.

A `Document` owns parsing, input routing, styles, layout and paint. It is `Send`, so a host can move it between
threads, but its updates and mutations need exclusive access. Moving ownership does not make concurrent calls
on one document safe. The renderer can work from a separate copy without borrowing the live document.

#### Choosing the owners

These are host arrangements supported by the Rust APIs, not five built-in window modes. The window host offers
the single-thread and window/page/render arrangements; an engine supplies its own scheduling for the others.
The C API's handoff restrictions are [below](#c-api-threading). GPU execution is separate from these CPU threads
in every diagram. Keep platform window/event-loop calls on the thread the platform requires.

| Arrangement | Document owner | Render submission | What it means for the game |
|---|---|---|---|
| One application thread | Game/main thread | Same thread | UI changes and drawing preparation use the game's CPU budget. |
| Game + render | Game thread | Render thread | Direct game/UI access; style and layout still run on the game thread. |
| Game/render + UI | Dedicated UI thread | Game/main thread | Moves document work off the game thread without adding a render thread. |
| Game + UI + render | Dedicated UI thread | Render thread | Both document work and render submission are separate from simulation. |
| Scheduled document task | Whichever worker exclusively owns the document for that task | Host's chosen render thread | No permanent page thread; the scheduler orders document tasks and message delivery. |

**One application thread.** Run input, game logic, UI construction, `Document::update`, render preparation and
submission sequentially. The renderer can use the document's display list and text engine directly; no mirror
or delta queue is needed. `ruin view --one-thread` / `Options::threads = false` combines the viewer's three
roles this way. That setting does **not** disable the optional text worker pool.

<img src="threading-single.svg" width="100%" alt="One CPU thread runs game logic, owns and updates the document, then prepares and submits rendering. The GPU executes separately. No cross-thread frame handoff is needed.">

**Game + render.** The game owns the document and can build immediate-mode UI or change a markup page directly.
It records deltas for the render thread. Rendering can overlap the next game update, but a large UI relayout
still delays game logic on this arrangement.

<img src="threading-game-render.svg" width="100%" alt="The game thread owns simulation and the document. Ordered FrameDeltas cross to a render thread that owns the Mirror and renderer. UI layout stays on the game thread.">

**Game/render + UI.** The game sends input and a snapshot of the UI's game data to a dedicated UI thread. That
thread owns the document and sends semantic actions back, such as a button's command or an edited value. The
game/main thread also applies frame deltas and submits drawing. This separates layout from simulation while
keeping render submission on the main thread.

<img src="threading-ui.svg" width="100%" alt="A game/main thread runs simulation and render submission. A separate UI thread owns the document. Input and game data travel to UI; UI actions and ordered frame deltas return.">

**Game + UI + render.** Give each role its own thread. Game/UI messages carry input, game data and UI actions;
document/render messages carry ordered deltas. The host chooses queue bounds and whether to wait for a particular
UI update or draw the last applied scene. Decoupling allows overlap, but queueing can add visible input latency.
Ruin does not provide a game-state synchronization protocol.

<img src="threading-game-ui-render.svg" width="100%" alt="Three CPU owners: game logic, a UI thread with the Document, and a render thread with the Mirror. Input and state go from game to UI, actions return to game, and ordered frame deltas go from UI to render.">

Several documents can share one owner thread, or independent documents can have different owners. They do not
need one OS thread per page. Keep each document's delta stream and mirror separate. A shared `FocusDomain`
coordinates focus across documents, not their updates or game data. Front ends with `Rc` state, such as retained
widgets, stay on their owner thread even though the underlying `Document` is `Send`. Immediate-mode building
runs where its document is owned; any application state captured by the builder must be usable on that thread.

#### What the page thread costs

It is not inherently a light message relay. The document owner handles hit testing, focus, typing, scrolling,
UI construction/binding, restyling, layout, text shaping and display-list paint as needed. "Paint" here builds
drawing commands; the render side prepares GPU records, glyphs and uploads, and the GPU rasterizes them. Initial
page loads, broad style changes and large text/layout changes can make document work substantial.

Unchanged frames reuse retained work, and local edits use invalidation to limit what runs. Supported animation
tracks can advance in the renderer from a clock without rerunning layout or paint; document time still matters
for input and animation events. None of this gives a fixed time budget for the page thread. Putting the document
on the game thread includes its work in that thread's frame time; a dedicated UI owner moves that work elsewhere.

#### The document/render handoff

The render side needs two things independently of the live document:

- **Glyph outlines** come from a `GlyphSource`. The `TextEngine` is one; a `Glyphs` is another, holding the fonts'
  data (shared, not copied) and the outlines it has loaded. Fonts are only ever added to an engine, so a renderer's
  `Glyphs` keeps in step by taking the ones added since it last looked.
- **Frames** cross as a `FrameDelta`: after an update, the commands it changed (a patch's ranges, or the whole list
  when it was built again), their glyphs, the canvas, clock and transitions, and the fonts the engine gained, copied
  out. The renderer's thread applies it to its `Mirror`, its own copy of the list and glyphs, then patches or
  prepares from that. Document and render work can overlap; a bounded queue or recycled delta buffers can still
  make a producer wait for the consumer. Reusing deltas preserves their buffers between frames.

Deltas are applied in order, starting with a full frame; do not drop intermediate patches to catch up. Apply
queued deltas and then draw once. `Mirror::apply` checks list/glyph/font consistency, but these are not sequence
numbers and cannot detect every skipped patch. Queue ordering and reliable delivery remain the host's job.

`ruin view` runs this way by default, as a pipeline of three threads. The window's thread only takes the
system's events and sends them on as input. The page's thread owns the document: it applies input (hit tests,
focus, typing, scrolling), watches the page's files, updates and records a delta each frame, including an empty
delta when nothing changed. The render thread applies deltas, uploads
and presents. If deltas queue up behind a slow present, it takes them all in and draws once. It hands deltas back
after presenting, so with two in flight the display's vsync paces the page and a fast page can't starve the present.
A reload resets the render thread's mirror and the renderer's glyphs (`forget_glyphs`), because the new document's
text engine numbers its fonts afresh.

#### On the web

The web playground uses the dedicated-UI-thread arrangement, with a browser worker as the UI thread. The page
calls `transferControlToOffscreen` on its canvases and hands them to a dedicated module worker
(`ruin_host.js`). The worker loads `ruin-web`, owns the `Document`, gets WebGPU from its own `navigator.gpu`
and creates the surface from the `OffscreenCanvas`; style, layout, paint, upload and submission all run there,
in the worker's own `requestAnimationFrame` loop (a timer where a browser has none). Without WebGPU, WebGL 2 draws
into the same canvas ([below](#webgl-2)), and without that the CPU renderer's pixels go into the other offscreen
canvas's 2D context, also in the worker. The page's thread keeps
what only it can do: the DOM events, the hidden `<input>` an input method composes in, gamepad polling (workers
have no `navigator.getGamepads`), the clipboard, the cursor and scrolling the pane. It sends Ruin
`ruin_web::protocol::Message`s: the page, the pane's size and scale, input, settings, and `Edit`s from
gameplay running beside it (set text, set or toggle a class, set one inline style property, insert markup,
remove a node; nodes are named by `#id` or by the `@handle` an insert answers with). Each message is one string,
fields separated by U+001F. The worker answers input with what it did (cursor, the text field's caret box, text
to put on the clipboard, what scrolled past the page), immediately, and sends its frames' timings in batches a
few times a second, or at once when the page must act on one; the GPU's time among them is taken with timestamp
queries on the worker's own device. The keyboard leaving the canvas for the rest of the page is `Blur`, which
hides the text box over a field, and its return is `Focus`, which puts it back.

A phone's browser may take the GPU device from a tab put away, stop its frames, or end its worker, all without saying
so, and the network may not be back when the tab is. So when the tab comes back or a sample is chosen, the page asks
the worker for a sign of life, and the worker the GPU; a worker that doesn't answer is replaced as above, from what the
first one downloaded, and again until one starts. A timer draws when no frame has come for two seconds in view.

The files a page names (style sheets, animations, images, fonts) aren't compiled into `ruin-web`. The `Session` says
which ones the page wants (`files_to_fetch`, after a load and after each frame, as an edit or an app may name more),
the host script fetches them from beside itself, and each goes back as bytes (`file_fetched`, or `file_failed` with
why, an error where the page names it). The page draws from its first frame without them. Style sheets wait for one
another, so they cascade in the page's order. The session keeps what the page shown has, images decoded, for the next
page loaded: the playground loads the page again at every edit. The host hands over a few milliseconds' worth a frame.

When the browser takes the GPU device away, the page ends the worker and starts a new one, with the page and settings
it had, and with new canvases. A canvas handed to a worker shows its frames through a connection to the browser's GPU
process, and once that process has ended Chrome makes another for WebGL only, so what WebGPU draws into the old canvas
never shows; and Safari, before a fix of November 2026, gave a worker whose GPU process ended no WebGPU again. The page
swaps the new canvas in, with the keyboard's focus, at the first frame drawn into it.

##### WebGL 2

It's the same renderer (`ruin::gpu`) over wgpu's WebGL backend, in a WebAssembly file of its own (`ruin_webgl`, the
feature `webgl`), which only browsers without WebGPU download. What differs:

- **Records.** WebGL 2's shaders read no storage buffers, so the clips, stops, transforms and cold records are in
  `Rgba32Uint` textures there, the same bytes, 16 to a texel (`gpu/records.rs`). The shaders' accessors are the only
  part that changes, by substitution, so WebGPU's shaders stay as they are. This follows the device's limits, not the
  platform: a phone whose driver has too few storage buffers for its vertex shaders draws the same way.
- **The kept frame.** A WebGL canvas can't be copied into, so the kept frame is drawn over it.
- **Compiling.** wgpu asks whether each program linked as soon as it's started, and that waits for the compiler. `ahead_gl.rs`
  answers for the browser until `KHR_parallel_shader_compile` says they're done, so the CPU draws meanwhile as it does
  with WebGPU. A browser without that extension waits.
- **Falling behind.** WebGPU holds a page back when its GPU is behind, and WebGL may not: past three unfinished frames
  Ruin waits.

The host script chooses. `navigator.gpu` may be there and give no canvas a context, so it tries one, and asks for an
adapter while Ruin downloads. It takes WebGL 2 where the browser says it isn't slow and names a graphics card. A
renderer done in software loses to Ruin's own drawing on the CPU. One through Direct3D 11, as on Windows, compiles with
Microsoft's old compiler, which took 71 seconds for the least of the paint shader's programs and nearly six minutes for
the largest.

A page in a 3D scene (`WorldPipelines`) isn't drawn with WebGL 2: wgpu can't write a shader that looks up the scene's
depth there.

##### In the page

Where a browser can't hand a worker a canvas (no `OffscreenCanvas`, `transferControlToOffscreen` or module
workers), the same host script runs in the page, and `?main-thread` forces that for comparison. Both modes give
the same messages to the same `ruin_web::Session`, so only the transport differs. Answers from a worker arrive
after the browser has acted on the event, so the page predicts what Ruin takes: it cancels the keys a page acts
on (focus, caret and selection keys, Enter, Escape, Backspace, Delete, select all, undo and redo) and leaves the
browser's shortcuts alone; a drag's drop effect follows the previous answer; and copied text is written with the
async clipboard API instead of in the copy event.

The inspector runs in the same `Session` as the page (`ruin_web::inspector`): the reflector's `InspectorPanel` in
a document of its own, with user 1's input routed by the shared `InspectorInput`, so its shortcut, Escape, picking
and the panel's pointer and keys behave as in the native hosts. It draws into a second canvas the page hands Ruin
with the first (an offscreen one in a worker), laid over the pane rather than into the page's canvas: that canvas
is as tall as the page and the browser scrolls it, so a panel drawn into it would slide with every scroll until
the next frame, and the CPU path would composite a page-tall image each frame. The overlay is laid out at the
pane's size and stays put; the page sends `Scroll` with the pane's offset, which `InspectorInput::set_page_offset`
and the highlight use, and pointer positions on the page are moved to the overlay's for routing. With WebGPU the
overlay is a second surface on the same device, drawn by a sibling renderer (the page's pipelines) cleared to
transparent; on the CPU, and with WebGL 2, whose context draws into its own canvas alone, it's a CPU renderer of its own whose straight-alpha pixels the host puts in the overlay's
2D canvas. The drawing's JSON says the overlay's size, whether it changed, and code sites the panel asked to open,
which the page shows in its editor or a Rust tab, as a browser opens no editor. Reloading the markup keeps it open,
re-observes the new document and picks the element at the same place in the tree when it has the same tag. The
web build carries the inspector with its feature `inspector`, which is on by default and in every debug build: about
300 KB more compressed on a 4 MB module, against a second module that would download the whole renderer again and could
not share the page's `Document`. An app's own build (`--no-default-features`) leaves it out: `no_inspector.rs` stands in
for it there.

#### Scheduled documents and worker jobs

A host can schedule the whole document update as a task instead of dedicating an OS thread to it. Transfer
exclusive ownership to that task, finish it before scheduling another task for the same document, and send its
delta to the renderer. Keep non-`Send` front-end state on a fixed owner thread; the document's `Send` guarantee
does not extend to every object an application attaches to its UI.

Separately, **any ownership arrangement can use a pool inside an update**. `Document::set_jobs` accepts a `Pool`
of `Jobs` (`ruin::jobs`): rayon's global pool by default with feature `threads`, an engine's own job system via
`Jobs::threads` and `Jobs::run`, or `Pool::serial()` to keep that document's work on its caller. Building Rust
without `threads` changes the default pool to serial; it does not prohibit moving documents to other threads.

<img src="threading-jobs.svg" width="100%" alt="Two independent scheduling choices: a document can move exclusively between successive host tasks, and each update may fork eligible text batches to a shared worker pool. All batch jobs join before update returns and results are applied in order.">

The pool currently splits eligible large text batches, not the whole parse/style/layout/paint pipeline into
independent stages. Each text worker shapes against shared fonts; unsupported worker cases fall back to the
owning text engine. Runs have a minimum of 2048 texts, and fewer than two runs stay on the caller. Results are
applied in order, so serial and parallel updates produce the same frame. `Jobs::run` must finish every task
before returning: the update waits for those results. A custom scheduler must allow nested work to finish if a
document task uses that same pool; use a serial inner pool if it cannot. Hosts can share a `Pool` across documents.

#### C API threading

The C build enables the default text worker pool. `ruin_document_set_jobs` selects a shared host scheduler
created with `ruin_jobs_new`, a caller-only pool from `ruin_jobs_serial`, or the default pool again with null.
Documents retain their pool and share it through reload; freeing a pool handle does not detach documents.
The host callback must join every started task before returning, including on failure. A shared pool can
receive simultaneous batches from different documents, and its final release can run on another thread.
Worker panics and batch protocol errors are reported only after the callback returns and poison the invoking
document. See [the worker-pool guide](jobs.md) and [the executable C example](../examples/c/jobs.c).
Calling the C API from one application thread keeps internal work there only when a serial pool is selected.
The C API exposes owned `RuinFrame` packets and per-stream `RuinFrameRecorder` handles.
`ruin_document_record_frame` captures the last completed update; `ruin_core_apply_frame` maintains a
render-owned mirror and prepares/patches the core without accessing the document. Captures own commands,
fonts, image pixels and effect references. A consumer can free or recycle a packet after applying it; the
core keeps its own state. Each recorder has independent font and sequence tracking. Incremental packets
must arrive in order; a gap, duplicate or stale packet is rejected before changing the core. A newer full
snapshot recovers from dropped packets or starts another renderer. First capture, skipped document updates,
scale changes and a different document automatically produce full snapshots. See [frame handoff](frames.md)
and [the native-thread C example](../examples/c/frames.c).

`ruin_core_update(core, doc)` remains the direct path and needs exclusive access to **both** handles during
the call. Use owned packets for independent document and render work, keeping the core on its render owner.
The frame queue and its backpressure belong to the host. Recycle packets only after every consumer finishes;
apply every incremental packet or request a full snapshot after dropping any. Core arrays and data pointers
remain borrowed and are invalidated by later core calls: a packet owns input to the core, not GPU uploads.
Copy upload bytes before mutating the core. Native texture keys and canvas node IDs still refer to host-owned
resources, whose lifetime must extend through actual GPU consumption. Effect callbacks may run on the render
thread under their existing thread-safe contract.

The implementation and existing checks are in [the window pipeline](../crates/ruin/src/window/pipeline.rs),
[the cross-thread document test](../crates/ruin/tests/document/threads.rs),
[the jobs contract](../crates/ruin-layout/src/jobs/mod.rs), and [the C render boundary](../crates/ruin-capi/src/render.rs).

Spaced background tiles use the same image/gradient draw paths. Each layer carries its tile size and gaps;
CPU and GPU coverage integrate the periodic gaps without expanding tiles into draw commands. With at least
two copies on a `space` axis, the first and last touch the positioning area's edges; otherwise one copy uses
`background-position`. Patterns extend into the painting area. The gap mask uses the projected pixel footprint
under affine transforms; this is an antialiasing approximation for rotated intersections, as other shape
edges are. See [CSS Backgrounds 3](https://www.w3.org/TR/css-backgrounds-3/#background-repeat).

In the C render records, a spaced image/gradient's cold record is followed by one 64-byte record whose first two
floats are the gaps. A patch updates an existing pair in place; growing an instance from one record to two rebuilds
its allocation. The extra vertex read is only for spaced tiles, through the same portable cold-record accessor (and
Lumina device address). Engine backends rebuild the library, the generated header and the shader together whenever
`RUIN_ABI_VERSION` changes.

Border-image spacing uses that same gap coverage, with at most nine image commands regardless of repeat
count. Unlike background spacing, its free space is shared before, between and after whole tiles, and a
region too small for one tile draws nothing. Every edge scales its own source slice by its border-image
width; only the center borrows top/left scaling with bottom/right fallback. Shared-edge coverage is enabled
only where both pieces reach the boundary.
See [CSS border-image drawing](https://www.w3.org/TR/css-backgrounds-3/#border-image-process).

Gradient border sources resolve once against the border-image area's size, then each slice maps the gradient
parameters into its destination rectangle. This preserves nonuniform conic/radial scaling
without rasterizing a temporary image. Linear, radial, conic and their repeating forms share the URL path's
nine-slice placement, repeat modes and optional center fill. Procedural slices retain fractional coordinates;
`border-image-width:auto` is the slice's own width, measured in the border-image area the gradient fills, as the
standard's tests and every browser have it.
Current color and image tint apply to the shared stops. Each nonempty slice adds one draw. Shape coverage
stays in common destination coordinates, avoiding seams from rounding separate coordinate transforms.

Solid and gradient fills have their shared-edge flags in `aux1.x`, above the tiling bits. Conic gradients also use
`aux0.w` for their horizontal-to-vertical stretch (1 for ordinary conics). The Rust `Cmd::Fill` carries `joins`, in
top/right/bottom/left order; ordinary fills use `[false; 4]`. CPU and GPU use the same half-open edge partition as
URL image slices. The source argument of `ruin_layer(p, source)` is for optional bindless composites; uniform
wrappers ignore it. Track headers hold a border-color flag and side selector, for the sides' independent color
tracks, and radius bindings hold corner-track references. Follow each binding's next index; not every reserved
binding slot is reachable.

Fill gradients (linear, radial and conic backgrounds, repeating or not, tiled or not) bake their colors once,
when built, into a ramp that follows their stops in the stops buffer ([strip.rs](../crates/ruin/src/render/strip.rs)).
The ramp starts with a three-record header. For five stops or more, a strip of evenly spaced points over the
stops' range follows: 16 bits per premultiplied channel, 16 intervals for each stretch between stops (at most
1024). A fragment computes `t` as before, then reads the two points around it and mixes them, where the stop loop
read every stop up to `t`. Fewer stops keep the loop, which is cheaper than reading a strip; on an Intel Arc,
eight-stop and six-stop gradients drew about 15% faster from a strip, while two- to four-stop gradients drew no
faster. Points are mixed from the same premultiplied 8-bit stop colors the loop mixes, so a strip color matches
the loop's to within a 256th of an 8-bit step. An interval holding a stop where the colors bend or jump (a hard
stop, an end stop, or offsets the GPU could place on either side) is marked, and the loop colors it, so hard
stops and repeating boundaries stay exact. The header also says where every stop the loop would mix is
transparent, before one offset and past another, so those fragments are colored without reading any stop. A
gradient with such a clear end has a header even without a strip. The fragment shader tests the clear ends first,
before shape coverage, tiles and clips: a pixel there draws nothing, exactly as the full path would color it.
Small tiled gradients that are mostly transparent, such as a star field of dots in `background-size` tiles, then
cost about what a solid fill does per pixel; on an Intel Arc, a HUD's three full-width star layers drew in less
than half the time. Rendering each tile once into an atlas would still shade every covered pixel, and keeping that
atlas updated when stops animate would cost more than this test. Spaced tiles and repeating linear gradients,
which filter across the pixel, skip the test. The vertex stage reads the clear ends too
(`gradient_reach`): a linear or radial gradient that fades out before its box's edges, such as a page's soft
glow, draws only the box around the band or ellipse it colors, a unit wider, so its clear pixels aren't shaded at
all; on an Intel Arc, the achievements example, under two such glows, went from 4.50 to 4.23 times
`ruin capture --gpu-time`'s fixed reference. Frame stats count the cut quad. Recoloring a gradient, or moving its stops,
bakes the ramp again and writes it over the old one in place when it fits (the stop count is the same), so a
patch uploads only those records; animated stops restyle and patch this way every frame. Path gradients
(glyphs and SVG brushes), spaced tiles' nine samples and repeating linear gradients' pixel-wide filter keep the
loop. The CPU renderer always walks the stops, and the parity tests compare against it.
`RUIN_GRADIENT_RAMP` in a gradient's `aux1[0]` flags says that a ramp follows its stops.

Each background layer is an instance of its own. Drawing a box's gradient layers as one, blended in the shader, was
slower: 1.13 to 1.46 times in the page shader and up to 1.85 times in the whole one. It would need a small pipeline of
its own.

### Cooked pages

`ruin_css::cook` writes what the parser made of a page and its style sheets as bytes, and reads it again in place of parsing
(guide.md, "Pages cooked for a build"). What holds it together:

- **The text stays the truth.** It always ships, and a piece is found by its text's hash, its length, its origin, its place (the
  address, and what an `@import` puts around it) and its offset. So there's nothing to invalidate: another text finds nothing.
- **One build reads what it wrote.** `cook::BUILD` is a hash of `ruin-css`'s own source, made by its build script, so that a
  fix to the parser counts without a new version number. There's no format version to forget.
- **No cache at run time.** A cache a program fills by itself could keep the output of a parser that's since been fixed. Only
  a build cooks, and the engines' hooks cook every page anew each time.
- **What's cooked is checked as it's made:** each piece is read back and written again, and one that isn't the same is left out
  and parsed. The tests do so with every sheet that `ruin-css`'s tests parse, and open every example both ways to compare trees,
  rules, diagnostics and display lists.
- **A type that gains a field doesn't compile until it's written too** (`cook/types.rs` destructures them all).
- **Ruin's own sheets are cooked in `cook/own.bin`,** which `cargo xtask own-sheets` makes. It's old when they changed, or what
  the parser makes of them did (a type it's made of gained a variant or a field), and not after every change to `ruin-css`. A
  test fails then and says so, and a debug build parses the sheets meanwhile, as any build does when a type changed: the file
  starts with a hash of the lists in `cook/types.rs`. It isn't made while Ruin is built, as a build
  script would have to compile `ruin-css` a second time for that, in every build of everyone's.

## Bindless Advantage

**In Ruin's wgpu renderer.** Where the device has `TEXTURE_BINDING_ARRAY` and
`SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING`, and binds 128 textures in an array, pictures' textures
are bound 128 at a time (`gpu/pictures.rs`), and a run of pictures is one draw as long as they're in the same 128: the
low bits of a texture's id are its slot (`RenderCore::set_textures_at_once`, `RenderCore::texture_page`), the lowest one free. Vulkan, Direct3D 12 and Metal
have both features; browsers and OpenGL don't, and keep a draw and a binding for each picture. The shaders differ in
one short file each (`picture_one.wgsl`, `picture_many.wgsl`).

Either way a pixel of a picture is one filtered read (`ruin_picture`), not four texel reads blended in the shader.
That matters most for bindless, as each read chooses its texture. The icon atlas, pictures that repeat and textures whose
texels need converting are still read texel by texel. Measured on GitHub's runners in December 2026, best of four runs,
in milliseconds a frame:

| Page | GPU | Four reads, a draw each | One read, a draw each | One read, bindless |
|---|---|---|---|---|
| 3,000 pictures of 66 by 66 | lavapipe (software) | 18.7 | 16.3 | 11.1 |
| 3,000 pictures of 66 by 66 | Apple Paravirtual | 8.5 | 8.8 | 6.7 |
| 300 pictures of 66 by 66 | lavapipe (software) | 11.7 | 9.4 | 8.7 |
| 300 pictures of 66 by 66 | Apple Paravirtual | 2.7 | 1.9 | 1.8 |
| A photo of 1280 by 900 | lavapipe (software) | 18.0 | 11.7 | 12.4 |
| A photo of 1280 by 900 | Apple Paravirtual | 3.1 | 2.2 | 2.4 |

The 3,000 pictures are 24 draws and bindings, not 3,000, and recording a frame takes 0.5 ms of the CPU, not 2.7 (Linux).
A lone big picture is 6 to 9% slower there than with a draw of its own.

On a real GPU, the bench's scenes of pictures ([bench/README.md](../bench/README.md#completed-rendering-and-the-software-fallback))
draw both ways. An Intel Arc integrated GPU, on a quiet PC, December 2026, GPU time in milliseconds a frame at 1x, the median of
7 rounds with Vulkan and 5 with Direct3D 12:

| Page | Vulkan, a draw each | Vulkan, bindless | Direct3D 12, a draw each | Direct3D 12, bindless |
|---|---|---|---|---|
| One photo filling 1280 by 720 | 0.52 | 0.38 | 0.53 | 0.57 |
| 80 thumbnails | 0.81 | 0.69 | 0.83 | 0.72 |
| 209 covers of 66 by 66 | 0.96 | 0.75 | 1.02 | 0.85 |

At 2x bindless also wins every page but the lone photo with Direct3D 12, though rounds differ more. That photo costs 0.04 ms
more at 1x, and with Vulkan 0.13 ms less, so a run of one picture is drawn as any other: binding its texture by itself would take
a second pipeline to win one and lose the other. No graphics card of its own memory has been measured.

**In Lumina.** The sample backend for [Lumina](../examples/lumina/README.md)'s Vulkan RHI. No GPU speedup has been
measured there. The portable render core stays independent of Vulkan, Slang and descriptor-set layouts.

[RuinPaint.slang](../examples/lumina/Source/RuinPaint.slang) reads instances, colors,
clips, cold records, gradient stops, transforms and pass globals through device addresses. An 88-byte root block
holds eight addresses and five texture heap indices; Lumina passes its address through push constants. Effects
have a separate 16-byte root. Pictures bigger than icons have textures, and slots, of their own, and the engine supplies slots
for its own textures, which are never copied. The shared coverage and animation math comes from the generated HLSL, so the Vulkan host does
not maintain a second paint implementation. The shader accesses textures through the engine's descriptor heap;
buffer addresses do not remove image descriptors. See the Vulkan guidance on
[buffer device addresses](https://docs.vulkan.org/guide/latest/buffer_device_address.html) and
[descriptor indexing](https://docs.vulkan.org/samples/latest/samples/extensions/descriptor_indexing/README.html).

**Immutable roots.** The adapter reuses paint/effect roots whose complete buffer-address
and texture-slot tuple repeats within one `Draw` invocation. Its open-addressed table retains CPU storage but
invalidates GPU addresses at each invocation. Uploaded roots stay immutable; Lumina's frame-slot fence controls
their transient allocation lifetime. Counters distinguish requests, copies, reuse and payload bytes. Standalone
tests exercise key completeness, collisions, growth, reset and failed uploads; the engine self-test compares
cached and uncached rendering byte for byte. This reduces duplicate root uploads without changing draw order.
The self-test reports sample-specific counters, not GPU timing or a general performance guarantee.

**Mixed images and composites.** `Pass::image_batches` and the C API's `ruin_core_pass_items_batched`
merge adjacent image/instance runs only when their global instance indices are contiguous. The portable records
and ordinary pass stream are unchanged. `ruin_core_image_sources` supplies pictures' texture ids and instance indices;
Lumina resolves them into a backend-owned array of heap slots, defaulting other entries to the image atlas.
The vertex wrapper passes the selector in the reserved flat `tail.z` varying; the shared `ruin_image(p, source)`
accessor samples it with `NonUniformResourceIndex`. Distance-field glyphs still select the atlas.

`Pass::texture_batches` and `ruin_core_pass_items_bindless` also merge unmasked layer composites into
adjacent contiguous runs. `ruin_core_texture_sources` gives each picture's texture id or composite's
source pass. Lumina resolves the source pass to its target heap slot, including late backdrop passes. The
same flat selector reaches `ruin_layer(p, source)` for LAYER, BLUR and HOST instances; MASKED keeps its per-draw
layer and separate mask texture. No second selector buffer, larger instance record or extra pass is needed.
The ordinary and image-only interfaces remain available. Target offsets and shared coverage math are unchanged.

Lumina enables this only when its RHI reports **enabled** sampled-image non-uniform indexing. The fallback
shader omits that capability entirely and uses the original per-draw image/layer slots. The uniform path does
not enumerate or resolve selectors. The sample includes the small RHI capability patch it requires.
Selector allocations are persistent and immutable: a complete comparison
of resolved heap slots and table length reuses the address across invocations and frame slots. Changes allocate
a replacement and defer retirement of the old generation through Lumina's submitted and open command lists.
Instance edits, atlas/target replacement and host slot rebinding are included in the comparison; CPU core-pointer
identity is not used as a cache key. Removing all external images and composites, or shutting down,
retires the allocation.
CPU resolution/comparison still runs per invocation. Changed tables upload four bytes per global instance;
unchanged tables upload zero. Sparse patching is not implemented. No GPU speedup is claimed.

Host callbacks, effects, masks, backdrop copies and pass boundaries remain batching boundaries. Pass-item
getters share scratch storage, so the sample owns its outer pass list before a backdrop reads another list.
Tests cover source replacement,
external-to-atlas conversion, fresh-core equivalence and item order. Shader checks compile both variants and
inspect SPIR-V capabilities/decorations; the native self-test compares mixed engine/atlas images against both
the unbatched renderer and the CPU reference. It also rebinds slots between draws in one
command list: both generations match independent unbatched output, and earlier draws keep their original
image selection.

**The remaining costs.** Without batching, a picture with its own texture resolves its
id through `Pictures` to the draw's `Picture` slot. Composites with gaps in global instance order
and masked composites still draw separately. The shader fetches a cold record and follows clip and transform
indices when the item needs them.
These are offsets in directly addressed arrays, not descriptor lookups. Removing every index would enlarge
records, complicate relocation and invalidate more bytes when a buffer grows; pointers alone do not establish
that the resulting shader is faster.

What could still be done:

| Work | Expected advantage | Contract and validation |
|---|---|---|
| Ordered indirect draw packets | Reduces CPU submission work for compatible runs | Lumina has indirect drawing, but a batch also needs per-draw root selection (for example a draw-ID table). Do not assume its current single-root `CmdDraw` interface already does that. Never reorder transparent UI or move draws across host/backdrop/effect boundaries. |
| Inspect accessor lowering and specialize only proven hot paths | May reduce loads, branches and register pressure in the shared paint shader | Compare SPIR-V and CI GPU captures first. Keep the common math and portable accessors; specialize bindings or a small number of item families instead of hand-porting the full shader. |
| Retained upload and resource lifetime contract | Makes engine frame overlap safe without whole-scene uploads | Upload changed ranges, then establish transfer-to-read dependencies. Keep old allocations, texture slots and borrowed external images alive until all queued consumers finish. A valid CPU handle is not evidence that an old GPU address remains live. |

Composite batching and sparse selector updates have still to be compared on CI. Compare
atlas-heavy text, many independent engine images, deep clips, animated radii and filter/backdrop scenes.
CI should report draw count, root bytes, changed upload bytes, CPU submission
time and GPU duration separately; fewer bindings is not evidence of cheaper fragments. Preserve the CPU/GPU
image comparisons, FXC/DXC coverage and Vulkan validation. Batching must not weaken host callbacks, custom effects,
AA controls, texture ownership or frame handoff.

## Inspector and standards completion

The development host's optional `inspector` feature exposes the existing reflector with **Ctrl+Shift+W**.
The CLI's `cargo build -p ruin --features cli,inspector` has it; `--features cli` omits it. Applications opt in with
`ruin` features `window,inspector`; omitting `inspector` removes the host overlay and its shortcut, and omitting
`reflector` as well leaves out that library. Features are additive across a Cargo dependency graph, so a shipping
workspace must not enable them through another dependency.

The overlay owns a separate document and renderer. It shows the element tree, attributes, selected computed
properties, original markup locations, diagnostics and a selected box. It opens picking; while picking, the element under the pointer is selected live (the page gets a pointer leave,
not the hover), a click keeps it and Escape stops picking before a second Escape closes. The outline is a tree: rows close and open, a pick
opens the rows it's in, the arrow keys walk it, and a filter keeps the rows whose element or code line matches.
Widgets only keeps the rows with code sites of their own, nested by those alone, and picks select the widget. Painted picks use `Document::painted_at`, which counts `pointer-events: none` boxes. Focus picks the page's focused element each time focus moves.
In Ruin's window it opens in a window of its own beside the page (`Options::inspector_window`). Over a page, it
docks down the right edge or floats (dragged off by its title bar, moved by it, sized by its
corner, kept within reach on screen), and its Close button asks the host to close it as the shortcut does.
Code sites: the tree keeps, per node, where the app's code built it (a file, line, column and, from C, a
function), interned once per place and nothing on pages that never set one. Rust's widgets and `ui!` record
`#[track_caller]` locations (parts a widget builds in closures take the widget's); C passes `RUIN_HERE`, and
widgets it doesn't place record none. The panel shows a widget's own site, a part's widget's, and the chain of
containers around it. Clicking a site, or a markup file's location, asks the host to open it; Ruin's window runs
`RUIN_EDITOR` (VS Code by default), and other hosts take the request. A site set on an element already shown
appears when the page next changes.
The source view shows a file/fragment name, line, character column and bounded original start tag. Parsed nodes
keep their source through insertion, cloning, moves and templates; runtime-created nodes have no markup source.
This is authorship information, not an assertion that runtime attributes still match the original text.
Per-attribute runtime provenance remains missing; inline diagnostics after edits can still use authored offsets. Fragment
sources are retained for the document lifetime, like stylesheet sources; reuse templates for repeated instances.
Escape closes the inspector before it can close the app. Both one-thread and page/render hosts use ordered, recycled deltas for it. Closing
releases its document and GPU renderer. No overlay document or GPU scene is constructed while it is closed. The
selected box is outlined by its bounds as drawn, not its exact transformed shape. A page on another
device is inspected from a window of its own: [Remote inspection](#remote-inspection).
The collapsed Cascade section explains the base cascade on demand using the rendering cascader itself.
It records expanded longhands, resolved variables, selected/overridden declarations and rollback selection,
with origin, importance, matching specificity, layer names and original stylesheet spans. Inline styles and
presentation hints are labeled as current values rather than pointing into stale markup. Ancestors and UA
defaults are optional views; Refresh works even without page rendering damage. Generated boxes resolve through
their authored owners, including nested markers. The `inspect` feature exposes `Document::inspect_cascade`
without widgets and is omitted from shipping feature graphs. Reports replay ancestry, not layout or painting;
per-property inheritance paths link to their supplying ancestor or reset, including pseudo-elements,
custom properties, invalid-variable fallback and CSS-wide defaulting. These paths explain declaration
origins, not variable/relative-unit dependencies or post-cascade marker adjustments.
The separate lazy Motion view shows retained animation clocks, pause/delay/fill state, resolved property
tracks and samples, actual interrupted transition endpoints and custom-effect parameter ramps. It refreshes
on clock-only frames. Keyframe source snapshots identify the rule applied to the running timeline even while
a replacement stylesheet is pending. `Document::inspect_motion` exposes the same owned data without widgets;
the source metadata and API are excluded when `inspect` is disabled. While Motion is open, an independent
`Document::capture_motion` observer retains up to 32 new transition records with applied before/after base
cascades, source locations, timing declarations and interrupted endpoints. The first observed update
establishes a baseline; existing transitions are not backfilled. Closing or changing selection drops the
observer. Clock-only updates share the baseline; observed restyles replay ancestry. The bound is on record
count, not source bytes. Shipping builds omit the capture registry and hooks. Variable/unit dependencies,
inherited motion consumers and runtime mutation call sites remain open.
See [inspector contracts and limits](inspector.md).
Event inspection uses independent bounded observers in `ruin::document`'s optional `event-trace` feature,
enabled by `ruin::reflector` and also exposed as `ruin/event-trace` for hosts with their own debugger.
The panel retains 128 input outcomes and animation/transition notifications, with frame,
document-clock time, user and the target's selector at capture time. Text, animation/property names and selector labels
are limited to 256 characters each; shortened entries and discarded older records are identified. Pause freezes
capture without replay on resume, Clear affects only this observer, and the selected-element filter limits the
view. Clicking a live event target selects it; removed targets keep their old label without selecting reused IDs.
Input history survives updates even when page damage is `NONE`. Capture neither enables nor drains the
application log; closing drops the observer and reload starts a new history. Multiple observers are independent,
and snapshots can be read on another thread without moving page ownership. Shipping graphs without the
reflector omit the tracing feature and its state. This records input outcomes and animation notifications, not
raw platform input, script mutations, handler call stacks or event bubbling. Those remain debugger extensions.

The C API has an optional `inspector` Cargo feature. Hosts opt a document in with
`ruin_document_enable_inspector`; user 1's Ctrl+Shift+W, Escape, picking and panel input are then routed by the
library. Other users retain their input and focus. The owner updates an independent overlay even when its own
damage is `NONE`. `ruin_document_inspector` borrows that overlay for a separate core/backend; fetching it again
per frame avoids retaining a handle across closing or reopening. Overlay outcomes never masquerade as nodes
of the inspected document. The Rust and C adapters share `InspectorPanel` in `ruin::reflector`.

Lumina enables this in its development sample and renders the overlay with a separate instance of the same
backend. It allocates nothing for the overlay while closed, retires its GPU resources on close, and its self-test
opens, closes and reopens through the shortcut before checking the overlay against the CPU renderer. Set
`RUIN_INSPECTOR=0` when building the sample, and omit the C library's `inspector` feature, to exclude both the
sample adapter and reflector widgets. Capability stubs remain in the C ABI. CI checks the shipping dependency
graph as well as the enabled tests. Godot also exposes Ctrl+Shift+W through its optional `inspector` feature,
enabled by default in the sample. Its overlay uses a separate RenderingDevice surface or CPU texture, follows
the view's zoom, and releases resources on close. Build that extension with `--no-default-features` to omit it.
Ruin's window, `ruin record`, Godot, Unreal and the C adapter share gesture ownership, shortcut handling and
picking in `ruin::reflector::InspectorInput` (a host that scrolls the page itself says how far with
`set_page_offset`); the Godot runtime test checks both rendering paths and input conversion.
Unreal draws the overlay through a separate render-target slot above the page in Slate, at the view's DPI scale.
Ctrl+Shift+W works while the view has keyboard focus; Escape closes it, and closing or loading a new page
retires the overlay's resources. The Unreal self-test exercises the native input bridge, picking, resizing,
closing/reopening and GPU/CPU comparisons. Its Shipping target excludes both the Rust feature and the native
overlay code, using a separate Rust library directory so skipped Cargo builds cannot link the development copy.
The Bevy and macroquad crates have it behind an `inspector` feature, off by default, and Unity's package opens it in the
editor and in development builds when `sync.py` built the library with it. A game with several pages has one open at a
time, for the page under the mouse.

An engine drives all of it through `ruin::reflector::PageInspector`: it offers the page's input there first, and after
each update hands over what changed and, when it can say, how its renderer drew the frame. So recording frames, their
costs, frame capture, Close and the clicked source line work the same in every host, and a new host has one thing to
connect. The C API is the same behind `ruin_document_enable_inspector`, with `ruin_document_show_inspector` for a debug
menu or a device without a keyboard; `ruin_core_update` reports the drawing by itself.

### Remote inspection

Capture and inspect a frame of a page that runs somewhere else, from the computer you develop on: a console's
development kit, a phone, a headset, a car's screen, a watch, or a Playdate on its USB cable. A panel over the page is
no use there: there's no room for it, no keyboard to open it, or no `reflector` in the build. Two desktop programs do
it over TCP ([how to](inspector.md#a-page-on-another-device)). It hasn't been
tried on a phone, a console or a serial port; only tests lose bytes as a serial port does.

**The device's side** is a debug module, `ruin::remote::Device`, compiled in only when a build asks for it (the feature
`remote`, off by default, and a shipping build's dependency graph is checked for it as for the inspector). It listens
to a **link the host gives it** (`ruin::remote::Link`): bytes in, bytes out, polled once a frame after the update,
never blocking. Every platform has a different one, so Ruin has the protocol, and TCP for a desktop, a phone or a
development kit; a host brings the rest: WebSocket for the web, the serial port for the Playdate and the ESP32, the
platform's own debug channel for a console, whose SDK can't be in this repository. Messages are framed and checked, and
sent again on a link that drops bytes, and a big one goes out in pieces over many frames so that the game keeps
running. It sends the page's side of a capture alone; the draws are worked out from that on the computer. Both ends
need the same version of the protocol, which says so rather than guess.

**The computer's side** is `ruin inspect <address>`: the inspector's own panel, in its own window, on a page that isn't
here (`ruin::reflector::RemoteInspector`, over a `ruin::remote::Viewer`).

What goes over the link:

1. **Hello**: Ruin's version, the platform, the pages there are, their sizes and scales, and what this build can do. A
   viewer shows only that.
2. **One frame.** The device captures its next frame and sends it, and everything in the Draw section works on it.
   `FrameCapture` was made for this: it holds the frame by value, points at nothing in the page, and `save` and `load` are
   bytes already (`.ruincap`). A renderer adds what it did with the frame, as it does for the panel now.
3. **The recording.** Each frame's record (`Document::frame_history`) as it happens, for the Cost section: some 180
   bytes a frame, 11 KB a second. A viewer whose link is too slow for that is told how many it missed. What a frame cost,
   element by element, is counted on the device for one frame in twenty, as if drawn afresh: a renderer's own counts,
   which know what it kept, aren't sent.
4. **The tree.** The outline, the page's problems, and the picked element's details, cascade and
   motion, sent again as they change, and picking by a point in the last captured frame, which finds what's there now. The
   panel shows them as values and words, so it needed no page model to read either a document or a link through. While
   Pick is on, the element under the pointer is asked for as it moves, one ask at a time. What happens in the page (input's
   outcomes, animations, transitions) is told of from when the Events section is first shown until it's paused.
5. **Pointing back**: outline an element on the device, and set a property, a class or an attribute there to try it,
   and put it all back. What the app changed itself since is left as it is. An app can turn this down
   (`Device::set_read_only`).

**Pages compiled ahead** ([`examples/small`](../examples/small/README.md): Playdate, Game Boy Advance, Nintendo DS, ESP32, Raspberry Pi Pico, Flipper Zero, Pebble, TI-89, NumWorks)
have no `Document`, so no `FrameCapture` either. They have a small module of their own, which says where the boxes are,
which of them were drawn again and why, how long that took, and what's on the screen: `ruin_small::inspect` on the
device, 4 KB of the Playdate's program, and
`ruin-small-inspect` on the computer. The device answers in lines of text, as a serial console carries them, and sends
numbers alone: the computer has the page's HTML, makes the elements' numbers as the compiler did, and keeps a copy
of the page in step with the device's focus, scrolling, texts and classes. That copy and the device's screen are what it
shows `ruin inspect`, as two pages. It also says which boxes the device has elsewhere than Ruin does. Why something was
drawn again is worked out from what changed on the page, so a redraw for another reason has none. The Playdate's menu runs
it in the stand-in for the console, not yet on one.

**Safety.** A link lets whoever is on it read the page and change it. It's never in a build by default, a network one
listens on this device alone unless the host says otherwise, and then takes a code shown on the device. Five wrong
codes lock it until it makes another. What's sent isn't encrypted, the code included, so a network has to be one you
trust. The other way round, the viewer opens only files that are on the computer, and refuses a frame with shapes at no
place or of endless size, but a device that means harm can still send one that takes all its time or memory to draw.

### Standards policy and remaining audit

CSS is maintained as modules at different levels; “CSS3” is not a single completion checklist. Use the
[CSS snapshot](https://drafts.csswg.org/css-snapshot/) as the module inventory, then record supported syntax,
semantics, diagnostics and tests per module. Prefer standard names when their semantics fit. Do not strip prefixes
blindly: the [Compatibility Standard](https://compat.spec.whatwg.org/#text-fill-and-stroking) specifies the
`-webkit-text-fill-color` and `-webkit-text-stroke*` names themselves. Text fill is implemented, including
inheritance, currentColor, CSS-wide resets, transitions and keyframes. Text strokes are implemented too,
with animated color, discrete width animation and computed-width inheritance;
no unprefixed aliases are invented. Other unsupported prefixed properties do not advise using an unprefixed
name which may not exist.

`nav-up/right/down/left` are in the [CSS UI 4 working draft](https://drafts.csswg.org/css-ui-4/#nav-dir), rather
than an established browser-wide routing API. They route arrows/d-pad input to the first matching ID in
tree order, including ordinary elements without `tabindex`. Self-targets hold focus without scrolling (a
`Blocked` outcome, as at a `navscope` wall, matching `:nav-blocked`, a Ruin extension); missing,
disabled or hidden targets fall back to geometric navigation. Focus remains per-user, survives live reload,
and leaves a target when it is removed, disabled or hidden. Text editing, control keys and `navkeys="app"` keep
precedence. Each document is its own root context: `current`, `root` and nonexistent named frames resolve
locally. A FocusDomain is not a target registry; cross-document routing still needs a host contract.
See [input](input.md#directional-focus-routes-draft-css-ui) for syntax and limits. Routes support discrete
animation, including escaped ID selectors.

Remaining standards work is tracked once in [Milestones](#milestones): animation breadth,
text/navigation gaps and conditional rules. Fixes to existing support take
priority over advertising new syntax. [Status](#status) and the compatibility report keep known differences visible.

## Where each piece comes from

| Piece | Source | How |
|---|---|---|
| Node tree, events, invalidation | slate-rs (ideas) | Re-implemented as a generational arena with dirty bits; slate-rs's `Reply` deferred effects and snapshot-then-route event handling carry over. Its `Rc<RefCell>` tree doesn't. |
| Layout | [taffy](https://github.com/DioxusLabs/taffy) 0.16 (code) | Copied whole into `ruin::flow` (MIT, its notice kept): CSS block, flexbox and grid, tested against browsers, with its own layout cache. Ruin's own from there, cut to what Ruin lays out with, its lengths plain integers rather than tagged pointers, so it can be changed to pool its scratch and fit how Ruin caches. |
| Threads | [rayon](https://github.com/rayon-rs/rayon)'s pool, `rayon-core` (dependency, feature `threads`) | The default `Jobs`: a batch's runs on rayon's global pool. Everything else about splitting work (how big a run is, which worker it gets, applying results in order) is Ruin's, so a host's own job system runs the same batches. |
| Shaping and glyphs | Glyphux | HarfRust shaping, bidi and line breaking through `glyphux-gpu`; MSDF glyphs from its atlas on the GPU. Ruin adds what UI text needs on top: caret, selection, ellipsis, a shaping cache, atlas pinning, and a small-size path for crisp body text. Fonts are the built-in Inter and what the host adds; with system fonts on, also the installed fonts, found by a scan of the platform's font directories that reads only each file's name, OS/2 and fvar tables, once per process, and loaded when a page first names them. A paragraph with a glyph its fonts lack is laid again with the fallback fonts: the host's (`Document::add_fallback_font`, at the text's weight where the font has a `wght` axis), then with system fonts on the platform's. Emoji (UTS #51's presentation and sequences) are spans of their own in a color font, ahead of the plain fonts that have the character. The CLI and the playground give every page Noto Sans Arabic and Noto Sans Hebrew, which the web build fetches the first time a page has text in those scripts. |
| Analytic antialiasing | Ruin's own | Trapezoid-CDF pixel coverage, a Jacobian clamp and rounded-rect, border and dash evaluators in a UI-specific paint layer with compact instances, y-down coordinates, retained per-node instance ranges and a clip stack that intersects. |
| CPU reference renderer | Ruin's own | A CPU rasterizer for the display list; GPU output is image-compared against it, and agents get deterministic PNGs from it. Its loops over rows of pixels go through [Warpforge](https://github.com/Azazel-Labs/warpforge)'s `wide!` (dependency), which compiles each for AVX2 as well and picks at run time. Every version gives the same pixels, and runs on whatever thread calls it. |
| Animated vector content | Ruin's Lottie implementation and vector/effect primitives; external code evaluated individually | Lottie emits native drawing commands (see [Unified content and rendering direction](#unified-content-and-rendering-direction)). |

## The subset

The tables below summarize support; they are not an exhaustive CSS inventory. `ruin spec` prints the current
property and element registries, accepted values and diagnostics. The compatibility report also lists missing
standard features, Ruin additions and differences. Keep these sources together when support changes.

### Markup

The parser accepts HTML-shaped elements, attributes, text and comments. Prefer explicit closing tags and
quoted attributes. It reports malformed input, but also performs limited recovery, including optional end tags;
it is neither a strict XML parser nor the full browser HTML parser. The
[element registry](../crates/ruin-css/src/dom/markup.rs) is the complete list.

| Elements | Current behavior |
|---|---|
| `html`, `head`, `body`, `title`, `meta`, `link`, `style` | Document structure, metadata, style sheets and component files |
| `div`, `section`, `header`, `footer`, `nav`, `main`, `aside`, `article`, `form`, `fieldset`, `legend`, `address`, `blockquote`, `figure`, `figcaption`, `dl`, `dt`, `dd`, `ul`, `ol`, `menu`, `li` | Block containers with user-agent defaults, and list markers on `li`; browser form submission is not implemented |
| `template`, `slot` | A named component definition for a bound page. A slot takes the caller's children here and in a template registered by `Document::define_element`. |
| `p`, `h1`–`h6`, `pre` | Text blocks; `pre` preserves whitespace and ignores its initial newline |
| `q` | Inline quotation, with language-aware generated marks and optional `cite` metadata |
| `ruby`, `rt`, `rp`, `rb` | Ruby annotation: `rt` sets its half-size text over (or under) the base before it; `rp`, the fallback parentheses, is hidden; `rb` is inline text in the base. `rt`, `rp` and `rb` end themselves |
| `span`, `a`, `b`, `strong`, `i`, `em`, `small`, `sub`, `sup`, `code`, `kbd`, `samp`, `var`, `cite`, `dfn`, `mark`, `s`, `del`, `u`, `ins`, `abbr`, `bdi`, `bdo`, `time`, `label` | Inline elements, with typography/control behavior where supplied by the user-agent sheet and input system |
| `table`, `caption`, `colgroup`, `col`, `thead`, `tbody`, `tfoot`, `tr`, `td`, `th` | CSS tables, with HTML's `colspan`, `rowspan` and `span`, and its older `border`, `cellpadding`, `cellspacing`, `width`, `height`, `align`, `valign`, `bgcolor` and `nowrap` as declarations any rule overrides. No `tbody` is added around a table's own rows |
| `br`, `hr`, `button` | Line break (with `clear`, in CSS or as its attribute, what's after it goes under the floats), thematic rule, focusable button |
| `input`, `textarea` | Text/password editing, checkbox, radio and range; multiline editing through `textarea`. Specialized browser validation/input types are not complete. |
| `select`, `option`, `optgroup` | Drop-down and single/multiple list selection |
| `img`, `canvas`, `lottie` | Images, host drawing and the implemented Lottie subset; canvas/Lottie children are fallback and not rendered |
| `svg`, `g`, `path`, `rect`, `circle`, `ellipse`, `line`, `polyline`, `polygon`, `defs`, `linearGradient`, `radialGradient`, `pattern`, `stop`, `clipPath`, `mask`, `symbol`, `use`, `marker`, `text`, `tspan` | SVG subset described under Vector drawing, Masks and SVG text |
| `script` | Script blocks in the language `type` names, run by a runtime the host registers (`ruin::script`); Ruin runs no language itself. With no runtime for the type, `ruin::script` reports `script-no-runtime` |
| `math`, `mrow`, `mi`, `mn`, `mo`, `mtext`, `ms`, `mspace`, `mfrac`, `msqrt`, `mroot`, `msub`, `msup`, `msubsup`, `mmultiscripts`, `mprescripts`, `munder`, `mover`, `munderover`, `mtable`, `mtr`, `mtd`, `mpadded`, `mphantom`, `merror`, `mstyle`, `semantics`, `annotation`, `annotation-xml`, `maction` | Formulas, as MathML Core lays them out, with the feature `math` (on by default) |
| `scene` | Recognized as planned, with diagnostics; draws nothing |

On a [bound page](binding.md), `{{expr}}` supplies text and attribute values. `{{if …}}` chooses siblings and
`{{for …}}` repeats them. `class:`, `style:` and `on:` bind individual classes, CSS properties and events.
Single braces are text. `ruin check` warns (`single-braces`) of a `{name}` that the page has in double ones elsewhere.
Nothing between `{{raw}}` and `{{/raw}}` in one text is read for braces. An expression can be an object, a list or `null`, up to 64
deep, for functions and components to take whole, and `json(...)` writes any value as JSON.
An expression can supply an inline default with `title ?? 'Adventurer'`. Only absence or null evaluates
the fallback. Even one direct read without a fallback makes an input required. Attribute names are lowercase in
the tree, as HTML's are, and a template's `showHealth` is the attribute `showHealth`, `showhealth` there.
A named `<template>` defines a component for that page. Binding removes the definition and expands each
instance into ordinary children in the same tree. There is no separate shadow tree or browser template API.
Default and named slots take direct children from the caller, retaining the caller's loop variables and
falling back to their own content when empty. An event handler in a template can use `emit('equip')` to call
the instance's `on:equip` handler. Binding resolves that connection and checks inputs and slot assignments.
An omitted required component input gives a `missing-component-input` warning at the call.
An absent field read from a supplied record gives a `missing-component-field` warning
there while the read is active. A direct `??` default makes that field optional.
When an input or event payload chooses between records with `??`, all fields come
from the same selected record, including fields used as lists.
The rest of the template remains live. Filled slots suppress warnings about their unused fallbacks.
A component's `bind:value="{{settings.volume}}"` connects a control to a caller's scalar or record field.
The binding follows the input through nested templates. List items and calculated expressions are read-only.
A template's `state="open: false"` names values that each instance has for itself, and `on:activated="{{open = !open}}"`
changes one. They belong to the instance's place in the page, so they move with a keyed row and go when it goes.
A row of a list, a whole list and a component each remember what they were last worked out from, and are passed over while it's all the same:
the stamps of the program's values, and of the records they're in the fields they read, which are compared, since a write to a list
doesn't say which record it was. A part that's passed over is still put in its place among its siblings.
A page can link a file of named templates with `<link rel="components" href="cards.html">`.
Ruin loads each address once before binding and keeps the source locations in each file. Component files
contain definitions only. The page supplies the links, including any other component files. A `<style>` right inside a
template styles what's written in that template, and the component's own element. A node is matched by where it's written (its source and
span), so slotted content and nested components keep their own styles. Such a rule counts as nearer than one in no
`@scope`. On the component's element it counts as one of the page's that comes first.
For [other front ends](front-ends.md#sharing-html-components), `bind::ComponentLibrary` keeps definitions
available in the page. Each set of input names and filled slots shares a compiled program for that template.
Values, handlers and live children belong to each host. When input or slot names change, Ruin validates the new bindings and applies them
to the host's existing nodes. Each slot keeps its place among siblings, even with an empty fallback.
Only the selected content of a changed slot is replaced. Each filled slot has its own reconciler.
Front ends can inspect each definition before mounting with `ComponentLibrary::describe`. The compiler
infers external inputs, editable names, slots and events from the template, including fallback content.
Emitted actions carry the host node, name and optional value, available as `$event` in a listener. Binding one
component as the root of a model also keeps its host and reads the definitions from the document.
ID lookup skips the contents of unexpanded definitions.
The parser reports retired binding attributes as errors (`old-binding`). [Upgrading a page](binding.md#upgrading-a-page) covers the replacements.

Attributes cover identity/classes, inline styles, media addresses, control values and selection, focus, drag/drop
and SVG geometry/presentation. `data-*` supports selectors and host data. `navkeys="app"` gives a widget
its own directional keys and committed text after native controls; `navkeys="dpad"` leaves controls Left and
Right (a checkbox turns off and on) and moves the focus on Up and Down, for menus driven by a pad. `navscope`
keeps directional focus inside an element (Tab still leaves), and `-ruin-spatial-navigation-contain: contain` looks
inside it before beyond it. `accesskey` presses its element with a key or a gamepad's button wherever the focus is
([how](input.md#a-key-for-a-button-accesskey)). A finger on a remote's or a gamepad's touch surface (`Input::Swipe`) takes the same steps through
the same code, and winds sliders ([how](input.md#remotes)). See [input.md](input.md) for routing and [engines.md](engines.md) for host drawing and
textures. An `on<event>` name does not install an embedded script runtime; the host implements behavior.

Rust hosts can register [application commands](commands.md). Bound button activations, keyboard and gamepad
shortcuts and explicit requests share the same state and queue. The nearest state on the target or its ancestors
wins, followed by the document, window and application. A disabled action blocks fallback. The host handles
the queue and updates state. This registry is created on demand and is independent of the event log.

SVG presentation attributes enter the author cascade below author stylesheet rules. Unknown or unsupported
features should be reported; known implementation differences remain listed under [Status](#status).

### Selectors

Type, `.class`, `#id`, `*`, `[attr]` and `[attr=value]`, compound selectors (`button.primary`), descendant (`a b`) and
child (`a > b`), next-sibling (`a + b`) and subsequent-sibling (`a ~ b`) combinators, selector lists, and the pseudo-classes `:hover`, `:active`, `:focus`, `:focus-visible`, `:focus-within`, their per-user forms `:hover-by(n)`, `:active-by(n)`, `:focus-by(n)`, `:focus-visible-by(n)` and `:focus-within-by(n)`, `:disabled`, `:enabled`, `:checked`, `:open`, `:modal`, `:popover-open`, `:placeholder-shown`, `:root`, `:scope`,
`:empty`, `:any-link`, `:link`, `:visited`, `:defined`, `:state()`, `:target`, `:dir()`, the form states `:required`, `:optional`,
`:read-only`, `:read-write`, `:default`, `:indeterminate`, `:valid`, `:invalid`, `:user-valid`, `:user-invalid`,
`:in-range` and `:out-of-range`,
`:first-child`, `:last-child`, `:only-child`, `:nth-child(an+b)`, `:nth-last-child()`, `:nth-of-type()`,
`:nth-last-of-type()`, `:first-of-type`, `:last-of-type` and `:only-of-type` (`odd`, `even`, `3`, `2n+1`, `-n+3`), for drag and drop `:-ruin-drag`, `:-ruin-drop` (`:-ruin-drop(valid)`) and `:-ruin-drop(active)`, and Ruin's `:nav-blocked` and `:nav-blocked()` (see [input](input.md)).
Sibling combinators follow
[Selectors](https://www.w3.org/TR/selectors-4/#adjacent-sibling-combinators): they compare element siblings
under the same parent, skipping text/comments; hidden elements still count. Mixed child/descendant/sibling
chains backtrack correctly, including subjects with `::before`/`::after`. `@supports selector()` recognizes them.
The pseudo-elements are `::before`, `::after`, `::marker`, `::placeholder` (the element a field shows its text in, while
that's its placeholder), `::first-letter` (a generated box before the rest of its text node, which stays whole in the
document: `Tree::letter_len` says how much of a text's start isn't laid out in its own place), `::first-line` (each element with text in
the line gets a node that has its style there and is never rendered; the text is laid out in those styles for its first
line, and what's after it in its own) and the highlights: `::selection`, `::highlight(name)`, `::target-text`,
`::spelling-error` and `::grammar-error`. A highlight is no box, so its rules are matched when text is highlighted, for
the elements that text is in, and never when styles are computed: a page that highlights nothing does no work for them.
Each property goes down from highlight to highlight, not from the element. They take what draws text another way and
moves none of it: `color`, `background-color`, the `text-decoration` properties, `text-underline-offset` and `-position`,
`text-shadow` and `-webkit-text-fill-color`. A rule for `::placeholder`, `::first-letter`, `::first-line` or a highlight
keeps the declarations that apply to it, and warns about the rest.

What's highlighted is a `TextRange`, two places in the document's own text nodes. `text_range.rs` finds where that is in
the laid-out text, whose white space is collapsed and whose letters `text-transform` may have changed, by going through
both side by side. The highlights are worked out again when they or the layout change or something is restyled, and only
the texts whose highlights came out different are painted.

The rule index separates descendant dependencies from preceding/following-sibling dependencies for class, ID,
attribute and interaction-state changes, including tests nested in logical pseudo-classes and position filters. A run of `+` visits only its
maximum following-element distance; `~` visits following siblings. Descendants are rematched only when the
selector path requires it (ordinary inheritance still propagates). Insertions, removals and moves rematch the
affected sibling lists, or their subtrees when necessary, only while active rules depend on those relationships.
General-sibling matching caches prefix results for each selector suffix and element during one cascade over an
immutable tree and sheet set. This avoids repeating a full scan of earlier siblings for every row. Cache state
never survives a mutation/pass. Functional tests check visit counts, mutation scope, fresh-frame equality and
worker parity; no timing improvement is claimed. Low-level cascade users must consult both
`RuleIndex::affects_descendants` and `affects_siblings` when queuing mutation restyles; `SiblingRestyle` carries
both `preceding` and `following` element distances and whether their subtrees need restyling. States change all the
time, so they're told apart: `RuleIndex::state_reach` has the same answer for one state of one element, from what the
selectors that test that state ask of the element with it (its `id`, a class, the tag, an attribute). Column
combinators (`||`) remain unsupported.

`:nth-child(an+b of S)` and `:nth-last-child(an+b of S)` count only element siblings matching the complex-selector
list `S`, including the subject. `of S` is not part of `:nth-of-type()` or `:nth-last-of-type()`. Hidden elements
still count unless excluded, as in `:nth-child(even of :not([hidden]))`. The filter is strict: one invalid argument
invalidates the rule; nested `:is()` and `:where()` keep their forgiving behavior. Specificity is one pseudo-class
plus the most specific filter argument. Logical functions and position filters share a 32-level nesting limit.
Each filter builds ranks once per parent within an immutable cascade pass, including nested filters; the public
standalone matcher does not retain selector-identity caches. Membership changes rematch the affected direction,
composing inner and outer relationships when both directions or descendant subtrees are involved.
See [Selectors 4 structural positions](https://www.w3.org/TR/selectors-4/#the-nth-child-pseudo) and
[the filtered rows example](../examples/filtered-rows.html).

[`:has()`](https://www.w3.org/TR/selectors-4/#relational) takes a list of relative selectors, each starting with
a descendant relation, `>`, `+` or `~`: `.card:has(> img)`, `li:has(+ li.active)`. It's strict, like `:not()`;
its specificity is its most specific argument's; it can't hold another `:has()` or a pseudo-element. Each argument
is stored as a complex selector ending in the element it's written on, the anchor, and is matched from the elements
it can find: the anchor's children, its descendants, its next sibling or its following siblings (and theirs, when
the argument goes down from there). The rule index keeps the features arguments test and the compounds `:has()`
is written on, with what their selectors style from them. A class, ID, attribute or state change on an element
restyles the ancestors that could be anchors (and their siblings, for arguments starting with `+` or `~`), and an
added, moved or removed element does the same from its parent up. An argument whose `:is()` or `:lang()` can read
above the anchor also restyles the changed element's subtree.

Attribute tests support `=`, `~=`, `|=`, `^=`, `$=` and `*=`. The [Selectors case flags](https://www.w3.org/TR/selectors-4/#attribute-case)
`i` and `s` force ASCII-insensitive and exact value matching, respectively. Without a flag,
[HTML's attribute list](https://html.spec.whatwg.org/multipage/semantics-other.html#case-sensitivity-of-selectors)
sets insensitive defaults on HTML elements, including `dir`, `lang` and `type`; SVG defaults remain sensitive.
Stored values keep their original text. Element HTML/SVG identity survives moves and clones, and participates
in `*-of-type` counting. Fragment insertion and element creation use their parent's context. This is still an
HTML-shaped parser: element/attribute names are lowercased; XML namespaces, namespace selector syntax,
and complete browser foreign-content parsing are not implemented. MathML's elements have an identity of their own as
SVG's do.

`:not()`, `:is()` and `:where()` accept lists of complex selectors, with nesting up to 32 levels. `:not()`
and `:is()` take the specificity of their most specific argument, whether it matched or not; `:where()` adds
none. `:is()` and `:where()` discard invalid arguments while keeping valid ones, with a diagnostic for each
discarded argument; an invalid argument invalidates the whole `:not()` rule. Arguments support descendant,
child, adjacent and general sibling combinators, but cannot contain pseudo-elements. These functions can appear in any compound, including before `::before` or
`::after`. Changes to nested class, ID, attribute, interaction and structural tests invalidate the same elements
as ordinary selector tests. The dependency compiler composes inner relationship paths with the outer selector
without expanding combinations of alternatives. Positive alternatives index their rightmost subject's
class/ID/type; ancestor or sibling keys are never mistaken for subject keys. Negation uses no such shortcut
unless another part of the compound provides one. Prefix caches distinguish nested arguments within the
immutable cascade pass, so one failed alternative cannot hide a different successful one.
This follows [Selectors 4 logical combinations](https://www.w3.org/TR/selectors-4/#logical-combination).
See [the selector example](../examples/logical-selectors.html).

`:lang()` tests the nearest inherited `lang` attribute. It accepts identifiers or strings, lists and quoted or
escaped wildcard ranges, following [Selectors 4](https://www.w3.org/TR/selectors-4/#the-lang-pseudo) and
[RFC 4647 extended filtering](https://www.rfc-editor.org/rfc/rfc4647.html#section-3.3.2). An explicit empty attribute
stops inheritance: `:lang("")` matches unknown language, while `:lang("*")` matches tagged content, including `und`.
A function adds one pseudo-class of specificity regardless of its list length. Language changes invalidate
inheriting descendants and the sibling/filtered-position relationships that depend on them. Language owners and
normalized tags are cached within each immutable cascade pass, with iterative ancestor walks.

Ranges and tags use RFC 5646 canonical aliases, extension ordering and extlang form from a pinned IANA registry;
for example `iw` and `he`, or `cmn` and `zh-cmn`, compare consistently. Private-use and extension payloads stay
opaque. Where nothing around an element has a `lang`, the page's `<meta http-equiv="content-language" content="fr">` says
its language, for everything `lang` does, as HTML's pragma-set default language does. No locale negotiation, default
language from an HTTP header or XML attribute-namespace interpretation is provided; set `lang` on the page/container and
on translated overrides. `lang` does not set writing direction,
change the translator's locale, or enable locale-specific casing/shaping. See [localization](localization.md).
Chrome 158.0.8127.108's captured queries use older identifier/prefix behavior: quoted/list/wildcard ranges,
canonical aliases and implicit intermediate-subtag matching differ. Tests distinguish that browser subset from
the Level 4/RFC expectations. [The language example](../examples/language-styles.html) shows inherited styling.

`:dir(ltr)` and `:dir(rtl)` read the nearest `dir` attribute that says `ltr` or `rtl` (ASCII case-insensitive), on
the element or an ancestor, as the user-agent sheet's `direction` follows it; without one it's left to right. `auto`
and invalid values leave it to the parent. They share `:lang()`'s inherited-attribute test, cache and invalidation.

Links (`:any-link`, `:link`) are HTML `a` and `area` elements with an `href`; with no history, `:visited` never
matches. `:scope` is the element that an `@scope` starts at, and the root element outside one. `:defined`
fails for an HTML element whose tag is a valid custom element name until the app defines it
(`Document::define_element`, `ruin_document_define_element`), as `customElements.define` does. A definition fills
each such element in once, from its template (a `<slot>` in it takes the element's own children, as a shadow root's
does, but in the light tree: page rules reach the template's nodes), adds its default attributes, sheds its style
sheet at user-agent origin and gives it a `Behavior` that takes presses, drags, keys, the wheel and (while it's
focused) gamepad buttons and sticks before Ruin's own handling.
`:state(name)` matches while the host has turned custom state `name` on for the element (`Document::set_custom_state`,
`ruin_document_set_custom_state`), as `CustomStateSet` does; changing one restyles what reads it. `:empty`
counts element children and non-empty text, not comments; an `input` is always empty and a `textarea` is by its
starting text, but other controls' anonymous boxes count. Adding or removing a child, or emptying or filling a text,
restyles its parent (and what its selectors reach) while a rule tests `:empty`. `:target` is the element the host
names with `Document::set_target` (`ruin_document_set_target`).

The form states follow [HTML's selectors](https://html.spec.whatwg.org/multipage/semantics-other.html#pseudo-classes).
What attributes say is read as selectors match: `:required` and `:optional` on the inputs `required` applies to,
`select` and `textarea`; `:read-write` on text fields and text areas that aren't `readonly` or disabled;
`:default` on checkboxes and radio buttons `checked` in markup, options `selected` in markup and a form's first
submit button. What values say is kept by the document in element states, updated as values change:
constraint validation of `required` (an empty text field, an unchecked checkbox, a radio group with none checked,
a select with nothing or its placeholder option chosen), `type="email"` (and `multiple` lists) and `type="url"`
syntax, a number field's value being a number within `min`, `max` and `step`, and `minlength` when a user made the
value. Disabled, `readonly`, and reset or plain buttons aren't candidates. A form is `:valid` or `:invalid` by the
controls it owns (its descendants, but those of a nested form), which `Document::is_valid` tells the app. `:user-valid` and `:user-invalid` add that a user
changed the control: a checkbox, radio button, slider or select at once, a text field when the focus leaves it.
`:in-range` and `:out-of-range` hold for number fields with a numeric `min` or `max`, and sliders (always in range).
`:indeterminate` is a checkbox the host made so (`Document::set_indeterminate`), until a user toggles it, or a radio
button whose group has none checked. While rules test `:default`, `:valid` or `:invalid`, changes to a form's
controls (one added, removed, made valid or invalid, disabled or retyped) restyle the form and what it holds.

### Compatibility reporting

The [online CSS inventory](https://azazel-labs.github.io/Ruin/conform/#compatibility) joins
Ruin's property registry to a pinned W3C Webref inventory, so missing properties remain visible.
It also lists selectors, at-rules, functions, descriptors and value grammars, with separate additions
and behavior differences. See [the inventory maintenance guide](../conform/compatibility/README.md).
Its layout fixture percentage is not a percentage of CSS implemented. A recognized property still
has only the accepted value subset shown by `ruin spec`.

### Properties

| Group | Properties |
|---|---|
| Box | `display` (`block`, `flow-root`, `contents`, `inline`, `inline-block`, `flex`, `inline-flex`, `grid`, `inline-grid`, `grid-lanes`, `inline-grid-lanes`, `table`, `inline-table`, `table-row`, `table-cell`, `table-row-group`, `table-header-group`, `table-footer-group`, `table-column`, `table-column-group`, `table-caption`, `list-item`, `ruby`, `ruby-text`, `math`, `none`, and Ruin's `-ruin-layout(<name>)`, a layout the app defines, its inputs custom properties), `position` (`static`, `relative`, `absolute`, `fixed`), `z-index`, `inset`, `top`/`right`/`bottom`/`left`, `anchor-name`, `position-anchor`, `anchor-scope`, `position-area`, `position-try-fallbacks`, `position-try-order`, `position-try`, `@position-try`, `position-visibility`, `anchor()`, `anchor-size()` and `anchor-center` (see [anchor.md](anchor.md)), `width` and `height` (lengths, `auto`, `min-content`, `max-content`, `fit-content`, `fit-content(<length-percentage>)`, `stretch`), `min-*`, `max-*`, `aspect-ratio` (a ratio, `auto`, or both), `box-sizing`, `field-sizing` (`fixed`, `content`), `will-change`, `overflow` and `overflow-x`/`-y`/`-inline`/`-block` (`visible`, `hidden`, `clip`, `scroll`, `auto`), `scrollbar-gutter` (`auto`, `stable`, `both-edges`), `scrollbar-width` (`auto`, `thin`, `none`), `scrollbar-color`, `scroll-behavior`, `scroll-snap-type`, `scroll-snap-align`, `scroll-snap-stop`, `scroll-padding*` and `scroll-margin*` (with logical longhands), `overscroll-behavior` and `overscroll-behavior-x`/`-y`/`-inline`/`-block` (`auto`, `contain`, `none`), `overflow-anchor` (`auto`, `none`), `float` (`left`, `right`), `clear` (`left`, `right`, `both`), `shape-outside` (a basic shape, `margin-box`, `border-box`, `padding-box`, `content-box`, a gradient, `url()`, `image-set()`), `shape-margin`, `shape-image-threshold`, `contain` (`layout`, `paint`, `style`, `size`, `inline-size`, `content`, `strict`; style containment scopes quotation depth and counter mutations; size containment sizes the box as if empty in its axes, with the inline axis horizontal), `content-visibility` (`visible`, `auto`, `hidden`), `contain-intrinsic-size` with `-width`, `-height`, `-inline-size` and `-block-size` (`none`, a length, and `auto` before either) |
| Spacing | `margin`, `padding`, and their sides; `gap`, `row-gap`, `column-gap` (and by their old names, `grid-gap`, `grid-row-gap`, `grid-column-gap`); logical properties: `margin-block`/`-inline` and `padding-block`/`-inline` with their `-start`/`-end` sides, `inset-block`/`-inline` and sides, `border-block`/`-inline` with sides and `-width`/`-style`/`-color`, `border-start-start-radius` and the other three corners, `inline-size`, `block-size` and their `min-`/`max-` forms (block and inline sides follow `writing-mode`, inline sides swapped by `direction: rtl`) |
| Flex | `flex`, `flex-direction`, `flex-wrap` (with `balance`, which shares items out so the longest line is as short as it can be), `flex-line-count`, `flex-flow`, `flex-grow`, `flex-shrink`, `flex-basis` (with `content` and `fit-content(<length-percentage>)`), `order` (also for grid auto-placement), `justify-content`, `align-items`, `align-self` (`self-start` and `self-end` follow the item's own `direction`; `baseline` and `last baseline` line items up by their first or last lines), `align-content`, each with `safe` or `unsafe` before a positional keyword |
| Alignment, flex and grid | `justify-items`, `justify-self`, `place-content`, `place-items`, `place-self` (for self-alignment, `auto` follows the container's item alignment and `normal` selects the layout's default). Only `justify-*` and the second value of `place-*` accept `left` and `right` |
| Lists | `list-style`, `list-style-type`, `list-style-position`, `list-style-image` |
| Pictures | `object-fit`, `object-position` |
| Color schemes | `color-scheme`, `accent-color`, `print-color-adjust`, `forced-color-adjust` |
| Math | `math-style`, `math-shift`, `math-depth` |
| Multi-column | `columns`, `column-count`, `column-width`, `column-gap` (`normal` is 1em in a multi-column box), `column-fill` (`balance`, `auto`; `balance-all` is `balance`), `column-span` (`none`, `all`), `break-before`/`break-after` (`auto`, `avoid`, `avoid-column`, `column`; the page values parse and break nothing), `break-inside` (`auto`, `avoid`, `avoid-column`, `avoid-page`), `page-break-before`/`-after`/`-inside`, `orphans`, `widows` |
| Gap decorations | `column-rule` and `row-rule` (each a list, with `repeat(<integer> \| auto, ...)`), their `-width`/`-style`/`-color`, `-break` (`normal`, `none`, `intersection`), `-visibility-items` (`normal`, `all`, `around`, `between`) and `-inset` with `-inset-cap`, `-inset-junction` (and the `-start`/`-end` of each), `-inset-start` and `-inset-end` (a length, a percentage or `overlap-join`); `rule` and `rule-*` for both; `rule-overlap` (`row-over-column`, `column-over-row`). On grids, flex boxes and multi-column boxes |
| Grid | `grid-template-columns`, `grid-template-rows` (with `[line names]`, or `subgrid` and names), `grid-template-areas`, `grid-template`, `grid`, `grid-auto-columns`, `grid-auto-rows`, `grid-area`, `grid-column`, `grid-row` (by number, name or span), `grid-auto-flow`; with `display: grid-lanes`, `fit-tolerance` (`normal`, `infinite`, a length or a percentage), `grid-lanes-direction` (`row` or `column`, `fill-reverse`, `track-reverse`), `grid-lanes-pack` (`normal`, `dense`) |
| Tables | `border-collapse`, `border-spacing` (one or two lengths), `caption-side` (`top`, `bottom`), `empty-cells`, `table-layout` (`auto`, `fixed`); on a table's parts, `visibility: collapse` (rows, columns and groups of them), `vertical-align` and the border style `hidden` |
| Paint | `background` / `background-image` (any number of layers) / `background-color`, `background-size` (lengths, `auto`, `cover`, `contain`), `background-position` (one to four values, including edge offsets), `background-repeat` (`repeat`, `no-repeat`, `round`, `space`, `repeat-x`, `repeat-y`), `background-position-x`/`-y` (with edge offsets), `background-clip` (`border-box`, `padding-box`, `content-box`, `text`), `background-origin`, `background-attachment` (`scroll`, `fixed`, `local`), `background-blend-mode` (all sixteen modes), `linear-gradient()`, `radial-gradient()` (`circle`/`ellipse`, an extent keyword or explicit radii: one length for a circle, two lengths or percentages for an ellipse), `repeating-linear-gradient()`, `repeating-radial-gradient()`, `conic-gradient()` (`from`, `at`, stops at angles or percentages), `repeating-conic-gradient()`, `url()` images (loaded as an `img`'s `src` is; `image-rendering` applies), `image-set()` of those and gradients (also in `border-image-source` and `list-style-image`), `border`, `border-width`/`-color`/`-style` (`solid`, `dashed`, `dotted`, `double`, `groove`, `ridge`, `inset`, `outset`) per side, `border-radius` per corner, with one radius or two (`50% / 60% 40%`), `corner-shape` and its longhands by corner, side and writing direction (`round`, `squircle`, `square`, `bevel`, `scoop`, `notch`, `superellipse()`), `box-shadow` (outer and inset), `outline`, `outline-width`/`-style`/`-color`/`-offset`, `opacity`, `isolation` (`auto`, `isolate`; see Opacity), `mix-blend-mode` (all sixteen modes; see Blend modes), `filter` (`blur()`, `brightness()`, `contrast()`, `drop-shadow()`, `grayscale()`, `hue-rotate()`, `invert()`, `opacity()`, `saturate()`, `sepia()`; see Filters), `color`, `clip` (`rect()`, on boxes out of flow), `clip-path` (`url()`, or `inset()`, `xywh()`, `rect()`, `circle()`, `ellipse()`, `polygon()`, `path()` or `shape()` in any geometry box, or a box alone) |
| Text | `font` (style, small caps, weight, width, size, line height and family; resets feature settings, kerning, variants, optical sizing, size adjustment and variation settings), `font-family`, `font-size`, `font-weight`, `font-style` (`oblique` with an angle too), `font-width` (and `font-stretch`: a percentage or a keyword), `font-variation-settings`, `font-optical-sizing` (`auto`, `none`), `font-size-adjust` (`none`, or a number or `from-font`, by `ex-height`, `cap-height`, `ch-width`, `ic-width` or `ic-height`), `font-synthesis` and its `-weight`, `-style`, `-small-caps` and `-position` longhands (the last two read, with no effect: neither is synthesized), `line-height`, `text-align` (with `-webkit-left`, `-webkit-right`, `-webkit-center`), `direction` (`ltr`, `rtl`, and the `dir` attribute; sets the containing block's paragraph base as well as box order and start/end alignment), `unicode-bidi` (`normal`, `embed`, `isolate`, `bidi-override`, `isolate-override`, `plaintext`), `letter-spacing`, `white-space` (`normal`, `nowrap`, `pre`, `pre-wrap`, `pre-line`, `break-spaces`, or a `white-space-collapse` and `text-wrap-mode` pair), `white-space-collapse` (`collapse`, `discard`, `preserve`, `preserve-breaks`, `preserve-spaces`, `break-spaces`), `text-wrap` and its `text-wrap-mode` (`wrap`, `nowrap`) and `text-wrap-style` (`auto`, `balance`, `pretty`, `stable`) longhands, `tab-size` (a number or a length), `text-indent` (a length or a percentage, `each-line`; not `hanging`), `word-spacing` (a length), `text-align: justify`, `text-align-last` (not `match-parent`), `text-justify` (`auto`, `none`, `inter-word`, `inter-character`, `distribute`), `hyphens` (`none`, `manual`, `auto` as `manual`), `hyphenate-character` (`auto` or one character), `hyphenate-limit-chars` (read, with no effect), `line-break` (`auto` as `strict`, `loose`, `normal`, `strict`, `anywhere`), `overflow-wrap` (and `word-wrap`: `normal`, `break-word`, `anywhere`), `word-break` (`normal`, `keep-all`, `break-all`, `break-word`, `manual`), `text-overflow: ellipsis`, `line-clamp` (`none`, or a number of lines, `auto` and what the last one ends in) and its `max-lines`, `block-ellipsis` (`no-ellipsis`, `ellipsis` or a string) and `continue` (`normal`, `collapse`) longhands, `-webkit-line-clamp` (with `display: -webkit-box` and `-webkit-box-orient`), `text-fit` (`none`, `grow`, `shrink`; `consistent`, `per-line`, `per-line-all`, or Ruin's `box`; a percentage limit), `text-transform` (`none`, `uppercase`, `lowercase`, `capitalize`), `font-feature-settings` (four printable ASCII characters per tag, optional on/off or integer value; overrides variants), `font-kerning` (`auto`, `normal`, `none`), `font-variant` and its `-ligatures`, `-caps`, `-position`, `-east-asian`, `-alternates` (`historical-forms`, `stylistic()`, `styleset()`, `character-variant()`, `swash()`, `ornaments()`, `annotation()`, named by `@font-feature-values`) longhands, `font-palette` (`normal`, `light`, `dark`, a name of `@font-palette-values`, `palette-mix()`), `font-variant-numeric` (`normal`, `lining-nums`, `oldstyle-nums`, `proportional-nums`, `tabular-nums`, `diagonal-fractions`, `stacked-fractions`, `ordinal`, `slashed-zero`: OpenType features the font may lack), `-webkit-text-fill-color`, `-webkit-text-stroke` (`-width`, `-color`), `vertical-align`, `text-decoration` (`-line`, `-color`, `-thickness`, `-style`: `solid`, `double`, `dotted`, `dashed`, `wavy`), `text-underline-offset`, `text-underline-position`, `text-decoration-skip-ink`, `text-emphasis` (`-style`, `-color`, `-position`), `text-shadow`, `ruby-position` (`over`, `under`, `alternate`), `ruby-align` (`start`, `center`, `space-between`, `space-around`), `ruby-merge` (`separate`, `merge`, `auto`), `text-box`, `text-box-trim` (`none`, `trim-start`, `trim-end`, `trim-both`) and `text-box-edge` (`auto` and every `text-edge` pair, plus Ruin's `ink`), `@font-face` (`font-family`, `src` with TrueType, OpenType and WOFF2 files, `font-weight`, `font-style`, `font-width` (and `font-stretch`), `font-variation-settings`, `font-feature-settings`, `size-adjust`, `ascent-override`, `descent-override`, `line-gap-override`, `unicode-range`, `font-display`), `@font-palette-values` (`font-family`, `base-palette`, `override-colors`), `@font-feature-values`; `writing-mode` (`horizontal-tb`, `vertical-rl`, `vertical-lr`, `sideways-rl`, `sideways-lr`), `text-orientation` (`mixed`, `upright`, `sideways`) and `text-combine-upright` (`none`, `all`) |
| Motion | `transform` (`translate`, `scale`, `rotate`, `skew`, `matrix`, with their X and Y forms, and the 3D functions), `perspective`, Ruin's `-ruin-spatial` (`page`, for a page in a 3D scene), `perspective-origin`, `backface-visibility`, `transform-style`, the `translate`, `rotate` and `scale` properties (applied in that order before `transform`), `transform-origin`, `transform-box`, CSS Motion Path's `offset-path` (`none`, `path()`, `shape()`, `ray()`, `circle()`, `ellipse()`, `inset()`, `xywh()`, `rect()`, `polygon()`, a `<coord-box>`), `offset-distance`, `offset-rotate`, `offset-anchor`, `offset-position` and `offset` (2D; `url()` paths are an error that says so), `transition` (`-property`, `-duration`, `-delay`, `-timing-function`, `-behavior`) on the properties [Animation](#animation) lists, and on custom properties registered with `@property`, which move whatever reads them (gradient stops included) by restyling; `@keyframes` animations with `animation-timeline` (`auto`, `none`, `scroll()`, `view()`, named timelines), `animation-range` (and `-start`, `-end`), `scroll-timeline`, `view-timeline` (with their `-name`, `-axis` and `-inset` longhands), `timeline-scope` and `animation-composition` (see Animation's Scroll-driven animations and Composition), `animation-trigger`, `timeline-trigger` (`-name`, `-source`, `-range`, `-activation-range` and `-active-range` with `-start`/`-end`), `event-trigger` (`-name`, `-source`), `trigger-scope` |
| Art and effects | `border-image` nine-slice, `image-tint`, `image-rendering` (`auto`, `smooth`, `high-quality`, `crisp-edges`, `pixelated`), `image-orientation`, Ruin's `-ruin-box-rendering` (`auto`, `crisp-edges`), `mask` and its longhands, `mask-type`, `backdrop-filter`, SVG fill/stroke properties, and the Ruin `effect` registry with typed inputs |
| Generated content and navigation | `content` on `::before`/`::after`, `::marker`, `::scroll-button()` and `::scroll-marker` (strings, `attr()`, the four quotation tokens, `counter()`, `counters()` and images: `url()`, `image-set()` and gradients, with alternative text after a `/`), and on any element or `::checkmark` (one image, which takes the place of what it holds), `scroll-marker-group` (`none`, `before`, `after`, with `links` or `tabs`), `scroll-target-group` (`none`, `auto`), `scroll-initial-target` (`none`, `nearest`), `counter-reset`, `counter-increment`, `counter-set`, inherited `quotes` (`auto`, `none`, string pairs), `nav-up`, `nav-right`, `nav-down`, `nav-left` (local directional focus routes) |
| Misc | `appearance` (`auto`, and Ruin's `host(<name>)`, a look the app draws), Ruin's `-ruin-host-bend` (`:root` only), `caret-color`, `cursor`, `pointer-events`, `touch-action` (`auto`, `none`, `pan-x`, `pan-y`, `pinch-zoom`, `manipulation`), `user-select` (`auto`, `none`, `text`), `visibility`, `window-drag` (`none`, `move`) and its older spelling `app-region` |

Values include lengths and percentages, `fr` (grid), `auto`, numbers, angles and times; `calc()`, `min()`,
`max()` and `clamp()`, the rest of CSS Values 4's math functions (stepped `round()`, `mod()`, `rem()`, the
trigonometric functions, `pow()`, `sqrt()`, `hypot()`, `log()`, `exp()`, `abs()`, `sign()` and its constants)
and Values 5's `progress()`, `sibling-index()`, `sibling-count()`, `random()` and `random-item()`; colors as `#rgb`, `#rrggbb(aa)`, named colors, `rgb()`, `hsl()`, `hwb()`, `lab()`, `lch()`, `oklab()`, `oklch()`, `color()` in CSS Color 4's predefined spaces, `color-mix()`, relative colors (`oklch(from var(--brand) calc(l + 0.1) c h)`), CSS Color 5's `alpha()` and `contrast-color()`, each converted to sRGB once as it's parsed and gamut mapped as CSS Color 4 maps it; `light-dark()` (colors and images) and `env()`, substituted as `var()` is, by the element's used color scheme (its `color-scheme` and the host's preference) and the host's environment variables;
`var(--name, fallback)` and custom properties for theme tokens; `inherit(--name, fallback)`, `attr()` with types, `if()` with `style()`, `media()` and `supports()`, and functions that the page writes with `@function` ([functions, conditions and scopes](css-functions-and-scope.md) has the design, and `@scope`'s). Every supported property also takes the CSS-wide
keywords `inherit`, `initial`, `unset`, `revert`, `revert-layer` and `revert-rule`, alone as its value. Shorthands apply the keyword to each
longhand, in cascade order. `inherit` copies the parent's computed value (relative lengths become pixels,
percentages remain percentages); `initial` restores the property's initial value; `unset` inherits inherited
properties and initializes the others. On custom properties, `initial` removes the value, enabling a `var()`
fallback; `inherit` and `unset` inherit it. `revert` discards the current origin for that property: author
rules, inline styles and SVG presentation attributes roll back to user then user-agent rules; user rollback
falls back to user-agent rules, and user-agent rollback
falls back to inheritance or the initial value. Rollback happens after shorthand expansion and variable
substitution, before computed values, so lower-origin em lengths use the element's final font size. The same
rules apply to generated content and keyframes (animations belong to the author origin for rollback).
Inherited custom-property references resolve on their parent, so changing a dependency on a child cannot
change an inherited token's meaning. Ruin has author, user and user-agent origins. Normal declarations prefer author over user
and user-agent rules; `!important` reverses that order. Inline styles win within the author origin at the same
priority. Shorthands expand before priority is applied, so an important border side or corner does not protect
the others. Custom-property importance selects its token value; it is neither inherited nor transferred into a
property consuming `var()`. Invalid substituted values compute to `unset`, rather than exposing a losing rule.

Hosts add preference/accessibility sheets through `Document::set_stylesheet_with_origin` or
`ruin_document_set_stylesheet_origin` (`RUIN_ORIGIN_USER`); the existing setters add author sheets. Replacing
a named sheet can change its origin. Important declarations outrank keyframes, while transitions still run
between important computed values. `!important` inside keyframes is invalid and reported. A named animation
keeps its clock, pause state and events even when every property is overridden, without keeping dummy paint
tracks. The host's `is_animating()` also accounts for pending subscribed animation events.
These rules follow [CSS Cascade](https://www.w3.org/TR/css-cascade-5/#importance) and
[CSS Animations](https://www.w3.org/TR/css-animations-1/#animations).

The standard [`all` shorthand](https://www.w3.org/TR/css-cascade-5/#all-shorthand) accepts `initial`, `inherit`,
`unset`, `revert`, `revert-layer` and `revert-rule`. It resets supported longhands, including Ruin additions, while preserving `direction`,
`unicode-bidi` and custom properties. Its longhand set is derived
once from the property registry, deduplicating aliases and overlapping shorthands. Priority, origin rollback
and later declarations apply per longhand. `all: initial` also removes user-agent defaults such as a div's
block display; use `all: revert` to retain lower-origin defaults.

**Cascade layers.** `@layer reset, theme;` establishes first-declaration order, and `@layer theme { ... }`
adds rules to a named layer. Anonymous blocks create distinct layers. Nested blocks and dotted names refer
to the same hierarchy; names are case-sensitive and merge across sheets only within the same origin.
Unlayered rules follow explicit layers; each parent layer has an implicit tail after its sublayers.
Normal declarations prefer later layers; important declarations prefer earlier ones. Inline styles retain
precedence over rules of the same importance. Specificity and source order decide ties within a layer.

`revert-layer` removes the current layer for that property, including declarations between its normal and
important positions. An important inline rollback removes inline styles and the animation origin while
preserving stylesheet important declarations. Rollback can expose lower layers, SVG presentation hints or
lower origins, then defaults to inheritance/initial values. `revert-rule` removes its own rule's declarations of the
property, normal and important, or the `style` attribute's. Custom properties, pending `var()` values,
shorthands and pseudo-elements use the same resolver. Named `@keyframes` collisions follow normal origin,
layer and source order. Inside a keyframe, `revert-layer` and `revert-rule` restore the underlying author value; `revert`
still rolls back the author origin.

Layer order and winning animation names are indexed when sheets change. Element updates reuse those ranks;
animation lookup does not reconstruct layer order. Replacing a sheet rebuilds both indexes and restyles.
The layer parser uses an explicit stack. Layer names accept CSS escapes, including dotted paths with escaped
segments; reserved keywords are checked after decoding. `@supports` groups participate only when their
conditions are true. Media groups retain repeated layer declarations and establish order from active
declarations at the current viewport. Layers declared in `@container` blocks order as if unconditional, as
CSS has them. Shadow-tree encapsulation remains outside this implementation; unsupported groups are diagnosed and their contents do not establish layer order.
These rules follow [CSS Cascade 5](https://drafts.csswg.org/css-cascade-5/#layering).

**Imports.** An `@import`ed sheet stays a sheet of its own, right before the one that names it, so the cascade needs to
know nothing of imports. What the rule says of it, and what was around the sheet that names it, is put around its rules as
it's parsed: media queries as groups, a layer as the one its rules start in (one without a name gets a name of its own,
which only its sheets have). It also declares the layers that came before it, so that layers have the order they'd have in
one sheet, whenever each sheet arrives. Replacing a sheet reads what it imports again from the text the page already has.
An address in a sheet is resolved as it's parsed to what the page would write, so a host reads files by one kind of
address; one in a value with a `var()` is resolved once the variable is put in, from the sheet with the `var()`. A sheet
that imports itself, however far around, is an error (`circular-import`), and so are more than 256 imported sheets
(`too-many-imports`): each import of a sheet is another copy of its rules, so a few files could otherwise make any number.
The layers before a sheet and what's around it are shared, not copied, until the sheet is parsed; for all of a page's
imports they come to 2 MB at most, written out, and sheets that are imported again to 8 MB.

**Nesting.** [CSS Nesting](https://drafts.csswg.org/css-nesting-1/) is flattened before a sheet is read, so the
cascade, the rule index and restyles see only flat rules. A nested rule becomes a rule of its own after the
declarations before it; the declarations after it become another rule of the parent's selector, as CSS's nested
declarations rules do. `&` is the parent's selector list as `:is()`, or the parent itself where that matches the
same elements with the same specificity (one selector, leading the nested one). Nested `@media`, `@supports` and
named `@layer` blocks wrap each rule they hold. Rules nest 30 deep at most (`nesting-too-deep`), and a nested selector with more than one `&` grows to 4096 tokens with its parents' at most
(`nested-selector-too-long`: each `&` copies them), a list of them to 131,072, and all of a sheet's to 4 million; nested at-rules
of other kinds, and an anonymous `@layer` that would make a layer per rule, are errors (`invalid-nested-at-rule`).
A sheet with no rule inside a rule isn't rewritten.

**Feature queries.** `@supports (display: grid) { ... }` evaluates declarations using the same parser as
ordinary rules, including supported values, CSS-wide keywords, custom properties, `var()` syntax and a
trailing `!important`. Unsupported properties or values return false. `selector()` tests one complete
selector; unsupported branches inside forgiving `:is()`/`:where()` also make the query false. This follows
[CSS Conditional 3](https://www.w3.org/TR/css-conditional-3/#at-supports) and
[Conditional 4](https://www.w3.org/TR/css-conditional-4/#at-supports-ext).

Conditions accept `not`, `and` and `or`, with parentheses required when mixing operators. Balanced unknown
future functions or parenthesized syntax evaluate false; malformed conditions are diagnosed. Condition
parentheses and nested group blocks use explicit storage rather than Rust recursion. Feature queries are
static: parsing keeps active rules at their original source position, and omits inactive branches before
indexing layers, selectors and animation names. Replacing a sheet rebuilds those indexes. There is no
browser CSSOM retaining inactive rules, and no runtime `CSS.supports` API or font-format/technology queries.
The result describes the supported parser subset; documented layout and rendering differences still apply.

Custom properties and pending substitutions share structural validation: malformed delimiters, bare
`--` names, invalid `var()` arguments, and stray declaration-level `!`/`;` are rejected before cascading.
A valid unresolved `var()` remains a supported declaration and is resolved at computed-value time.

**Registered custom properties.** `@property --name { syntax: ...; inherits: ...; initial-value: ... }` is kept
per sheet with its layer and media group, as `@keyframes` and `@counter-style` are, and the last valid rule in
cascade order (origin, layer, source order) wins; hosts register them with `Document::register_property`, which
wins over the sheets. Syntaxes are `'*'`, the data types `<length>`, `<number>`, `<percentage>`,
`<length-percentage>`, `<color>`, `<angle>`, `<time>`, `<integer>`, `<resolution>`, `<string>` and `<custom-ident>`, and
keywords, as `|` alternatives with `+` (space) and `#` (comma) multipliers. `syntax` and `inherits` are
required, and `initial-value` is too unless the syntax is `'*'`; it must be computationally independent (no
`em`, no `var()`). An invalid rule is dropped with `invalid-property-rule` (or `unsupported-property-syntax` for
`<image>`, `<url>`, `<transform-function>` and `<transform-list>`); an unknown descriptor is a
warning. Registered values are computed and stored as canonical text with the unregistered ones (lengths in px,
angles in deg, times in s, colors as `rgb()`), so `var()` substitution reads both alike and unregistered pages
pay nothing: the custom-property phase runs for an element only when it declares one, when what it inherits
lacks a registered value or holds a non-inheriting one, or when it has samples. A value that doesn't match its
syntax at computed-value time is the inherited (inheriting) or initial value, reported as
`invalid-registered-value`.

Transitions and keyframe animations of them aren't GPU tracks: each update samples the running ones at the
clock's time and restyles the elements whose samples changed (their descendants follow when what they inherit
changed). A sample stands in for the element's own value in the cascade: a transition's wins over `!important`
declarations, an animation's doesn't. Restyles for samples aren't changes of style, so they never start
transitions; after the restyle that a real change caused, new tracks are sampled and their elements restyled
again in the same update, so a frame never shows a transition's end value before it starts. Fresh frames compute
with the same samples, so live and fresh frames match at any clock time.

**Web fonts.** `@font-face { font-family: ...; src: url(...) }` names a face's files, which the host reads:
`Document::open` and `Document::load_fonts(dir)` from the page's directory, `load_fonts_with` through a closure,
or `wanted_fonts` and `load_font` in the host's own time (the browser component asks for them as `Font`
requests). Each rule's `src` is tried in order, a file that can't be read or isn't a font leaving the next, and
`format()` and `tech()` hints pass over files Ruin doesn't read without asking for them. A rule none of whose
files loads is a `missing-font` error. TrueType and OpenType files are read as they are. WOFF 1 tables are
copied or decompressed with zlib directly into their places in the original font. WOFF2 files are
decompressed (Brotli) and their `glyf`, `loca` and `hmtx` transforms rebuilt into the TrueType font they were
made from. One that the standard says to refuse (a wrong length, parts that overlap or have something between them) is a
broken file, whatever could be read of it. Until its file loads, a face's text is drawn in the next font of its
`font-family`, then the page is laid out again. `font-weight` gives a weight or a range: a variable font is
drawn across the range as far as its `wght` axis goes, a static one at its first weight. `font-width` and `font-style`
do the same for its `wdth` and `slnt` axes. Each is `auto` when it isn't given: the face is picked as a regular one is,
and a variable font is drawn as far as its axes go. A family's faces with `unicode-range`s form one font, newest first, each drawing only its
characters, then the rest of the text's list and the fallbacks: so a family split into script subsets, as font services serve
them, draws whole. `font-variation-settings` says where a face's axes are unless text says otherwise. `size-adjust` draws a face bigger or smaller for the same font size, lines, `ex` and all,
and the metric overrides replace its ascent, descent and line gap. `font-feature-settings` gives its text OpenType
features that the text's own style may turn off.

**Choosing a face.** Among a family's faces, width decides first, then style, then weight, each in the order CSS
Fonts gives: normal and narrow text looks for narrower faces before wider ones, light text for lighter, bold text
for bolder, and text of 400 to 500 for heavier up to 500, then lighter, then heavier still. `oblique` text takes an upright
face, slanted, before an italic one. Of two faces alike the newest is drawn. A variable font's axes
are then set, each over the ones before it: `wght` and `wdth` from the text's weight and width within the face's
own, `ital` or `slnt` from its style, whichever the face has (`italic` leans by 14 degrees along `slnt`), `opsz` from
its size, the `@font-face` rule's `font-variation-settings`, and the text's. Each combination
used is an instance of the font, kept as the font at a weight is. `opsz` is the text's size in whole pixels, so text
that changes size doesn't make an instance a frame; an installed font is drawn for text of 17 pixels at any size.
Text of weight 600 or more in a static font that isn't bold, by its rule or its file, has its letters thickened, by a
twenty-fourth of an em, and keeps the regular letters' advances. A variable font goes as far as its axis does.
A family that a page or the host adds faces to is those faces alone, `Inter` too: the built-in one is still what
`sans-serif` names.

**What comes after it.** A character the font lacks comes from the next family of the list that has it, then from the
built-in font at the text's weight and slant, then from the fallbacks. A font is one id through layout and paint, so a font
with something after it that not all text has is another instance of it, with the list. The families are looked in only
once a text lacks a character, one at a time: installed ones are read from the disk then, and a page whose fonts have
all of its characters pays nothing.

**Names for what a font has by number.** `@font-palette-values` and `@font-feature-values` rules are kept per sheet with
their layer and media group. What a name stands for follows the family the text turns out to be drawn in, which only the
text engine knows, so a style that uses names carries the rules in force, one list shared by all of them, and one that
doesn't carries none. The strongest and last palette rule of a name and family counts whole; feature values of a family
add up over its rules, the strongest of each name counting. A palette is the font's own with colors changed, or several
mixed color by color as `color-mix()` mixes. Text in another palette than the font's first is drawn in an instance of the
font that has it, so glyph images are kept apart by palette without anything after the text engine knowing. Features are
put together in the order CSS Fonts gives, the later winning: the `@font-face` rule's, the variants and named alternates,
`letter-spacing` and inter-character justification suppressing optional ligatures, then `font-feature-settings`.
The first family face covering a space supplies the strut and font-relative lengths when a `unicode-range`
excludes it from an earlier face. When a single-line `inline-block` continues a word, its glyphs keep the preceding text's
subpixel alignment. Standalone boxes snap to pixels independently.

**A font's scale.** `size-adjust` and `font-size-adjust` make an instance drawn at a scale: its outlines, colors, advances
and metrics are that much bigger in em, and nothing after the text engine knows. `font-size-adjust` measures each font as
its file has it and takes the place of its `size-adjust`; the fonts that stand in for it, the fallbacks and emoji included,
are each measured and scaled by themselves. `ex` and `cap` are what the font says they are (`OS/2`), or else the tops of
its `x` and `H`. The cascade measures the font before anything in those units, and puts the number in the place of
`from-font`, which is what's inherited. The outlines of made bold are moved, so the CPU, the GPU, strokes and
captures all draw the same letters.

**Media queries.** `@media` implements screen/all media types, viewport `width`, `height`, `aspect-ratio`
and `orientation`, host preferences `prefers-color-scheme`, `prefers-reduced-motion`, `prefers-contrast` and
`forced-colors`, input capabilities `pointer`/`hover`/`any-pointer`/`any-hover`, output `resolution`, the
host's `display-mode` and screen size (`device-width`, `device-height`, `device-aspect-ratio`), and the screen
Ruin draws to: `color` (8), `color-index` (0), `grid` (0), `color-gamut: srgb`,
`dynamic-range: standard`, `overflow-block`/`overflow-inline: scroll` and `scripting: enabled`. The host also says how
often the screen updates (`update`, fast by default), whether it's round (`shape`, from
[CSS Round Display](https://www.w3.org/TR/css-round-display-1/), `rect` by default) and how many bits of gray it has
if it has no colors (`monochrome`, 0 by default; `color` is 0 then).
The dimensions, ratios, resolution and the integer features accept boolean, colon, `min-`/`max-`, and range forms,
including `400px < width <= 800px`. Orientation accepts portrait/landscape; a square viewport is portrait.
Comma-separated queries, `not`/`only` media modifiers and nested `not`/`and`/`or` conditions follow
[Media Queries 4](https://www.w3.org/TR/mediaqueries-4/). Unknown features retain the standard third truth
value under negation; unknown media types are false. Invalid list entries become `not all` without discarding
valid sibling entries. Unsupported/invalid features and malformed queries are diagnosed.

Queries compile once to a flat expression arena; evaluation, nesting and destruction do not recurse.
Dimensions use CSS pixels from the host's viewport, including fractional breakpoints. `auto_height` does not
change the queried height: queries use the supplied viewport, never resulting content height. Nor does it
change the initial containing block: the root's percentage heights and positioned boxes resolve against the
supplied height, as in a browser's window, and only the page's own size grows to fit its content. Font-relative
values use Ruin's initial 16px font and normal line height, independent of author/root styles. Other length
units and math use the existing length resolver, with its documented font-metric and viewport-unit limits.

The retained rule index stores effective results of whole sheets and nested groups. An unchanged media environment
needs no query work; a change evaluates queries once and rebuilds selector dependencies, layer order and keyframe-name
winners only when a group's effective result changes. Active groups restyle document elements, update
generated content and animation tracks, and start normal transitions. A fresh frame at another size uses
an independent index. Lower-level users supply `style::media::Environment` to `RuleIndex::new` and call
`update_media` before cascading after any media environment change; a true return requires restyling and animation refresh. `Document` handles
this automatically, including C hosts using document update/frame APIs.

`<style media>` and stylesheet `<link media>` use the same query list, combined with any nested `@media`.
Missing or empty attributes match all media. Linked resources load even when inactive so resizing needs no
resource reads. Each occurrence keeps its owner and tree order, including repeated links to the same source;
`set_stylesheet` reloads every occurrence under that name while preserving their individual conditions.
Moving or removing an owner reorders or removes its sheet; ordinary element moves do not rebuild sheet order.
Changing/removing `media` through `Document::set_attr` or `ruin_document_set_attr` takes effect at the next
update and starts transitions normally. Lower-level condition edits call `RuleIndex::invalidate_media` before
`update_media`. Invalid queries are diagnosed; runtime values use their own diagnostic source.
This follows the [HTML stylesheet media model](https://html.spec.whatwg.org/multipage/semantics.html#attr-style-media).

**Host preferences.** `Document::set_media_preferences(MediaPreferences)` supplies `ColorScheme::Light`
or `Dark` and a `reduced_motion` boolean. Defaults are light and no reduced-motion preference. Following
[Media Queries 5](https://www.w3.org/TR/mediaqueries-5/#prefers-color-scheme), light includes no expressed
color preference; `(prefers-color-scheme)` is true for either value. Reduced motion accepts `reduce` and
`no-preference`; its boolean query is true only for `reduce`. Both features are discrete: min/max and range
comparisons are invalid/unknown, including under negation. They work in nested queries and sheet attributes.

The application supplies platform settings or its own overrides on the document-owning thread. The core
does not poll the OS unless it's asked to (below), infer preferences from the page's colors, recolor controls, or suppress animation
globally. CSS chooses the response, for example `@media (prefers-reduced-motion: reduce) { .pulse { animation: none } }`.
`keep_state_from` preserves preferences across reload; unchanged effective query results keep the rule index.
`window::Options::media_preferences` optionally overrides the document's preferences. With `None` the window tells every
page whether the user asked the system for less motion or more contrast, unless the app set its own, as a page reads
right either way. It tells only a page with the native style (below) whether the system is light or dark: a page whose
dark look nobody tried would come up in half of one. That's `Document::set_user_settings(UserSettings)`: each of its
fields is `None` where the system doesn't say, and the page remembers what it was last told, so that one an app or a game
set to something else stays (`document/user_settings.rs`).

A host with a window of its own calls `Document::follow_user_settings` each frame, with the feature `settings`
(`ruin_document_follow_user_settings` in C). `src/settings.rs` reads the system once a second for every page that calls it,
and asks it for no callbacks, as an engine may let go of the library that Ruin is in: once no page follows it, no thread or
handler of it is left. The engine integrations call it; the playground sends what the browser's media queries say
(`Message::Prefers`). On
phones the window also sets the safe area insets and text scale below. It asks Android through JNI
(`window/android.rs`), as Android tells changes to them only to a Java listener, and iOS through UIKit
(`window/uikit.rs`). Neither has unsafe code: they make only the calls that `jni` and `objc2-ui-kit` have as safe, and
find the app's window by asking the system for it, as the pointers winit has would take unsafe code to use.
When an iPhone goes from light to dark or back, the first frame of the new look is shown along with UIKit's own changes
(`window/uikit/look.rs`), as the system waits for those before it fades from the old look.
On an iPad and an Apple Vision Pro it also tells UIKit where the controls are (`window/hover.rs`, from
`Document::tap_areas`), after each frame that moved any: a clear view with a hover style over each, as only the system
knows where the user looks. UIKit passes a touch on one up to winit's view, so input is as it was.
The preferences also carry `contrast` (`prefers-contrast`, no preference by default) and `forced_colors`
(`forced-colors`, off). `Document::set_media_screen(MediaScreen)` supplies the `display-mode` (standalone by
default), the screen's size, which `device-*` queries read (the viewport's when it's `None`), how often it updates
(`update`) and whether it's round (`shape`). On Android the window sets the last two itself: `update` is slow while the
display dozes, as a watch's does when nobody uses it.

**A dial.** winit drops the scroll of a rotary encoder, which is what a watch's crown is on Wear OS and
a car's control knob on Android Automotive OS, so on both `window/dial.rs` reads the app's input before winit does: the
dial, and the touches and keys in the same queue. A car tells an app of its knob only once a view asks for it
(`window/knob.rs`).

**The accent color.** `Document::set_system_accent(Some(SystemAccent { light, dark }))` says which color the user
picked in the system, in the shade it has on light pages and on dark ones; `None`, the default, is the usual one of the
system the page is on. `AccentColor` is the one for the element's used color scheme and `AccentColorText` black or
white, whichever reads better on it. They're substituted at computed-value time like `light-dark()` below, so they work
in custom properties, `color-mix()` and gradients. C has `ruin_document_set_system_accent`, and `keep_state_from`
carries it over.

**Environment variables and color schemes.** `Document::set_env_variables(EnvVariables)` supplies what `env()`
reads, in CSS pixels: `safe-area-inset-*` and `safe-area-max-inset-*` (`EdgeInsets`), `titlebar-area-*` (an
`EnvRect`, undefined when `None`, so a fallback is used) and the virtual keyboard's rect, which gives
`keyboard-inset-top`/`-right`/`-bottom`/`-left`/`-width`/`-height`. Insets and the keyboard are 0 until set.
`preferred-text-scale` is a number: the text size the user asks the system for over its usual size, 1 until set.
`env()` and `light-dark()` are substituted at computed-value time as `var()` is, so they work in any property,
inside `calc()` and custom properties; an undefined variable with no fallback is the
`undefined-environment-variable` error and the declaration is invalid at computed-value time. `light-dark()`
chooses by the element's used color scheme: `color-scheme` lists the schemes it supports (`normal` is light
only), and of `light dark` the host's preferred one is used. The C API mirrors these with
`ruin_document_set_media_screen` and `ruin_document_set_env_variables`; both carry over through
`keep_state_from`. A change restyles the page only when a value read them (or a query's answer changed).

```rust
doc.set_media_preferences(ruin::MediaPreferences {
    color_scheme: ruin::ColorScheme::Dark,
    reduced_motion: true,
});
```

```c
RuinMediaPreferences preferences = { RUIN_COLOR_SCHEME_DARK, true };
ruin_document_set_media_preferences(doc, preferences);
preferences = ruin_document_media_preferences(doc);
```

C rejects unknown color-scheme constants without partially changing preferences. Low-level query/index/keyframe
lookup APIs accept an environment or a viewport tuple using
default preferences, no pointing devices and 1dppx resolution. The viewport used for media evaluation must match the cascade viewport.

**Input capabilities.** `Document::set_media_input(MediaInput)` and `ruin_document_set_media_input`
supply the primary `PointerAccuracy` (`None`, `Coarse`, `Fine`), its `hover` capability and the aggregate
`any_coarse`, `any_fine`, `any_hover` flags. Defaults report no pointing devices. The primary device can
be touch or keyboard while a secondary mouse remains available. Both aggregate pointer accuracies can
match simultaneously; `any-pointer:none` matches only when neither does. `any-hover:none` means no device
can hover. These discrete queries reject range/min/max syntax. Actual pointer events and `:hover` state
remain independent. Hosts choose capabilities, including accessibility overrides; Ruin does not infer
them from the last event. `window::Options::media_input` optionally supplies initial capabilities.
See [Media Queries 4 interaction features](https://www.w3.org/TR/mediaqueries-4/#mf-interaction).

**Output resolution.** `Document::set_media_resolution` accepts a `MediaResolution`, constructed with
`MediaResolution::dppx(value)` for positive finite output pixels per CSS pixel, including zoom;
the constructor returns `Option`. Core documents
default to 1dppx. `MediaResolution::INFINITE` describes resolution-independent output. Queries accept
`dppx`/`x`, `dpi` (96 per dppx), `dpcm`, and `infinite`, including negative numeric comparisons as required
by [Media Queries 4](https://www.w3.org/TR/mediaqueries-4/#resolution). Absolute `calc`, `min`, `max` and
`clamp` fold at parse time with typed number/resolution arithmetic, bounded to 32 nested levels and f32
precision. Other dimension types and math functions are diagnosed. Numeric infinity is clamped to the
representable range; the `infinite` keyword is distinct. NaN math becomes zero at the calculation boundary.
The Chrome version checked rejects negative resolution syntax and `infinite`; Ruin follows the standard
here. These differences are recorded separately from browser-matching checks.

C updates automatically use their validated scale for resolution. `ruin_document_set_media_resolution`
overrides it: positive finite dppx or positive infinity are accepted; zero restores automatic scale, and
invalid values leave state unchanged. `ruin_document_media_resolution` reads the current effective value.
This changes media queries and which picture an `image-set()` shows, not layout or rendering scale. The window host similarly uses its scale
unless `Options::media_resolution` overrides it; the web playground uses requested device scale, before
any canvas quality cap. Physical screen DPI remains a separate measurement. Input capabilities and
resolution survive document reload, including the C override. Environment changes use the same cached
query masks, sheet conditions, keyframe refresh and incremental/fresh behavior as viewport changes.

This is a responsive screen subset: other preference/display features, print rendering and browser
CSSOM/matchMedia remain unimplemented. Container queries are separate (below). OS preference and input-capability detection are the
host adapter's responsibility.
Dynamically inserting/cloning style/link nodes, editing style text, or changing a link's href/rel does not load or
reparse a sheet; hosts currently use the stylesheet setters for those updates.

Nested `@supports`, layers and keyframes work inside media groups, and media groups can occur inside
supported layers and feature-query groups.

**Container queries.** `container-type: size | inline-size` makes a box a query container (with style
containment, and size containment in the axes it answers), `container-name` names it and `container` sets both.
`@container [name] <condition>` takes the media grammar's `not`/`and`/`or` over size features (`width`,
`height`, `inline-size`, `block-size`, `aspect-ratio`, `orientation`, min/max and ranges), and nests in other
groups, in itself and in style rules. A sheet keeps its container groups like its media groups, each rule naming its
innermost; a nested group refers to the one it's in. Rules in groups are indexed as any other, and a group is
evaluated only for an element whose selector matched: against the nearest ancestor (the element itself, for a
pseudo-element's rule) whose type answers the axes the query reads and that has its name, from that container's
content box in the last layout. With none, the query is unknown and doesn't hold, even under `not`. A matched set
is what styles are shared and reused by, so the answers go with it.

The rule index keeps the containers a layout left. After a layout, a frame compares them with the ones its styles
were matched against; a container whose answers to the sheets' groups changed, or that became or stopped being one,
is restyled with its subtree matched again, and laid out again, until none changes (at most eight layouts). Size
containment keeps a container's size independent of what's in it, so this settles: one more layout per level of
containers whose answers changed inside others whose answers changed. A fresh frame starts with no containers, a
live one with the last frame's, and both settle on the same styles. A page without `@container` rules doesn't
collect containers at all.

`container-type: scroll-state` makes a box answer `scroll-state()` queries, and contains nothing. When a rule has one,
the containers a layout left are given what they answer too: which ways they can still scroll, by their range and offset;
which way they last went (`Carousels::scrolled`: a wheel, a drag, a key, a scroll button or `scroll_by`, not
`scroll_to`, the focus or a marker, which send one somewhere); and which areas a scroll container is snapped to, or would be from
where it is or is gliding to, found once for each scroll container. Each keyword is a bit of `ScrollState`, so a query
is a mask, and only a container whose answers to the sheets' groups changed is styled again. Queries of any kind aren't
asked again until something is styled, laid out or scrolled.

**Content left out.** `content-visibility: auto` leaves what's in a box out of layout and paint while it's away from
the view (`ruin::document`'s `skip.rs`). Styles are computed for all of the page; `Styles::skips` says which boxes'
content is out, and layout reads it: such a box is made with no children, the size its content had, kept as it's left
out, or its `contain-intrinsic-size` until it has been laid out. An update looks before it lays out, by the last layout and the
scrolling since, for what to show and what to leave out, and again after each layout for what more to show, until
there's none (at most eight layouts, one for each level of such boxes in others). Only the first look leaves content
out, so it settles. Where a box is seen is worked out from the page's view inward: through each box's transform, cut to
what clips it, and at a scroll container grown by its margin and moved by its offset. Each is found once for all that's
in it. Content comes in at half a view from the edge and goes at a whole one, so scrolling back and forth over an edge
does nothing. What's out of reach goes as the next comes in, as the page is laid out again then anyway, or once there
are 16. A look also says how far things may scroll before another could find otherwise, and until they have, or
something is laid out again or moves, there's none. A box on its way somewhere (a transform that animates) or off the plane is taken to be in view, but for
what a scroll container in it doesn't show. A box that's left out or put back is made again in its place in the kept
layout tree, and paint splices what it draws, so the work is that of the boxes that turned.

**Scroll anchoring.** Before it takes in a change, layout notes in each scroll container that isn't at its start the
first box in view (in one that's only partly in view, the first in it that is), and after, scrolls it as much as that
box moved (`anchoring.rs`). As in CSS Scroll Anchoring, a change to the style of the anchor or of what holds it, up to
the scroll container, means to move it, and isn't made up for. A view at the end of what it scrolls is
held at the end instead when content left out is laid out there, or it would stop short of the last row by as much as
the guesses were. The page's own scroll is the host's: it asks for the difference with `Document::take_page_shift`.

**CSS escapes.** Names, keywords, function names and dimension units accept simple escapes and one-to-six
hexadecimal digits with an optional whitespace terminator, following [CSS Syntax](https://www.w3.org/TR/css-syntax-3/#escaping).
Escaped punctuation does not become a selector separator or a block delimiter. An ID starting with a digit
must escape that digit: `#\31 23` selects `id="123"`, while `#123` is an invalid selector. CSS strings and URLs
share the decoder, including escaped Unicode and string line continuations. Null and invalid Unicode escape
values become U+FFFD. CRLF is one newline for escape termination; backslash-newline is invalid in names.

Tokens keep their source spelling and byte spans for diagnostics. Shared name/keyword helpers decode at
parser boundaries; ordinary names remain borrowed. Stored class/ID, custom-property, layer, animation, font
and grid names use their decoded values and preserve case where the grammar requires it. Variable detection
also recognizes escaped `var()` functions, including inherited custom-property references. Live class changes
and directional navigation use the same decoded identity as markup. Tests escape names throughout all sample
stylesheets and compare display lists, and compare escaped/ordinary values for every supported property.
This extends the supported CSS grammar; it does not implement every CSS Syntax recovery rule or every CSS module.

Length syntax needs a separate qualification: `ex`, `cap`, `ch` and `ic` are measured from the font an element's
style chooses (the ink of its `x` and `H`, the advances of its `0` and `水` along the line, which are their heights where
they stand upright in a vertical one; the tests `ch-units-vrl-007` and `-008` give a cell with upright text a height in
`ch` and want it measured across, which is against the specification, and Chrome, Firefox and Safari all fail them), but media and container queries take them of a font that doesn't say (0.5em, 0.7em, 0.5em and 1em),
as a font with no such glyph is. On a character grid (`@media (grid)`) `ch` is a cell. The cascade asks for them through
`CascadeInput::fonts`, once for each element whose font, `writing-mode` or `text-orientation` isn't its parent's. Small/large/dynamic viewport units share the one host viewport.
Container units are of the nearest query container's content box on their axis, from the last layout (see
Container queries), and of the viewport on an axis with none, as in CSS. Logical viewport and container axes map
to width/height: accepting their names does not implement multiple viewport sizes or writing-mode-aware axes. See
[the length parser](../crates/ruin-css/src/style/values.rs).

Math functions fold at parse to a plain length when they have one unit, and otherwise to an interned program. Units
that aren't percentages resolve when the style is converted for layout. One with a percentage goes to `ruin::flow` as a
handle: a linear one (pixels plus a fraction of the basis, which is most) carries both numbers in the handle, so
resolving it is a multiply-add; any other names an entry in a per-element list that layout keeps beside the tree.
Viewport units are pixels in layout's styles, so a resize converts again the styles of the elements that have
them, and nothing else.

## Performance rules

- **Reuse an unchanged frame.** Clean stages retain their results. A host can avoid requesting redraws when
  nothing needs them; the default window pipeline still processes input, deltas and presentation. Animations,
  custom effects and host content can require work even without style/layout damage.
- **Computed style is a compact struct**, not a property map. Selector matching runs only on style-dirty nodes, with
  rules bucketed by their rightmost id, class and tag. Every restyle copies and compares whole styles, so a new
  property that most elements leave at its initial value goes in an `Option<Arc<..>>` group of rare ones (as
  `border_image` does), where it costs a pointer; a test holds the struct's size to a bound raised only on
  purpose, and the bench's restyle scenes time the cascade on CI.
- **Layout is incremental.** The `ruin::flow` tree lives between frames: an element whose style changes its geometry gets
  its new `ruin::flow` style, and only what it reaches is measured again. Text is shaped once and kept, keyed by its text,
  runs and line height but not its width: it's reused at any width it fits in unbroken, aligned any way.
- **A block that only stretches resizes without layout.** When everything in a block stretches across it (auto
  width, fixed margins and padding, text that no longer wraps) or is a leaf as wide as its content with room to
  spare (a button), the block keeps a record of its last layout. Given another width the record holds for, it is
  laid out from that: the boxes in it stay where they are and widen or narrow with it. A resize of a page of cards
  then lays out the grid, not every card.
- **A box of only text is one layout node.** A block holding just inline content, and a flex row whose one item
  would be its text (a button's label, a centered caption), are laid out as their text: `ruin::flow` measures it inside
  the box, and the text is placed where block or flex layout would put it. Labels are most of a UI's boxes.
- **A grid of like columns skips `ruin::flow`'s grid layout.** Most grids are a run of equal columns (`repeat(4, 1fr)`,
  `repeat(6, 40px)`) filled row by row with items that take their place and size from it. Ruin lays those out
  itself: a column share, one height per row, each item at its cell. It works the numbers out in `ruin::flow`'s order and
  hands any other shape to `ruin::flow` (spans, margins, set row sizes, centering, an item too wide for its share, rows
  that a min- and a max-content height would size apart). A test lays grids out both ways and expects the same
  boxes to the bit.
- **Intrinsic sizes ask for no more than they need.** A width asked for alone (a grid's fr columns, a flex row's
  minimums) is a text's widest word, not a paragraph wrapped there for a height nobody reads; `ruin::flow`'s cache keys
  don't tell such questions from whole ones, so they're answered outside it. Block layout reads no available
  height, so a block's questions that differ only there share one cache entry.
- **Reuse memory within retained capacity.** Growth, first use and rebuilds can allocate. Shaping entries, leaf contents, layout results and computed styles that a
  pass replaces are kept and filled again by the next, once nothing else holds them. Layout's working lists come
  from per-thread pools. A display list's glyphs are all in one buffer, each glyph run a range of it: a patch
  rewrites a run in place when it has as many glyphs as before and adds it at the end otherwise, and the list is
  built again (without the glyphs no run holds) once those are more than its runs hold, and more than 16k.
- **A big sheet that many documents use is parsed once.** A sheet of 2 KB or more is looked for by its text,
  offset and origin among the ones open documents keep (`parse_sheet_shared`). The first document parses it as
  usual; the second parses it again with a table of names of its own and keeps that; each later one copies it,
  interning its names in the order parsing would and moving the selectors' atoms into its own, with its own source
  on the sheet and its diagnostics. Rules share their declarations (`Rule::declarations` is an
  `Arc<[Declaration]>`). The parse goes with the last document keeping it, and a reload is a new text. Tests check
  that a sharing document draws, reports and interns what one parsing the text alone does.
- **Paint and render records are retained.** Supported patches upload changed ranges, and supported scroll
  splices append new records while preserving draw order. Children added to or taken out of a box that isn't a
  scroll container (a feed's lines, text written into an empty element) splice too: the box is drawn again
  whole, with all it holds, in place of its run of commands (one that drew nothing goes in where the layout's
  paint order puts it). A box whose subtree isn't one run of the layout (a child lifted out by `z-index` or out
  of flow) or that holds a scroll container rebuilds. Changes outside these paths rebuild; retention does not
  mean every mutation is a small upload.
- **Eligible plain text edits skip surrounding layout.** A single-style, single-line run that still fits its
  retained layout can reshape and replace glyphs directly. Fixed box size alone is not sufficient: decorations,
  strokes and other rich-text cases take the general paths. Live numbers are
  where immediate-mode UIs are strongest, so this path has its own benchmark.
- **Measured in CI.** See [Benchmarks](#benchmarks).

## The GPU scene

Ruin keeps a retained scene on both CPU and GPU. The render core builds and patches it on the CPU; shaders
sample its records and supported animation tracks when drawing. This is a retained instanced renderer, not a
GPU compute layout/culling pipeline.

**Core and backends.** Everything but the GPU calls is in `ruin::render`, which knows no GPU API: it builds and
patches the records, packs the atlas (its coverage waits in memory, as rectangles), plans the passes and their
textures, and lists every write as a byte range of its own copy of a buffer, with the room each buffer needs. A
backend owns GPU buffers, textures and paint/effect pipelines: it grows what the core says to, copies the writes, and
replays the passes. `ruin::gpu` implements this contract; Lumina uses its own bindings and translated shader
math. Other engines must supply a backend. A write names a range in the core's retained CPU data; consume or
copy it before a later mutation invalidates the borrowed data. See [engines.md](engines.md).

**Drawing less of each item.** The paint shader is one big fragment shader, and its size costs every fragment:
on an Intel Arc iGPU, a fill drawn by it takes about twice what a shader of only fills takes, though the work
done is the same. So `ruin::gpu` draws long runs of plain items (fills, one-color glyphs and gradients sampled once
a pixel, which is all but repeating linear ones and those with gaps between their tiles; untransformed or only
moved, as a group moves what's in it, glyphs by whole pixels; in no clip the shader tests: `RenderCore::runs`) with
a second pipeline whose fragment shader is only that, `ruin_plain_fragment`, which takes the move off the pixel as
the page's shader does. (Most of a page is drawn in the body's group, so plain items through a transform that only
moves them are most of what it draws; text moved by part of a pixel is filtered, by the page's shader.) A run shades at least `PLAIN_RUN` fragments first: a pipeline switch drains that GPU, so
small runs between other items stay with the page's shader (switching for every run cost more than it saved on a
table page). A software rasterizer (llvmpipe, Direct3D's WARP) is the other way round: it runs every branch of the
page's shader for every fragment and switches pipelines for next to nothing, so on a CPU adapter `ruin::gpu` sets
the threshold to 0 (`RenderCore::set_plain_run`) and every plain run takes the small shader. A plain run draws each
item's four corners, not the ring of ten vertices that goes round a border's or a shadow's hollow. The page's shader (`ruin_page_fragment`) has no code that covers paths from their edges either:
those loops took registers that slowed every fragment of a page by about a third, paths or not. Paths covered
from their edges draw with a shader of their own (`ruin_path_fragment`), items in a clip path with a part
covered from its edges with the page's one with that code (`ruin_clipped_fragment`), and a filter's passes with
theirs (`ruin_filter_fragment`, or `ruin_clipped_filter_fragment` in such a clip path). `ruin_fragment`, which draws
anything, is for engines with one pipeline: no renderer here compiles it, and compilers take longest over it;
`RenderCore::runs` says which (`Shading`). Instance ranges are drawn with ten vertices from vertex 4, a ring around a border's inside, around
the box an outer shadow is cut out around, or around the middle of an inset shadow's hole, so those insides aren't
shaded at all. An inset shadow draws nothing where less than a 512th of it is left, on the GPU and the CPU alike
(that moves no 8-bit channel by half a step); five blurs inside its hole, clear of its largest corner, less is
always left, so that middle is its ring's hollow. A hollow is the inside clear of its rounded corners across or
down, or in from every side to where each corner's curve is at 45 degrees, whichever is biggest: a round dial's
shadow then skips the square inside its circle, where the band between its corners would be empty. On an Intel
Arc, that took the HUD example from 3.09 to 2.97 times `ruin capture --gpu-time`'s fixed reference.

**What's resident:** instance records (one per fill, border, shadow or individual glyph, each compact and fixed-size),
transforms (one per node that has or animates a transform, with its parent's index), clips, animation tracks,
gradient stops, and glyph/image/path atlases owned by the render core. A record refers to its transform and
clip by index, and supported animated fields can refer to tracks instead of holding fixed values. A record is in three parts: 32 bytes every
instance has (its rectangle, kind, clip, transform and one more word), its color in a buffer of colors alone, and
for anything but a plain glyph 64 bytes more in a storage buffer that the extra word indexes. A text glyph's extra
word is its atlas corner, so it is 36 bytes, and a page of changing numbers uploads little more than a third of
what a single wide record would cost. Spaced images/gradients append a second 64-byte record for their gaps;
ordinary tiles do not allocate it.

**A page in a 3D scene is drawn through its camera, by the pixel.** `world.wgsl` follows the paint shader's math and
answers its `ruin_xform` and `ruin_clip` itself: the page's own transform and the panel's place in the view, as one map,
found where each pixel's ray meets the layer. So the records are a flat page's, a camera's move uploads nothing but its
uniform, and a bent panel needs no mesh: its layers are planes, cylinders or balls that the ray is met with, and the
page is drawn on the plane that touches there. One about `x` is one about `y` in a panel turned a quarter, which the
uniform says, so the shader has one cylinder. A ball has the page by distance and direction from its middle. A page
that's in a scene (`Document::set_in_world`) keeps the depth of every projection, all seen by one eye 10,000 CSS pixels
away, from which the shader gets each layer's distance back. What a layer needs, a filter or a mask or a faded group, is
drawn flat (`sheet.rs`) and stands in the scene through its element's transform. An emoji's texture holds it at 256
pixels to the em and halved six times (`Emojis::in_world`), and the shader chooses among them by the pixel
(`world_glyph`): distance fields take seconds to make for an emoji and can't hold two in five of Windows' own. See
[world.md](world.md).

**Text is drawn from distance fields from 48 device pixels to the em up, and from 20 where it's scaled or turned**
(`ruin::text::TextFields`), and from masks below.
A mask is exact in shape but on a quarter of a pixel; a field is at its exact place across, and a little off in shape.
Measured against each letter's exact coverage at eight places in a pixel, as a share of its ink: a field of Inter is off
by 3.0% at 20 pixels and 3.7% at 18, a mask by 5.8% and 6.4%, and Chinese, Arabic, Hindi, serifs and light weights
come out alike or better from 20 pixels. Under that, very light strokes get up to 7% heavier in a field, and one light
Japanese font still is by 4% at 20. A stretched mask is off by 15 to 60%, a field by 3 to 10%. The baseline is on a whole
pixel under 48 pixels, as a mask's is, so that flat edges are sharp. Fields of 48 texels to the em are nearly as good at
these sizes, 96 help only very light fonts, and 128 are worse for small text, whose pixels skip texels. A field takes
0.3 to 1.2 milliseconds to make where a mask takes 2 to 8 microseconds, so a page's are made ahead on several threads, as
its masks are (`ruin::render`'s `letters.rs`). That's why still text waits until 48 pixels, though at its real size it
looks the same from 18: opening a page of 250 Chinese characters would take 82 milliseconds more on four ARM cores, 310
on one thread, and 16 MB of atlas. A transform that only moves leaves text still, and so does one that turns it by
quarters or mirrors it onto whole pixels, as vertical text's does: a mask's texels are pixels there too. What a
transition scales or turns is drawn one way for as long as it runs, by the most it scales to (`cpu::Motion`): the GPU moves what it was given and can't
change it halfway. A patch that would have text drawn the other way builds again (`ruin::render`'s `shown.rs`).

**3D transforms in perspective draw directly.** A `Cmd::PushProjection` is a transform record like a
`PushTransform`'s: it holds the projective inverse whole (`t.w` = 2), composed with the transforms around it (and
inside it: a 2D transform in a projection, or a projection in a projection, multiplies the 3×3 maps). The vertex
stage draws an instance's rectangle, grown by how far its antialiasing reaches (the inverse's Jacobian at its
corners, in local units), through the forward map as homogeneous positions, so the rasterizer clips it where it
passes behind the eye (back faces aren't culled: one turned past edge-on shows its back). The fragment stage takes
the pixel's center back through the inverse to local coordinates, and every kind evaluates there as it does
without a projection: edges, rounded corners, borders, shadows (blurred in the box's own units), gradients and
images are exact at every depth, perspective-correct by construction. Antialiasing uses the inverse's Jacobian
at the pixel (an edge's local distance divided by a device pixel's length along its normal), repeating gradients
and tile gaps use the same Jacobian as their footprint, and text in perspective draws from distance fields
whose sharpness follows the Jacobian's scale, so edges stay sharp near and far. The CPU reference does the same
math per pixel (`Xf::persp`, `vector::projective_frame`), skipping pixels outside the grown rectangle or
behind the eye as the quad does. A projection whose contents read or write page pixels as they are (filters,
backdrops, clip paths, canvases, effects; `projection_layers`) still draws into a layer at its flat place and is
resampled through the projection, and so do the projections around it. A changed projection patches by rewriting
its record and composing those inside it again, as a changed 2D transform does.

**3D scenes are sorted when the list is built.** A box with `transform-style: preserve-3d` that nothing flattens
(`ComputedStyle::preserves_3d`: overflow other than visible, `contain: paint`, opacity below 1, `filter`,
`backdrop-filter`, `clip-path`, `mask`, `isolation: isolate` or an effect draw it flat) starts a scene
(`ruin::paint::scene`): its boxes are planes, each through its own matrix after those of the planes holding it,
and a plane that preserves 3D itself carries the scene on. The builder sorts the planes back to front with a BSP
tree in f64, in the projected space after each plane's perspective (the viewer looks down z from +∞): what of
each plane is behind the eye (w at or below the near limit) is cut away first, planes seen edge on or turned away
with `backface-visibility: hidden` are dropped (the planes they hold aren't), coplanar planes keep the boxes'
order, a plane that draws nothing of its own (`ScenePlane::hollow`: it carries the scene on, with no background,
border, shadow, outline, text, content or track other than its transform, as a cube's own box) is sorted but never
split along, and a plane crossing the splitting plane is cut in two along it (past 2048 pieces, sorted by where most of
it is). It then draws each piece directly, as any box in perspective: a `PushTransform` or `PushProjection` of the
plane's matrix around the plane's own commands, no layer, inside a clip path of `ExactShape::Cut` parts where it
was cut. A cut is a convex polygon whose edges each cover pixels their own way (`CutEdge`), a pixel taking the
least its edges give it. Where the splitting plane draws along the cut (its extent, a pixel wider, reaches the
line), the line is where the two planes cross and is drawn smooth: the piece drawn first takes every pixel the line
touches (`Grown`) and the piece drawn after antialiases its edge over it (`Smooth`), so the crossing is antialiased
and nothing under shows through. Past where it draws, both pieces take pixels by their centers (`Whole`), so a
see-through plane's pieces meet with no seam and nothing drawn twice. The clip's own sides are put 512 px past
what the plane draws. The renderers know nothing of 3D. A
plane's commands are made for its first piece and copied for the others (`PaintIndex::copies`), whose animation
ties follow the first's. The index keeps each scene drawn (`DrawnScene`): its run of commands, the space it's
drawn in, and its sorted, cut planes. A change to anything in a scene, or to a plane's matrix (a transition or
animation of a plane's transform included), or to an element holding one, draws the outermost scene it's in again
whole as a patch's redraw does (`redraw.rs`): sorted and cut again, its old places in the index forgotten, the rest
of the page patching as usual. When the scene draws as many commands as it did (a turning cube), they're written
over the old ones in place and only those that differ are reported changed, so a renderer patches its records:
transforms and projections rewritten, and a changed cut's program written over its old one (a clip path whose
inside opens only transforms and projections drawn directly is patched as one holding only draws). A hollow plane
that draws nothing takes no place among the commands, so a cube's faces, drawing as many commands each, keep the
same kinds of command in the same places whichever order they sort in, and a renderer patches them in place;
otherwise the run is spliced. A scene in a scroll container's child is drawn again the same way, in its run in
the child, the child's run growing or shrinking with it. Splices and slides keep the scenes the index has: their
runs move with the commands around them, their boxes, planes and copies are renumbered to the new layout, those
in children cut go with them, and those drawn with children added or boxes drawn again come back with them (a
renderer splices runs holding a scene's projections and cut clips in as it does any others: a projection drawn
directly is a transform record more, a cut a clip record and its program; one drawn as a pass builds again). A plane
redrawn alone (it's copied), a box in a scene whose children change, and a window whose scroll container is in a
scene (its children would go in among a plane's copies) still build the list again (`Fallback::Space3d`). Hit
testing takes the scene the index keeps and tries its pieces from the front.

**3D views are one image on the page.** `Document::set_camera3d` makes an element's content box a 3D view
(`Media::views`, a `ruin::paint::view3d::View3d`: a camera and recorded shapes), and `Document::draw3d` records
what it draws, repainting the box only when the shapes or the camera changed. Each shape becomes geometry in the
scene's own units, made once and kept by a hash of the shape (`view3d::piece`): an opaque filled sphere or capsule
is an instance of a shared unit capsule mesh, an opaque block an instance of a unit cube whose top narrows by its
taper, and everything else a chunk of vertices and triangles (`view3d::flat`): fills cut into triangles by the
nonzero rule, lines as a quad a segment, text as its glyphs' triangles, arrow heads, translucent solids, and
solids' outlines and edges. What depends on the camera is left to each vertex: where it lands, a facing shape's
plane, pixel lengths at the shape's middle's depth, line joins and caps, a sphere's outline, a block edge's facing
test. Painting the box makes one `Cmd::Image` (`Render3d`, a drawn image keyed by the view) over the part of the
box its shapes can reach (the box round their corners as the eye sees them, grown to a 128 pixel grid from the
box's corner, so it keeps its size while they move), inside a clip of the content box. `ruin::gpu` draws it into
a multisampled target with reversed-Z depth (1, 2, 4 or 8 samples, `View3d::set_samples`, a document default of
4, held to what the device supports), projected in the vertex shader (`render/view3d.wgsl`): blocks and spheres
and capsules first, instanced, depth written, lit per pixel; then lines where solids hide them, at their stroke's
`hidden` share (the depth test reversed); then every chunk in recorded order, depth tested a hair nearer than it
is, not written, blended. Its buffers keep instances in stable slots and chunks in a pooled arena by hash, so a
camera move writes the uniforms and a changed shape writes its own slot or chunk. The CPU draws the same
triangles (`view3d::raster`): the same vertex math, spheres and capsules tessellated as finely as their size on
screen needs and lit at their vertices, a z-buffer, and 2x2 samples a pixel at 4 and up (2x1 at 2, one at 1). It
matches the GPU within a tolerance, not exactly. A shape that reaches behind the near plane is cut there (a solid
isn't drawn). Picking (`View3d::pick`) takes the last shape recorded with a pick id that the point hits: a solid
where a ray from the eye meets it, the rest by its triangles as the CPU places them, lines within the slop. A
view can show a scene (`ruin::paint::view3d::scene::Scene`, kept per view in `Document::scenes`): nodes in an arena with
generation-checked handles, each a group or a shape in its own space, its values resolved through overrides,
tracks, its own, style rules and its material, then its parent. It's recorded into the view's shapes (each picked
as its node, with a high bit set) before the first pass of an update when it changed, and again after the restyle
when a custom property its `var()`s read changed, so an update matches a fresh frame; what `draw3d` draws goes after it. A camera that keeps something in view
(`Document::fit_camera3d`, `Document::fits`) is placed from the camera the app set, the box's size and what's kept: each
edge of the view is a plane every point kept must be inside, and with the camera's turn fixed the nearest eye is
the root of a convex function made of straight pieces, found by Newton's method (`view3d::fit`). It's placed when the
app changes any of them and before the first pass of an update, in the last layout, and again after the passes in
the new one, so only a frame that resized the box paints it twice. A label pinned to a scene point
(`Document::pin3d`) is moved with a translate at the end of each update, as carets are, by a second pass with
nothing to restyle or lay out; one whose place didn't change moves nothing. Text in a view is set by the
document's text engine in the view element's font when it's recorded, into glyph outlines in ems, cut into
triangles and placed on the plane it faces (the view plane, or the one `along` gives); a click anywhere in its box
picks it. See docs/render3d.md for the design and its numbers.

**Glyph stroke coverage.** A `Cmd::Glyphs` with positive `stroke` draws a centered, miter-joined
outline in its own color; zero draws the normal fill. A fill followed by a stroke uses two commands.
The stroke follows the outline the glyph's contours make together: a variable font keeps strokes as
contours that overlap (an R's leg over its bowl, an A's bar across its sides), and their edges inside the
glyph aren't outlined (`ruin::text::merged_outline`). Small outlines use cached coverage masks. Large or
scaled outlines a 32nd of the font size wide or thinner are cut from the glyph's own field as it's sampled: what's within
the band's outer edge less what's within its inner one. So a stroke of any such width takes no field of its own, and one
thinner than a pixel covers as much as it should. Wider ones use a distance field of their own: the merged outline's
multi-channel field, read as half the width less the distance from the outline, with a range that reaches past the
stroke, so its corners stay mitered (`ruin::text::stroke_field`). Mask keys include width in pixels; field keys include
width divided by font size, so equivalent scaled outlines reuse the field. CPU and GPU renderers share these shapes, the
masks and the shader that samples fields. A glyph with hairlines, thinner than a 64th of the font size, has a field of
twice the texels each way. CSS `-webkit-text-stroke*` uses this path for ordinary HTML text, generated text,
controls and ellipses. SVG text continues to use its separate SVG `stroke` properties.

**Current division of work.** [RenderCore](../crates/ruin/src/render/render_core.rs) retains CPU copies of
instances, colors, cold records, clips, transforms, stops, globals and tracks. It builds/patches records, culls
eligible offscreen content, plans layers and passes, prepares atlas uploads, and evaluates/composes transforms
and animation parameters that the shaders do not handle. The backend uploads requested ranges and submits draws.

Shaders evaluate supported field tracks, apply transforms and clip/opacity chains, sample atlases and composite
in paint order. A frame containing only eligible GPU tracks can update just the four-byte clock; this is not a
bound on all animation or host work. Scrolling normally updates transforms and scrollbar records. Crossing a
culling chunk can splice drawing commands or trigger a full fallback build.

**Not implemented:** compute-based hierarchy composition/culling, subtree animation-cluster dispatch and 16×16
tile binning/shading. These are possible experiments, not completed milestones or committed next steps. They
would need measurements and correctness work; there is no guarantee they preserve the record format or beat the
current renderer. Ordered translucent UI cannot use a nearest-surface visibility result in place of compositing.

**Custom effects and AA.** Rust hosts register `Effect` implementations through `Document::register_effect`.
C/C++ hosts use `ruin_document_register_effect`, with typed number, length and color parameters, reach/paint callbacks
and an optional destruction callback. CSS selects the effect and supplies inputs; typed host overrides use
`set_effect_input` / `ruin_document_set_effect_input`. Effects emit Ruin shapes through `Fx` / `ruin_fx_*`,
so their drawing participates in CPU rendering and the backend's effect passes. A backend must implement those
passes; skipping them is not a supported fallback. Callback concurrency, borrowing and lifetime requirements
are documented in [the C effect API](../crates/ruin-capi/src/effects.rs).
In Unreal, Rust callbacks emit shape records on the owner thread and the render graph draws those copied records
with the generated shared shader; effects can't call Unreal materials.
[Its README](../examples/unreal/README.md#custom-effects) describes registration.

Effect primitives use Ruin's analytic antialiasing. Host drawing owns its own AA: the
[Lumina sample](../examples/lumina/README.md) provides hard-edge and analytic triangle modes, with a 0.5–2 target
pixel coverage width, for both its background triangle and canvas. That switch affects the host triangle;
it does not disable or change the UI shader's coverage.

A polyline's segments are an instance each, cut where they join at the bisector of their directions, each colored
from its own signed distance. A segment's quad reaches as far as its widest half-width, glow and feather, and at a
joined end only to that bisector, a pixel past it: neighbors' quads then barely overlap, where they once covered
twice their width past each end. On an Intel Arc, the effects example's lightning went from 3.51 to 2.40 times
`ruin capture --gpu-time`'s fixed reference.

**Drawing with the host.** A game or app draws its own content in a `canvas` element's box, between Ruin's
drawing: UI, then a forward-rendered model, then more UI over it. The canvas paints a `Host` command at its content
box, in paint order with everything else, and the GPU renderer's `render_with` stops there and hands the host the
command encoder, the target, the content box (its viewport) and a scissor; the host records its own passes, with
its own pipelines and depth buffer, and Ruin draws the rest of the page on top. A rectangular canvas is drawn
straight into the target it is in, with a render pass break but no intermediate canvas texture. A
rounded canvas, or one in a rounded clip, gets a texture of its own, which Ruin composites with the canvas's
corners and clips at full antialiasing, as it does an opacity layer; so does one inside an element's `opacity`,
whose composite is faded, and in an isolated opacity layer the host draws into the layer's texture, so the layer's
opacity applies to it too. Every texture the host sees has the renderer's format.
The CPU reference asks the host for an image of each canvas's pixels and draws it the same way, so host content
is image-compared too.

**Opacity fades what's drawn; a layer is opt-in.** CSS opacity has group-compositing semantics for an element
and its contents; browsers may optimize how they implement that grouping. Ruin defaults to `PushOpacity`,
which multiplies the alpha of each draw inside it (nested ones multiply), avoiding a target for each fade.
Overlapping children show through one another: two children at full alpha, under an
`opacity: 0.5`, draw their overlap darker than a browser would. An element whose contents must fade as one (a
card whose parts overlap, a group being cross-faded) takes `isolation: isolate`, and then its `opacity` is a
`PushLayer`, drawn as CSS draws it. A color's own alpha (`rgb(0 0 0 / 50%)`) is the third kind, and touches neither.
On the GPU a fade is a record in the clip buffer: no clip, its opacity, and the transition of its opacity, if one
runs; every instance already names its clip, and the vertex shader multiplies the fades along the chain (a mask's
own drawing starts again from none, so what it masks isn't faded twice). A changed opacity rewrites that record and
nothing inside it. The CPU reference multiplies the same alphas into its coverage.

**Blend modes mix a layer with what's under it.** An element with a `mix-blend-mode` other than `normal` is a
`PushLayer` that carries the mode, so its contents are grouped first, then mixed with the backdrop as CSS
Compositing says: the source becomes `(1 - αb)·Cs + αb·B(Cb, Cs)`, and that is composited over the backdrop as
any color is. Colors mix as their sRGB-encoded values, as browsers mix them. The CPU reference does it at
`PopLayer` (`cpu::mix`). On the GPU, closing the layer opens a late pass that copies what the parent target holds
under the layer's bounds (a backdrop with no filter after it), and the composite is a `MASKED` instance flagged
`MASKED_BLEND` that reads both textures and mixes them in the shader (`blend_mixed`, a port of `cpu::mix`).
Both mix 8-bit values, as GPU layers and browsers hold them: the dodges, the burns and saturation divide by small
differences, and mixing f32 on one side would turn rounding into visible differences. A blended layer counts
against the layer budget but never falls back to a fade, since a fade can't blend.

An inline element has no box to push a fade around: what it draws is spread through its block's text (fragment
backgrounds and borders, glyph runs, decoration lines, shadows, outlines), interleaved with its neighbors'. So the
text's drawing pushes a `PushOpacity` around each stretch belonging to a fading inline element, nested as the
elements are, recorded in the paint index (`TextRun::Fade`) so a patch rewrites them and a transition or keyframes
on the element tie to each. Boxes it holds (an inline-block, an image) fold the fading ancestors' opacity into
their own layer command; an animated one ties its track there, scaled by any other opacity folded in. What an
inline element can't use (transforms, sizes, filters, clip paths, masks, isolation) is a
`ruin check` warning at its declaration.

**Text that `position: relative` moves is moved in its paragraph** (`layout/moves.rs`). Lines are broken, sized and
aligned as if it stayed. Then the leaf hands out a copy with the glyphs of each such inline element moved, so that
whatever goes by the glyphs has them where they're drawn, and the text keeps how far each was moved
(`TextLayout::moved`) for what goes by the lines instead: fragments, decoration lines, highlights, carets and hits.
A paragraph in which nothing moves is shared as ever and keeps nothing more.

**A text's backgrounds are drawn first, all of them, and then its letters,** in as few commands as there are colors and
fonts. CSS draws a text line by line, and each line's elements in order, so a background or border can be over letters
before it: a tall padding over the line above, a negative margin over what's beside it. Where one is, by the letters'
own outlines, the text is drawn in parts (`paint/text_order.rs`): what's over the letters before it starts a new one, of
its fragments and then its glyphs. Text on one line with no negative margin and nothing moved isn't looked at, nor is
an element with no background or border.

**Clips that can't cut are skipped.** The vertex shader already cuts every quad to its clip's bounds, rounded out
to whole pixels, and a clip's bounds lie inside those around it. So a clip with no corners whose rectangle has
whole-pixel edges on the page, through a transform that only moves by whole pixels and no transition moves, covers
every pixel drawn in it wholly: the core marks its record like a fade's (`FADES`, with a mark of its own the shader
doesn't read), and the fragment shader passes it over instead of working out a coverage of 1. A game's screen
inside three `overflow: hidden` boxes then costs nothing per pixel for them. The marks follow what they depend on:
a patch that moves transforms marks the clips inside again as it bounds them, a splice marks the clips it adds, and
a view whose origin leaves whole pixels (or comes back to them) marks them all again.

**What opaque boxes hide isn't drawn.** A big fill (a big path's inside among them), or a gradient whose stops are
all opaque, with no transition or fade and only skipped clips or moved rectangles around it,
covers the whole pixels of its rectangle and its clip with full alpha; turned, scaled or slanted, those of the largest
level box inside it; with rounded corners, those of its rectangle
taken in on each side by 1 - 1/√2 of its biggest radius and a pixel, inside its arcs. The core keeps up to 1024 of the
biggest such occluders (at
least 32 by 32 device pixels) and leaves out of each pass's draws the instances drawn before them, in the same
pass, that lie wholly under them in what the target shows, one or several together: the canvas color under a
full-screen sky, rows under an opaque panel. One they cover only in part, saving at least 16 by 16 fragments,
is drawn once for each of up to 16 rectangles of what shows of it, scissored to it (`PassItem::Trimmed`): an
editor's background between its panels, a panel around the page in it. A scissor leaves out only pixels an opaque
draw later in the pass writes over whole, so the frame is the same. A backend draws `RenderCore::draw_items`
instead of the pass's items. The C API's `ruin_core_pass_items_trimmed` gives them as `RUIN_ITEM_TRIMMED`
items naming their rectangles in `ruin_core_pass_trims`, which `examples/c/main.c` draws scissored; its other
getters, and the batched forms, give the trimmed instances whole. Nothing is left
out of a pass with a backdrop or a custom effect, which may read what's under them, nor anything a transition
moves. Candidates are found as instances are written; what's hidden and trimmed is worked out again from the
records after every build, patch and splice and when the view changes, so a patched core draws what a fresh one
does. The fill under everything is cleared rather than drawn: when the first instance the root pass draws, past
what's hidden, is such a fill and covers every pixel of the target (an opaque canvas color, a page's background
over the whole view, or a box over the whole view that hides the background, such as a map's ground),
`RenderCore::root_clear` gives its color as the instance draws it, and `ruin::gpu` clears the root target to that
and leaves the instance out, so a full frame shades the window once less.

**Layers share textures.** Isolated opacity layers, masks and what they mask draw into textures before they're composited,
but not one each: the render core packs the layers at one depth (how many layers enclose them) into one texture, a
rectangle each, and the backend draws all of them in one render pass, switching only the scissor and the uniforms
between them. Compatible masks/layers at the same depth can therefore share passes, and a texture pool keeps
the targets across frames. Nesting, host drawing and effect dependencies can require additional passes. A layer with a canvas in it keeps a texture of its own, as the host
drawing there may assume. Their memory is capped: once a frame's layers and masks hold
`RenderCore::set_layer_budget`'s texels (32 million to begin with, 128 MiB), an isolated layer opened after that is
drawn as a plain fade instead, overlaps showing through. This bounds those layer allocations; it is not a limit on
all renderer or host GPU memory.

**Unchanged layers are kept.** A layer target is drawn again only when one of the passes drawn into it changed since
the last frame (`RenderCore::passes_changed`, by target `RenderCore::targets_changed`); otherwise its texture still
holds what it drew, and the frame composites that. Writes note the records they change; a build changes everything,
and an atlas upload changes the passes that read the atlas (text, fields, masks). A layer pass reads its instances,
their colors, cold records and stops, the clips, fades and clip programs around them, the transforms all of those are
in, and its uniforms. When a write touches any of them, those words are compared with what the pass read last time,
so a patch that writes a whole buffer again changes only the passes whose part of it differs. A pass also changes
with its items, rectangle, hidden instances and the layers it composites. A pass that follows the clock in the shader (an
instance or fade a transition sets) or draws what isn't in the records (a host's canvas or image, an effect, a
backdrop) is drawn every frame. What the core works out from the clock itself (moving transforms, rounded clips'
corners, animated filters) it writes, so a static layer, such as a game's projected floor, is kept while the page
around it moves or scrolls. A backdrop's copy and filter passes are kept the same way (`RenderCore::backdrops_kept`):
from what's drawn under it in its pass (with the layers and earlier backdrops it composites kept) and its own passes'
records, over a target that starts the same. A layer's target starts clear; the root target when the host clears
it (`Renderer::set_backdrop`, `RenderCore::set_root_clear`) or the page's canvas color is opaque, since over an
engine's frame the glass reads what the core doesn't know. The backend then skips the copy, the filter passes and the render pass break, and composites
what they hold. Nothing more is held than the textures the pool already keeps, so `set_layer_budget` caps the same
memory. Pool textures are given out again only by a full build, which draws every target. A backdrop inside a
transform that isn't seen in perspective (a hover card that follows the pointer) has passes made for its clip on the
page from a multiple of how much its blurs shrink, as many pixels across as it is and that many more: a patch that
moves the transform moves them, by whole pixels in those shrunk too, rather than building the list again
(`RenderCore::move_backdrops`, as `move_masks` does a mask's). Its box resized (the card filled for another place),
its clip takes the new shape and the passes keep their size while they hold it, so one that shrank is made for more
than it needs. One that grows past them, or would reach past its pass (near the page's edge), builds again
(`backdrop-resized`), with room to grow by a quarter across and down where that fits.

**The frame is kept too, and drawn again only where it changed.** With `Renderer::set_retained` (on in Ruin's
windows and the web playground, off by default, since a game's frame under the page is the host's), the root pass
draws into a texture the renderer keeps, which is copied into the target each frame. The core notes where each
instance of the root pass draws (its quad inside its clip's bounds) and, at each look, works out what may have
changed (`RenderCore::set_root_damage`, `RenderCore::root_damage`): an instance whose records were written, where it
was and where it is now; one that follows the clock, where it is; the composite of a layer that changed, where it is.
Those are padded, merged into at most six rectangles (past 36, gathered first into a 6 by 6 grid of the frame, so
merging costs the same however many change, and given up as soon as they cover half of it, or when what all of it shades
is estimated to cost less than the pieces, their many short runs of instances and the copy), and the root pass is
drawn again only inside them, each over the backdrop, with only the instances whose place meets the rectangle
(`RenderCore::root_runs_in`): a hovered button draws its own ten instances, not the page's fourteen hundred. What the core can't place is the whole frame: a build, other items or uniforms in the root pass, a
view that moved (a scroll), an atlas upload, another clear color, a host's image, canvas or effect, a backdrop, an
instance seen in perspective, a shadow a transition sizes, or damage past half the frame. A counter, a hover or a
caret then shades a few small rectangles and a copy instead of the whole window. Where most of the page changes frame
after frame (after four in a row: a scroll, a page of live numbers), or the target's size does (from the first: a window
being resized would need a texture for every frame), the frame isn't kept: it's drawn whole, straight into the target,
without the copy, and the next small change draws it whole into the kept texture once. Nor does the core
then work out where each change draws, which would take as long as drawing it: it only counts the instances written, and
looks again once at most 18 were, and every sixteenth frame however many were. A page that swaps between
changing all over and changing in one place on every single frame gains nothing from this, and takes a few percent longer. `ruin::gpu`'s `retained_frames`
tests compare kept frames with fresh ones pixel for pixel, through patches, animations, scrolling and every example.

**Filters are passes the size of the element.** `filter` draws the element into a layer of its own, covering what
it draws, grown by as far as the filter carries it and cut to what can show. The element isn't clipped or faded
there by what clips it: the result is, when it's composited. Each function is a 4x4 matrix over premultiplied
color, as CSS defines them, except `blur()` and `drop-shadow()`. Both functions take the Gaussian standard
deviation as their blur length; `box-shadow` instead takes a blur radius, twice that value. Linear steps commute with a Gaussian blur, so a
run of them between drop shadows folds into one blur (sigmas add as squares) and one matrix. The matrix rides on
the composite that reads the run's last pass, so `filter: grayscale(1)` is one layer and one composite. A blur
is two more passes, along x then y, each reading the one before (taps out to three sigmas, 512 pixels at most),
and a drop shadow is a pass that composites the content blurred and moved, in its color, and the content over it.
A blur of four sigmas or more (up to the 512-pixel cap) runs at a half, quarter or eighth of the size (factor
2 from 4, 4 from 14, 8 from 32 sigmas): two passes shrink the source through a tent filter two factors wide,
along x and then y (2f taps a pixel each, where one pass in both directions takes 4f²), the two blur passes run
there with the sigma left once the tent and the bilinear grow are counted (each adds a variance of f²/6 + 1/12),
and the composite that reads the result grows it back bilinearly as it draws (`LAYER_GROW`), with no pass at full
size; only what can't read it shrunk (another blur after it, a drop shadow's content) gets a pass that grows it
back. The factors keep the result within about a level of 8 bits of the exact blur. An animated blur runs a
chain of passes for each level its sigmas reach (sized by the largest sigma of that level), all drawing into one
full-size pass; each pass carries the sigma and its chain's level (`BLUR_GATED`), and the vertex shader draws
only the chain whose level the sigma has now, so a clock tick still uploads only the clock, the level follows the
sigma alone (nothing pops back and forth), and a blur growing from nothing runs shrunk once it's big. The blur
passes and the composites growing them back draw with a fragment shader of their own (`ruin_filter_fragment`),
so the paint shader everything else draws with keeps its code. (The paint shader still holds a copy of the blur
case: without it, the Intel Arc driver compiles code 3 to 10% slower for every page.) Values are clamped once per run, where browsers clamp after each function: a difference only
where a run pushes a channel past its range and back. The CPU reference draws the same steps with exact taps at
full size, including input outside the requested image that a filter brings into view. It takes only the taps that have
something to read, for the pixels that show. From a reach of 256 pixels on, it slides sums of five cosines along instead
of taking hundreds of taps for each pixel (`paint/cpu/blur.rs`), whose work doesn't grow with the reach.

`filter` and `backdrop-filter` transitions and keyframes interpolate each function's arguments before combining them. Shorter lists
pad with the matching identity functions; incompatible function orders switch at the midpoint of a keyframe
segment or a transition with `transition-behavior: allow-discrete`. With normal transition behavior they change
immediately. Animated passes keep textures covering the animation's largest reach, including
easing overshoot. A clock tick changes parameters without rebuilding the element's drawing or reallocating its
targets. Single blur sigmas and drop-shadow geometry use GPU tracks; color matrices and runs combining several
blur functions are evaluated by the render core into retained records. A blur-only animation with one blur per
run uploads only the four-byte clock. Starting, replacing or stopping a filter track can rebuild the pass graph.
A patch that changes only a still filter's parameters (a restyle, or a Lottie effect's tick) rewrites its records in
place when its passes still fit them, and otherwise rebuilds it with room for the next change.
Animated backdrops retain the same envelope and parameter program, with the copy and filter passes kept late
at their ordered backdrop boundary. They read the current target on every draw, including after source content
changes. A clock-only blur backdrop also uploads just the four-byte clock. Starting/stopping or replacing a
track can rebuild the pass graph; color functions and multiple blurs per run retain the shared render-core
evaluation path. The CPU reference redraws animated filters fully to clear old extents. The C render core and
engine backends consume the existing records and backdrop pass protocol; no shader or C ABI extension is needed.
The [browser oracle](../crates/ruin/src/document/tests/data/backdrop-animation-browser.md) checks 55 values,
including all supported functions, identity padding, discrete changes, relative lengths and easing overshoot.
This follows the [Filter Effects 2 draft](https://drafts.csswg.org/filter-effects-2/#BackdropFilterProperty),
which delegates interpolation to Filter Effects 1. Backdrop-root semantics retain the limits described below.

`backdrop-filter` runs the same steps over what's under the element, in the border box, under its background
and cut to its rounded shape. What's under it is everything in its pass's target by then: the page, the host's
drawing in canvases, effects, and what was in the target before the page (the engine's frame, or the backdrop
the host clears to); a layer's insides when the element is in one. Its pass covers the box's clip grown by as
far as the steps reach, and is late: it and the steps' passes are drawn when the pass under it reaches a
`PassItem::Backdrop`, which ends the render pass, copies that rectangle of the target into the backdrop's pass,
draws the steps' passes, and goes on drawing over what the target holds. The result composites into the pass,
inside the box's clip and fades. The target has to allow copies out (`COPY_SRC`); a host's that doesn't shows
nothing under the glass. The CPU reference reads its own drawing, the backdrop color and the host's canvas
images in it.

**Vector drawing.** An `svg` is a box like a `canvas`: inline, as an image is, and its children aren't laid out. It's sized by
CSS, then by its `width` and `height` attributes, with its `viewBox`'s aspect ratio filling in a missing side and kept
between its minimum and maximum; with a `viewBox` alone it's as wide as there's room for, and 300 by 150 with none of those. Its shapes paint in its content box, after its background and inside its clip
(the UA sheet gives it `overflow: hidden`, as browsers do), through the viewBox fitted by `preserveAspectRatio`.
A shape's geometry (`cx`, `cy`, `r`, `rx`, `ry`, `x`, `y`, and a rect's `width` and `height`) is a CSS property its attribute presents, as in SVG 2:
a rule or an animation moves and sizes it, a bare number is user units in the attribute only, and percentages are
of the viewport (`r`'s of its diagonal over the square root of 2). A nested svg has them too, and a use's `x`
and `y` stay attributes. `vector-effect: non-scaling-stroke` (also an attribute, not inherited) strokes a shape's outline on the page, its
width and dashes in the page's units, so a viewBox that scales the drawing leaves its lines as thin as they say.
`paint-order` (also an attribute, and inherited) puts the stroke under the fill, for
shapes, svg text and HTML text's `-webkit-text-stroke`, and moves a shape's markers among its fill and stroke.
A `pattern` used as a fill repeats its children inside the filled path. Its tile uses fractions of the object's
bounds by default, or viewport units under `patternUnits="userSpaceOnUse"`. Its children use user units
by default, fractions of those bounds with `patternContentUnits="objectBoundingBox"`, or the tile's
`viewBox` when present. The grid and its contents move together through `patternTransform`. Paint visits
the tiles that intersect the bounds in pattern space, clipping each tile and fading the grid as a whole.
Where all a tile draws is shapes in plain colors, each is cut to the tile and joined with its copies into one path, and
edges that two tiles share are left out of it, so no line shows between them at any angle or zoom (`svg/pattern/joined.rs`).
Curves stay curves (`svg/pattern/rings.rs`). Where one outline would have too many edges beside a pixel to be drawn
from them, it's made in blocks of tiles that overlap. A see-through color whose blocks still don't fit in one path,
a pattern of more than 200,000 edges, and those past a million edges in one SVG, can show faint lines between tiles.
Tiles with gradients, text, groups or clips in them are drawn one by one, and a thin line can show where two meet off
the pixel grid.
A reference back to an active pattern uses the fill's fallback if one is given. Pattern references share
the eight-level depth limit with `use`. Patterns on strokes and inheritance between pattern definitions
through `href` aren't supported.

`marker-start`, `marker-mid` and `marker-end` (properties, inherited, and attributes; `marker` sets all three) name a
`marker` by `url(#id)`. A path's vertices are its subpaths' starts and its segments' ends; a closed subpath's start
joins its closing segment, and a curve's direction at an end is toward its nearest distinct control point. Each
marker draws its children in a viewport `markerWidth` by `markerHeight` (3 by 3) fitted to its viewBox, whose
`refX`, `refY` sits on the vertex, turned by `orient` (an angle, `auto` along the bisector of the directions in and
out, or `auto-start-reverse`) and scaled by the stroke's width unless `markerUnits="userSpaceOnUse"`. What a
marker draws is hit as its shape. Each fill or stroke is one `Path` command: a path in its own units, a transform to the page, a fill rule or a
stroke, and a brush: a color, or a shared gradient as a matrix from the path's own units to the gradient's unit
space (where a linear gradient runs along x and a radial one out to the unit circle, from its focal point), a
spread method and stops. In the path's units, moving or scaling the command leaves the gradient as it is. `url(#id)` resolves when the svg paints: the id in the svg, then in the page, its `href` chain followed
for stops and attributes, `objectBoundingBox` coordinates taken from the shape's bounds (cached with its parsed
attributes), and the opacities multiplied into the stops.

**Paths from their edges.** Both renderers cover a shape exactly, per pixel, from its edges, with nothing
rasterized ahead (`ruin::paint` `edges`, paths.wgsl; the GPU runs the CPU's math in its order of operations). Its
curves become quadratic Béziers (a cubic split until each piece is within 0.02 of a device pixel; a fill's split
where they turn in y), and they go into a program in the stops buffer, binned into tiles 8 device pixels across
at the scale the shape is drawn (at most 96 a side; halved to 4 pixels, at most 192 a side, while a tile lists too
many). Each
tile lists the edges within a pixel of it and, for a fill, those beside it that cross some of its rows, with the
winding number of those that cross all of them counted ahead, along a ray toward whichever side lists fewer. A
pixel reads its tile's entries: the winding number at its center, counted exactly over lines and curves (a
curve's crossing from its quadratic), says whether it's inside, and the nearest edge that bounds the fill (on
the side the winding number says), its distance carried into device pixels through the transform's Jacobian at
the pixel, clamped to the pixel's footprint, covers it as a straight edge would (the trapezoid area clip edges
use). A curve's nearest point is the root of a cubic, in closed form, polished by two Newton steps. A stroke is
the union of its pieces: each line's or curve's body (round where it meets the next, cut flat for a bevel or a
miter past its limit), each miter join's wedge, and butt, round or square caps at the ends of open subpaths, so a
translucent stroke that crosses itself isn't darker there; one thinner than a pixel is covered as a band across
its nearest centerline. So a drawing stays sharp at any zoom, turn or perspective. The GPU draws it as one
instance over the rectangle its program covers, the paint (a color, or the gradient's matrix and stop range)
where a glyph's would be. A pixel in a tile no edge reaches is inside or not by the tile's winding number alone,
and one wholly inside a piece of a stroke at least half a pixel wide is covered, whatever the rest are, so
neither reads further. A big shape (the ground of a map, as big as the screen) is
drawn in pieces instead, when its program's tiles are rectangles in its own coordinates and there are at least 16
of them: runs of tiles of a kind along a row, joined with the same runs on the rows below, at most 1024 pieces. The
tiles its edges reach are an instance reading its program over them; those it covers whole in one color, a plain fill
with every side joined, which hides what's under it as an opaque fill does; those it doesn't reach, nothing. A stroke's
pieces are cut to where it may cover anything, and a level or upright line alone in one is a plain fill. Pieces
meet at the tiles' sides, and a pixel is the piece's its center is in (a path's instance tests its rectangle as a
joined fill does), so none is drawn twice. It keeps room for a power of two of them, at least 8, each with its
record, so a camera that glides over it patches the pieces where they were. A shape that changes (a hover that sets `d`, a Lottie morph) writes its program over
its old one when it fits in the room it was given (a quarter more than it took), so a tick uploads only that.
Corners are covered from the nearer of their two edges, so a pixel at a sharp corner can be off its exact area
by up to about a sixth, and edges of separate subpaths that coincide, facing each other, can leave a faint seam.

A big path drawn from a mask is drawn only over the tiles of its mask that it reaches: tiles at least 16 texels
square, at most 32 across, cut and joined as a path's pieces are, those whose texels and the texels around them are
all 0 left out, so the waves over a map's sea shade their own pixels and not the water between them. Each piece reads
the mask a texel to a pixel as the whole does. Through a transform, which filters the mask, a piece has the sides
it shares with the rest of the mask: past them it shades nothing, as its neighbor shades those pixels, and it reads
the mask's texels across them. A mask is cut only when its pieces' quads cover fewer device pixels than its own,
which many small pieces through a transform that turns them may not. A patch writes the pieces over the room a fresh frame gave them, or
draws the mask whole in the first instance there.

Covering a pixel from its edges costs the GPU two to three times what reading a mask does (4.5 ns a fragment
against 1.5 to 2 on an Intel Arc iGPU), so it's kept for where a mask falls short: a shape drawn through a
transform that magnifies it in any direction, or in perspective, whose mask's texels would show
(`edges::from_edges`). Drawn as it is, moved, turned or shrunk, as a page's icons, its svg images and its
animations mostly are, a shape comes from its mask (below), filtered bilinearly, a texel to a pixel at most. Both
renderers choose the same way from the transform alone, so a patched frame draws what a fresh one does.

A tile lists at most 64 edges, so a pixel reads at most that many. A shape not magnified, one whose tiles would
list more even at 4 pixels (dense hatching, hundreds of slivers in a few pixels) and a dashed stroke are drawn from a coverage mask
instead: curves flattened to a tenth of a device pixel, strokes outlined (miter, round and bevel joins; butt,
round and square caps; dashes, restarting on each subpath, up to eight lengths) before the transform so a
stretched stroke stretches as SVG's does, and the outline filled with the same signed-area rasterizer as glyphs.
The mask is cached by the path's content hash, the transform's linear part and a quarter-pixel offset, and the
GPU renderer draws it from the glyph atlas as one instance; moving it reuses its mask, and scaling or rotating
it rasterizes a new one. `currentColor` is the shape's CSS `color`, so a
hover rule recolors an icon with a paint-only patch, and so does one that sets `fill` or `stroke`. Each element's parsed attributes are kept, keyed by a hash
of the attributes, so a repaint doesn't parse again. This is the base Lottie animation builds on.

**Lines beside a float's shape.** A float with a `shape-outside` keeps its shape as `ruin::flow` has it (`FloatArea`):
a rounded box, whose radii its `shape-margin` lengthens; outlines, grown by the margin exactly, with a disc at each
point; or an image's rows of opaque pixels, grown by the margin. It's in the margin box's own pixels, cut by
that box, and made again only when the float's boxes change size; floats alike in style and size share one. A block's lines are given bands of narrowed room, as
beside any float: one for a plain float, and for a shape strips of a pixel or less, a whole number of them to a line
from the content's top. So a line as tall as `line-height` says goes around just what the shape has beside it, and one
that doesn't fit moves down by a strip. When a taller inline box wraps and still cannot fit beside the
shorter line, that line aligns to the shape at its own height. Other floats and boxes with a formatting context keep clear of the whole margin
box. Layout can't read an image, so what paints one says which of its pixels are opaque (`OpaqueRows`: the document's
loaded images, drawn once by the CPU renderer at the size of the content box). What a shape takes has a limit, whatever
the style: an outline of more than 32 points (4 with a margin) is kept as rows of whole pixels, or taller ones where
it's more than 1,024 pixels tall, an image is drawn at most that big, and a block's lines have about as many strips
beside them, a line tall and then taller where a pixel's would be more. Of the floats beside a block, the last one placed
is furthest in, so the others are asked only for where they stick out above or below it. An outline that goes up and down more than 64 times its height has taller rows, and where more than 16 floats have
an image for a shape, all of them are looked at less closely: in half as many pixels across and down, and half again for
each four times as many floats. A paragraph with floats among its text keeps each one's strips as it places the next. A
page whose floats have no shapes lays them out as before. [Chrome's lines](fixtures/shape-outside-oracle.txt) for 92 floats are laid out beside Ruin's by a test.

**`clip`.** A `clip: rect()` is kept with the `clip-path` in one field of the computed style (`ClipPathValue::Clipped`), as
hardly any element has either, so no style grows for it. Each is set, inherited and unset alone. A box that's out of flow
draws the two as one clip: the rectangle alone, or as the last part of the `clip-path`, intersected. Unlike in CSS, a box with a `clip`
is a stacking context, as one with a `clip-path` is.

**Clip paths and reuse.** `clip-path` clips a box, or an svg element, to a shape in one of its boxes, or to one of
them with its corners, round or shaped. On a box, a box alone, `inset()` and `circle()` use rounded-rectangle clip records, as does `overflow: hidden`. `ellipse()`, `polygon()`,
`path()`, `shape()` and `url(#id)` are a `PushClipPath`: a few parts, each a path with its fill rule, combined in order
(union, subtract, intersect or difference, inverted or not, at an opacity), and a transform to the page. A part
made from a basic shape (an ellipse or circle, a rounded or plain rectangle, a polygon) keeps that shape too.
When every part has one (at most 8 parts, polygons of at most 16 edges, a transform that inverts), the clip is
exact: both renderers evaluate it per pixel. The GPU's clip record points at a small clip program in the stops
buffer (a header per part with its kind, fill rule, operation and opacity, then its points or its ellipse or
rounded rectangle and, under a rotation or skew, the matrix from the page to the shape), and the shader and the
CPU run the same math: a polygon's exact area per pixel after its points go to the screen, and an ellipse's or a
rounded rectangle's distance to its edge, antialiased the way rounded clips are. It needs no atlas page or upload
and stays sharp at any scale or pixel ratio; a patch that changes it rewrites the record and its program in
place. Any other part (`path()`, an svg `clipPath`'s children, a Lottie mask's path, a polygon of more edges) is
covered from its edges when the clip is drawn through a transform that magnifies it, or in perspective, by the
program a shape's fill is, made at the clip's scale: in the clip program, it
follows its part's header, padded to an eighth of its size's power of two, so a mask that changes a little keeps
its program's length and is written over in place. A `clip-path` that animates is always a `PushClipPath`, a box's
`inset()` and `circle()` too, so that each frame rewrites one clip record. A clip of more parts, with a part too busy for its tiles, or
with such a part not magnified (where a mask is as sharp and cheaper), is a mask: the CPU rasterizes the parts into one coverage mask, cached by content like a shape's, and multiplies
it into everything inside; the GPU puts the same mask in the atlas, and a clip record that points at it, sampled
the way the CPU samples it. A `clipPath`'s shapes are in the user space of what it clips (a box's is its border box,
in pixels from its corner), or in its bounds with `clipPathUnits="objectBoundingBox"`. `use` draws the element
its `href` names, moved by `x` and `y`, inheriting the use's paint where the target doesn't set its own; a
`symbol` draws in a viewport the use's size, and a nested `svg` in its own `x`, `y`, `width` and `height`, both
clipped to it. Uses nest up to eight deep, so one that names itself stops. A group's `opacity` fades what it draws
(see Opacity) when it draws more than one shape, or is a layer with `isolation: isolate`, and multiplies into the
colors of one that doesn't. A box that draws something from
another svg (a use, a `url()` clip, a gradient) is noted in the paint index, and a change in any svg repaints
those boxes too.

**Masks.** A `mask` is a content mask, `PushMask`, its drawing, `MaskContent`, what it masks, `PopMask`, inside a
clip to its region: an svg `mask`'s `x`, `y`, `width` and `height` (by default 10% past the masked element's
bounds on each side), or a box's border box. An svg `mask` draws its children, in the masked element's user space
or (`maskContentUnits="objectBoundingBox"`) its bounds, and masks by their luminance unless `mask-type: alpha`;
a gradient or a picture masks by its alpha, and is placed and drawn by the code that draws backgrounds. Several layers come to
one mask by their alphas, made of masks in masks (`paint/mask.rs`), so a renderer needs nothing for `mask-composite`: `add` is
a layer over those under it, `intersect` and `subtract` the layer masked by them, inverted or not, and `exclude` the
luminance of both in white with `BlendMode::Exclusion`. One layer costs what it did. A group's or a use's bounds are the union of what it draws, so
`objectBoundingBox` masks, clip paths and basic shapes work on them too. A mask with an empty region still opens,
showing nothing, so the commands keep their shape as it changes; on a box, a mask whose region or kind changed
rebuilds, and a change to what it draws patches like any other command. On the GPU, the two halves are passes the
size of the region, so a patch can move what's in them. Retention is not unbounded: cache eviction and repacking can require additional uploads.

**The mask atlas.** Glyphs and path masks share one R8 texture array, so text and shapes stay in one draw. It starts as
one layer 2048 texels square and grows a layer at a time. Nothing in it moves: a record's atlas corner keeps its 16 bits
of `v`, whose rows count through the layers, 4096 to each whatever the texture's side, so at most 16 layers. A mask
wider than a layer starts the array again with a bigger side. Up to 16 MiB it grows rather than let go of what a frame
doesn't draw; past that, those pages go first, and it grows on, to its budget (64 MiB), only for a frame whose own masks
need the room. After 60 full builds in a row that would fit in half of 16 MiB, a bigger one goes back to one layer. At
the budget the masks of big shapes give up room, those that can be drawn from their edges first and then clips at half
the resolution, and `RenderCore::left_out` says when something still didn't fit. `ruin::gpu`'s texture has two layers
from the start on Metal, OpenGL and in browsers (8 MiB, not 4): wgpu makes a texture of one layer that isn't an array,
which OpenGL can't view as one, and an Intel Mac runs out of graphics memory drawing with such views.

**Pictures.** An image drawn at 64 texels or less a side, a tile among them, shares one RGBA8 texture with others like it, so a page's
icons are one draw. Every other picture has a texture of its own, of the one mip level it's drawn at, bound beside the shared
one, so text and icons go on in the same draw as a picture and only two different pictures cut it. 64 is where a texture stops costing much more than its
texels: D3D12 gives the smallest one 64 KB, Vulkan on an Intel GPU 8 KB and Metal 16 KB, and an icon of 32 by 32 is
4 KB. The core knows what draws each texture. One that nothing draws goes at the next change to the page, but for the last few drawn whose picture is still
loaded, in case it comes back (a tab, a hover): a sixteenth of the budget at most. When the pictures on the page pass the budget, the biggest are drawn from a
smaller mip level. A picture of BC blocks stays in them, in a texture of its own however small, as blocks can't share one with RGBA8;
where the GPU doesn't read them it's decoded. An engine's texture is drawn from in place: at the mip level that fits, with straight alpha or
linear light converted as the shader reads it, since a copy would cost as much as the texture each time it changes. Both go
through `RenderCore::texture_writes`, so a backend has one path for the two.

**Svg text.** Paint, not layout, sets svg text: a `text` element's characters, and its `tspan`s', with white space
collapsed, are shaped by the page's text engine in segments, a new one at each `tspan` that sets `x`, `y`, `dx` or
`dy`. A segment that sets `x` or `y` starts a chunk, which `text-anchor` places by its advance; `dominant-baseline`
moves each glyph by its font's ascent and descent. A run of glyphs filled with a color, in a drawing that's only
moved and scaled, is a `Glyphs` command at the scaled size, drawn from the glyph atlas like the page's text;
anything else (a gradient, a stroke, a rotation or skew) draws the glyphs' outlines as one path per run, through
the same code as a shape. Text inside an svg changes its svg's drawing, not the layout, so editing it repaints the
svg in place.

**Lottie.** A `lottie` element is a box like an svg's: sized by CSS, then its `width` and `height` attributes,
then 300 by 150, with the animation fitted into its content box and centered (as web players do, it has no size
of its own). The JSON is parsed once, by Ruin's own reader, into a model of layers, shape items and animated
properties. The reader follows the Lottie Animation Community's Lottie Animation Format 1.0.1, whose JSON schema is
vendored in `conform/lottie/spec/` (Community Specification License 1.0, with its attribution). It's made of tables
(`lottie/spec.rs`): each object it reads lists the spec's object types it's made of, by schema name, with each
property they declare marked drawn, a label (names, counts) or warned, and the extensions it reads too (After
Effects' text layers, effects, expressions, the shape modifiers 1.0.1 leaves out, 3D keys), each labeled as one. A
key in neither, or an enumeration value the spec doesn't define, is named in a warning. A test walks the schema
and fails when one of its object types, properties or enumeration values isn't in the tables, or the tables name
one it doesn't have, and prints the coverage per section: every property of every 1.0.1 type is drawn, except
names, a group's property count and an unknown type's `ty`. The spec's defaults are drawn (round caps and joins,
a miter limit of 0, masks intersecting). Slots (`slots`, `sid`) give properties and image assets their values. A
file targeting another major version, or a newer minor one, is diagnosed. Where the spec's text and the players
all disagree, Ruin draws as the players do, and the difference is recorded: a stretched layer's time is
(t − st) / sr, not the t / sr − st its Precomposition Layer section writes, and its skew matrix, read literally,
is the transpose of the skew its text describes. Drawing a frame evaluates that model and emits `Path` commands with brushes, the same commands an
svg makes, so edge programs, gradients and masks are shared. Paths that aren't animated are built once at
load. Keyframes ease along their cubic Bézier (Newton's method, then bisection), hold, and follow motion paths by
arc length; layer transforms compose anchor, scale, skew, rotation and position, through parents, and a layer that
auto-orients (`ao`) turns along its motion path; precomps recurse with their own start, stretch and time remap,
clipped to their `w` and `h`. With no script engine, the expressions players meet most are
recognized by their text and run natively: `loopOut` and `loopIn` (cycle, ping-pong, offset, continue; on paths,
cycle and ping-pong), `wiggle` (smooth noise like ThorVG's, the same at the same frame), and `time` times a
number; others are diagnosed and their keyframes play. Each fill or stroke draws the shapes before it in its group
and the groups around it, in the paint's coordinates, so a group's transform carries a stroke's width with it.
Trim paths cut the flattened shapes, one at a time or as one, at device resolution. A repeater replaces the shapes
and paints before it in its group with its copies, as ThorVG makes them: copy `k` (counted on from the offset) is
moved by the repeater's position `k` times, scaled by its scale to the `k`th power and turned `k` times about its
anchor, and faded from the start opacity to the end; the first copy is on top unless later ones go above. Shapes
and paints after a repeater take all its copies as one. Shape modifiers remake the outline of each shape before
them in their group (and in the groups before them), in the shape's own coordinates and in order, as ThorVG does:
round corners cut each sharp vertex back along both sides, by up to the radius and half the side, and curve
through it, make a sharp rectangle a rounded one, and leave ellipses as they are; offset paths move each side out
(or in) and join them mitered, round or beveled, and grow an ellipse's radii; pucker and bloat pull the vertices
toward the center of the shape's points and push the control points away, or the reverse; zig-zags set ridges
along each segment, sharp or smooth. Merge paths make the shapes before them in their group one shape: merging
them as they are leaves the paths alone, and adding, subtracting, intersecting and excluding keep each shape, in
the group's coordinates, as a clip part (`ClipOp` union, subtract, intersect, difference, the first adding). A
fill after covers a merged shape as a rectangle around it clipped to its parts, so the boolean is exact at any
size on both renderers without cutting paths. Strokes, trims and modifiers after a merge follow each shape's own
outline, which waits for path booleans, and are diagnosed; so is twist. The document keeps a clock: `set_time`
marks the lottie elements whose frame moved, and the next update repaints their commands in place, the same patch
a hover makes (a frame that adds or drops a shape rebuilds the list). `is_animating` tells the host to keep
drawing, and `ruin view` advances the clock every frame while it's true. Each element plays by that clock on its
own (`Playing::playback`, a `lottie::Playback`): where it was at a moment, at a speed (negative plays backwards),
paused or not, through a stretch of frames or the whole timeline, looping or holding the end as its `loop`
attribute says. `Document::pause_lottie`, `play_lottie`, `seek_lottie`, `set_lottie_speed`, `play_lottie_segment`
and `play_lottie_marker` (a stretch the file's `markers` name) change it from the frame shown, which only repaints
when that frame moves; it lasts while the element plays an animation, through edits and a new file. C has the same
as `ruin_document_lottie_*`, and `ruin_document_load_animation` for a file the host read. Layer opacity
multiplies into colors, as on a single svg shape. An image layer is a `PushTransform` around a `Cmd::Image` of its
asset, faded by its tint's alpha: embedded as base64 in the file, or a file the document names beside the
animation (`Animation::image_files`) and loads with the page's images, `Document::set_image` handing it to the
animations that show it. A layer's masks are a `PushClipPath` around its commands: its mask paths in order, each
adding, subtracting, intersecting or differencing (lighten and darken are union and intersection), inverted or
not, at its opacity (an inverted mask's fades what's outside it, as the spec's Mask section has it; ThorVG
fades the hole), its outline expanded (or contracted) by a round-joined offset as ThorVG does. They start from
nothing when the first adds, and from the composition's frame otherwise; the frame also bounds an inverted mask.
When a mask is feathered (which ThorVG doesn't draw), the masks are a content mask instead: their clip around a
path filling the frame, blurred by half the largest feather as the layer is drawn, so the edge fades as After
Effects shows it; a feather larger across than down is diagnosed.
On the GPU, a tick that changes a mask rewrites its clip record in place and rebuilds the instances inside it, so
an animated mask doesn't upload the page again. A layer's effects run over what it draws, inside its masks, as one
`PushFilter` with a step each, in order, as ThorVG draws them: a Gaussian blur and a drop shadow, scaled as the
layer is drawn (blurriness to a deviation of 0.3 times it); a fill, a matrix to one color at its opacity; and a
tint, a matrix mapping luminance from black to white onto its two colors; and a tritone, a `Tritone` step mapping
each straight color's luminance onto its dark, midtone and bright colors (straight between them, the midtone at
half), mixed its blend of the way back. A tritone isn't linear, so on the GPU it's a pass of its own that
composites what came so far through the matrix so far and the tritone (`LAYER_TRITONE`). A stroke effect is a
content mask in place of the layer's masks: the masks it names, trimmed, stroked with a round brush, which also
recolors the layer when it isn't white. Other effects are diagnosed. A tick that changes only effect parameters
(a fill's color, a tint's amount, a blur's blurriness, a shadow's distance) rewrites them in place on the GPU: the
render core keeps, per filter, where its matrices, tritone colors, blur deviations and shadow offset were written
(`FilterLog`), and a patch writes the new values there when the passes still hold them (a blur no wider than its
target was sized for, a shadow inside its pass). When they don't, that filter is rebuilt with room to spare (twice
the reach and a few pixels more), so the ticks after patch again. A text layer's glyphs are `Path`s, one per glyph
(a stroke drawn over or under its fill, as the file says): the file's own glyph shapes when it carries them
(`chars`), and otherwise, set by `Animation::set_fonts` when the document loads the animation and again when it
gains fonts, outlines from the page's fonts, the font's family and style choosing the face (a family it doesn't
have is set in the default font, diagnosed). Either way the layout is ThorVG's: the document's size scales glyphs
made at size 100, tracking adds to each advance, lines break at `\r` and at spaces where the next word would leave
a text box, and each line is aligned to the start, middle or end of the box (justified lines are diagnosed and set
at the start); the box drops the first baseline by the font's ascent. In the page's fonts, each line of a
document is shaped as one run when the fonts are set, so it's kerned and its ligatures and marks join, each
cluster a path of its own (a cluster of one glyph shared by every document); right-to-left text is set left to
right and diagnosed. The file's own glyphs are set one character at a time, unkerned, as ThorVG sets them. The
document shown at a frame is the last that starts by then. Text animators (`lottie/animators.rs`, an extension
the spec leaves out) apply glyph by glyph, as ThorVG applies them to the file's glyphs (in the page's fonts too,
where ThorVG gives the whole text the first glyph's share): each range selector gives a glyph a share of
its change from where the glyph is counted (by bytes, bytes but spaces, words or lines; in percent of the text or
by index), through its shape (square with smoothness, ramps, triangle, round, smooth), eased and times its amount
(none without one, as in ThorVG). The shares move the glyph, scale and turn it about its origin (and an anchor the
alignment sets, by ThorVG's formula), fade it, mix its fill and stroke colors, set its stroke width, add tracking
from it on and line spacing to the lines after. Their anchor points, skews, 3D turns, hue, saturation and
brightness, randomized order, expression selectors and grouping by word or line are diagnosed, and so is text on
a path.

A track matte is a content mask: `PushMask { luminance, inverted }`, the matte layer's commands, `MaskContent`,
the matted layer's, and `PopMask`. Each half draws into a layer of its own, and the second is composited where
the first's alpha (or the luminance of its premultiplied color, CSS Masking's) says, or where it doesn't when
inverted. On the GPU both halves are passes the size of the clip they're in (the `<lottie>` box), not of what
they drew, so a tick that moves a shape inside a matte patches its instances like any other.

**Transforms.** A box with a `transform` wraps its commands (shadows to children) in `PushTransform` and
`PopTransform`. The matrix maps the box's coordinates to its parent's, about `transform-origin`, and renderers
compose the ones that nest. Both renderers evaluate every item in its own coordinates: each device pixel's center
is mapped back through the inverse to evaluate gradients, dashes, shadows and corner radii. This is not a
guarantee of exact pixel-area coverage under every transform. Edge
coverage comes from the signed distance in local units divided by how fast it changes across the device (the
length of the edge's normal through the inverse's transpose), so an edge is a device pixel soft at any scale,
turn or skew (exact for straight edges under any affine transform), and a transform that only moves keeps exact
area coverage. Dots of dotted borders and text drawn from distance fields use the transform's area scale (the
square root of its determinant) instead, exact for scales and turns. Glyph and path masks are filtered
bilinearly through the transform, as a browser's compositor does while it animates one. A clip records the
transform it was pushed under; an isolated opacity layer stays in page pixels. On the GPU each transform is a 64-byte
record (forward, inverse, scale) that instances and clips refer to by index, so changing a transform rewrites that
record and the ones nested in it, not the instances inside, unless a clip, layer or canvas inside it had bounds
worked out through it. Hit testing maps the pointer through each transform on the way down.

**Hit testing stays on the CPU,** from the laid-out boxes and a spatial index. When the pointer is over something
that's animating, the CPU evaluates that element's tracks at the event's time (see Animation). Hit testing does not wait for GPU
readback; capture and test paths can read pixels separately. Inside a line,
the pointer is over the innermost inline element whose glyphs it's on, so a link in a paragraph takes the hover,
the hand cursor and the click. Inside an svg, the pointer is over the topmost shape whose fill or stroke covers it,
tested against the paths the list draws: painting notes which element drew each of an svg's paths (the outermost
`use` for what one draws), and the test walks them in order with the clips and masks open around each. A box's
own `clip-path` and `mask` leave it and all it holds unhit where they hide it. A mask is tested only at the
pointer, and only when something under it would be hit: its fills and paths that cover the point are blended
there, and the point is masked out where that leaves nothing, by the mask's alpha or luminance, through the masks that join several layers. This is what
Chrome and Firefox do; the CSS masking spec (since 2025) and Safari leave hit testing to clips alone. A mask that
draws text or a picture isn't tested and hides nothing from the pointer.

## Animation

Supported retained animation tracks avoid repeated style, layout and paint where their drawing can use those
tracks. Some values are evaluated in shaders; transforms and some filter/effect parameters need CPU work.
Transforms containing masks, clip paths or canvases can repaint at each tick, and Lottie evaluates and repaints
on the document side. Starting or ending a track can also invalidate paint.

**Tracks.** A transition or animation becomes one track per animated field: the field, the from and to values (or
keyframes), the start time, duration, easing, iteration count, direction and fill mode. Starting a transition writes
one track and points the record's field at it. GPU-evaluated fields need no CPU changes until it ends; transforms
and filter parameters that cannot be represented by a field track update retained records. `cubic-bezier()` and
the named easings are evaluated on the GPU by solving the curve with a fixed 20 halvings, the same steps as the CPU
evaluator, so the two agree to within rounding. A frame with only GPU-evaluated tracks writes the four-byte
clock and draws.

**Piecewise-linear easing.** Standard `linear()` works in timing longhands, both shorthands, keyframe-local
curves and custom effect input transitions. Number/percentage `calc()`, `min()`, `max()` and `clamp()` are
resolved once; length units are rejected. Canonicalization fills omitted positions, expands two-position
plateaus and clamps descending inputs. Duplicate positions make discontinuities; endpoints can extrapolate,
and outputs can overshoot. Immutable points are shared by styles/tracks. CPU and GPU use an upper-bound
binary search, with sixteen point pairs per existing 128-byte track-buffer slot on the GPU. Other easings
allocate no point records. Clock-only GPU fields still upload four bytes; no new binding, pass or instance
format is introduced, including in Lumina's pointer-based binding. Filter/shadow envelopes include easing
overshoot so retained layers keep the pixels that can become visible.

This follows [CSS Easing 2](https://drafts.csswg.org/css-easing-2/) and
[Web Animations fill phases](https://www.w3.org/TR/web-animations-1/#calculating-the-transformed-progress).
The current draft allows a single constant point and gives linear discontinuities a before flag. Captured
Chrome 158.0.8127.108 rejects a single point and uses the last coincident point even in the affected fill phases.
Its paused `steps(..., jump-start)` at exactly zero also retains the pre-jump value, while Ruin treats zero
elapsed time as active. [The reproducible oracle](fixtures/linear-easing-oracle.html) and
[captured values](fixtures/linear-easing-oracle.txt) keep those exceptions explicit; tests compare the remaining
syntax and sampled transforms. Ruin exposes resolved curves, not a CSSOM specified-value serialization API.

**What's built.** Transitions of `color`, `-webkit-text-fill-color`, `-webkit-text-stroke-color`, `background-color`, `border-color` (independent top/right/bottom/left longhands),
`opacity`, `transform`, `box-shadow`, `border-radius`, `filter`, `backdrop-filter` and `text-shadow` (see Transforms and Filters).
The shapes inside an svg animate `transform`, `opacity`, `stroke-dashoffset` and their geometry (`cx`, `cy`, `r`,
`rx`, `ry`, `x`, `y`) too: they have no boxes for a
renderer to tie tracks to, so svg paint samples their tracks at the clock's time, and the clock repaints an svg
when one of its shapes' values moves. A shape's CSS transform takes the place of its `transform` attribute.
Both use the computed `transform-origin`, by default `0 0` in user units. The presentation attribute accepts
unitless coordinates as well as CSS lengths, percentages and keywords. CSS rules override it. The reference
box is the viewport by default, or the shape's own bounds with `transform-box: fill-box` or `stroke-box`.
The shape's dimensions and pivot use the same conversions for absolute units. `pathLength` scales the dash array and offset by the
shape's length over it.
When a restyle changes one of those on an element whose `transition-property` covers it, the document
starts a track from the value before (or from where a running track is) to the new one, and paint ties it to the
commands that draw the value: the box's solid background fill, its border, its opacity (its fade, or its isolated layer), and the glyph runs
and decoration lines of its text and of descendants that inherit the color. `DisplayList` carries the tracks, the
ties and the time. The GPU keeps each track as a 128-byte record after the cold records (WebGPU guarantees four
storage buffers to a shader, and those are taken), and an instance names its track in the high 16 bits of its
kind, so even a bare glyph can follow one. For these properties, `Document::set_time` moves the clock with no restyle or paint, the host
hands it to `Renderer::set_time`, and that writes the clock and any CPU-evaluated parameter changes. While a track runs, paint keeps drawing what it ties
to, even at its transparent or fully opaque end: a box fading in from `opacity: 0` is painted and faded, and a
background going to `transparent` is still a fill. A track ends when its time is up, when the property changes
without a transition, when `transition-property` stops covering it, or when the element is no longer styled; the
element then repaints once with its style's value. Reversing a running transition to where it started shortens it
by how far it got (CSS's reversing shortening, from the eased progress), and a negative delay is shortened with it.
A box that transitions its opacity and opens what a renderer can't splice into a list it drew (a backdrop filter, a
filter, a mask, a blend mode or `isolation: isolate`: a hover card, say) keeps its fade drawn between tracks too, at
opacity 0 and 1, so a fade starting or ending patches its opacity rather than drawing the box again; faded out, the
renderers draw nothing of it, its backdrop included.
An element that starts being rendered (added, no longer `display: none`, on the first frame) has no value before, but for
what `@starting-style` rules give it: the cascade styles it a second time with those rules among its others, against its
parent's new style, only when it has transitions and rules of that kind are in effect, and its transitions start from
there. A `transform` in percentages waits until the element's first layout says what they're of. Rules for
pseudo-elements in `@starting-style` are a warning, highlights' too.

**Border colors.** Each side has its own clock, delay, easing, reversal and keyframe track. `border-color`,
`border` and side shorthands select the supported color longhands without expanding the timing lists: the
last matching entry, including `all`, supplies each side's timing as specified by
[CSS Transitions 1](https://www.w3.org/TR/css-transitions-1/#transition-property-property). Border widths/styles
remain non-animated. Important sides stay protected, including when keyframes use variable shorthands.
The CPU and GPU apply each track only to its selected side. Static sides retain their color; shader-only
clock ticks upload four bytes. Four simultaneously changing sides use four existing 128-byte track records;
static borders allocate none. No new pipeline, buffer binding or record size is needed. The important-property
mask uses one bit per animated longhand.

[Browser color samples and events](fixtures/border-colors-oracle.txt)
cover shorthand precedence, delays and zero-duration sides; CPU/GPU tests cover incremental changes, separate
keyframes and reversal.

**Discrete properties.** `-webkit-text-stroke-width` and `nav-up/right/down/left` support keyframes and
transitions. They switch at 50% of eased progress, with the same delays, direction, iteration, fill and pause
rules as other tracks. Following [CSS Transitions 2](https://drafts.csswg.org/css-transitions-2/#transition-behavior-property),
transitions require `transition-behavior: allow-discrete`; the default `normal` changes these values immediately.
The behavior list cycles against `transition-property`, and the `transition` shorthand resets it. The
timing and behavior of an already running transition remain fixed; removing its property cancels it. The
`-webkit-text-stroke` shorthand selects both width and color without shifting their timing-list position.
Allow-discrete also enables transitions between incompatible shadow/filter lists. This does not make other,
unsupported properties animatable.

On clock ticks, the document repaints discrete widths only when the sampled value changes, including
inheriting descendants and generated text. Explicit descendant widths form inheritance boundaries. No layout
is needed; changing glyph coverage can require new atlas entries and drawing commands. Focus routes are sampled
at the input clock, so an arrow pressed after the switch uses the new route even before the next paint update.
These tracks share timing data with renderer tracks but do not bind to shader fields.

**Corner radii.** Each of the four physical corner-radius longhands has its own clock, easing, delay, keyframes and
transition event name. `border-radius` selects all four without expanding timing-list positions. CPU drawing,
GPU fills/clips, host canvases and custom effects combine the sampled corners before joint overlap reduction,
then apply insets and sliced-fragment masks. This follows the [CSS overlap rule](https://www.w3.org/TR/css-backgrounds-3/#corner-overlap).
Reversing one corner leaves the others' clocks intact. A static-corner edit refreshes the shape without restarting
active corners. Important corners remain protected, including variable keyframes.

The existing linked command binding holds additional corner-track indices in reserved words. One reachable
radius binding evaluates the combined geometry; the other corner entries retain address slots but are skipped
by the linked chain. No new record stride, buffer or pipeline is required. When only shader-evaluated tracks
move, clock updates still upload four bytes. Static shapes have no radius bindings. Each independent active
corner has its own track record.
[Captured browser values and events](fixtures/corner-radii-oracle.txt) cover 40 sampled sets and 48 notifications;
retained/fresh CPU/GPU tests cover the resulting geometry, separate clocks, reversal and changing static corners.

A corner has one radius or two, `border-radius: 50% / 60% 60% 40% 40%`: across, whose percentages are of the box's
width, and down, whose are of its height. Nearly every corner is a circle's, so records and commands keep one number a
corner: a circle's radius, or an ellipse's two in the bits of a negative float, each to a 64th of a pixel (up to 508
pixels across and 255 down, and in coarser steps past that; `ruin::style::corner`). A box of circles pays a comparison
for it, and nothing in memory or uploads. The distance to an ellipse's edge is the first-order one, exact where the
curve meets the sides. [Shapes Chrome drew](fixtures/corner-shapes-oracle.html) check it, with the area the curve itself covers: Chrome's
own coverage is up to two pixels short on a row that a flat curve runs along. The inner edge of a border whose sides
differ has two radii too, as CSS says. Three things take one radius of an ellipse: a blurred shadow, whose blur hides
the difference, takes one pair for all its corners, as circles do; effects and canvases a host draws are given the shorter.
Radius tracks resolve percentages for each box or inline fragment. Images and background
tiles keep that box's rounded shape; a partial tile cuts only the edges inside it, so an edge shared with the
box is antialiased once. Nine-slice border images keep their own piece shapes, and SVG/Lottie drawing commands
keep their own geometry and viewport clips. An element's CSS overflow clip still follows its radius track.
Seam underlays keep the touching child's grown shape separate from the parent's border and padding corners.
The CPU and shader constrain that shape to the animated parent at draw time; a clock tick uploads four bytes.
Geometry edits refresh the binding, including changes to the child's size or radii, without restarting the
parent's animation. Host canvases and custom effects also receive the current content/border corner radii.

**Corner shapes.** `corner-shape` cuts each corner along a [superellipse](https://drafts.csswg.org/css-borders-4/#corner-shaping)
in the ellipse its radii make: `x^n + y^n = 1` with `n` two to the power of the parameter, turned inwards below 0. A round
corner is as it was, and a square one is a radius of 0: neither pays anything. A box with any other corner is drawn from
outlines instead (`ruin::paint::corners`), polylines within a fiftieth of a pixel of the curve, and both renderers cover them
as they do any path: no new record, shader or upload.

- A background, picture and overflow clip is clipped by the outline or filled along it. A border is the outline with its
  inner one cut out; sides of their own colors meet on lines through the halfway points of the two curves. Dashes run
  along the middle, a whole number of them. A spread, an outline's offset and a border's inner edge keep their
  distance along the curve, as the standard says, not a scaled copy.
- A blurred shadow is the outline through a blur filter, which costs a layer: a round box's is computed.
- Opposite corners turned inwards that would cross get the largest radii that don't, found by bisection, as the
  standard says. Chrome 159 takes an approximation that leaves a gap between them.
- A corner's shape, and on such a box its radii, colors, shadows and images, are sampled by paint each tick and its commands
  written again; the renderer's own tracks draw round boxes alone. Shapes mix by where their curves cross the corner's
  diagonal.

[Boxes Chrome drew](fixtures/superellipse-oracle.html) check it. Not done: effects, canvases and other shapes a host draws,
and a nine-slice border's pieces, keep round corners; hit testing takes the whole box, as it does with round ones; `corner`
and its shorthands with a radius and a shape in one aren't read.

**Clip paths.** Two `clip-path` shapes of a kind mix length by length, as CSS Shapes has it: insets with their radii,
circles, ellipses, polygons of one fill rule with as many points (and how round their corners are), and paths of one fill rule whose commands match once
relative ones are made absolute. Two `shape()`s with the same commands mix command by command, and so do a `shape()` and a
`path()`; `xywh()` and `rect()` are the `inset()` they come to. A length and a percentage mix as a sum of both. Any other pair switches halfway, and
transitions only with `allow-discrete`: two kinds of shape, shapes in two boxes, a box alone, `none`, a `url()`, and a
circle or an ellipse with a keyword such as `closest-side` for a radius. Paint samples the track at the clock's time, for a box in its own size
and for an svg element in its bounds, and a clock tick changes that one command. The CPU draws again what it clips; the
GPU rewrites the clip's record and builds again the instances inside it, or the whole list when what's inside opens a
clip, a layer, a filter or a canvas of its own. No layout runs, and nothing is uploaded for the mask, but for a `path()`
that isn't magnified, which is rasterized anew each frame: a polygon costs less.
[Chrome's values](fixtures/clip-path-animation-oracle.txt) for 38 pairs and 8 compositions are drawn beside Ruin's by a
test.

**Background images move from one to the next.** `background-image` transitions and animates by the [CSS Images 4
interpolation draft](https://drafts.csswg.org/css-images-4/#interpolating-gradients), further than browsers go: Chrome 159
switches from one gradient to the next halfway, in keyframes alone. `transition: background` moves the color, the
images, their positions and their sizes; in a keyframe the `background` shorthand sets those, with a warning for its other
parts.

- Layers pair up from the top. Two gradients of one function, both repeating or neither, mixed in one color space and
  with as many stops, mix part by part: angle, center, radii, stops' places and colors. A repeating one is repeated to as
  many stops as the other's (64 at most). `to left` and the like turn the short way to the angle they come to in the box;
  angles go as they're written.
- Stops that would mix a length with a percentage switch halfway, in transitions only with `allow-discrete`.
- Any other pair cross-fades: other functions, unlike stops, `url()` pictures, and `none`, which fades in or out. The
  images are added by their shares with premultiplied alpha, and the tile's own size goes from one to the other. One
  turned back halfway fades from what shows, as a list of shares (six images at most).

Values keep their keywords, lengths and percentages (`ruin::style::transition::image`) until paint, which samples the
track at the clock's time and resolves them against each layer's tile. A clock tick rewrites that layer's one fill, or
its few. Where all images but one are opaque, a cross-fade is those images drawn over each other, each with the opacity
that gives it its share; otherwise it's an isolated layer that adds them, `BlendMode::PlusLighter`, which is
`mix-blend-mode: plus-lighter` as well.

`border-image-source` and `mask-image` move the same way, with one difference: from or to `none`, or an svg
`mask`'s `url(#id)`, in any of a mask's layers, they switch halfway, in transitions only with `allow-discrete`. A border image's other properties
stay the element's own. An animated mask rewrites what masks alone; one that comes or goes, or draws another number of
commands, is a new list.

`background-position-x` and `-y`, `background-size`, `mask-position` and `mask-size` go as they do in browsers: two lists
are repeated until they end together (64 entries at most, past which they switch), and each place or size stays a sum of
pixels and parts of the box until paint has the layer's area (`ruin::style::transition::tiles`). `auto`, `cover` and
`contain` switch halfway, in transitions only with `allow-discrete`. Paint samples these too: a tick rewrites the layer's
fill, with no layout and nothing uploaded but its record.

**Text fill.** `-webkit-text-fill-color` sets HTML text's foreground independently of `color`. It is inherited,
with `currentColor` (the initial value) resolved against each element's own color. Generated content,
controls and ellipses use it too. Borders, decoration lines and text shadows keep their own color semantics;
SVG text continues to use SVG `fill`. Its transitions and keyframes use the existing GPU color tracks,
including transparency, importance and inherited animation overrides. Foreground runs and ellipses carry
exact command references, so equal-colored shadows cannot accidentally acquire a foreground animation.

**Text strokes.** `-webkit-text-stroke` sets `-webkit-text-stroke-width` and `-webkit-text-stroke-color`;
its omitted parts reset to zero and currentColor. Widths compute to nonnegative pixels before inheritance.
The `thin`, `medium` and `thick` keywords use 1, 3 and 5 forty-eighths of the element's font size; percentages
are invalid. Fill paints first, then the centered stroke, with miter joins and a miter limit of four.
Text shadows use the fill silhouette, including when the fill is transparent. Stroke color inherits its
own animation unless a descendant explicitly sets it, and currentColor follows that element's color.
The stroke has its own command binding, so fills, outlines, shadows and ellipses do not acquire each
other's animation. Color transitions and keyframes are implemented. Width animation is discrete, with
keyframes and opt-in discrete transitions as described above.

**Text shadows.** Each animated list entry retains a pass for its unblurred glyph masks, separable blur passes
when needed, and a tinted composite. The shader interpolates blur, offset and premultiplied color; clock-only
frames upload four bytes and keep the same glyphs and targets. Missing entries pad with transparent shadows.
Descendants follow the nearest inherited shadow track unless they set their own `text-shadow`; `inherit` and
`unset` continue following it. Ellipsis glyphs use the same tracks. Shadows keep coverage masks even at large
sizes and zero blur, so starting or finishing a blur does not change glyph representation. Static shadows keep
the pre-blurred glyph cache.

**Transforms.** A `transform` transition's ends are lists of at most four functions (translate, scale, rotate,
skew), with lengths resolved against the box drawn until then. Lists of the same functions in the same order (or
one list and `none`) mix function by function, so `rotate(0deg)` to `rotate(720deg)` turns twice; any others are
decomposed into translate, rotate, scale and skew and mix as those, turning the short way, as CSS's matrix
interpolation does. The track keeps the box's `transform-origin` as its pivot; paint ties it to the box's
`PushTransform`, and a box transitioning from `none` is drawn through an identity transform while it runs. The
shader doesn't evaluate it: `Renderer::set_time` works out each tied transform's matrix on the CPU, once, and
rewrites its record and those of the transforms inside it that aren't relative to it, 64 bytes each. Nothing inside
is rebuilt, so the renderer bounds what's inside a moving transform without it: a clip's bounds are those of the
clips around it (the shader still clips to its rect), a layer inside one covers its clips, and nothing is culled.
A mask, a clip path or a canvas inside has a texture drawn where it is, so paint doesn't tie that transition:
the command takes the value at the clock's time, and `Document::set_time` repaints the box at each time instead.
Hit testing takes the transition's value at the document's time.

**Keyframes.** `@keyframes` rules and the `animation` properties (`animation-name`, `-duration`,
`-timing-function`, `-delay`, `-iteration-count`, `-direction`, `-fill-mode`, `-play-state`, and the shorthand)
animate the same properties as transitions, on the same tracks. Each property an animation's
keyframes set becomes a track holding its stops: each keyframe's value, worked out as the element's style with the
keyframe's declarations applied (so `currentColor`, `em` and `var()` are the element's), and the element's own
value at a missing `0%` or `100%`. A keyframe's `animation-timing-function` eases the way to the next one; one that
reads a variable is worked out for each element with the custom properties the element has without its animations, and
one that comes to nothing usable leaves the animation's own easing. The
track's `from` and `to` are both the element's own value, drawn while the animation has no effect (in its delay
without a backwards fill, after its end without a forwards one). The GPU keeps the stops as records after the
tracks' (`MAX_STOPS`, 65,536 a property), and the shader works out the iteration, the
direction and the segment from the time. An animation is drawn over a transition of the same property; when
several animations set one property, the last named of those with an effect at the time wins, so one still in its
delay, or over, leaves the property to those before it unless it fills. The document notes the times that changes
at, and puts the other's track in place at the first update past one. A restyle that still names an animation keeps its start;
one that finished without a fill isn't started again until its name goes away and comes back. A paused animation
is held where it was. The caret blinks this way: `ruin-caret.on` plays the user agent's `ruin-caret-blink` (half
a second shown, half hidden, forever), and the document restarts it from now each time the caret moves, so it
stays solid while you type and blinks once it's still.

Keyframes of `transform` resolve each stop's list against the element's border box from the last layout, so a
`translateX(50%)` is half the box's width; when a relayout changes the size of a box whose stops have percentages,
its track is worked out again. The stops' lists are lined up the way a transition's are: function by function when
each stop has the same kinds, in the same order (missing ones counted as identities), and as matrices otherwise,
each rotation the short way round. The renderer evaluates a transform track on the CPU, at the frame's time, as it
does a transform transition.

**Scroll-driven animations.** `animation-timeline` gives an animation a timeline other than the clock (CSS
Scroll-driven Animations): `scroll()` follows a scroll container's offset along an axis, `view()` the element's
place in its nearest scroll container's scrollport (its border box against the padding box, the edges moved in by
the insets, `auto` taking the container's `scroll-padding`), and a `<dashed-ident>` a timeline an element names
with `scroll-timeline` or `view-timeline`. A name is looked for on the element and then each element around it:
one that names it is the timeline; one whose `timeline-scope` takes it in, or the root element, which takes in
every name, gives the last element under it in tree order that names it (passing over what's under another
element that scopes the name), or nothing. Its tracks are the clock's tracks held: the document works out where
on the timeline the animation is from the scroll offset and holds them there, as it holds a paused animation's,
so the renderers draw them unchanged. Scrolling moves only the holds of the timelines that follow what scrolled,
and paints their elements again; a layout finds each timeline again (its scroll container may have come, gone or
resized). `animation-range` maps the animation onto part of the timeline, an offset into it or into a view
timeline's named range (`cover`, `contain`, `entry`, `exit`, `entry-crossing`, `exit-crossing`). An `auto` (or
`0s`) duration fills the range with the iterations; a time-based duration and delay are proportions of their sum,
and an infinite count plays once. At the very end of its timeline (a scroller scrolled all the way) an animation
that ends there shows its end, as the end of a scroll timeline is inclusive. A timeline that can't be followed
(no scroll container, one that doesn't overflow on the axis, `none`) is inactive, and the animation has no effect.
The clock doesn't run for scroll-driven tracks (`is_animating` passes over them).

**Animation triggers.** An animation with an `animation-trigger` (CSS Animation Triggers) is made with the element's
others and held before its start, so its `backwards` fill shows and nothing runs. An element's `timeline-trigger`s
measure a timeline as a scroll-driven animation does, after each layout and scroll, and become active inside the
activation range and inactive outside the active one. When one changes, each animation attached to it gets its action:
the hold is let go, taken again, or the tracks are made anew from now, reversed for `play-backwards`. From then on it's
a clock animation like any other, so a trigger costs a measurement when its scroll container scrolls and nothing in
between. Names are found as timelines' are, with `trigger-scope` in `timeline-scope`'s place.

An `event-trigger` hears what input does to its element. Elements that name one are listed as they're styled, so input
on a page without any does no more than look at an empty list. Otherwise each input compares where the user's pointer
and focus were with where they are, and what that comes to (`document/input/trigger.rs`) is kept for the next update,
which has the styles and the frame's time, and acts on it in order (`animate/event_trigger.rs`). A trigger with one list
of events is never active: it does its animations' one action each time. One with `enter / exit` is, and while it is it
hears only what ends that. Animations go from there as a timeline trigger's do. Turning one round makes its tracks anew
as mirrored forward ones, so no renderer has to play backwards.

**Scroll buttons and markers.** `::scroll-button()` and `::scroll-marker-group` boxes are nodes kept beside the tree:
children of the scroll container's parent that stand before or after it when children are walked (`Tree::rendered`),
and that the document's own `children` leave out. A `::scroll-marker` is a child of its group's node that knows its
element. What's scrolled to depends on layout, and the markers' style on what's scrolled to, so an update lays out,
works out the current marker of each group and the buttons that have nowhere left to go (`document/carousel.rs`),
and restyles and lays out again when one changed, three times at most. Scrolling that changes none of them costs
the comparison alone.

**Composition.** `animation-composition: add` and `accumulate` combine each keyframe's value with the element's
own when the stops are worked out (the missing `0%` and `100%` stay the element's own): colors add channel by
channel premultiplied, clamped; opacity, lengths (and their percentages), numbers, radii and the lengths of two clip
shapes that mix add; a transform's
functions follow the element's for `add` (one matrix past eight), and for `accumulate` combine one by one where
the lists pair up (moves, turns and skews add, scales as `a + b - 1`), as matrices taken apart in the plane
otherwise. `translate`, `rotate`, `scale` and `transform` each combine with the element's own of the same property.

**Transforms in keyframes.** `translate`, `rotate`, `scale` and `transform` are one track, but each goes by the
keyframes that set it. When keyframes set more than one, their stops are put together: a stop wherever one has a
keyframe, with where the others are by then. Between two stops one easing moves all that move, when it's the same for
each and they all have both stops; otherwise the stretch is cut where their easings turn or jump (32 pieces for a
curve) and goes straight between, so it needs nothing new of the renderers.

With the event log on, each update reports where the page's animations got to since the last
(`animation_events`, until the next update): an animation's start, each iteration after the first, its end and its cancel (its
name gone from the element's style before it ended), once an animation however many properties it animates. They
come from each track's start and length, worked out at the update's time, so an update that jumps past several
iterations reports the last; animations already playing when the log turns on aren't reported as starting, and the
user agent's own (the caret's blink) aren't reported.

`transition_events` reports Run, Start, End and Cancel with active elapsed seconds from retained property
tracks and registered effect parameters. Delays, interrupted/reversed tracks, removed targets and hidden
ancestors are covered. Full stylesheet replacements reconcile against the previous frame just like incremental
edits. Rust, C and the independent inspector history share this path; it builds no reader snapshots while
unsubscribed. Border colors and radii report individual longhand names, including when selected by shorthands. DOM bubbling/composite ordering and Web Animations objects remain absent; see
[transition contracts and browser evidence](transition-events.md).

Limits: a groove, ridge, inset or outset border changes color at once (its sides are shaded from the
color); a `currentColor` border or background doesn't follow a color transition. Instances can name up to
65535 tracks; past that, what they draw takes its end value at once.

**What can animate.** `transform`, `opacity`, `color`, `-webkit-text-fill-color`,
`-webkit-text-stroke-color`, `background-color`, the four `border-*-color` longhands (also selected by
`border-color`/`border`), `box-shadow`, `text-shadow`, `filter`, `backdrop-filter`, `border-radius`, `offset-distance`,
`offset-rotate`, `clip-path` and `-ruin-host-bend`; an svg shape's `stroke-dashoffset`, `cx`, `cy`, `r`, `rx`, `ry`, `x` and
`y`; `-webkit-text-stroke-width` and the `nav-*` properties, which switch halfway; and custom properties.
`corner-shape`, `background-image`, `background-position`, `background-size`, `mask-image`, `mask-position`, `mask-size`
and `border-image-source` animate too ([how](#animation)).
Layout properties also animate (below): `width`, `height`, `min-`/`max-width`/`height`, the insets, `margin-*`,
`padding-*`, `row-gap`, `column-gap`, `flex-basis`, `flex-grow` and `flex-shrink`, with their shorthands and logical
names, and `font-size` (below). `transition` or a keyframe on any other property (`letter-spacing`, …), or one not built yet,
is a warning naming what does transition, and the property changes at once.

**Layout properties.** A layout track is a track like the others (same clock, delays, easing, reversal shortening,
events and keyframes), but nothing draws it: the computed style keeps the end value, and before every layout the
document samples the running layout tracks at the clock into `Styles::layout_samples`, a sorted list of
(element, property, value) that the layout builder lays over the style when it converts a box (and that inline
margins and padding read for their edges). A frame built from scratch samples the same list, so a live frame is
the fresh frame at the same time. On a clock-only update, the elements whose samples changed (or whose track ended)
are laid out again in place, with their ancestors and siblings, and repainted; a frame with no running layout
track costs nothing extra. Values mix by kind: a length and a percentage mix as a linear `calc()` of a pixel part
and a fraction of the containing size, carried in the layout's own length handles (no interned `calc()` per
frame), so a percentage keeps following its container mid-flight; `em`, `rem` and viewport units resolve to pixels
when the value changes; `flex-grow`/`flex-shrink` mix as numbers. `auto`, `min-content`-style keywords, `none` and
`calc()` with `min()`/`max()`/`clamp()` or another non-linear function over percentages switch at the halfway point, and transitions between such
a pair run only with `transition-behavior: allow-discrete`. Sizes, padding and gaps never go below zero during an
overshooting curve; insets and margins may. `font-size` and `letter-spacing` are not layout tracks: they inherit,
so a sample would have to restyle every descendant's text and `em` length each frame, which this path avoids.
`font-size` runs on the path of registered custom properties instead: its transitions and keyframes are tracks of
pixel sizes, sampled each update into `Styles::custom_samples` under the name `font-size`; the cascade puts the
sample in place of the element's own size (kept in `ComputedStyle::own`, which transitions head for) before anything
in `em` resolves, and the element and what inherits from it are restyled and laid out again. An animation doesn't
override `!important`; a transition does. `letter-spacing` doesn't animate.

**The CPU evaluator.** Tracks are deterministic, so the CPU can compute any animated value at any time without
asking the GPU. A clock-only animation does not restyle, lay out or repaint the page. The renderer still samples
transforms, filter matrices and host/effect inputs when those need CPU work; color and radius records can be
evaluated entirely by the shader. Other CPU evaluations include:

- **Retargeting:** a transition interrupted halfway starts its new track from the value at that moment.
- **Hit testing:** the boxes under the pointer are evaluated at the event's time.
- **Animation events:** the document reports keyframe start/iteration/end/cancel and transition
  run/start/end/cancel notifications when subscribed. These are frame logs, not DOM dispatch.
- **The CPU reference renderer:** `ruin render --time 0.3s` draws any moment of an animation, so an agent can
  check a transition frame by frame and GPU frames can be image-compared at fixed times.

**Bounds.** Culling and redraw regions use the area an element covers over the whole animation, not its current box.
Easing curves that overshoot (`cubic-bezier()` or `linear()`) widen that area; it is bounded from the curve's
control points and extrapolated endpoints.

## The window host

**A surface the system takes back.** Android destroys the window's surface when an app is hidden, before winit's
`suspended` returns, and gives another when it's shown. The window's thread asks the render thread to let go of it and
waits until it has; the device, atlases and mirror stay. Frames sent meanwhile are applied but their boxes are kept, so
the page's thread stops as it does for any slow present. `resumed` makes the new surface on the window's thread, where
some systems need it made, and the render thread presents what it has. iOS leaves the surface but stops an app that
draws while it's hidden, so there the render thread only stops, and isn't waited for: it may be asking the window
something, which UIKit answers on the window's thread. On other systems `suspended` never comes. winit doesn't tell of
a changed content rectangle, safe area, text size or dark mode on phones, so `window/system.rs` compares them each time
the event loop is about to wait.

**Idle scheduling.** The native host offers `Options::event_driven` (`ruin view --event-driven`) in both
threading models. It waits for input/system repaint when the document and inspector have no active animation
or timed interaction; the page/render pipeline stops sending empty frames. Continuous drawing remains the
default for game-style callbacks. `Options::repaint` accepts a cloneable, thread-safe `RepaintHandle` for
app-owned background changes and monotonic deadlines (`request`, `request_after`, `request_at`). The earliest
request wins; a notification wakes the existing event loop, whose timer schedules the frame without a timer
thread or recurring poll. The callback still runs on the document owner. Publish shared data before requesting
a frame; the handle does not transfer the document between threads. Future deadlines survive ordinary input
frames. Requests are queued before startup and rejected after shutdown; no request state is allocated when
the option is absent.
`run_app` has no file polling timer. Live-reloaded files are checked every 100 ms, without drawing an unchanged
page. The offscreen benchmark's idle case simulates host suppression and does not measure OS wakeups, power
or actual window-event-loop CPU consumption.

**Native software windows.** Every native window has CPU rasterization and native pixel presentation through
softbuffer; `ruin` feature `window-software` is a window with only that, no wgpu dependency or
initialization. `window` adds the GPU for `Options::renderer = Renderer::Auto`: try the GPU, then use software if
adapter, device or surface initialization returns an error, or the only adapter is a CPU standing in for one. Explicit `Software` bypasses GPU initialization; explicit `Gpu` reports its
failure. The CLI includes both and accepts `--renderer auto|gpu|software`.

**A window outlives its GPU.** A driver that crashes, updates or is reset takes the device away, and everything made on
it. The window opens a GPU again at once (`window::recover`, `window::gfx::recovery`). If that one is lost within a
minute, or none is found, the CPU draws the page, and a thread looks for a GPU after 1 s, 2 s, 4 s and so on up to 5
minutes, until one draws again. On Windows a window that a GPU has drawn in shows nothing that's put there without one,
so the CPU's pixels go through WARP, Windows' own CPU standing in for a GPU, as a copy that needs no shader. Canvases whose
`Canvases::gpu_lost` returns false stay on the CPU. The nightly loses a window's GPU twice, with threads and without.

**A GPU window starts on the CPU.** A driver takes seconds to compile the paint shaders the first time a machine
runs them, so `Renderer::new_in_background` compiles them on a thread, and until `Renderer::ready_for` the page the CPU
renderer draws it and its pixels are copied into the window's surface, which takes no shader (`window/start.rs`). The
thread then asks for a frame, and the GPU renderer takes the whole list in and draws it. Surfaces that can't be
copied into, and pages with an app's textures, wait for the shaders instead.

The Bevy sample compiles them on a thread too, but the CPU draws nothing there: a page is missing until the shaders it
needs are there, and one that comes to need another stays as it was. The HarmonyOS sample has a window of its own and
still waits for every shader before its first picture (`Painter::open` in `examples/harmony/src/screen/gpu.rs`). It
could start as Ruin's window does, with the CPU's pixels copied into the surface. That has to be tried in
OpenHarmony's emulator first.

The page shader takes longest to compile, so three stand in for it (`Shading::Boxes`, `Gradients` and `Pictures`: the
same WGSL, each with some kinds of item), which compile first and in about half the time. It compiles after them, with
those for curved clip paths, and draws from then on: with the three, a page that goes back and forth between boxes,
gradients and images switches pipelines each time (the newspaper sample took a third more GPU time a frame). A page
with a curved clip path waits for its shader on the CPU, and goes back to the CPU if one comes in meanwhile.

**Shaders compiled ahead** (feature `precompiled`, Direct3D 12). wgpu compiles a shader as the program runs, in two
steps: naga and Microsoft's compiler make DXIL, and the driver makes the GPU's code of it. The build script of
`ruin-precompiled` does the first, for the paint shaders and the effects', with the registers wgpu gives their
bindings; `gpu/modules.rs` asks it for each pipeline's modules, and has wgpu compile the WGSL when there are none or
the device refuses them. wgpu can't check such a shader, so the call that hands it over is `unsafe`: that crate holds
it, takes only the WGSL's text from its caller, and answers with what its own build made of the same text. The registers
are wgpu's own business, so the crate allows only the wgpu releases it has been tested with, of wgpu 31 and 30. The shaders of 3D views
aren't among them, and an effect an app registers is compiled by wgpu as ever: there is no list to add it to.
On one PC with an Intel Arc GPU, a first launch of Ruin's window on Direct3D 12 handed over to the GPU 1.5 to 2.6 s after it
opened, against 46 s with FXC, the compiler Windows has, and 5.6 to 7.2 s on Vulkan, whose drivers take SPIR-V: there the
driver is the wait, so nothing is compiled ahead for it.

Both renderers use the same input, focus, editing/IME, clipboard, reload, scroll and optional inspector paths,
with single-thread or window/page/render ownership. Event-driven scheduling sleeps when settled. The CPU
renderer retains raster caches and collects damage across queued deltas before presentation. Its
`set_view(size, origin)` bounds pixel storage to the visible viewport plus filter input padding. The inspector
has its own transparent CPU scene and is composited into the native buffer without altering retained page pixels.
GPU-only canvas commands and external textures without CPU reference pixels return explicit errors; provide
CPU content as images. Software presentation is opaque SDR RGB; it follows the platform compositor, without a
host-controlled swap interval. GPU atlas budgets do not configure CPU caches.

Correctness checks cover queued edits, scroll, reload, resize, DPI scale, unchanged repaint, inspector
close/reopen and native presentation on owner/render threads. Backend-selection tests inject adapter/device/
surface errors and verify that explicit software never calls the GPU initializer. The software-only dependency
graph excludes wgpu. The nightly runs the native tests on Windows and macOS, and under Xvfb on Linux.
What real drivers do when they fail, platform IME and occlusion, and what presenting and idle wakeups cost aren't
tested.

## Benchmarks

The separate [bench workspace](../bench/README.md) times Ruin markup and immediate mode beside Dear ImGui, egui,
[RmlUi](../bench/rmlui/README.md) and, for the CPU renderer, [ThorVG](../bench/thorvg/README.md). Its README has the
scenes, what each measurement covers and what it doesn't.

- [The Bench workflow](../.github/workflows/bench.yml) keeps CPU times, stage times (with the GPU's own where the
  adapter has timestamps), uploads, allocations and memory for each run, and a history from release to release.
- A release's checks time its scenes and the last release's by turns on one machine, and fail when one is slower by a
  tenth in every round (`scripts/careful/speed.py`). They compare work, memory and sizes too (`costs.py`).
- Run timing and profiling on CI runners, never a developer machine. Local functional tests, image parity and
  allocation-only `--smoke` checks are allowed. GitHub's runners have no graphics card, so their GPU times are a software
  adapter's.
- A native CPU-only run must not initialize a GPU device. Presentation cost isn't measured.
- General superiority to another UI library is not established by the architecture or a particular sample's draw/upload
  counters.

## Live update

The window host watches source files and opens a **new document** when they change. It configures that document,
reports diagnostics and, if there are no errors, calls `Document::keep_state_from` before replacing the old one.
An error leaves the last error-free page visible. The new page restyles and lays out in full; the render mirror
and font/glyph state reset. This is not an incremental DOM diff.

[State transfer](../crates/ruin/src/document/keep.rs) matches by ID or by position under the nearest ID. It carries
scroll offsets, each user's focus and field selection, the focus domain, control values/checks/selections and
compatible typed host effect inputs. New markup wins when it changes a control's declared starting state.
Register effects on the new document before transferring their inputs. Arbitrary Rust objects, script state,
widget contexts and animation clocks are not preserved by this operation. Hosts using the C API can invoke
`ruin_document_keep_state_from`; they own file watching and application-state restoration.

An app in `.rnx` files (`ruin::rnx`) watches its page and the linked files alongside Rune's modules. It stages a new
document and component library for an HTML edit and calls `Document::replace_page` after the view
builds successfully. This transfers the host clipboard, system font setting, scrollbar width and screen
density along with the usual state. The front end keeps its components' state.

[`PageFiles`](../crates/ruin/src/document/page_files.rs) is what the engine integrations and the playground load pages
with. It resolves each file a page names to a path beside the page, asks for it once, takes the files in any order, and
links the style sheets when all that are wanted are there, so no frame shows half of them; what those import comes
after, in the same way. It keeps a hash of each
file, not its bytes, to say whether one changed.

## Scripting

`<script type="...">` blocks run in whatever language the host registers a runtime for (`ruin::script`, feature
`script`); Ruin runs no language by itself, so it favors none: `examples/rhai` is a sample runtime. The window host
runs a page's scripts each frame and reloads them live (`Options::scripts`). The C API has no script runtimes.
A block's state survives reloads in memory only; Ruin never writes it to disk, and a game
keeps it across restarts with `Scripts::save_all` and `restore_all`. Other behavior comes from Rust callbacks and
document mutations, `ruin::bind`, immediate mode, retained widgets, or an engine using the C API.

## C API and front ends

The generated [C header](../crates/ruin-capi/include/ruin.h) remains usable from **C99** and C++; C23 is not a
requirement. Check `RUIN_ABI_VERSION` against the linked library (currently 27). Breaking API changes are allowed
when needed; a version check does not make differently versioned headers and libraries interchangeable.

Both authoring paths exist: retained markup/tree APIs and the ImGui-style `RuinIm` callback builder. The latter
mounts in a document element, shares CSS, input, focus and rendering with markup, and offers controls, containers
and HTML islands through `ruin_ui_*`. Its borrowed `RuinUi` is valid only for the current synchronous callback;
do not re-enter document/core functions from that callback. Free the context before its document.

The C surface also exposes events, control state, fonts, IME, focus domains, custom effects and typed inputs,
host textures, render records/passes and the optional inspector. It is not full parity with every Rust API or
widget. Owned frame snapshots/deltas and shared custom/serial job pools are supported; see
[C API threading](#c-api-threading). The control table below describes Rust front ends, not a promise that each
entry has a C wrapper.

## Immediate mode

`ruin::im` (the `im` feature of `ruin`) builds UI the way Dear ImGui does: `ui.button("Save")` every frame, with
`clicked()` on the response, and no tree for the program to keep. The widgets live in a document anyway. Each is
one of `ruin::components`' components, a plain element with an `ru-` class, copied in from a parsed template (`Document::template` and
`insert_template`) the first frame it's built, and kept while the code keeps building it. Widgets are matched
by an id made from their container, their kind and their label (or their count among their kind, or an id the
code gives); a widget built ahead of where it was is moved, one built for the first time is inserted, and one
not built is removed when its container ends. A widget changes the document only where it changed, through the
setters that compare first, so a frame that builds the same UI changes nothing and costs no layout or upload.
Input comes back through the document's event log (`set_event_log`, `events`, read with an `EventCursor`):
what was activated, edited, pressed and dragged, by node, which the context maps back to widgets. Reading takes
nothing, so the widgets and the app's own code on the same page read the same events. The theme is a stylesheet any
page can restyle, and a widget can carry the page's own classes too.

A list builds only the rows in view, with `space` for the rest, as a list clipper does. Two ids the same in
one container are reported with the line that built the second, and kept apart.

## Tool controls and flavors

Ruin's controls are meant to carry a game editor or a desktop tool, as Dear ImGui and Unreal's Slate do. Each
control is one component in `ruin::components` (markup, its named parts, and the theme's rules), and its behavior
that isn't markup (a drag field's scrubbing and parsing, a tree's arrow keys) is plain functions there too
(`DragSpec`, `tree_key`), so immediate mode and the retained widgets build the same elements and act the same.

The table lists every control in each way of writing: immediate mode (`ruin::im`), the retained widgets
(`ruin::widgets`), `ui!`'s markup, and C, whose functions start with `ruin_ui_`. It's written from the list in
`crates/ruin-capi/src/parity`, whose tests build each control all four ways, take each through the same clicks, drags
and keys, and fail when one shows another page, tells a screen reader something else or leaves another value. A way of
writing that lacks a control says why there, and so does a new function that comes to one of them alone. "Next" is
what's still to come to all of them, not a release schedule.

<!-- controls: written by `RUIN_PARITY_WRITE=1 cargo test -p ruin-capi parity` -->
| Control | `ruin::im` | `ruin::widgets` | `ui!` | C | What it does | Next |
| --- | --- | --- | --- | --- | --- | --- |
| Text | `text` | `text`, `text_with`, `label` | `text`, `label` | `text` |  |  |
| Button | `button` | `button` | `button` | `button` |  |  |
| The page's own classes, on any widget | `class` | `class`, `class_when` | `class` | `class` | `ui!` names them after a widget's arguments: `button("Save", class = "big", class:busy = saving.get())` |  |
| Checkbox, toggle, radio group | `checkbox`, `toggle`, `radio` | `checkbox`, `toggle`, `radio` | `checkbox`, `toggle`, `radio` | `checkbox`, `toggle`, `radio` |  |  |
| Progress bar | `progress` | `progress` | `progress` | `progress` |  |  |
| Plot | `plot_lines` | `plot` | `plot` | `plot_lines` |  |  |
| Markup in a widget's place | `html` | `html` | `html` | `html` |  |  |
| Elements of the page's own | `element`, `style` | `element` | a tag, as it is | `element`, `style` | any tag, with a style that follows the app's values |  |
| Rows, groups, grids, lines and gaps | `row`, `group`, `separator`, `grid`, `space` | `row`, `group`, `separator`, `grid`, `space` | `row`, `group`, `separator`, `grid`, `space` | `row`, `group`, `separator`, `grid`, `space` |  |  |
| Window | `window` | `window` | `window` | `window` |  |  |
| Modal window | `modal` | `modal` | `modal` | `modal` | over a page that waits for it: the focus stays in it and goes back after, and Escape or its button closes it |  |
| Collapsing header | `collapsing`, `tree_node` | `collapse`, `tree` | `collapse`, `tree` | `collapsing`, `tree_node` |  |  |
| Tooltip | `tooltip` | `tooltip` | `tooltip` | `tooltip` | after half a second of hover | the core's `title` |
| Drag field (min, max, step, format) | `drag`, `drag_int` | `drag`, `drag_int` | `drag`, `drag_int` | `drag`, `drag_defaults`, `drag_int` | Shift ×10, Alt ×0.1, a click or Enter to type, Escape cancels |  |
| Vector fields, colored axes | `vec2`, `vec3`, `vec4` | `vec2`, `vec3`, `vec4` | `vec2`, `vec3`, `vec4` | `vec2`, `vec3`, `vec4` |  |  |
| Slider | `slider` | `slider` | `slider` | `slider` | the arrow keys, Page Up and Down, Home and End step it |  |
| Spin box (arrows) | `spin` | `spin` | `spin` | `spin`, `spin_defaults` | a checked `SpinSpec`, commit and cancel, and stepping by keys; [behavior](spin.md) | repeating while the pointer holds, stepping by the wheel |
| Color swatch and picker (HSV, alpha, hex) | `color`, `color3` | `color`, `color3` | `color`, `color3` | `color`, `color3` | a chip and its hex code, opening a square of saturation and value, hue and opacity strips, the channels as drag fields and the hex code to type | eyedropper, saved colors |
| Combo, searchable | `combo`, `combo_enum`, `combo_with`, `option` | `combo`, `combo_enum`, `combo_with`, `option` | `combo`, `combo_enum`, `combo_with`, `option` | `combo`, `combo_with`, `option` | a search box past 9 items; the arrow keys, Home, End and typing go to an option, Enter chooses it |  |
| Text input, placeholder, search box | `input_text`, `search` | `field`, `search` | `field`, `search` | `input_text`, `search` |  |  |
| Multiline text | `input_text_multiline` | `textarea` | `textarea` | `input_text_multiline` |  |  |
| Tree view (selection, keys, lazy children) | `tree_view`, `tree_item` | `tree_view`, `tree_item` | `tree_view`, `tree_item` | `tree_view`, `tree_item` | arrows, Home and End; children are built only while open | choosing several |
| List box (single, multiple) | `list_box`, `list_box_multi` | `list_box`, `list_box_multi` | `list_box`, `list_box_multi` | `list_box`, `list_box_multi` | a click, Ctrl and Shift clicks, arrows, Home and End (Shift extends) | building only the rows in view of a long list |
| Table (resizable, sortable, virtual rows) | `table` | `table`, `table_with` | `table`, `table_with` | `table` | a heading's click sorts, its edge sizes its column, a press chooses a row; only the rows in view are built, and a cell holds any widgets. In im and C the app sorts; `ruin::widgets` sorts by a compare function, and `table` there is the quick one for text | keys through the rows |
| Log, console | `log` | `log` | `log` | `log` | only the lines in view are built, and it keeps to the end | filtering by level |
| Tabs | `tabs` | `tabs` | `tabs` | `tabs` |  |  |
| Splitters | `split_h`, `pane`, `split_v` | `split_h`, `split_v` | `split_h`, `pane`, `split_v` | `split_h`, `pane`, `split_v` |  |  |
| App frame, panel, pane | `app`, `panel`, `pane` | `app`, `panel`, `pane` | `app`, `panel`, `pane` | `app`, `panel`, `pane` |  |  |
| Docking | `dock`, `dock_with` | `dock`, `dock_with` | `dock`, `hooks` | `dock`, `dock_with` | a `DockLayout` of stacks of tabs in splits, and floating windows over them: a tab dragged to a stack's middle joins it, to an edge splits it, along tabs goes between them, and off the dock floats. Panels keep their state when moved, and the layout saves as a line of text. What each panel may do, a lock, and tabs' menus with the app's own items | windows outside the app's window |
| Toolbar, icon buttons | `toolbar`, `tool`, `tool_separator`, `icon` | `toolbar`, `tool`, `tool_separator`, `icon` | `toolbar`, `tool`, `tool_separator`, `icon` | `toolbar`, `tool`, `tool_separator`, `icon` | `icon` before a tool gives it one: text, a glyph or inline SVG |  |
| Status bar | `status_bar` | `status_bar` | `status_bar` | `status_bar` |  |  |
| Menu bar, menus, submenus | `menu_bar`, `menu`, `menu_item`, `menu_check` | `menu_bar`, `menu`, `menu_item`, `menu_check` | `menu_bar`, `menu`, `menu_item`, `menu_check` | `menu_bar`, `menu`, `menu_item`, `menu_check` | arrows, Home and End, Enter, Escape a level at a time, Tab out, and typing a label's start; [menu behavior](menus.md) |  |
| Context menu | `context_menu` | `context_menu` | `context_menu` | `context_menu` | a right click, the Context Menu key or Shift+F10; the menu's keys, and the focus goes back after |  |
| Toasts | `toasts` | `toasts` | `toasts` | `toasts` | short messages in the corner that go by themselves, or stay until closed; the pointer or the focus on them stops their time |  |
| Captions | `captions` | `captions` | `captions` | `captions` | what's said and heard, at the bottom, with who speaks: at the player's size and background, beside a signed video's image |  |
| [Property grid](properties.md), inspector | `props`, `prop`, `prop_group`, `props_with`, `props_bar`, `prop_or`, `prop_group_closed`, `prop_wide`, `prop_row`, `prop_node`, `prop_many`, `prop_list`, `prop_list_nodes`, `inspect`, `inspect_as`, `inspect_or`, `inspect_rows` | `props`, `prop`, `prop_group`, `props_with`, `props_bar`, `prop_or`, `prop_wide`, `prop_when`, `prop_node`, `prop_many`, `prop_list`, `prop_list_nodes` | `props`, `prop`, `prop_group`, `props_with`, `props_bar`, `prop_or`, `prop_wide`, `prop_when`, `prop_node`, `tip`, `enabled`, `mixed`, `prop_many`, `prop_list` | `props`, `prop`, `prop_group`, `props_view`, `props_bar`, `prop_row`, `prop_group_closed`, `prop_wide`, `prop_node`, `prop_list` | one divider for every row, a search, and only what's changed; rows with a default, a checkbox, rows of their own or no name | headers that stay in view (sticky isn't supported), reflection through `ruin::reflector` |
| Breadcrumbs | — | — | — | — |  | next |
| Asset browser grid | — | — | — | — |  | later |
| Curve, gradient editor | — | — | — | — |  | later |

What one of them lacks, and why:

- **combo of an enum**: C, C's enums are numbers: `ruin_ui_combo` takes the index.
- **rows made of a Rust type**: `ruin::widgets`, to come: each field needs a `Var`, which `#[derive(Bind)]` could make; `ui!`, to come, with the widgets; C, a C struct doesn't say what its fields are: build a row for each.
<!-- controls end -->

Tab, the arrows and Enter reach all of them, and trees, pickers and menus move their own focus ([menu behavior and
differences](menus.md)). The theme has rules for each one's disabled, hovered, active and focused state, with
`:focus-visible` rings.

For app data, `ruin::collections` keeps selection and pending edits by model key, independent of any
front end. The retained `widgets::Grid` composes these with `Ui::each` keyed by row and column. Each
axis indexes variable sizes with prefix sums so a resize or viewport lookup takes logarithmic time.
The model supplies sizes and display order. Only cells in view and cells holding focus have widgets.
Removing a key clears its widget and focus. A `draft_field` keeps the original and unsaved text even
then, and the app decides how to resolve a missing or changed value before accepting the edit.

A flavor is the look of all of them at once: a style sheet of the theme's custom properties (`--ru-bg`,
`--ru-accent`, `--ru-row`, `--ru-font-size` and the rest, set on `.ru-root`), applied after the theme, so
switching flavors is swapping one sheet (`set_flavor`) and nothing is restyled by hand. Every rule in the theme
reads its colors, type and sizes from the tokens, and a page can set any token itself. The flavors:

- **editor**: dark, dense. Neutral grays, so the viewport's own colors read true beside the panels; one blue
  accent, for selection and focus alone; 12px type and 20px rows, so an inspector shows many properties without
  scrolling; small radii; no transitions, since a tool answers at once.
- **editor-light**: the same sizes on light grays, for bright rooms, with the accent darkened to keep its
  contrast.
- **app**: light and roomy, for desktop apps people use now and then. 14px type, 32px rows (a finger can hit
  them), larger radii and a soft focus halo.
- **app-dark**: the same sizes on dark blue-grays.
- **hud**: in-game menus over a running game. No page background and translucent panels, so the game shows
  through; 16px type and 40px rows, readable from a couch; an amber accent; square corners; 3px focus rings,
  since a controller's focus must be seen from across a room; a text shadow over busy scenes.
- **base**: the theme's own tokens, the look pages had before flavors.

`ruin view editor.rs` runs an editor built from them: menus, a toolbar, a hierarchy, a viewport, an inspector,
a log and a status bar, with a flavor picker in the toolbar. `ruin view gallery.rs` shows every control, with the
same picker.

## The native style

`<link rel="stylesheet" href="ruin:native">` is one style sheet with the look of the system the page is on. It isn't a
flavor to pick: flavors are looks of Ruin's own for tools and games, and the native style is whatever the system's is.
`Document::platform` starts as the system the program is on (`Platform::here`), and `set_platform` swaps the sheet in place under
the same name, so the link's order and conditions stay. Every look is `native/base.css` (where things go, and the
classes a page names its parts with) followed by the system's own sheet, all in the layer `ruin-native`.

- iOS, Android, Windows, macOS, GNOME and KDE have looks. Linux has GNOME's unless `XDG_CURRENT_DESKTOP` names KDE; the
  web has a plain one.
- The Windows look's sizes and colors are those of WinUI's published sources. Where the controls go is its own
  Settings app's: cards for rows, and a sidebar that shrinks to its icons in a narrow window.
- The Mac's sizes and colors are measured from AppKit's own controls and System Settings on macOS 26, as Apple
  publishes few of them; the colors are the ones `NSColor` names. Glass is drawn as a solid with a soft shadow: what
  scrolls under a bar isn't seen through it. GNOME's are libadwaita's style sheets, and KDE's are Breeze's color schemes
  and metrics with Kirigami's cards.
- Each look follows its system's latest release; the version isn't read.
- Light and dark come from winit on Windows, macOS and the web, from the settings portal on Linux, and from the system
  itself on Android and iOS, as the text size does.
- On Windows the window reads the accent color, the text size and whether animations are on from
  `Windows.UI.ViewManagement.UISettings` (`src/settings.rs`), through the `windows` crate, whose calls to it are
  safe. Windows tells of a change on a thread of its own, which wakes the window's. What an app set itself
  (`Options::media_preferences`) stays.
- A Mac's accent color and Reduce Motion come from AppKit through `objc2-app-kit`, read again when the window is back
  in front: hearing of a change needs an `unsafe` call. On Linux a thread asks the desktop's settings portal over D-Bus
  (a small client of Ruin's own, `src/settings/portal.rs`) and listens to it: `color-scheme`, `accent-color`,
  `contrast` and `reduced-motion`, and GNOME's text size and animation setting.
- A drop-down's menu opens where its system has it: with the chosen option where the select shows it on Windows and
  the Mac (`Document::place_pickers`), and under the select elsewhere.
- A right click in a text field opens the menu a touch selection has, where the click was (`touch_select/context.rs`):
  Cut, Copy, Paste and Select all, only with the native style, and never Cut or Copy in a password. The page or the app
  can turn it off or show its own.
- The safe areas are read through `env()`, which the host sets.
- The widgets of `ruin::im` and `ruin::widgets` keep their flavors.

## Frame capture

For a scalable still, `Document::render_svg` exports the frame's display list in paint order, evaluating
transitions at its recorded time. It reads the shaped glyphs from the same text engine as the CPU renderer
and reuses their outlines in the SVG. Export adds no fields or passes to ordinary frames. It preserves
the canvas alpha and keeps raster images as embedded PNGs. SVG viewers do their own edge coverage, gradient
interpolation and filtering. Conic gradients are wedges, color emoji are their fonts' shapes and gradients, and plain
shapes and text in perspective are paths with their points already projected. What SVG can't say (a backdrop, an effect, or
a gradient, image or blur in perspective) is drawn by the CPU renderer and embedded as a picture of that part
alone; light that an effect adds goes in a picture of its own, blended with `plus-lighter`. A canvas
is its host's to draw, as it is for the CPU renderer. An image that's only on the GPU returns an error with its
position in the list. See
[the guide](guide.md) for examples.

Nobody should have to wonder why a frame took 10 ms. Every update records a fixed-size summary (stage times, the
paint path and the named `Fallback` that forced it, restyle causes by kind, what was relaid, repainted, scrolled,
how many commands changed) into a 240-frame ring kept in place, and the render core says how it took the list
(`RenderPath`, and a `RenderFallback` when it built again) for hosts to attach (`Document::note_render`). Fallbacks
are enums, not strings: each has a name, what it means and what avoids it, and nothing falls back without one.

A `FrameCapture` holds one frame by value: the baked display list (glyph outlines recorded, images by pixels) with
the element each command draws for as text, the frame history, and the render core's draws in backend order with
their pass, quad, fragments, clip chain and which clips trim them. It points into nothing live; element ids are
kept as bits, to find an element again if it still exists. It saves to a versioned binary of its own (`RUIN-CAP`,
`CAPTURE_VERSION`), and a version it doesn't read is an error that says so.

Playback draws the capture's list on the CPU renderer with only the commands drawn by draw N kept (layers whose
composite is later left out), so the GPU's order is what's replayed; it reproduces the live frame pixel for pixel.
`FrameCapture::steps` groups the draws by command, in the order a page paints instead (a layer's contents, then the
layer), each with its element, bounds and cost, and `replay_step` draws the frame as it stood after one. Steps are
worked out from what a capture holds, so older files have them too. A step inside a layer, a filter or a mask shows
nothing until the step that puts the group on the page, which it names. Draws the renderer leaves out because something
opaque covers them count for nothing in a step's bounds and cost, though the replay paints them.

A `FrameRecorder` opens its frames as captures (`FrameRecorder::capture`). While recording it keeps a plain copy of each
display list with the element each command draws for, and everything else a capture holds is made when a frame is opened.
A frame whose paint path is `None` shares the list of the one before, at its own time. Elements are named when first
drawn, as they may be gone later. The copies take at most 32 MB (`FrameRecorder::set_drawing_limit`), counting outlines
the lists share once and pictures only when nothing else has them. Past that the frames with the quickest updates lose
theirs first, and those built again last; a frame that would be the first to go isn't copied at all.
The inspector counts what a recorded frame cost when it's gone to (`FrameReport::of_capture`), from its copy: counting
each while recording would slow the page that's recorded.

A saved `Recording` has what its frames drew, so they open the same with no page (`Recording::capture`), on another
machine too. For each page recorded, the file keeps every command, outline, picture, glyph and element once, and each
frame has their numbers. A file from version 2, before that, still opens, with its reports alone. Saved from the
inspector, elements also have the declarations that style them at that moment; the perf overlay has no page when it
saves, so its files have declarations only for the costliest elements that a frame's report names.

What a capture doesn't hold yet, for a tool that shows a frame being made:

- The element tree with its boxes: only elements that commands draw for are kept. Adding it needs a new
  `CAPTURE_VERSION`.
- What made each box lay out again, and why a batch of draws ended where it did.
- What effects and host canvases cost: they're steps with no draws, so their cost isn't known, not zero.
- Quick stepping: every replay draws the page from its first command.

The pixel stack renders those prefixes culled to the pixel's neighborhood. Costs are estimates in plain fill
fragments (per-kind weights from the shader's work, plus clip tests, gradient stops and blur taps); findings are
checks over the capture alone, ranked with CPU findings by a fixed exchange rate. They read the core's own state so
they don't report what the engine already does: the capture's core marks plain clips and the draws whose clips
each hold them whole (the vertex stage tests none for those), works out what opaque rectangles hide, and is asked
which layers it would keep on a next frame where nothing changes (`RenderCore::passes_changed` after a clock
step); those draws are left out at no cost, and so is the opaque fill under everything that the renderer clears
the window to instead (`RenderCore::root_clear`). Real GPU time comes from
timestamp queries on a replay (`ruin capture --gpu-time`): each run also draws a fixed reference workload, and
times are read as ratios to it, since an integrated GPU's clock steps between runs (and with the CPU's load) far
more than any one draw costs. `WGPU_ADAPTER_NAME` picks the adapter by name (`"basic render"` for WARP: the one in
Windows is only taken by name, as its shader compiler crashes on most pages), to time a frame on a software rasterizer.
Parts are timed by taking their draws out, alternating with the whole run by run,
with differences inside the pairs' spread reported as within noise. Every kind is timed: each kind of
instance, and the commands that draw without instances of the paint pipeline (registered effects' shapes,
canvases, backdrops), so the kinds account for the frame.

## Accessibility

The accessibility tree is built from the document and its last frame, not kept beside them: `access_tree` walks
the elements once, and an element with no role of its own (a `div`, a `span`) gives its children to its parent, so
the tree holds what a screen reader reads. Roles come from the tag, or a `role` attribute naming one of ARIA's;
names follow ARIA's name computation. Bounds are the boxes' border boxes in page pixels, and a host scales and
scrolls the whole tree with one transform on the root, so scrolling doesn't change a node. `AccessTree::changes`
compares two trees by node, which is what an adapter sends.

The `access` feature adds AccessKit, which speaks to each platform's screen reader. The window opens its adapter
before it shows itself, as AccessKit asks, and sends a new tree only when a frame changed something or the
screen reader acted; in the pipelined mode the page thread builds the update and the window thread hands it over.
A screen reader's requests come back as `AccessAction`s and run as the user's own input at the next frame. Ids
are the documents' node ids, so a node keeps its id while it lives.

`aria-owns` moves an element under its owner as Chrome has it: the first owner keeps it, an element can't own what it's
in, and owned elements come after the owner's own. Live regions are announced by the platform's adapter from the tree
(AccessKit's, or a browser). `Announcer` works the same out from one tree to the next for hosts with neither, such as an
engine that hands text to the system's speech.

`Narrator` says what a screen reader would, in words, for a host with a voice and no reader. It compares the trees of two
frames, so it needs nothing of the page or of how it was written: an immediate mode's page is read as one in HTML is. What
the focus is in is said only on the way in, and what the user changes without its name again.

`Document::access_revision` says whether the tree may differ without building it: it moves with the frame and with what
changes nothing drawn, such as an `aria-label` or the focus. The window, the web and the C API build a tree only when it
moved.

On the web, `AccessMirror` turns the tree into elements in a layer over the canvas, and sends only what differs between
two trees; its script changes them in place, so that a live region stays the same element with the same text node, which
is what browsers announce. It has these rules, each for a reason that isn't obvious:

- The layer takes the pointer, because browsers' hit tests for a finger that explores the screen pass over what doesn't.
  The host listens on it as on the canvas.
- Elements are placed from their nearest drawn parent, so scrolling a list changes what's in it, not everything below.
- A reader's click comes as a click with no press, or in Chrome after a press with no pressure, which is kept from the
  host: its place is the middle of the element, where another may be.
- Elements that take the focus are stops of the browser's Tab too (`tabindex="0"`): a reader's own cursor takes the
  browser's focus away as it reads, and the next Tab goes on from there.
- The host's text box stands in for the field typed into, through `aria-owns` on an element around the field, which has no
  role of its own. If the field's own element changed instead, Orca would take the focus for gone.
- It's on for everyone, as a browser doesn't say whether a screen reader is on. An update is built when the page
  changed, at most every 100 ms, but at once when the focus moved.

The C API has the tree as an array of plain nodes, what changed and what went as indexes and ids into it, and the
announcements ([engines.md](engines.md#screen-readers)).

A text field has its text by its lines as drawn (`AccessNode::text`), with where each character starts and the user's
selection, all worked out from the layout that places the caret. AccessKit gets a node for each run of a line, 200 characters
at most, as it counts a word's place in a byte; their ids are the field's index with the top bit set, which no node's id
has. A place in them that a reader asks for comes back as a line and a character.

What it leaves out: only text fields have places for their characters, not a paragraph. On the web a
field that's typed into isn't read letter by letter, as the text box over it is emptied after each word, and the C API gives a
field's text whole, without the caret. A reader's cursor
doesn't scroll what it reads into view in a list that scrolls. Of the engine samples, Bevy's, Godot's and Unity's hand the tree to
their engines.

What has read it so far is Orca, on Linux: a page in Ruin's window, in Chrome, in Godot and in Bevy, with what it says kept in
`scripts/orca/` and compared by `scripts/orca-check.sh`. No one has heard it yet with NVDA, Narrator, VoiceOver or TalkBack.
With the caret told, AccessKit gives the page itself the text of its fields too, and Orca reads the first field's as a window
opens. On Linux, AccessKit gives something with an `aria-roledescription` no role that Orca can read.

## Agent tooling

- `ruin render page.html --size 800x600 -o page.png`: a deterministic PNG from the CPU reference renderer, and
  with `--time`, a chosen moment of the page's transitions.
- `ruin check page.html`: diagnostics as text or JSON, each with a file, line, column, and what to use instead.
- `ruin capture page.html`: what a frame cost and why (stage times, paint path and fallback reasons, findings
  as what to change, costliest draws), from a page or a saved `.ruincap`; `--pixel X Y` and `--draw N` explain
  a pixel or a draw.
- `ruin record page.html`: the page played over time as a script of pointer and key steps says, as an animated WebP or
  numbered PNGs.
- `ruin inspect ADDRESS`: the inspector on a page another program or device draws (see
  [Remote inspection](#remote-inspection)), and `ruin capture --from ADDRESS` a frame of it.
- `ruin dump page.html`: the node tree with computed styles and laid-out boxes, for checking layout without pixels.
- `ruin spec`: the supported subset as JSON, so an agent can look up a property before using it.
- `ruin playground`: a local page with an editor beside Ruin's drawing, for trying the subset by hand (its completions and hovers come from `ruin spec`, so it offers only what Ruin
  supports), with the browser's drawing of the same markup beside it to compare. The same page
  is published on GitHub Pages, drawing with `ruin-web` (built for `wasm32-unknown-unknown` with wasm-bindgen:
  one page kept between frames, drawn by the GPU renderer with WebGPU or [WebGL 2](#webgl-2), or on the CPU where
  the browser has neither; there `cpu::Renderer` keeps the last frame, its glyph and path masks and its layers, and draws again
  only where the commands an update changed were or now are), along with the conformance report. It runs in a
  dedicated worker that owns the canvas where the browser allows (see [Threads](#threads)).

## Milestones

This section has what the milestone numbers in diagnostics mean, and what's open. What works is described above, and
how it differs from browsers in [Status](#status). The order isn't a schedule.

`ruin check` says that a missing feature is planned for a milestone:

- **M1**, painting: a `background-*` property that Ruin doesn't have.
- **M3**, animation: an `animation-*` or `transform-*` property that Ruin doesn't have.
- **M5**, the `scene` element: it stays in the tree and draws nothing. It was to show Speedline's scenes; animated
  content belongs in the shared core instead
  ([Unified content and rendering direction](#unified-content-and-rendering-direction)).

M0, M2, M4 and M6, and the game UI milestones G1 to G25 but for what's in the table, are done. G3, which other pages
name, is the render core that knows no GPU API, with its shaders in WGSL and HLSL.

| Open work | What's left |
|---|---|
| Controls (G6) | Date and time inputs, `fieldset`, and touch gestures that select a range of a list. [Tool controls and flavors](#tool-controls-and-flavors) lists the missing widgets. |
| Bindings (G7) | Nested lists in record fields require structured data. A flat `Model::list` or C value table only supplies scalar fields ([binding.md](binding.md)). |
| Generated content (G13) | Animation of `content`, `quotes` and the counter properties. The 55 published and 134 additional ready-made counter styles lack `speak-as` and image symbols. See [predefined counters](predefined-counters.md) for draft limits. |
| Conditional rules (G16) | `style()` and `scroll-state()` container queries. |
| Selectors (G17) | Column combinators. |
| Animation (G18) | `list-style-image` doesn't animate. Animating a box from its old place to its new one (FLIP) is a proposal. |
| Focus routes (G20) | Routes from one document to another. |
| Engines (G21) | A reference Direct3D 12 backend. |
| Touch controls (G22) | [What's left](touch-controls.md#where-it-stands): more phones and tablets, and Unity's and Unreal's gamepads. |
| HDR (G23) | All of it: floating-point color, HDR output, and bloom where the display has none ([Optional HDR and emissive bloom](#optional-hdr-and-emissive-bloom), [the order](#delivery-and-evidence)). |
| Remote inspection (G25) | Trying it on phones, consoles and serial ports ([Remote inspection](#remote-inspection)). |
| Inspector | What an inherited animation moves, and which handlers an event reached. |
| Accessibility | Screen readers in macroquad, letter-by-letter reading outside Ruin's window and Bevy, and people trying it with NVDA, Narrator, VoiceOver and TalkBack ([Accessibility](#accessibility)). |
| Bindless | [Bindless Advantage](#bindless-advantage). |

### One core, equal front ends

Markup, immediate mode, retained widgets and the C API build the same document. Core nodes have tag names, and
components are markup with child-index paths to their parts. Anyone can add a front end outside Ruin's crates:
`ruin::reconcile` and C's `ruin_reconciler_*` match each build with the last, and [front-ends.md](front-ends.md) says how,
with Lua that has HTML and CSS in it as the sample. `ruin::im` has a matching of its own. What's planned to make the front ends typed:

| Work | What's left |
|---|---|
| Element kinds | Typed primitive kinds rather than repeated tag-name classification. |
| Style handles | Public typed inline declaration blocks. Internal computed-style interning is not this API. |
| Typed geometry updates | Plot points, as `set_effect_input` has effects' inputs. |
| Typed components | Named-part specifications in place of the child-index paths of `Component::parts`. |
| Compile-time CSS | `css!` validates at compile time but emits text parsed again at runtime. |
| Separate markup front end | A `ruin-markup` split and an optional markup feature. |
| Host-content primitive | A typed host-content kind with intrinsic sizing and local-coordinate input, beside canvases and engine textures. |

Class handles are document-scoped and reject foreign use; register them again for a replacement page after
live reload. See [registered classes](classes.md). Planned style handles must follow the same lifetime rules.
Preserve `Document: Send`, exclusive ownership,
owner-thread restrictions for `Rc` front ends, and renderer handoff through resolved records/deltas. Every new
incremental path must match a fresh frame.

## Generated text and translation

[Lists](lists.md), [counters](counters.md), [predefined counter styles](predefined-counters.md) and
[quotation marks](quotes.md) say what's supported and where it differs from browsers. One sparse program works out
counters and quotation depth for list items, markers and generated boxes: it tracks the elements that take part and their
ancestors, caches their strings across unrelated updates, and rebuilds the order after a structural change. A reversed
counter with no start takes one pass to find it and one to count, rather than a scan of each subtree.

The app owns translation: Ruin asks it for a message by key with typed arguments and shows the text as it is, so a
formatter such as Fluent isn't a dependency. The page keeps its own words beside each key: they show when the app has no
translation, and `Model::messages` lists them for a tool that gathers text ([localization](localization.md), [values in markup](binding.md)).

Glyphux does the Unicode bidi analysis and reordering. The containing block's `direction` is the paragraph's base, as
[CSS Writing Modes](https://www.w3.org/TR/css-writing-modes-3/#direction) says, and is part of what the shaping cache
keys by. `unicode-bidi` puts Unicode's own controls (embeddings, overrides and isolates) around an element's text as it's
laid out, as that standard describes it: they draw nothing, and the text that's copied, found or named by a range has
none of them. An element without the property adds nothing.

## Status

How many of the
web standards' own tests Ruin passes is in the [README](../README.md#web-standards), and
[the guide](guide.md#conformance) says how they run.
Filtered-position syntax follows Selectors 4: `of` is ASCII-insensitive and its selector list excludes
pseudo-elements. Chrome 158.0.8127.108 differs in two captured queries: it rejects uppercase `OF` and accepts
`of ::before` as a nonmatching filter. These are explicit exceptions in the browser comparison tests.

Those results do not measure the proportion of CSS implemented. The following are known limits and
differences, not a claim of complete browser compatibility. The
[compatibility audit](../conform/compatibility/audit.json) records these alongside the generated standard inventory.

### Layout, paint order and incremental updates

- **How much a page can ask for:** what's past these limits is left out, and the rest of the page is drawn. Elements
  go 512 deep (128 on the web, where a deep page has no larger stack to go to), as in browsers' parsers; what's deeper
  has a `too-deep` warning. Functions in a value or a selector go 64 deep, and a value's `var()`s take up to 16 MB of
  text to read; past that it's invalid. An image file has 32,768 pixels a side and 134 million in all at most (33
  million where pointers are 32 bits). A `filter` draws 16 drop shadows, each moved up to 65,536 px, and has what's
  within 16 million pixels around the page to draw them from; something further off that shows only by its shadow is drawn
  where that lands. On the CPU, a shadow from further off is left out when what casts it shows as well, or shows by another
  of its filters' shadows, or has a host's canvas in it. Filters, masks, blend modes and isolated groups go 32
  deep in each other; an element further in is drawn without its own. An `<svg>` has a shared limit of 100,000
  expanded elements and pattern tiles. Before repeating a tile Ruin checks that its descendants and
  drawing commands fit that limit across the whole grid. Grids that exceed the limit paint nothing.
  A wavy line is straight after 10,000 half waves. Those three have no warning.
- **Custom layouts:** `display: -ruin-layout(<name>)` is Ruin's, for a layout the app defines (CSS's own is the Houdini
  Layout API, which browsers haven't shipped). Its inputs are unregistered custom properties, so they change at once
  rather than transition, and its box has no baseline, so it sits on a line as an inline box without one would.
- **Looks the app draws:** `appearance: host(<name>)` is Ruin's. The element is laid out and takes input as any other, and
  neither it nor what's in it is painted, `opacity`, `filter` and shadows of its own included. CSS's keywords that mean
  `auto` do; `none`, which takes a control's native look away, isn't supported: style the control instead.
- **Math:** formulas follow MathML Core, and conform/math compares them with Chrome's. A formula is one box in its
  line, never broken across lines. Percentages in the sizes, padding and margins of what's inside one are of
  nothing. Tables (`mtable`) are laid out as formulas, not as CSS tables: `border-collapse` and the like do nothing
  in one, and columns share what a cell that covers several still needs. An operator stretches by the shapes its font
  has; one its font has none for keeps its size. An accent sits over its base's middle rather than by its lean, and
  `math-depth` scales each level by 70% and then 55%, the bundled font's own numbers, whatever the font. Text put
  straight into an `mrow`, which isn't valid, is still drawn. The elements MathML Core leaves out (`mfenced`,
  `menclose`, `mglyph`) are laid out as rows, as browsers do. Where Chrome doesn't do what MathML Core says, Ruin
  does: a root's sign and a stretched bracket are as wide as the shape drawn, where Chrome keeps the room of the
  widest the font has; a slanted letter's lean is kept clear of what follows it, its superscript and a big
  operator's limits; and an operator with scripts on it keeps an operator's space around it. A hyphen in an `mo` is
  drawn as a minus sign, as Firefox does. Padding after a slanted letter covers its lean, where MathML Core adds
  the two.
- **Ruby:** a ruby is one inline box, never broken across lines. In both `vertical-lr` and `vertical-rl`,
  `over` is on the right and `under` on the left. Annotations use the leading above and below
  single-run text bases, adding height only where they don't fit. For bases with inline boxes or mixed runs,
  annotations still add their full height. There's one level of annotation over and one under each base: no `rtc`
  (or `display: ruby-text-container`), `ruby-base` and `ruby-base-container` boxes, so `alternate` puts every
  annotation on its own side, and `inter-character` (vertical annotations) is unsupported. `ruby-merge: auto` merges
  a ruby's annotations when any one is wider than its base, and a merged row is placed by `ruby-align` as a whole,
  its annotations side by side, rather than as one line of text.
- **Multi-column layout:** columns are laid out in horizontal writing modes only: a multi-column box in a
  vertical one is a block of one column. The content is laid out once as one column, then moved into the columns.
  A broken box paints slices of one background and border, and its shadow goes round each but not where the box is
  cut. `box-decoration-break: clone` is unsupported. In columns of limited height, a tall empty block or a grid or
  flex box of plain blocks can split across columns. Contiguous grid and flex items stacked in source order can
  break at item boundaries and between lines. In contiguous rows of a grid, a row flexbox or a grid-lanes
  container with row tracks, each row shares its items' break requests when it fits in a column. Spanning or
  overlapping rows and boxes with decorated gaps keep their internal breaks together. When an auto-height
  grid or flex container or item breaks early, the unfinished fragment extends to the column edge without
  changing its children's positions. Scroll containers, size-contained
  boxes and replaced elements still move as a unit. An absolutely positioned box whose containing block is
  outside the multi-column box goes where its static position was in the one column. Plain absolutely positioned
  blocks inside a column, including nested absolute boxes inside simple grid, grid-lanes and flex containers,
  have independent breaks with `column-fill: auto`, a constrained height and no spanners.
  Only in-flow block children
  of the multi-column box span its columns (`column-span: all` on a box nested deeper does nothing), and a
  spanner's `auto` margins are 0. Balancing finds the shortest columns by bisection, to within 1/64 px, and
  takes a break that's to be avoided only when no height balances without one. `column-fill: balance-all` is
  `balance`, and paged media's breaks (`page`, `left`, `right`, `recto`, `verso`) do nothing. A page with a multi-column box lays out and reads out
  whole when its text changes, without the in-place paths.
- **Gap decorations:** when a grid, grid lanes or a flex container of plain blocks breaks across columns,
  its rules follow the fragments. A break through a gap suppresses the row rule. Between grid tracks the
  remainder of a split gap takes no room in the next column. A container holding text
  or an unsplittable child still moves whole. Rule colors, widths and insets change at once in a transition or animation. A line no wider than 1px
  is moved onto a whole pixel of its box, as browsers do with every line; a grid's goes from its first track to its last,
  as the web's tests have it. A page has lines between 262,144 cells of its grids and columns at most, shared out in
  order: a box that would go past that has none (`too-many-lines`). `column-wrap` and `column-height`, which most of the module's other
  tests are about, aren't supported.
- **Grid lanes (masonry):** items are stacked in columns, or in rows when the box has a template for rows alone or
  `grid-lanes-direction` says so. That property and `grid-lanes-pack` are a proposal that the standard's draft doesn't have yet, so
  they go by the web's tests and may change with them; `grid-auto-flow: dense` packs too. Lanes taken from the last that don't fit
  run over on the first's side, which one of those tests has the other way around. A box of lanes with plain
  blocks can split like a grid. `fit-tolerance` changes at once rather than in a transition. In the
  direction items are stacked in, `normal` and `stretch` leave an item its own size, as the standard says. Screen readers and Tab
  take the items in the order they're written in, not where they end up.
- **Physical alignment:** `justify-self`, `justify-items` and `justify-content` treat `left` and `right` as `start` and
  `end`, even in a right-to-left row where the physical edges run the other way.
- **Lining up by lines of text:** `align-content: baseline` and `last baseline` put what's in a box at its start and its end: they
  don't line it up with what's in the boxes beside it. In a row whose lines run down, and in `justify-items` and `justify-self`,
  `baseline` is the start and `last baseline` the end. An item placed out of the flow with `last baseline` is at the end
  though it's too big for its place, as the web's tests have it, where the standard's text has it at the start. An inline block that
  scrolls sits on its bottom margin edge, not on its last line, unless `baseline-source` says so.
- **Subgrids:** what's in a subgrid sizes the tracks of the grid around it, at any depth, in grids and in lanes. Items of a subgrid that
  is turned (its text runs the other way than the outer grid's) or mirrored line up by their baselines among themselves alone, and so do
  those of lanes that are a subgrid. A box in a subgrid's columns whose width depends on the height of rows that aren't sized yet
  isn't measured again once they are. In lanes that stack from side to side, a card no wider than there's room for can be narrower
  than what's in it, when that has an `aspect-ratio` and `min-width: 0`.
- **Content left out:** how near the view content is laid out is each engine's choice: Ruin's is half a view each way.
  An `img`, `svg` or `canvas` with `content-visibility: hidden` still draws what it is. A page that
  says `auto` and is drawn whole (no host scrolling it) has all of it laid out, but for what its scroll containers
  don't show. An animation in what's left out still counts as running, `contain-intrinsic-size` changes at once
  rather than animating, and there's no `contentvisibilityautostatechange` event. While a whole page is selected, all of it is laid out.
- **Scroll anchoring:** along the block axis of horizontal writing alone. Only boxes are anchors, not lines of text: in
  one long paragraph partly in view, the paragraph's top stays. A scroll container that snaps isn't anchored, and nor is
  a page laid out whole again (a resize of a page with viewport units, a new style sheet).
- **Anchor positioning:** a box with fallbacks starts from its own style on every layout rather than from the last one that fit, and
  `@position-try` declarations win over the box's own even when those are `!important`. `position-area`'s `self-` keywords count in the containing block's direction, not the box's,
  and `anchor-center` narrows the containing block it's in before the box's insets apply. A box follows its anchor's
  scroll only through the boxes between them whose overflow isn't visible, and `anchors-visible` counts only those
  as clipping the anchor (not `clip-path` or the viewport). While a page has anchors, a changed text lays its page out
  through the boxes holding it rather than in place, so the boxes placed against it move with it.
- **Paint order:** boxes with a `z-index` are drawn as CSS 2.2's appendix E says, one of 0 in tree order among the
  positioned boxes around it. Floats go over the backgrounds of all the blocks around them. And where a negative margin (of
  more than a pixel, up or down, or any way in a page with floats) has blocks overlap, all of what's in them is drawn in
  CSS's order: the blocks' backgrounds, then floats, then text and what's in its lines, then what's positioned. The one thing
  that isn't is a block's outline, which browsers draw over the text of the others. A block that scrolls, clips, fades or has a
  transition of its transform, or that the host moves, is drawn whole. Where boxes with no `z-index` overlap for another reason
  (`position: relative` with an offset, a height less than what's in it), these differ, so that a row or a card keeps what's in
  it and can be drawn, scrolled and updated by itself. A positioned box with no `z-index` is drawn over what's in flow
  in the box it's in, but under a later box after that one. When it comes after a box that's placed against one further
  out (a light behind a bar, say, both in `body`), it's drawn over that box, as in CSS, unless it's in a box of its own
  after it, or in one that clips or scrolls. `body` hiding its overflow isn't such a box while `html` doesn't clip, as its
  overflow is the viewport's, though what's in flow in it is clipped by it here. A `body` that scrolls is, and so is a
  positioned box around a `position: fixed` one. A box that's a stacking context without being positioned
  (it fades, turns or is clipped, say) is drawn in flow, so later boxes go over it and the positioned ones around it do
  too, unless a box that's in it is placed against one further out: then it's drawn among the positioned ones, as in CSS.
  It draws that box, faded and cut as it is itself, but not when it, or a box between it and the containing block,
  clips or scrolls what's in it, or in columns: the box is then drawn outside it, and fades with it, but its
  `clip-path`, mask, filter and `mix-blend-mode` don't reach it, where a browser's do. Nor does a flex or grid item that
  only a `z-index` makes a stacking context draw a box in it that's placed against one further out. A flex or grid item is drawn with the block it's in. In each case browsers draw the box over all
  that's in flow in the stacking context (an item over the backgrounds alone); `position: relative; z-index: 0` does that here.
  A positioned inline box in a line (an inline block, a button) is drawn among the positioned boxes of the block the
  line is in. The text of an inline element with `position: relative` isn't: it's drawn with its line, in flow, so a
  positioned box before it that overlaps it covers it, where browsers draw the text over that box.
- **Logical properties:** a flow-relative declaration picks its physical side from the box's own `writing-mode`
  and `direction`, also for `inherit` (which copies the parent's value of that physical side). `revert-layer` and `revert` on a physical side don't reach a logical declaration of the same
  side in a lower layer or origin, or the other way round, and the inspector lists both as selected. An
  `!important` inline-side declaration protects both of its possible sides from animations.
- **Writing modes:** `writing-mode` lays a box out in its own block and inline axes, its block children stacked
  across the page from the right (`vertical-rl`, `sideways-rl`) or the left (`vertical-lr`, `sideways-lr`), and a
  box whose axes are turned from its parent's (an orthogonal flow) is sized as CSS Writing Modes says: fit-content
  in its parent's block size. Where that size is indefinite, lines fit in the viewport, limited by the parent's
  fixed maximum and the nearest scroll container's fixed content size or maximum. A larger minimum wins over
  a maximum before the viewport limit applies. For an orthogonal grid item, measuring a row's `max-content`
  contribution still uses unwrapped lines. Its margins take space out of this
  allowance, with percentages based on its parent's inline size. A vertical page grows sideways, so an
  automatic viewport height is the viewport's height. An inline element whose `writing-mode` differs from its
  parent's lays out in its block container's mode, where CSS makes it an inline-block in its own (its text
  inherits the value all the same). The page flows as its `body` does, in `writing-mode` and `direction`, unless the
  `body` or the root element has `contain`: the root element is laid out so, and its other children still inherit what it
  computed to. An absolutely positioned box whose containing block is in
  another writing mode than its parent, and `position-try-fallbacks` in vertical modes, are placed as if both were
  horizontal. Content overflowing a `vertical-rl` scroll container to the left can't be scrolled to. In vertical
  lines with mixed or upright text, inline replaced elements use the middle of their margin box as their central
  baseline. Text is shaped across and turned a quarter turn. Characters that `text-orientation` stands upright (with `mixed`, those of
  Unicode's `Vertical_Orientation`) take the font's vertical forms (`vert`) and heights (`vmtx`, `VORG`, or its ascent
  and descent where it has neither, as browsers do), each centered across its line. A variable font's changes to those
  heights (`VVAR`) and its closer vertical spacing (`vpal`, `vkrn`, `vhal`) aren't read. In a font without vertical
  forms `、` `。` `，` `．` are moved to the top right of their cell, and brackets turn with the line.
  `text-combine-upright: all` takes one em, its run in the font's narrower forms (`hwid`, `twid`, `qwid`) and squeezed
  across if it's still wider; a line too short can break inside it, and `digits` isn't read. Carets in
  editable vertical text are drawn as if the text were horizontal.
- **Container queries:** an element is answered from the last layout, so a frame whose containers change answers
  lays out more than once (up to eight times); a page whose rules make containers keep changing each other's
  answers shows what the eighth layout made. `em` and `rem` in conditions use the initial font size rather than
  the container's. Container units are read from the same last layout: an element's style carries the size they're of,
  and once any sheet or `style` attribute uses them, a container that resizes styles everything in it again, used
  or not. `inline-size` is the width and `cqi`/`cqb` are `cqw`/`cqh`, in vertical writing too. `scroll-state(stuck)`
  is unknown, as there's no `position: sticky`. The page's own scrolling is the host's, so `html` answers
  `scroll-state()` as a box with nothing to scroll. Of areas that snap in the same place, the first is the one snapped to, as
  in Chrome, though the focus or a link's target should be preferred.
- **`:has()`:** an argument is matched by walking what it can find, with no cache shared between anchors: a
  `:has()` on an element with a large subtree (`body:has(.x)`) walks that subtree each time the element is
  matched. Telling which ancestors could be anchors uses their tag, ID and classes only, so an anchor written
  with attribute or state tests alone (`[open]:has(.x)`) is restyled on any change its arguments test below it.
- **Stacking:** a z-index box stops at a clipping ancestor rather than joining the outer context with that clip.
  `set_offset` does not create a stacking context. An outline paints after its descendants, not last in the
  whole stacking context; inline outlines ring separate fragments.
- **Fallbacks:** style/structure edits can rebuild layout or paint. Rich text, changed command topology, complex
  clips/layers and content outside retained target bounds can miss patch paths. Ordinary scroll splices and
  children added to or taken out of other boxes are implemented on both document and GPU sides; supported splices
  upload appended/changed ranges rather than the full list. Runs holding clip paths and projections drawn
  directly splice too. A splice that adds or cuts a layer, mask, filter or canvas, or a projection drawn as a
  pass (or changes whether a kept one is), is a full upload, and so is one that moves a scroll container (content
  above it grew): its clip moves, and clips aren't patched. The clip programs splices append pile up in the stops
  until a build compacts them, as the instances they leave behind do.
  Dead instance storage is periodically compacted by a full build.
- **Floats:** left/right floats and clearing work, with text wrapping in narrowed line bands. A float after some text,
  in an inline element or not, goes at the top of the line it's met in, or under that line when it doesn't fit beside
  the text before it; the line stays whole. Logical float sides remain. Layout beside floats bypasses caches that do not
  encode the preceding floats.
- **Float shapes:** a `shape-outside` doesn't transition or animate, and in a vertical writing mode lines go around the
  margin box. A line that isn't as tall as its block's `line-height`, or that a lowered one put out of step, may keep
  clear of up to a pixel more of the shape, and up to a line more beside shapes that reach over 1,024 pixels down from
  the block's top. An `img`'s `object-fit` doesn't move the shape of a `url()`, which Chrome
  has it do. Where Chrome isn't what CSS Shapes says, Ruin is: a box's corners as `padding-box`, `content-box` and
  `margin-box` have them, the margin below a path, a `url()` stretched over the content box (as in Firefox), and the line that a float
  after some text is met in, which Chrome runs over the shape.
- **Inline spacing:** start/end margin, border and padding consume line space, but percentage inline edges have
  no resolved basis. In an element at the top or bottom of its line, each run is put there by itself: CSS puts the
  element there with all that's in it.
  An absolutely positioned inline box with no preceding text uses the insertion point on the hypothetical line
  beside earlier floats, with the block's text alignment and direction. The box takes no space on that line.
  `display: inline` is not a general browser inline formatting implementation for arbitrary element kinds. An
  absolutely positioned box whose containing block is an inline element (one with `position: relative`, say) is placed
  in the box its text takes, from its first line's part to its last's, as tall as its font and out to its padding, without
  the edges of the elements in it. In vertical text it's as tall as its lines, without the padding. When the inline
  element has a block in it, it's placed in the box of those blocks and what's between them, without the element's text before and after.
- **Defaults:** fragments do not acquire a body or its margin, nor a body with no `html` tag an `html` element: its
  background fills the page as a browser's does, but `:root` is the body, and `rem` its font size. Buttons, fields and
  selects take the page's font family, weight, style, spacing, `text-transform` and `text-shadow`, and buttons its
  `line-height`, which a browser's reset; their text is black and 13.333px, as a browser's is. A button centers what's in
  it with `align-items` and `justify-content` in Ruin's own sheet, so one given `display: flex` or `grid` still does,
  where a browser's stretches its items from the start: set both to have them so. Buttons, fields, textareas, selects and sliders are inline boxes, as in
  browsers.
- **Scrolling:** content is culled in 32-pixel CPU chunks. Most scrolls update transforms and thumbs; changed
  visibility can splice rows, while complex clips/layers/canvases can rebuild. Shrinking content clamps offsets
  at layout, and so does `scroll_to` after other changes: until then its offset can be past the last layout's range
  (`Anchoring::beyond`), as what was added isn't measured yet. `scroll_by`, and a container that snaps, go by the last
  layout. `overflow: auto` uses the scroll-container path.
- **Scroll snap:** a scroll container snaps; the page's own scroll is the host's, so `scroll-snap-type` on the
  root does nothing yet, nor does `scroll-behavior`. Keys, a scrollbar's page, `scroll_by` and `scroll_to` jump to
  their snap position unless `scroll-behavior` is `smooth` (browsers glide for keys either way), and a wheel snaps
  0.1s after it stops. A touch that reaches an end stops there: no rubber band or glow. A layout that moves
  the items doesn't snap it again until it's next scrolled. `block` and `inline` are `y` and `x`, the horizontal
  writing mode's.
- **Scroll-driven animations:** the page's own scrolling is the host's, so `scroll(root)` (and `scroll()` with no
  scroll container around the element) follows the root element only when it's a scroll container itself, and is
  inactive otherwise, as root snapping is. Scroll offsets run from the scroll container's top left in every
  writing mode (see Scroll snap and the writing modes), so a `vertical-rl` or right-to-left scroller's progress runs
  from that corner too; `block` and `inline` do follow the scroll container's writing mode (vertical: `block` is
  `x`). A view timeline's scrollport is the padding box, classic scrollbars' room included. Names under
  `::before` and `::after` aren't found by a `timeline-scope` search. Composition's value underneath is the
  element's own, not the animations below it (only the last with an effect plays), and discrete values,
  filters, shadows and box-relative radii replace rather than add. A paused scroll-driven animation holds where it
  was; one paused before its timeline was first followed starts where the timeline is.
- **How far a box scrolls:** a scroll container with columns has its end padding after whatever reaches furthest, not
  after what's in its flow alone. A transform doesn't change how far anything reaches, where in CSS an element moved past
  the end can be scrolled to.
- **Scroll buttons and markers:** a scroll button scrolls 87.5% of the scroll container's view, as Page Down does.
  Focus stays on a marker that's pressed (browsers move where Tab goes next to its element), so a gamepad can go on to
  the next one, and a button that becomes `:disabled` keeps it. The page's own scrolling is the host's, so the root
  element makes no buttons or group. The `prev` and `next` buttons, `::column::scroll-marker`, and pseudo-elements
  inside a button or marker are unsupported. A button reads the
  counters its scroll container starts with and changes none, as in Chrome. In right-to-left text
  the items overflow to the left, where nothing can be scrolled to yet, so the buttons are disabled.
  In a virtual list, only the rows that are there have markers. A button or marker has no anchor of its own: name its scroll container with `anchor-name`. The buttons
  are laid out after their scroll container and take Tab after its markers, as in Chrome; the draft puts them before
  it. `scroll-initial-target` moves the nearest scroll container only.
- **Animation triggers:** a trigger has one timeline, not a list. An `event-trigger` hears no events of the elements
  inside its own but the clicks that activate it, and `keypress()` no key that types nothing but Enter. A control
  that the space bar or a gamepad checks is an `input()` and `change()`, not a `click()`. An animation with both a
  scroll-driven `animation-timeline` and a trigger ignores the trigger. A trigger that's taken away leaves its
  animations as they were. A page sent elsewhere with `ruin::cast` doesn't play there what an `event-trigger` started
  here.
- **Scrollbars that come and go:** a page with the native style has its system's (`document/bars.rs`): on Windows 11 a
  2-pixel line while the mouse is about or something scrolls, 6 pixels with a track once the mouse has been on it for
  0.4 seconds, and gone 2 seconds after; on iOS and Android a thin one while something scrolls. `scrollbar-color`
  colors them, the track showing only on a wide one. While they don't show they're commands that draw nothing, so
  they come and go by changing two commands in place. Other pages' always show.
- **The page's scrollbar:** a host that scrolls its view of the page has Ruin draw one with
  `Document::set_page_scrollbar(true)`, as Ruin's window does: the last two commands of the list, over the page at
  the view's right edge, coming and going whatever the page's style. Dragging it answers `Response::unscrolled`, as a
  wheel the page didn't take does, so the host scrolls. The root element's `scrollbar-color` and `scrollbar-width`
  style it; `scrollbar-width: none` leaves it out.
- **Scrollbars:** overlay content by default instead of reserving a classic scrollbar gutter. Standard/thin
  thumbs use 8/4-pixel widths in 12/8-pixel lanes, with a minimum 24-pixel length. With classic scrollbars
  (`Document::set_scrollbar_width`, which conformance runs with at Chrome's 15 pixels), `overflow: scroll`
  keeps that room on each axis (none with `scrollbar-width: none`, the same for `thin`), but `overflow: auto`
  takes none even once its content overflows, where a browser lays the box out again with the bar's room.
  `scrollbar-gutter: stable` keeps the room beside `auto` and `hidden` content whether or not it overflows. On the root
  it does so inside the root's own box, not beside the viewport, whose bar is the host's.
  `::-webkit-scrollbar` and its parts aren't in the standard, so a page of Ruin's ignores rules for them, with one
  warning that names `scrollbar-width` and `scrollbar-color`.
- **Rules for browsers alone:** the web pages the browser component shows count on some that no standard has, so there
  they work. A document knows that it's one of the web's (`Place::on_web`), and what only those may have is read in
  `ruin-css/src/style/selector/web.rs` and `sheet/web.rs`; an ordinary page doesn't look there.
- **The web's old names, on its pages alone:** a property that Ruin has can be written with `-webkit-` before its name, in a
  `transition` too, and so can `@keyframes`. `-webkit-margin-start` and its like are the logical margins and paddings, and
  the old flexible box is today's: `-webkit-box-pack` is `justify-content`, for one. Those with
  nothing to do in Ruin are left out without a word: `-webkit-tap-highlight-color`, `-webkit-font-smoothing`,
  `-webkit-text-size-adjust`, `-webkit-user-drag`, `-webkit-touch-callout` and `-webkit-overflow-scrolling`. Old values, such as
  `-webkit-linear-gradient()` and `-webkit-fill-available`, and `::-webkit-input-placeholder` aren't read yet.
- **The web's scrollbars, on its pages alone:** `::-webkit-scrollbar`, with its
  `-track`, `-track-piece`, `-thumb`, `-button` and `-corner`, and `:hover`, `:active`, `:vertical`, `:horizontal`, `:start`,
  `:end`, `:increment` and `:decrement` on them. Their rules are matched for scroll containers alone. Sizes, margins, padding,
  borders, colors, gradients, shadows and `display` apply; a picture, `opacity`, a transition or an `outline` doesn't, and is
  reported. `scrollbar-width` and `scrollbar-color` win over them. As with Ruin's own, a styled bar lies over the
  content of an `overflow: auto` box, where a browser makes room for it, and one with nothing to scroll isn't drawn. The page's
  bars take the rules for `body` as well as those for `html`.
- **Filters inside an SVG:** a `filter` on an element inside an `<svg>` isn't drawn, which is a warning: the `<svg>` is filtered
  whole. Put it there, with what it's for in an `<svg>` of its own.
- **Containing blocks in a line:** a `filter` or `backdrop-filter` on inline text, or a `will-change` that names one,
  doesn't hold the `position: fixed` boxes in it, as the standard has it do. Make it an `inline-block`.
- **Overscroll:** Ruin draws no bounce, stretch or glow at a scroll container's edge, so `overscroll-behavior:
  contain` and `none` both just keep the scroll; a host that draws its own effect reads the value. On the root
  it's the viewport's, which is the host's: Ruin's hosts pass nothing on past the page anyway. Only
  a box a user scrolls keeps a scroll, so the property does nothing on `overflow: hidden`.
- **`overflow: hidden`:** in a browser it's always a scroll container, which scripts, the focus and CSS can scroll. Here
  it is with `scroll-snap-type`, `scroll-marker-group`, `container-type: scroll-state` or a `::scroll-button()`
  (`Overflow::Held`), and otherwise it
  clips and nothing more, as most do, so it needs no transform of its own. `scroll-initial-target` alone doesn't make it
  one.
- **Virtual lists:** rows use one template height. Variable heights are unsupported; f32 offsets lose subpixel
  precision for content around 16 million pixels long. Virtualization bounds rendered rows, not all host data.

### Text, controls and focus

- **First lines:** when an outer block and an inner one that starts with the same line both have a `::first-line` rule,
  the inner one's applies alone, where CSS nests them. An element in the line inherits from it, but a value the element
  sets to just what its block has counts as inherited, and lengths in `em` stay as they were measured in the block.
  A `text-transform` in the line that would change how many bytes a letter takes (`ß` to `SS`) is left as the block's.
  An inline element's own background in the line is as tall as its font is outside it. A block with `text-fit: box`,
  and a text field, have none.
- **First letters:** when an outer block and an inner one that starts with the same letter both have a `::first-letter`
  rule, the inner one's applies alone, where CSS nests them. The letter inherits from the element its text is in, but a
  value its rule sets to just what the block has counts as inherited, and lengths in `em` stay as they were measured in
  the block. Punctuation in another element than its letter (`<q>`'s marks) is styled without the letter. A text field's
  text has none.
- **Text box trimming:** `text-box-trim` trims block containers' first and last formatted lines (through blocks
  with no padding or border between, including blocks that split a span). An inline block keeps its own lines.
  Inline boxes warn and vertical lines keep their height. Text directly in a flex or grid container, such as a
  button's label, is trimmed by that container's own `text-box-trim`, where CSS would leave the anonymous block's
  lines untrimmed. That's what a label wants. Ruin measures cap height and x-height from the font's `H` and `x`
  (0.66em and 0.5em without them) and ideographic edges from its `水`.
  A trimmed line's edges are its root inline box's: taller inline content on
  the line overflows the trim. Floats beside a trimmed first line are placed against the line before it moves up.
  Ruin adds `ink` to `text-box-edge`: the top of the tallest glyph drawn on the first line and the bottom of the
  deepest on the last, read from their outlines once per glyph and cached with the paragraph; a line that draws
  nothing goes to the text edges, and so do glyphs without outlines (emoji kept as pictures).
- **Color glyphs:** a glyph its font draws in its own colors (`COLR`, `SVG `, `sbix`, `CBDT`) stays in its text's
  `Cmd::Glyphs`. The CPU and GPU renderers each draw it as an image Glyphux makes of it at up to four times its size,
  so its mip level at that size is the glyph's own pixels and a transform has more to enlarge. It's placed on whole
  pixels unless its text is drawn from fields. An image is kept by glyph, size and slant, and by the text's color for
  a glyph that uses it; those glyphs take a transitioning color's end at once on the GPU. A capture keeps them as
  pictures 256 pixels to the em.
- **Font features:** HTML and SVG text apply inherited feature settings to each run. `font-variant-caps`
  requests the corresponding OpenType features only: missing small/petite capitals are not synthesized,
  and petite caps do not fall back to small caps. `font-variant-position` likewise applies `subs`/`sups`
  without synthetic scaling or baseline shifts. A font without the requested feature keeps its default glyphs.
  Named alternates and a face's own `font-feature-settings` are those of the first font a text is drawn in, for the
  characters that come from another font too. `font-variant-emoji` remains outside this subset.
- **Font palettes:** `font-palette` changes at once in transitions and keyframes, where CSS mixes the two. Colors past
  sRGB in `override-colors` are brought into it. Lengths don't work inside `sign()` there.
- **Font selection:** `font-width`, `font-variation-settings`, `font-size-adjust` and `font-weight` change at once in
  transitions and keyframes, where CSS interpolates them. `ic-height` takes every font's `水` to be an em tall. An emoji or
  a mark stays in the font of the character before it if that has it, though an earlier family does too. Bold is made only for the fonts `font-family` names: letters that come
  from a fallback font are drawn as that font has them, and so are glyphs with colors of their own.
  Italics made for a font that has none lean by about 11 degrees whatever `oblique`'s angle is. A font's `avar` version
  2 table isn't read, so an axis that moves others by it moves only itself.

- **Text metrics:** text under 48 device pixels to the em, or under 20 where a transform scales or turns it, uses unhinted
  coverage masks without browser gamma adjustment, which such a transform stretches. Larger text uses MSDFs
  (`Document::set_text_fields` changes from what size). Paragraph origins snap to whole pixels, with glyph placement quantized more finely; SVG/Lottie drawing has separate placement behavior.
- **Whitespace and direction:** `pre-line` collapses spaces/tabs and preserves newlines, across inline runs.
  HTML source CR/CRLF normalizes to LF before entity decoding; a CR from `&#13;` or a text edit acts as a space.
  A preserved tab is a space of
  its own, set to reach the next `tab-size` stop from its line's start once lines are broken: lines break as
  though each tab were a full stop wide, so a line with tabs may break a little early, and a tab whose stop
  is under half a `ch` away goes on to the one after. The stops are the tab's own element's, not its block's.
  Right-to-left paragraphs, and text fitted to its box with `text-fit: box`, keep their tabs a full stop wide.
  `pre-wrap` hangs the spaces a line wraps after, and those before a forced break or the end only as far as they
  don't fit. A `nowrap` part of a text that wraps stays on one line, and the other way around. A line break at the
  end of a block's text adds no line, but in a text field. An ideographic space at the end of a line that doesn't
  wrap hangs, where CSS keeps it, and one at a wrap in `pre-wrap` can start the next line. The space a line ends with
  inside an inline element's border or padding isn't taken out. Full bidi whitespace trimming also needs work.
  `dir="auto"` isn't supported. A tab between two words that both read against their block's direction is in order with
  them, where each side of it should be put in order by itself. With `unicode-bidi:
  plaintext` every paragraph of a block goes as its first does, and in a text field `unicode-bidi` does nothing. A line read from the right ends in its ellipsis at the left. In
  a field, Left and Right move the way they point along a line of one direction; in a line of both, by the line's own.
  A selection over both directions lights only what's in it, but an inline element's background there is one box, from
  its leftmost letter to its rightmost, and an input method's underline in a text area covers its first line alone.
  Font-relative and viewport/container unit approximations are documented in [Properties](#properties).
- **Source line breaks:** a collapsed newline adds no space beside a zero-width space, between wide,
  fullwidth or halfwidth East Asian characters other than Hangul, or where CJK punctuation meets a Latin
  word. Ruin uses its Unicode 15.1 width table and treats the won sign like other currency signs.
  Variation selectors and direction controls don't interrupt this rule across inline elements.
  The writing system doesn't yet affect how ambiguous-width punctuation such as curly quotes joins.
- **Where lines break:** by Unicode 18's rules, which `line-break: strict` and `auto` are; `normal` and `loose` ease
  them as CSS Text says, more in text whose nearest `lang` is Chinese or Japanese (`ja`, `zh` or `yue`). A small kana
  starts a line only in `loose`, as the specification has it since 2024: a few of its tests still want it in `normal`.
  A `<wbr>` marks a soft break with no visible space or hyphen. Ruin doesn't read `word-break: auto-phrase`.
  With `manual` or `keep-all`, Thai, Lao, Khmer and Burmese break at
  spaces and explicit breaks. Normally they also break between words, which a small neural
  network for each finds (Glyphux's, trained by the Unicode project). A list of Thai compounds from Unicode's
  dictionary keeps pairs of words together. Both methods sometimes place a break a letter or a word off.
  Without the feature `word-breaks`, they break only at spaces and where the text says, and a page
  with such text warns (`word-breaks-feature`). A double click or Ctrl and an arrow still take a whole run of them as one
  word.
- **Text spacing and hyphens:** `hyphens: auto` breaks only at soft hyphens, as `manual` does: there are no
  hyphenation dictionaries, and `hyphenate-limit-chars` is read but limits nothing. A line broken at a soft
  hyphen gets its hyphen after lines are broken, so it can overflow by the hyphen's width when there's no
  narrower break; such a paragraph is laid out once more a hyphen narrower. Hyphens aren't added in
  right-to-left paragraphs or text fitted with `text-fit: box`. `hyphenate-character` takes one character.
  `hyphens: none` makes each soft hyphen a combining grapheme joiner, which neither breaks nor draws. `text-wrap: balance` balances a paragraph of up to ten
  lines (it searches for the narrowest width that keeps its line count), and `pretty` only keeps a last line
  from being one word; `stable` wraps as `auto` does. `text-indent` doesn't take `hanging`, or a
  percentage in a comparison (`min()`, `max()`, `clamp()`),
  and indents a block's first line only when that line is the block's own text, not a nested block's or one
  after a line of an inline-block. `text-align-last: match-parent` isn't supported. Justified lines widen
  their word separators (`inter-character`: their characters; `auto`: their spaces, and between CJK
  characters); a line with none is set at its start.
- **Tables:** laid out as CSS Tables 3 says, and as browsers do where it leaves things open; see
  [Tables](tables.md) for how, and [how they're built](tables-plan.md). Borders that cells share are drawn over what's in the cells, not under it, and a
  transition of one's color jumps to its end. A table with no element of its own (cells put straight in a block) never
  shares borders. Corners aren't rounded on a table whose borders
  collapse. A table in a multi-column box is moved whole into a column, like a grid, and not broken between its rows.
  HTML's `rules` and `frame` attributes aren't taken.
- **Images in variables:** an image that only a variable names (`background: var(--picture)`) isn't loaded by itself; name
  it in a rule of its own, or load it from the host. A registered custom property's address is from the sheet that uses it,
  not the one that sets it, as Ruin has no `<url>` syntax yet.
- **Web fonts:** `local()`
  sources are passed over, as on a machine without the font. `font-display` is read, but every value draws the
  next font until the file loads and the face after, as `swap` does. `font-style: oblique` draws the face as
  italic. A face stays in the text engine once loaded, even when its sheet is removed or its `@media` stops
  matching, and `@media` around the rule doesn't keep it from loading.
- **Editing:** multiline wrapping, long-word breaking, selection, IME, password, checkbox/radio/range and select
  controls exist. Text fields and areas keep a bounded, shared history of changed byte ranges for
  [undo and redo](input.md), with the selection at each change. Passwords have no history.
  The caret, clicks and Delete take whole grapheme clusters; Backspace takes an emoji whole and a letter's marks one by
  one, as Chrome's does. Specialized browser validation/input types
  are incomplete. Select/list and menu type-ahead search Unicode-lowercased labels with a one-second timeout; locale-specific
  collation, full case folding and Unicode normalization are not implemented. Mouse/pen list range drags support
  per-user anchors, modifier snapshots, live option edits, cancellation and clock-driven edge autoscroll.
  Selection changes use the shared Rust/C Edited event stream. Touch retains tap selection and scrolling.
  [List selection](input.md#selecting-list-box-ranges) records Ruin's gesture and event-timing policy.
- **`:hover` under a pointer that rests:** when the page moves or changes under it, what it hovers is found again once the
  pointer moves or scrolls. A browser finds it again after the layout.
- **Focus:** users have separate input/focus state. Directional route targets are revalidated when hidden or
  disabled; explicit focus-affecting attribute edits also check focus. Do not infer full browser focus lifecycle
  semantics for every style mutation. Shared domains arbitrate per-user ownership immediately; the losing
  document clears its local focus styling/editing/keyboard at its next update or input. Domains do not route keys.
- **Selection defaults:** the user-agent sheet favors application behavior: the page is non-selectable by default,
  with designated text elements selectable. This differs from browser page-wide selection defaults.
- **Highlights and placeholders:** `::selection` and the other highlights don't take `-webkit-text-stroke`, and
  selected images and boxes aren't tinted. What an element makes itself (`::before`, a list item's marker) is in a
  selection, and never in a `::highlight()`. A `::highlight()`'s name is all that tells it from others: there are no
  `Highlight` types, and `StaticRange`s have no counterpart, as a range is always of the text as it is now.
  `::placeholder` styles the box that holds the field's text and its carets, so its `opacity` fades the caret of whoever
  is in the empty field too.
- **Links to text:** a text fragment (`#:~:text=`) is looked for in the page's text as it's laid out, so what isn't
  displayed isn't found and nothing is opened to show it. White space alone parts words, but in the scripts written
  without it, whose every letter may start one.
- **Case mapping:** `text-transform` uses per-character Unicode mappings, with Turkish and Azerbaijani dotted and
  dotless I and Dutch initial IJ chosen by the nearest `lang`. Decomposed dotted I and initial IJ are recognized within
  one text node, with the two characters adjacent. Other language-specific casing and contextual forms such as Greek
  final sigma are missing. Capitalize uses whitespace word boundaries and uppercase in place of full titlecase rules.
- **Languages:** a text's nearest `lang` picks the shapes its font has for that language, such as Urdu's 4, 6 and 7.
  The inherited `font-language-override` property can choose an OpenType language system for shaping in HTML and
  SVG. The `@font-face` descriptor is still unsupported. Urdu, Kashmiri, Saraiki and Western Punjabi are drawn in
  an installed Nastaliq font when the page's own fonts lack their letters. A word broken inside keeps the shapes its letters have joined.
- **Letter spacing:** applied after clusters, including an explicitly enabled ligature as one cluster.
  Letters that join, as in Arabic's scripts, stay joined.
  It contributes after the final character; ellipsis itself is not spaced.
- **Decorations:** `text-decoration-thickness` and its shorthand component support lengths, percentages, `auto`,
  `from-font` and draft width keywords. Explicit thickness and from-font metrics propagate from the declaring
  element, and so do auto thickness and placement. Geometry rounds to CSS pixels before device
  scaling; line-through uses an ascent estimate. Same-kind nested lines keep the innermost one. Thickness animation
  remains unsupported. See [text decoration contracts and browser differences](text-decorations.md). SVG text
  decorations are unsupported. Text shadows cover glyphs, not decoration lines or emphasis marks, and paint
  beneath the text block. Underline placement (`text-underline-offset`, `text-underline-position`) and skip-ink
  are the decorating element's, as thickness is; `auto` underlines in vertical text go on the left whatever the
  language, where browsers put Chinese and Japanese ones on the right. Skip-ink leaves wavy lines whole and gaps
  of the line's thickness (at least a pixel) beside the ink; `auto` skips no Han, kana, Bopomofo or Hangul.
  `text-decoration-inset` is missing.
- **Emphasis marks:** shaped in the run's font at half its size, centered on each character's advance, against
  the font's over or under edge, including in vertical text. They don't make the line taller,
  as browsers do when the leading has no room, and on a ruby base they overlap an annotation on the same side
  rather than going outside it. Marks go on every character but spaces, punctuation and control or format
  characters; a ligature or cluster gets one.
- **Caret color:** `caret-color` colors the caret of the user who is focused in the field; other editing users'
  carets keep their own colors.
- **Ellipsis:** at a line's end, which is its left for text read from the right; uses the crossing glyph's
  font/style rather than the container's. Inline backgrounds can extend to the clip beyond the cut. Custom string
  ellipses are unsupported.
- **Text strokes:** fill then centered stroke (stroke first with `paint-order: stroke`), with independent colors and inherited computed width. Width
  animation switches discretely and repaints glyph coverage. SVG text uses separate SVG fill/stroke semantics.
- **Generated content:** draft `quotes: match-parent` and counter/content/quotes animation are
  missing. An image alone in a `::marker` is one among text, not in the marker's place, so it has no size but its own. One alone in a `::before` or `::after`
  is in the box's place, so `width` sizes it, as CSS Content 3 says and three of the web's tests check;
  `css-pseudo/marker-content-012.html` is compared with a page that expects the opposite. Automatic marks use pinned CLDR 48 data and can differ from a browser's typography; see
  [quotation marks](quotes.md).
- **Lists and counters:** a gradient marker is 1em square and an image marker's gap is a space, as the draft says, where
  Chrome's are smaller and fixed. A tall image marker outside its item doesn't make the first line taller. Generated list
  items count in the draft's tree order, unlike Chrome. A counter's text is at most 256 code points, past which it's
  decimal. See [lists](lists.md) and [counters](counters.md).
- **Checkboxes and radio buttons:** a page's background and border show on them, which browsers leave out while
  `appearance` is `auto`; `padding` does nothing on either, as in browsers. `appearance: none`, which would let a page
  pad them and take their mark away, is a warning. `ruin check` warns when the page's own colors hide the mark.
- **Form validity:** `pattern` isn't checked (there's no regular expression engine), nor `maxlength`'s too-long
  state, custom validity, `fieldset`, the `form` attribute, or date and time inputs. `type="url"` checks a scheme,
  and a host for the schemes of the web, not every rule of URL parsing. A number field's text that isn't a number is
  invalid, where browsers keep such text out of the field. With no form submission or reset, `:user-valid` and
  `:user-invalid` start only from a user's change, and nothing clears them.
- **Dialogs and popovers:** a press outside closes a popover as the button goes down, where browsers wait for it to come
  up. `cancel` can't be prevented: use `closedby="none"`. A popover isn't anchored to its button until the page's CSS says
  so. The top layer is in the root element, so a page that fades `html` itself fades its dialogs too. A modal dialog
  holds all of the users, those of a split screen's other parts too.
- **Directions and links:** `:dir()` doesn't resolve `dir="auto"` from the text (it's left to the parent), and
  `:visited` never matches, as there's no history. `:defined` matches
  a custom element name only once the app has defined it (`Document::define_element`).

### Rendering, vectors and animation

- **Gradients in other color spaces:** `in <space>` mixes at paint, into stops close enough together that sRGB between
  them is within half a level. Colors are brought into sRGB as they're parsed, so a gradient between `lch()` colors
  outside it starts and ends at the ones nearest them, where browsers mix the colors as written and cut the result.
  `none` in a stop's color is 0, not taken from the stop beside it, and `display-p3-linear` isn't a space yet. A
  gradient border image with `border-image-width: auto` is as wide as its slices, as browsers and the standard's tests
  have it, though the specification's text can be read as the border's width.
- **Math functions:** a number, angle or time is worked out as the declaration is parsed, so math that makes one
  may hold only absolute lengths: `opacity: sign(1em - 10px)` is invalid, though `width: calc(10px * sign(1em -
  10px))` works, since a length's math is evaluated at layout. Products of two dimensions and divisions by one
  (`calc(1px * 1px / 1px)`, `calc(10px / 1em)`) aren't supported: CSS's typed arithmetic is not. Results are
  worked out in `f64` and clamped to ±10⁹; NaN becomes 0. `sibling-index()` and `sibling-count()` aren't
  supported in `@position-try`, where browsers count from the positioned element (a
  warning says to set a registered custom property to them and read it there with `var()`). A page that leaves out its
  `<head>` has none, so its `body` is the first child of `html`, where a browser makes the head and has it second.
- **`random()` and `random-item()`:** the number is worked out from its key, the property and the element's place in the document's
  storage, so a page looks the same each time it opens, where the standard draws new numbers for each page. `random()`s nest
  in each other as deep as other math, 32 times. Two calls of a function on one element share the numbers that
  the body draws, and an unregistered custom property's are drawn where it's read (register it for one number that
  children share). Neither is supported in `@position-try`.
- **`@function`, `if()`, `inherit()` and `attr()`:** they aren't supported in `@position-try` (a warning says so), nor is
  `style()` in a function's `@container`. In `@keyframes`, one that comes to nothing leaves its declaration out, as a
  `var()` does there; `ruin check` reports a function that isn't defined. A function's result of `revert-layer` or
  `revert-rule` on a custom property doesn't roll it back. `style()` compares relative lengths by the parent's font
  size, and tests custom properties only. A parameter's type that `@property` doesn't take in Ruin is left unchecked,
  with a warning. A call that leaves out an argument with no default is invalid, as the standard's tests have it, where
  the draft's newest text gives the parameter no value.
- **`attr()`:** names are matched in lowercase, without namespaces, and `type(<image>)`, `type(<url>)` and transform types
  are errors. No URL is given or chosen by an attribute's value, through custom properties, transitions and animations too.
  What a value changes the size of isn't followed, as in the standard: a length in `em` where an attribute set the
  font's size, or an answer from `@container`.
- **`revert-rule`:** one that meets a `revert-layer` of the layer it uncovers falls to what's under both, where the
  standard's tentative tests have a cycle and the property unset.
- **`@scope`:** `@import ... scope()` isn't supported. In one that's nested in a style rule, `@keyframes` and the like
  and an anonymous `@layer` are errors.
- **Registered custom properties:** their transitions and animations cost a restyle of each animated element
  (and what inherits from it) every update they run, not a GPU track; nothing is restyled once they stop. A
  length and a percentage don't interpolate (they switch halfway, in transitions only with `allow-discrete`),
  where browsers mix them as `calc()`; animating one that a declaration reads inside a mixed-unit `calc()`
  makes a new interned `calc()` per frame. A registered value in relative units is made absolute after the
  element's own font size, so `font-size: var(--x)` with `--x: 2em` uses the parent's font size, where browsers
  find a cycle. Keyframe values substitute `var()` from the element's values without animations. Unregistered
  custom properties animate with keyframes (switching halfway) but transition only as custom effects' inputs,
  even with `allow-discrete`. `Document::register_property` replaces the host's earlier registration of a name
  rather than failing as `CSS.registerProperty()` does. `<image>`, `<url>` and transform syntaxes
  aren't supported.

- **A variable as a keyframe's easing:** `animation-timing-function: var(--ease)` in a keyframe eases by the element's
  variable, as CSS Custom Properties has `var()` work in any property's value. Browsers ignore the declaration there and
  keep the animation's own easing (Chrome 158 and 159, as
  [measured](fixtures/keyframe-easing-oracle.txt)); every other case in that page is as Chrome has it.

- **Planned native GPU features:** multi-draw-indirect with a count buffer and GPU culling for 3D views with many distinct
  meshes (glTF models, varied blocks), where instancing unit meshes stops covering it, where the adapter has them and
  behind a capability check. Texture binding arrays are in: see [Bindless Advantage](#bindless-advantage). Buffer device addresses are
  not planned: frames are already a few draw calls and the cost is shading, which they don't change.
- **HDR and emission:** the default renderer follows premultiplied sRGB conventions and contains 8-bit
  assumptions. End-to-end linear HDR composition, explicit emission above one, bloom and HDR display output
  are planned in [Optional HDR and emissive bloom](#optional-hdr-and-emissive-bloom); accepting a target format
  or an engine HDR window does not establish support. The SDR fast path must not pay for disabled features.
- **Opacity:** default fades multiply each draw's alpha. Overlapping children therefore differ from CSS group
  opacity; `isolation: isolate` requests grouped composition. Exhausting the layer budget falls back to plain
  fades, which changes overlap behavior. The default budget is 32 million texels, not unlimited layer storage.
  An inline element always fades per draw: `isolation: isolate` doesn't group it (`ruin check` says so), and
  its overlapping fragments, shadows and text show through one another. When opacity animates on more than one
  of an inline box's fading inline ancestors at once, or on the box itself too, the box follows only one track.
  Filters, clip paths and masks aren't drawn on inline elements (each a `ruin check` warning).
- **Relative insets of inline elements:** a percentage across the lines (`top` or `bottom`, in text across the page) is
  `auto`, where browsers take a share of the containing block's height when it's a definite one. The moved text is
  drawn, and found by a pointer, with its paragraph, so what comes after the paragraph is over it, where browsers put
  positioned text over all that isn't.
- **Blend modes:** a blended element mixes with what the nearest layer below it holds (an isolated or masked
  ancestor, a filter's pass) or the page, where browsers mix it with the nearest stacking context: a `z-index`
  or a transform makes a stacking context but no layer, so it doesn't isolate what's blended in it. Give such an
  element `isolation: isolate` and an opacity below 1 to make it one. An inline element isn't blended (`ruin
  check` says so). `plus-darker` isn't supported.
- **Colors:** every color is converted to sRGB as it's parsed, and colors outside sRGB are gamut mapped then,
  so wide-gamut displays show the mapped color. Transitions and animations interpolate in sRGB, where browsers
  interpolate colors written in `lab()`, `oklch()` and the other non-legacy forms in Oklab. `currentcolor` can't
  be the origin of a relative color or an input of `color-mix()`, `alpha()` or `contrast-color()` (the value is an
  `invalid-value` error). `contrast-color()` takes the color as an opaque background and picks by the WCAG 2.1
  contrast ratio.
- **Color schemes and forced colors:** `color-scheme` chooses `light-dark()`'s branch, but the user agent's own
  colors (the canvas, controls, scrollbars) stay light in a dark scheme, and `<meta name="color-scheme">` isn't
  read. `forced-colors: active` answers queries when the host says so, but Ruin never forces colors itself, so
  `forced-color-adjust` has nothing to opt out of; `print-color-adjust` is computed but Ruin doesn't print. The
  `scripting` feature answers `enabled`, as hosts drive pages through their APIs. `env()` takes no indices (CSS
  Environment Variables' second argument form); a registered custom property's value can't read `env()` or
  `light-dark()`, and neither can a custom property animated in `@keyframes`.
- **Text fitting:** `text-fit` follows the CSS Text 5 draft: lines are broken at the text's own size, then each
  line's text is scaled about its start to fill the line (one factor for all lines with `consistent`, the
  smallest any takes). Inline boxes keep their size; letter and word spacing scale with the text (the draft
  scales only percentages of them). A line's height scales with its text when its line height comes from the
  font size (`normal`, or a number); a length line height is kept, the text centered in it as it was. Beside
  floats lines aren't fitted, and intrinsic sizes are the unfitted text's. A limit the draft would read as no
  limit (a grow under 100%, a shrink over 100%) is a warning, and the declaration is dropped. `box` in place of
  `consistent` is Ruin's own, not CSS's: the text is wrapped again at one size, the largest that fits the width
  and the content box's height (with no height of its own, the width alone), found by halving to within 0.2%.
  Inline boxes keep their size, and a text with inline boxes fits its width alone, as it's measured. `grow` never shrinks, so
  text too tall at its size stays so with `grow box`.
- **Heights in percent, deep in lines:** an inline block, flex, grid or table box in the lines of more than eight
  others in each other's lines takes a percentage of a height as of one that isn't known, as `auto`. Its width may
  follow from its height (by `aspect-ratio`, or vertical text), and each level would then double the work.
- **Boxes with a ratio:** content that's too tall makes a flex row with an `aspect-ratio` taller, as the standard has it for
  every box. Chrome keeps such a row in shape when its items stretch, though not a column, a grid or a block, and no
  standards test covers it. A table's rows and cells and a `select` don't follow a ratio, and in vertical text the sides
  aren't swapped. With `auto` beside the ratio it's the content box that has it, also with `box-sizing: border-box`,
  except where a padding, a border or a size is a percentage or a `calc()` of one.
- **Line clamping:** `line-clamp` counts the lines of a block and of the blocks inside it, or with `auto` keeps what
  fits in its height, and what comes after has no box at all (`continue: collapse`): it takes no room, can't have the
  focus and isn't there for a screen reader. `continue: discard` is a warning, as Ruin has no pages to leave content
  out of. `-webkit-line-clamp` clamps a block without `display: -webkit-box` too, where the standard needs it; with that
  and a horizontal `-webkit-box-orient`, it doesn't clamp. A `-webkit-box` that isn't clamped is laid out as a flex
  container. Where not even the first word leaves room for the ellipsis, the line is cut between two letters, as the
  standard has it since 2026-12-17. Left to do: a float beside the last line kept isn't clipped at the block's bottom
  edge, `text-box-trim` doesn't trim the last line kept of a block inside, a positioned box inside a block that's cut goes
  with it wherever its containing block is, and a `button` and a `select` don't clamp. A `fieldset`, an `input` and a
  `textarea` aren't clamped, as the standards tests have it, and a `fieldset`'s lines don't count for a block around it.
- **No box of its own:** what's in an element with `display: contents` is laid out in the element around it, and still
  inherits from it. It has no box to draw, clip, move or scroll, no counter of its own and no lines to draw under its text. The elements the
  standard names that are more than a box around what's in them (an image, a field, a `canvas`, a line break), an `svg`, what draws in one
  and all of a formula are hidden instead, and the page's outermost elements and those in the top layer keep a block box. `drawn_rect`
  has no rectangle for one, and a gamepad's arrows pass it by, though Tab doesn't and a screen reader is told where its content is. Its
  scroll buttons aren't placed after what's in it. `ruin check` says when the rule that takes a box away also styles it, but not when
  another rule does, as pages take a box away at some widths alone.
- **Individual transforms:** `translate`, `rotate` and `scale` animate as one transform with `transform`: a
  transition on any of the four starts for a change to any of them, and `!important` on one keeps animations off
  all four. Each interpolates as its functions would in `transform`.
- **Motion paths:** `path()` is in pixels from the box's own top left corner where it's laid out, as browsers
  place it; a `ray()`, a basic shape and a `<coord-box>` are in the `<coord-box>` of the box holding it as paint
  finds it (its containing block, or for a box with a `z-index` its stacking context), where `fill-box` is the
  content box and `stroke-box` and `view-box` the border box. `ray(... contain)` shortens the ray by half the
  box's larger side, where CSS fits the whole turned box inside the containing block. `offset-path: url()`
  and motion paths on the shapes inside an svg aren't supported (an error and a warning). While `transform` transitions or animates on a box on a motion path, the path's move goes before
  the whole running value, `translate`, `rotate` and `scale` included, and the box is painted again each frame
  rather than moved by a GPU track. Placing a box again after layout moved or resized any box redraws every box
  on a motion path.
- **`transform-box`:** an svg shape's `stroke-box` is its bounding box grown by half its stroke width on each
  side, without the miter or cap reach browsers add.
- **3D transforms:** `transform-style: preserve-3d` keeps a box's children in one 3D space with it, sorted back
  to front and cut where they cross, the crossing antialiased (see The GPU scene). `overflow: clip` flattens a scene as other clipping overflow does, and
  `preserve-3d` alone doesn't make a box hold positioned descendants (its transform does). A change inside a scene, or to a plane's transform
  (an animation turning a cube), sorts and draws that scene again in a patch, the rest of the list untouched, so a
  scene changing every frame costs its own sort and draw a frame; a scene drawn inside a projected box that layers (see below) is drawn in that layer. A box seen in perspective draws directly through a projective transform record (see The GPU scene).
  One holding a filter, backdrop, clip path, canvas or effect instead draws into a layer at its flat place and
  is resampled bilinearly through the projection, so what lies outside the page before projecting is lost there.
  A transition or animation with a 3D end repaints its box every frame and patches its projection's record (one
  drawn into a layer rebuilds its GPU instances). Images in perspective sample the mip level for the box's
  own scale, not per pixel, so far, strongly foreshortened images can alias. 3D lists whose functions don't pair
  up, `matrix3d()` among them, aren't decomposed: they change at once instead of interpolating.
- **Filters:** consecutive compatible color/blur steps are combined and clamped once per run; browsers clamp
  between functions. Blur support is bounded to three sigmas and at most 512 pixels. Backdrop capture requires
  a copyable target and only sees the content already drawn there. Both filter properties support retained animation.
  GPU passes quantize to 8 bits while the CPU reference retains floats; nearly transparent filtered edges can
  have large straight-RGB readback differences even when their composited colors agree within rounding.
- **Backgrounds:** `background-repeat: space` supports whole copies and equal gaps, with one positioned copy when fewer
  than two fit. Standard physical positions support one/two values and
  four-value edge offsets; backgrounds also accept three-value offsets. Object positions, radial/conic centers
  and circle/ellipse centers share the standard parser. Relative offsets normalize to ordinary length math
  and resolve against each consumer's positioning area. Logical position keywords remain unsupported. An untiled gradient can extend
  into borders instead of repeating there. Very fine repeating gradients can use their average color.
  Repeating linear gradients without spaced tiles integrate a projected one-pixel box in premultiplied color;
  cardinal directions are exact, and rotated/skewed footprints use the inverse transform. The projected box
  approximates the full two-dimensional pixel footprint on diagonals. Whole repeats plus at most two partial
  intervals bound work by stop count; pixels contained in one ramp use its midpoint color. Radial/conic gradients,
  non-repeating hard stops and the separate spaced-tile sampler have point-sampled color boundaries.
- **Background layers:** `background-clip: text` shows a layer through a mask of the element's glyphs, drawn
  again from its texts' runs: the glyphs of boxes in it that scroll or are transformed, vertical text's, and text
  decorations, shadows and strokes aren't in the mask, and glyphs an ellipsis cuts still are. A layer that blends
  (`background-blend-mode`) draws in a layer of its own over one holding the element's background, so a blended
  background costs offscreen passes as `mix-blend-mode` does. `fixed` layers of an element that is or is in a
  transformed box (or a 3D scene's plane) are placed as `scroll` ones. A scroll container that scrolls `fixed`
  backgrounds in it, or its own `local` ones, patches those boxes rather than only moving its content. Ruin keeps
  no `none` layers in `background-image`, so in `background` only the last layer may lack an image; its color then
  takes the clip after the images', as CSS's last layer, and a longhand clip list longer than the images does
  too (CSS ignores the extra entries). `background-position-inline`/`-block` and `box-decoration-break` are
  unsupported: an inline element's fragments are sliced, each placing its background in its own box rather than
  as one box laid end to end. The canvas has the root's background, pictures and color, whatever its clip, or the
  body's when the root has none: it's placed in the root's box and painted over the whole page. The root's opacity,
  filter, clip path and mask are its canvas's too, and its transform isn't, but for one that is animated or in 3D on a
  root with one of those, which takes the canvas along. While the root has a transform, a change to the canvas's
  background builds the page's list again. A `backdrop-filter` on the root filters what's behind the page, such as
  the game it's drawn over, where CSS gives it no effect.
- **Borders and seams:** bevel shades and dotted-border placement differ from browser choices. An opaque child's
  border seam underlay and nine-slice shared-edge handling exist, but arbitrary adjacent shapes can still reveal
  their independently antialiased edges. Outline `auto` is solid currentColor; `invert` is unsupported.
  Spaced border-image tiles use area coverage for gaps; fractional-edge filtering differs from Chrome's
  image sampling, although whole-tile placement follows the same rules. Procedural border sources retain
  fractional slice coordinates; Chrome's rasterized gradient slices can round them, changing repeat periods.
  Spaced gradients weight the painted intervals inside the projected pixel footprint, using at most three
  centroid samples per axis independent of repeat count. This is exact for affine color ramps, but approximates
  nonlinear gradients and footprints crossing color stops; it is not full gradient supersampling.
- **Image files:** an animated GIF, WebP or PNG plays. One frame of each is decoded at a time, from its file, which stays in
  memory. Its clock starts when it's first drawn, and stops while it's hidden, clipped away or outside the page's view:
  it goes on from there, where a browser may skip ahead. One that falls more than 32 frames behind goes on from where it was. A frame of 10 ms or less shows for 100 ms, as in browsers. What a page's pictures
  draw has a limit, all together: 1920 by 1080 pixels 24 times a second. Past it each waits its turn, so they play slower, and
  those past 33 million pixels in one frame of each stay on their first until others go out of view. A file of more than 4096 by
  2048 pixels shows its first frame, as does a texture file of several (DDS, KTX2), with an `animated-image` warning. `image-animation` and `:animated-image` aren't there yet.
  Colors are taken as sRGB: embedded ICC profiles aren't applied, so a wide-gamut photo looks duller than in a
  color-managed browser. A JPEG's, PNG's or WebP's EXIF orientation turns it upright, as
  `image-orientation: from-image`, the default, says; `image-orientation: none` shows it as the file stores it, in
  an `img` (whose natural size turns back with it), a background, a border image (sliced as stored) and a list
  marker. Ruin has no origins, so `none` applies to every image, where a browser keeps a cross-origin image
  upright. A `#xywh=` region is of the upright image: with `none` the same pixels show, as stored. The deprecated
  `<angle> || flip` form is an `unsupported-value` warning (a `transform` turns an image). JPEG and lossy WebP pixels can differ from a browser's decoder by
  a few levels of rounding.
- **SVG files as images:** an `<img>` or `url()` naming an SVG file draws its shapes, built once at load as a
  standalone page and replayed at each place it's shown, so it stays sharp at any size and scale. One
  with a `viewBox` and no width or height is as wide as there's room for in an `img`, in its `viewBox`'s shape (300 by
  150 without a `viewBox` too, and so for a side it doesn't give), fits the area as a background and fits 1em as a list marker, as CSS's default sizing says. Only `preserveAspectRatio` `none` or the default (`xMidYMid meet`) is honored; other alignments center. Fragment
  identifiers (`#id` views) are ignored, its text is drawn as outlines without text blur, and a border image
  doesn't use an SVG file yet (it draws the border's own style). What the file has that Ruin doesn't draw is an
  `svg-image` warning on the element or rule that names it.
- **Host drawing:** a transformed canvas receives a rectangular drawing region rather than an automatically
  rotated host viewport. The host supplies its own AA/depth behavior. Clips, masks and canvases can force a
  transform animation to repaint instead of taking the retained-transform path.
- **SVG:** focal radial gradients follow the SVG 1.1-style clamped focus and ignore `fr`. Nested
  clip-path clipping and non-shape uses inside clip paths are incomplete. A `clip-path` doesn't clip an inline element
  (a warning says so), its `margin-box` counts an `auto` margin as 0, and one that is a box alone keeps the corners a
  `border-radius` had before it animates. One around a box at a part of a pixel fades the box's edge a second time. A mask
  names a `mask` element of the page only, not another file's (`file.svg#id` is the file as a picture), an element's own
  `backdrop-filter` shows nothing under its mask, and `mask-border` is not implemented. On an HTML
  box, `fill-box` is the content box and `stroke-box` and `view-box` the border box. Path coverage masks (paths too busy to cover from their edges, dashed strokes, clips of
  more than 8 parts) are capped at 2048 pixels per dimension, so larger ones can be cut off even when the overall
  atlas can grow larger. `vector-effect: non-scaling-stroke` undoes the svg's own scaling (its viewBox and its
  shapes' `transform`s) but not CSS transforms on the svg or around it, which browsers undo too; `vector-effect`'s
  other keywords, which no browser draws, are invalid. Markers always clip to their viewport (`overflow` on a
  `marker` isn't read), only go on `path`, `line`, `polyline` and `polygon` (as SVG 1.1 says; SVG 2 adds every
  shape), and only by an id in the page.
- **SVG text:** uses only the first x/y/dx/dy list values. Text paths, textLength, per-character rotation,
  decorations, text shadows and vertical writing are unsupported; some baseline positions are estimates.
  Patterns are not implemented.
- **Lottie:** masks (feathered too) and alpha/luma mattes work, but effects other than blur, drop shadow, fill,
  tint, tritone and stroke, parts of text animators, text on a path, right-to-left text, expressions
  beyond loops, wiggle and time, 3D, blend modes, layer styles, strokes of merged paths and twist are incomplete
  and diagnosed. The reader covers every object type and property of Lottie 1.0.1 (a test measures it).
- **Animation:** the supported property families and fallback paths are listed in [Animation](#animation).
  `background-image` moves between gradients, where browsers switch, and `mask-image` and `border-image-source` do too.
  `list-style-image`, `background-repeat` and the like, and the rest of a border image and a mask don't animate.
  `animation-composition: add` replaces images, as in browsers. Layout properties animate by laying out again each frame they
  move; `font-size` animates by restyling the element and its descendants each frame it moves, and
  `letter-spacing` and other inherited text metrics don't animate. In `transition-property`,
  the inline-side logical names (`padding-inline-start`, `margin-inline-end`, `inset-inline-start`, …) select both
  the left and right longhands, since the side depends on each element's `direction`; browsers select one.
  `calc()` with `min()`/`max()`/`clamp()` or another non-linear function over a percentage switches halfway rather than interpolating, and
  `interpolate-size` is not supported, so `auto` and the sizing keywords switch discretely.
  Some shaded borders and currentColor backgrounds/borders change immediately.
  `linear()` follows the current Easing 2 draft; constant curves and discontinuous fill boundaries differ
  from captured Chrome 158 behavior, as recorded in the animation oracle above.
  Instances can address at most 65,535 tracks; overflow takes the end value.
- **View transitions, gliding boxes and what leaves:** what these don't do is listed in
  [view-transitions.md](view-transitions.md#limits). Differences from the specification: input goes to the page, not to
  the transition's boxes; one that starts while another runs goes on from what's drawn, where a browser skips the first to
  its end; of two elements with one name the first drawn has it, where a browser gives up the transition; a `width`, `height` or
  `object-fit` on an old or new picture doesn't resize what it shows; and `view-transition-group`, `view-transition-scope`
  and `@view-transition` aren't supported. A page cast elsewhere
  doesn't show one.

### Host and tooling boundaries

- **Native software presentation:** in every native window (alone through `window-software`), including the inspector,
  retained viewport drawing, startup GPU fallback and drawing while a lost GPU is away. What isn't tested is under
  [The window host](#the-window-host).
- **Linux phones:** a Wayland window like any other. What's a phone's (the input method on for passwords, a second tap that
  brings the keyboard back, the field kept in sight, a resting pointer that hovers nothing) starts with the first finger,
  or at once where the desktop says it's a phone's (`QT_QUICK_CONTROLS_MOBILE`, which Phosh and Plasma Mobile set).
  Virtual phones with both use the sample every night, drawn by the CPU. No real phone, GPU drawing on one, Ubuntu Touch
  or Sailfish OS has been tried, and an input method that asks for text around the caret to be deleted isn't heard, as
  winit doesn't pass that on.
- **Linux with no window system:** the feature `linux-console-kms` puts the page straight on the screen, through the
  kernel's display interface (KMS) into two memory buffers shown in turn, with libinput, xkbcommon and libseat for the
  keyboard, mouse, touch and console. The page is the window's own, on the same thread with the same input; only what's
  around it differs, and `run_app` picks it where there's no desktop. A simulated screen (vkms) on each push checks its
  pixels against the page's, and a virtual machine every night uses the sample installer. No real screen has been
  tried. A changed screen while it runs, rotation, several screens, blanking an idle screen, gamepads, an accessibility
  tree and GPU drawing remain open.
- **A terminal:** the feature `terminal` lays a page out on a terminal's grid and draws it in characters, or in pixels by
  Kitty's graphics or Sixel. The grid is the cascade's: where `@media (grid)` matches, computed styles are brought to
  whole cells of 8 by 16 CSS pixels and text to one size in a font whose every character is one or two cells
  (`ruin-css`'s `style::cells`, `ruin-layout`'s `text::cells`), so layout, paint and input know nothing of it. The
  painter (`ruin-paint`'s `paint::cells`) puts a mark in the display list for each character and line, draws it with the
  CPU renderer at 8 by 16 pixels a cell and reads each cell's colors back, so opacity, clips and overlaps are the
  renderer's own. Tests replay what's written on an emulated terminal and compare it with a fresh screen. Letters
  in transforms that turn or scale them, right-to-left text on terminals that reorder it themselves, an accessibility
  tree (the terminal's text is what a screen reader gets) and emoji that terminals disagree on the width of remain open.
- **A Stream Deck:** [the sample](../examples/streamdeck/README.md) draws a page with the CPU renderer, the hidden gaps
  between the keys included, and sends the keys that `Renderer::redrawn` covers. Its keys are touches, each by a user of its
  own. CI runs it over USB against a virtual one (Linux's `uhid`); no real one has been tried, so how fast one takes
  pictures in isn't known. Decks of other sizes, their knobs and their touch strips aren't covered.
- **Smart glasses:** [the sample](../examples/glasses/README.md) has its page compiled ahead of time, as the other small
  devices do (`examples/small`), since all of Ruin takes too long to download over the glasses' link. Meta Ray-Ban Display
  runs it in its browser, in a canvas. For the Even Realities G2, a page on the phone draws, brings colors to 16 levels of
  light and sends the four pictures that fill the screen, each only when it changed. CI compares every pixel in Chrome and
  in Even's simulator. No real pair has been tried: whether Meta's browser runs WebAssembly isn't documented, and how fast
  a G2 takes pictures in isn't known.
- **A page shown somewhere else:** the feature `cast` ([guide](cast.md)). It's one stream with different players at its
  end: a browser's (`player.js`, for OBS and Twitch) and Ruin's own (`cast::Player`). The tree keeps a list of the nodes
  touched since the last look (`ruin-css`'s `dom::touched`, off until something watches), and `cast::Source` compares
  those with what it sent, so a step costs what changed and a node listed for nothing costs a comparison. Steps are
  numbered and in order; a list that grew too long, or another document, compares everything. Tests make random changes
  and compare the player's page and pixels with the source's after each, for someone who came late too. Canvases, 3D
  views and app-drawn controls don't go. A binary form of a step, the C API and the engines remain open.
- **Cloud Phone:** [the sample](../examples/cloud-phone/README.md) puts a `cast::Source` and `player.js` in one web page, so
  that the browser on Cloud Phone's servers draws text and boxes of its own rather than a canvas. Focus goes beside the
  steps, by `Source::id`. WebAssembly runs there; the sample has run only in Chrome set up like the phone.
- **App-owned windows:** `run_app` gives an app the input the page didn't take, held keys, raw mouse motion,
  window commands (cursor grab and visibility, fullscreen, title, decorations, close) and on the GPU the
  window's device with textures bound to `Image::external` images. `ruin::window::pads` reads gamepads with gilrs on a
  thread of its own, which sleeps until one says something (on Windows gilrs itself looks at each pad 125 times a
  second), and gives them to the page as input; nothing reads them on Android, iOS, musl or FreeBSD, where gilrs
  doesn't. What has `window-drag: move` drags the window: the page's thread finds the press there and the window's thread
  asks winit for the drag, the maximizing or the system's menu, so neither page nor app hears of the press. Dragging it
  with a finger or a pen, and resizing a window without decorations by its edges, remain open. Several OS windows and a public winit adapter for hosts with event loops of their own
  remain open. When the window loses its GPU, `AppFrame::gpu` gives the new device, for the app to make its textures
  on. Locking the cursor confines it where the system can't lock it (Windows, X11).
- **Reload** transfers selected state to a new document; it does not patch an existing DOM or preserve arbitrary
  host/script objects. The host re-registers effects and restores any extra application state.
- **Threading** is exclusive document ownership with optional worker jobs and separate render consumption.
  The page owner can also be the game thread; it performs substantial document work when needed. C callers
  can record owned, sequenced frame packets for a render-owned core, or synchronize direct core/document access.
- **Inspector** is removable and implemented for the window host, the C API, the web playground, and the Bevy, Godot, Lumina, macroquad,
  Unity and Unreal samples. It shows selected tree/style/box information, on-demand base cascade provenance, live motion
  with keyframe sources, a recording of what frames cost and why, and captures of what one draws.
  Opt-in transition history preserves applied before/after declarations and interrupted endpoints. Inherited motion
  consumers, exact transformed picking outlines and [more of a page on another device](#remote-inspection)
  remain missing.
- **Unreal rendering** draws registered effects through the shared effect shader, including typed inputs and
  clock-driven geometry. Canvas `PassItem::Host` invokes an immutable native
  render-thread snapshot that adds RDG passes. Missing
  providers warn. Direct Slate presentation loads the existing SDR surface through its RDG custom-draw callback;
  transformed/stencil-clipped Slate widgets and HDR windows fall back to texture presentation. HDR output is untested.
- **Touch adjustment** follows what browsers do for taps, which no standard specifies: a touch on nothing that
  takes taps presses the nearest tap target its contact covers. It's decided when the touch goes down, so the
  press, `:active` and drag events go to the adjusted target too, where a browser adjusts only the tap and
  long-press gestures and leaves `pointerdown` on the touched element. Its candidates are focusable elements,
  labels for checkboxes and radio buttons, open select options and `draggable` elements, not elements with
  script click handlers, which Ruin doesn't have. The C pointer event has no contact size, so C hosts get the
  default reach.
- **Diagnostics** report many missing features, but recognized/aliased syntax and the limitations above still
  need semantic audits. A clean diagnostic result is not proof of browser equivalence.
