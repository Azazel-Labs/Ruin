# Changelog

## 0.216.0

**Ruin releases every night for now, to crates.io too.** Each night's ready work goes out as one release, and it goes
to crates.io once the whole test suite has passed on its commit. A night with nothing new releases nothing. This is
the first version on crates.io since 0.191.0, and the first with `ruin-css`, `ruin-layout` and `ruin-paint`.

**Select text with a finger.** A long press takes a word, with handles to drag and a menu to cut, copy and paste, in
Ruin's window and the web playground.

**The Unity package draws pages on the GPU**, with the CPU as its fallback. `RuinPainter.Draw` returns false while the
editor compiles a shader the page needs. Canvases the game draws, engine textures and `backdrop-filter` over the game's
own picture aren't drawn there yet, and it hasn't been tried on Metal, consoles or phones. The C API gains
`ruin_core_runs`, `RuinRun` and `RUIN_SHADING_*`, which tell any backend which of the smaller shaders draws what.

- `position: fixed` boxes stay put as Ruin's window or the playground scrolls the page, and select lists and popups
  open in view there.
- On a phone the page scrolls to keep the field you type in above the keyboard, and allows for fixed bars given as
  `scroll-padding` on `html`.
- CSS reads the text size the user asks the system for, as `env(preferred-text-scale)`, and the native style's text
  follows it.
- On Android, Ctrl and Shift work on a connected keyboard, and tapping a field again brings the keyboard back.
- In the web playground, a quick tap on a text field opens an iPhone's keyboard too, and letters typed fast all arrive.
- An open page whose style problems go away no longer crashes its window.
- CSS that browsers read and Ruin doesn't yet is a warning that says so, rather than an unknown property taken for a
  typo.
- Problems name the likely fix: `display: flexx` is a typo of `flex`, a table is one warning that says to use a grid,
  and no HTML element is taken for another's typo.
- `ruin spec` lists every unit Ruin reads, from `ch` and `dvh` to `cqw` and `dppx`.
- `ruin check --help` describes that command alone, and a mistake on the command line shows its message, not the whole
  manual.
- Breaking: `Variables` gains `text_scale`, and `Variables::get` returns an `Option<Value>`: a length or, for
  `preferred-text-scale`, a number.
- Breaking: the C API's ABI is 21: `RuinEnvVariables` gains `text_scale` (0 means 1).

### Upgrading from 0.191

Change the version to 0.216 and fix what the compiler names, with these. The version each came in has the details.

- **Rust API.**
  - `Options` gained fields: build it with `..Options::default()` (0.194.0).
  - `run_app`'s `MakeApp` and `FrameFn` closures take `&mut AppFrame` where they took the time, which is
    `frame.time()` (0.194.0).
  - A `nav-*` route to the element itself or to the page's edge returns `KeyOutcome::Blocked`, a new variant
    (0.193.0).
  - `Shading::Whole` is now `Shading::Clipped` and `Shading::ClippedFilter` (0.215.0).
  - 3D views: `GpuPass::Solids` is `GpuPass::View3d`, the `view3d::solids` module is gone, `View3d`'s shapes are
    reached through `shapes()`, `shapes_mut()`, `set_shapes()` and `into_shapes()`, and `FrameStats` reports
    `views3d`, `views3d_samples` and `views3d_triangles` (0.202.0). `paint::view3d::SAMPLES` is 1, not 4 (0.205.0).
  - `Reflector::costs_wanted` takes the page (0.210.0).
  - `Variables` gains `text_scale`, and `Variables::get` returns an `Option<Value>` (0.216.0).
  - The `rhai` feature is gone: copy or depend on the sample `examples/rhai` and register
    `ruin_rhai::Rhai::new()` for `text/rhai` (0.192.0).
- **C API.** The ABI is 21 (it was 19): rebuild against the new header and shader. `RuinEvent` is 104 bytes, and
  `RuinEnvVariables` gains `text_scale`, where 0 means 1.
- **What pages do.**
  - Escape no longer closes a window, and the page's controls aren't logged, unless the options `escape_closes`
    and `log_events` are on (0.194.0).
  - Checkboxes and radio buttons are `inline-flex`, as in browsers, so a label's text stays on their line (0.193.0).
  - On-screen keyboard letter keys are sized by `width`, not `min-width` (0.215.0).
  - 3D views hide what's behind solids by depth, and the CPU and GPU match there within a tolerance (0.202.0).
- **Engines.** Bevy: `RuinPlugin { absorb_input: true, ..default() }` (0.215.0). Godot: Enter in a field emits
  `submitted`, not `activated` (0.215.0).

## 0.215.0

**Pages set formulas.** `<math>` lays out MathML, the web's own markup for math, inline in a sentence or on a line of
its own, and takes CSS. It's drawn in STIX Two Math, built in, or in another font with an OpenType `MATH` table.
- `math-style`, `math-depth`, `math-shift`, `font-size: math`, `text-transform: math-auto` and `display: math` work.
- The feature `math`, on by default, holds the layout and the font (400 KB). Leave it out and you ship neither.
- A notebook sample sets the LaTeX you type, works it out and plots it with sliders.
- An overflow of less than 1/64 px, left by rounding, no longer makes a box scroll.

**An app can look native with one style sheet.** A page that links `ruin:native` takes the look of the system it
runs on: iOS and Material looks, and a plain one on desktops and the web until they get theirs. Its light or dark
follows the system in Ruin's window on Windows and macOS, and `--platform` and `--color-scheme` preview another
system's.

**Pages show in macroquad games.** `macroquad_ruin` (examples/macroquad) gives a `RuinPage` that draws HTML and CSS
over a macroquad game with Ruin's CPU renderer, on the web too, and says which clicks and keys the page took.
`cpu::Renderer::redrawn()` lists the parts of the picture the last drawing wrote, so any host can copy only those to
its texture.

**The playground draws at once.** It starts on the CPU renderer and moves to the GPU when its shaders have compiled,
where a first visit used to wait for them, about 30 seconds on one PC. It also recovers when the browser's GPU
process crashes, where it used to freeze.

- Ruin runs in an Android app: it follows the phone's bars, dark mode and fonts, and keeps going after it's hidden.
- The web playground fetches the images, fonts and animations a page names, instead of carrying them all in its
  download.
- The wgpu renderer's largest shader is two, the page's and a filter's, each with the code for clip paths covered from
  their edges, so browsers and drivers compile it faster. `ruin_fragment` stays for engines with one pipeline.
- Items under a transform that only moves them, as most of an ordinary page is, draw with the plain shader.
- A hover card with a backdrop filter that moves to another place on the page, and grows or shrinks there, patches its
  passes rather than having the renderer build the whole list.
- A page whose few texts change never starts rayon's thread pool.
- A renderer can blend in linear light (`Renderer::set_blend` on the CPU), and Bevy pages can ask for it; sRGB stays
  the default. However many pages a Bevy camera has, they share one texture and add no full-screen pass.
- Buttons, text fields, textareas, selects and sliders stretch to a column flex container's width and to their grid
  area, as in browsers, where their width is left auto.
- `ruin check` reports a style rule left open before other rules, rather than taking them in without a word.
- The cursor in an empty field starts where its text is aligned, on the right or in the middle too.
- An `img` added to a page after it loads shows its image.
- A visual novel sample: lines type out and the cast reacts as they do, in three languages.
- The Godot extension is first class in C#: `RuinPage`, a typed page node with C# events and elements, and GDScript
  gains the same calls. A Godot game with a Ruin page no longer crashes now and then as it closes.
- Ruin's on-screen keyboard fits a phone held upright: its keys shrink to the room it has.
- A frame's GPU time leaves out timestamps the driver never wrote, rather than count from 0 and show minutes.
- The README says how to open and check a page of your own with the `ruin` command.
- Breaking: `Shading::Whole` is now `Shading::Clipped` and `Shading::ClippedFilter`.
- Breaking: in Bevy, `RuinPlugin` has a new field, so write `RuinPlugin { absorb_input: true, ..default() }`.
- Breaking: in Godot, Enter in a field emits `submitted`, not `activated`.
- Breaking: letter keys on Ruin's on-screen keyboard are now sized by `width`, not `min-width`: a page that makes them
  narrower should set `width`.

## 0.214.1

- Touch works in the web playground on an iPhone. Safari often numbers touches below zero, and the playground
  refused every one that was.
- Tapping a text field in the web playground focuses its text box within the tap, which an iPhone needs to open its
  keyboard. `Document::text_input_under_tap` says which field that is, for hosts that run Ruin off the page's thread.
- Ruin's C API builds for 32-bit targets.
- A window on Android or iOS keeps a clipboard of its own unless it's given one (`Options::clipboard`), as the
  system clipboard Ruin uses elsewhere has none for phones; `system-clipboard` does nothing there.
- CI tests Ruin on macOS, Windows on ARM and musl Linux, and compiles it for iOS, Android, RISC-V and FreeBSD.

## 0.214.0

**Ruin compiles in parts.** `ruin-css` (markup and CSS), `ruin-layout` (layout, text and effects) and `ruin-paint`
(display lists, the CPU renderer and images) are crates of their own, which `ruin` brings in and re-exports at the
same paths. Depend on `ruin` alone, as before.

**Pages show in Bevy games.** `bevy_ruin` (examples/bevy) gives a `RuinPage` component that draws HTML and CSS over a
camera on Bevy's own GPU device, in the same pass as the scene, and its glass keeps an HDR scene bright.

**A map's zoom and its hover card patch.** A map easing toward a zone is cut for where its zoom is going, guessed
from its last steps, so one cut lasts the whole flight: the sample map's zoom builds whole only the two frames that
learn it's zoomed, down from 5. A hover card with a backdrop filter that fades in and out keeps its layer drawn and
patches its opacity, rather than having the renderer build the whole list each time it shows or hides.

- A loot sample: names over dropped items that never cover each other and hold still as the camera moves.
- The Unity package works in Unity 6: page events reach the game, it reads the Input System, and tests can play a
  page with virtual input.
- SVG art an animation or transition scales up stays sharp as it grows, rather than stretching the masks made when
  it started.
- A tap soon after a swipe that ran to a list's end, or the page's, is a tap again.
- `ruin::render::shaders` lists every shader the wgpu renderer draws with, its entry points and variants, and
  `ruin_linear_blend()` says when a target blends in linear light (off unless an engine turns it on).
- A frame built whole because paint spliced in a layer names the element that opened it, in the cost view and in
  recordings, and its hint says to fade such an element by an opacity transition.
- The CPU renderer skips a backdrop filter faded to nothing.

## 0.213.0

**Three text samples.** Text showcase, Newspaper and Combat text show what Ruin's text can do: columns, fitted and
trimmed headlines, text in perspective, and floating combat numbers, with two Kenney typefaces (CC0) in
examples/fonts.

- Plain paragraphs split across columns, rather than staying whole in the first.
- A headline fitted to its box is trimmed at its fitted size, not the size it was before fitting.
- Text in perspective keeps every line far down a tall page. What a tilted plane shows was cut off at a fixed
  distance from the eye, so whole lines went missing; the cutoff now follows the map's scale, on the CPU and the GPU.
- Values in `@font-face` decode CSS escapes, as other rules' do.
- CI builds and tests Ruin without a GPU on 64-bit ARM Linux, and the nightly runs the whole suite there and
  compiles Ruin once for its tests.

## 0.212.0

**Zooming a map hitches less.** A zoomed transform's paths are cut for the middle of the range their programs hold,
so a zoom can go about 1.6 times in or out, and turn back, while frames patch; before, crossing each doubling or
halving built the whole frame again. Full builds also keep the last build's path programs rather than cutting them
again. On the sample map's zone sequence (into a zone, back, into another), frames built whole fall from 9 to 4,
the worst frame from 45 to 33 ms, p99 from 38 to 19 ms and the time spent building whole by 63%.

- Each engine plugin (Godot, the Unity package, the Unreal plugin) has its own `.gitignore` for its build output,
  so it goes with the plugin when it's copied.

## 0.211.0

**A game can show a perf overlay in its own view, shipped or not.** It graphs the last 120 frames against the frame
budget, with rebuilt frames, hitches and slow frames marked, and shows frames a second, the mean and worst frame
time, the three costliest elements and when and why the page was last built again. Freeze it on a hitch, step
back frame by frame or rebuild by rebuild, and Save writes a `.ruincap` the inspector opens. Hidden, it costs
nothing measurable; shown, about 0.15 ms of CPU a frame on the sample map and one small render pass.

- `Options::perf_overlay`, `Options::perf_overlay_key` and `AppFrame::perf_overlay()` show it in `ruin::window`
  apps, and `ruin view --perf-overlay` (Ctrl+Shift+P) in the viewer. Its controls take only the pointer over the
  panel.
- C and C# can show it, give it a hotkey and a frame budget and save it, with the new
  `ruin_document_*perf_overlay*` functions; `ruin_core_update` tells it which frames were built again.
- The web playground's Perf button shows it over the drawing, on WebGPU and the CPU fallback. Save isn't
  available there yet.
- docs/perf-overlay.md covers what it shows, turning it on from Rust and C, and what it costs.

## 0.210.0

**The inspector records frames, so a hitch can be stepped back to and examined.** Press Record in its Cost section
and it keeps the last frames' reports (240 by default). A strip shows one bar per frame, as tall as its update time
and red where the frame was built again. Click a bar or step one frame, or one rebuild, at a time, and the Cost
section shows that frame's costs and why it was rebuilt; picking finds what that frame drew where it drew it, even
after the page has moved on.

- `FrameRecorder` keeps a ring of `FrameReport`s and steps through them. Nothing is counted while it's off.
- `Recording` saves and loads a multi-frame `.ruincap`, and `CaptureFile` opens either kind. `ruin capture rec.ruincap`
  prints each frame, marks those built again with `!` and lists their costliest elements. Dropping a `.ruincap` on a
  desktop window with the inspector open shows it again.
- The reflector gains `record_frames`, `set_recorded_frames`, `recorder`, `show_recorded`, `recorded_frame` and
  `show_recording`. `Document::note_update_time` lets a host that times frames itself, such as ruin-web, give
  recorded frames their update times.
- Counting a frame's costs reads each path program's tiles once, so on a zoomed map it takes about 2 to 4 ms a frame,
  and no longer stalls after a zoom.
- A `ui!` element whose whole style is given by a value (`style = expr`) has it applied; it was dropped. The
  inspector's Elements tree indents by depth again.
- Breaking: `Reflector::costs_wanted` takes the page.

## 0.209.0

**A map marker with a mask inside it moves by patching the frame instead of building it again.** A player's marker
with a faded view cone (`mask-image` under a rotated element) made every frame that moved it rebuild whole, and
after two such frames its mask passes grew to the size of the screen. Now the mask's passes keep their size as it
moves and are rewritten in place. Zooming the sample map into a zone and back builds 9 frames whole instead of 12,
all of them the zoom's own, and the passes drawn a frame fall from about 2.6M texels to 0.4M.

- A map zoomed each frame keeps patching when markers beside it fade in or out.
- The inspector and playground say which way a changed transform couldn't be patched: `transform-changed` now means
  only a transition starting or stopping or a 3D transform coming into or out of view, and the new
  `RenderFallback::TransformHoldsPass` (`transform-holds-pass`), `TransformZoomed` (`transform-zoomed`) and
  `MaskResized` (`mask-resized`) name the rest.

## 0.208.0

**The inspector shows what each element costs the GPU, and why a frame was built again.** Its new Cost section
lists the costliest elements first, each with its share of the fragments and instances drawn and the CSS that
draws it, such as a `radial-gradient(...)` background or a layer from `opacity`. The playground's status line
names the element whenever the renderer rebuilds a frame instead of patching it, and why.

- `FrameReport` is one frame's report kept by value: per-element costs, the frame's timings and why it was
  rebuilt, and each element's rect, so `element_at` picks against a frame the page has moved on from. A frame
  recorder or an in-game overlay can keep and show these.
- `RenderCore::costs` and `FrameCosts::of_list` count a frame's costs per draw, and `FrameCosts::by_element` sums
  them by element. Nothing is counted unless asked for.
- `RenderUpdate::cmd` names the command a patch fell back on, and `Document::note_render` and
  `Document::command_owner` turn it into the element. ruin-web's frame JSON gains a `"render"` field.
- The inspector's reflector gains `costs_wanted`, `show_costs`, `show_report` and `cost_report`.

## 0.207.0

**A 3D view's camera keeps what you name in view.** Say which way to look and what to show, and Ruin works out how
far off the camera is and where it's aimed so that all of it fits the box, and again when the box is resized, the
subject moves or grows, or the view turns.

- `Document::fit_camera(view, Fit::scene())` keeps everything drawn in view. `Fit::node` keeps one node of its scene
  and what it holds, `Fit::sphere`, `Fit::block`, `Fit::points`, `Fit::shape` and `Fit::shapes` a volume whether or
  not it's drawn. Lines count by their width, and dots and labels by their size on screen.
- `.margin(Px(16.0))` leaves room at the edges (in pixels, a share of the view's height, or scene units),
  `.steady()` keeps the camera the same distance off as the view turns, and `.zoom(2.0)` comes nearer than fits.
  `Document::unfit_camera` lets go.
- `Camera::fitted` places a camera once, for a host that draws a view itself, and `Scene::record_node` gives what
  one node draws.
- C: `ruin_view3d_fit`, `ruin_view3d_fit_points` and `ruin_view3d_camera`, which reads back where the camera is.
- The Molecule and Orbits samples use it, so neither is cut off in a narrow window.

## 0.206.0

**Solids that meet at exactly the same depth in a 3D view draw the same in every frame.** The GPU drew a view's
spheres, capsules and blocks in an order that varied from renderer to renderer, so on a seam where two touch, such
as the molecule sample's bonds, a pixel could change color between a patched frame and a fresh one. Since 3D views
draw one sample a pixel by default (0.205.0), this showed. Solids now draw in the order they're recorded, as a
fresh view draws them; a shape changed in place still updates only itself.

## 0.205.0

**3D views draw with one sample a pixel by default.** On high-density screens 4x MSAA cost more than it smoothed,
and a default that has to be remembered and turned off makes every app slower. A view that wants smoother edges
asks for them with `View3d::set_samples`, and a document with `Document::set_samples3d`.

- Breaking: `paint::view3d::SAMPLES` is 1, not 4. A 3D view that set no sample count, in a document that set none,
  now draws with harder edges and less GPU memory and fill.

## 0.204.0

**The CPU renderer draws layers, masks and filters faster.** Pixels are the same as 0.203.0's, bit for bit, on
every example page.

- Layers, masks and filters opened in memory the renderer keeps between draws clear only the pixels drawn there
  before, not the whole page.
- Masks, filters and backdrops skip working out clip coverage in rows a clip covers whole.
- Measured on a quiet machine against 0.203.0, at 1x and 2x: clips 40% and 46% faster, title-screen 23% and 40%,
  heroes 11% and 13%, achievements 10% and 12%.

## 0.203.0

**A zoomed-in map costs the GPU about 14% less.** A fill made of many separate shapes, such as a wood of trees
drawn as one path, no longer lists its shapes' edges in the tiles between them, so the GPU skips those gaps
instead of working out their winding. On a zoomed map capture the frame drops from 12.4 to 9.7 ms on the GPU;
other pages are unchanged, and pixels match the CPU renderer as before.

## 0.202.0

**3D views draw the way GPUs do, and the CPU draws them in about half the time.** Each shape's triangles stay on
the GPU, and turning the camera only updates a uniform. On the bench pages a camera turn updates 7–25x faster and
the GPU prepares it 4–10x faster. The CPU renderer draws city, molecule and orbits in about half the time it took
before and radar in the same time.

- Solids are instanced meshes with hardware depth, lines are screen-space quads, and lines hidden behind solids
  draw with a reversed depth test. Each view draws into its own MSAA target, 4 samples by default.
- `View3d::set_samples`, `Document::set_view_samples3d` and `Document::set_samples3d` set a view's MSAA samples
  (1, 2, 4 or 8). `Renderer::set_samples3d_supported`, `gpu::samples3d_supported` and
  `gpu::view3d::wanted_features` tell the renderer what the adapter supports.
- Turning a 3D view's camera patches its image instead of preparing the page again.
- The CPU draws 3D views with a depth buffer, at up to 4 samples a pixel with each pixel shaded once, in bands on
  threads. A small view is drawn on the calling thread.
- The CPU draws an image shown texel for pixel at a whole-pixel offset, such as a 3D view's image, by reading
  its texels directly. The pixels are the same as before.
- `pick3d` tests rays against the same triangles that are drawn.
- New: `Frame3d::over`, `render::view3d::Writes` and `RenderCore::patched_views3d`.
- `ruin capture` gains `--orbit`, `--orbit-frames`, `--orbit-cpu` and `--orbit-change same|moved|recolored|added`,
  which time a 3D view's update, the GPU's prepare and draw, and the CPU's render.
- Breaking: the `view3d::solids` module is removed.
- Breaking: `View3d`'s shapes field is private. Use `shapes()`, `shapes_mut()`, `set_shapes()` and
  `into_shapes()`.
- Breaking: `GpuPass::Solids` is now `GpuPass::View3d`.
- Breaking: `FrameStats` reports `views3d`, `views3d_samples` and `views3d_triangles` in place of `solids`,
  `solids_texels` and `solids_fragments`.
- Breaking: in 3D views, fills and text behind solids are hidden by depth, pixel dashes are foreshortened, and
  spheres and capsules are tessellated.
- Breaking: the CPU and GPU draw 3D views alike within a tolerance, not pixel for pixel. 2D pages still match.

## 0.201.0

**A HUD scaled to fit its window draws as crisply as before.** Since 0.196.0, a transform changed once (a page
restyled, a HUD scaling to fit a narrower window) was treated as a map being panned and zoomed every frame from
then on: its icons and other paths were drawn the zoomable way, with visibly different edges from a fresh frame.
Now only a transform that changes two frames in a row is drawn that way, so a map panned or zoomed by setting its
transform still patches every frame after the second.

## 0.200.0

**Polygon clip paths cost the GPU less.** A clip path that is one polygon keeps a box found inside it: pixels in
the box skip walking its edges, and draws wholly inside it skip the clip test. The achievements page draws about
12% faster on the GPU, with the same pixels as the CPU renderer.

## 0.199.0

**The CPU renderer draws gradients and clip paths faster.** Pixels are the same as 0.198.0's, bit for bit, on
every example page; pages with clip paths draw in a third to two thirds of the time.

- A gradient fill's pixels are drawn in a loop made for its shape (linear, radial, conic, repeating tiles), so
  its speed no longer depends on how the compiler inlines one shared loop.
- Clip-path coverage under an exact clip is worked out a run of pixels at a time, and pixels well inside a
  clip-path polygon or circle skip it.
- Measured on a quiet machine, against 0.197.0 at 1x and 2x: goat-garden 66% and 74% faster, achievements 38%
  and 45%, positions 33% and 42%, settings 28% and 42%, clips 34% and 29%, character 27% and 25%, title-screen
  12% and 7%, music 5% and 10%, city 6% and 10%.

## 0.198.0

**Ruin's on-screen keyboard is opaque.** The keyboard Ruin draws for a player is solid in every state and sits
above everything else on the page, so nothing shows through it.

- A page box with its own `z-index` no longer draws over an open keyboard.
- A page's rules for `ruin-keyboard` and `ruin-key` (`.on`, `.locked`, `:focus`) still replace the defaults, so an
  app can make its keyboard see-through.
- The split-screen sample's keyboards are solid, and its README clip is recorded again.

## 0.197.0

**Apps can define their own layouts.** `display: layout(<name>)` places an element's children with a layout the
app defines in Rust or C, and Ruin brings a radial one for ability wheels, fans and clock faces.

- **Custom layouts.** An app can lay an element's children out itself: `Document::define_layout` defines a
  layout under a name (`impl CustomLayout`: it measures the items it's given and places each), and a page names
  it with `display: layout(<name>)`. Its inputs are custom properties, `--<name>-<input>` on the element and on
  each child, so a class, `:hover` or an inline style changes them. Padding, border, sizes and their limits, and
  positioned children work as they do for a flow root. A page naming a layout that isn't defined gets an
  `undefined-layout` warning and lays it out as `flow-root`.
- **A radial layout.** `ruin::layout::custom::Radial` sets items evenly around a circle, the first at the top:
  `--radial-radius`, `--radial-start` and `--radial-spread` say where, and an item's `--radial-turn` moves it on.
  The playground defines it as `radial`; its new Radial layout sample has an ability wheel, a fan and a clock
  face.
- **Custom layouts from C.** `ruin_document_define_layout` takes a callback that measures and places items with
  `ruin_layout_items_*`, and `ruin_document_define_radial_layout` defines the radial one. `examples/c/layouts.c`
  defines both. Windows (`Options::layouts`), the browser component and `ruin_document_keep_state_from` carry a
  page's layouts on to the next.
- **Players' UI from C.** `ruin_document_set_player_input` chooses what other players' mouse, touch and keyboard
  may do in UI with a `player` attribute (`RUIN_PLAYER_INPUT_SHARED`, `RUIN_PLAYER_INPUT_FOLLOW` or
  `RUIN_PLAYER_INPUT_OWNER`), as `Document::set_player_input` does; `ruin_document_acting_as`,
  `ruin_document_set_acting_as` and `ruin_document_player_of` match their Rust namesakes.
- **Tracy stays on this machine.** A program built with the `tracy` feature listens for Tracy's viewer on 127.0.0.1
  alone, so Windows no longer asks to let each new build through the firewall. For a program on another device than
  the viewer (a console, a phone), the new `tracy-lan` feature listens on the network as `tracy` did.

## 0.196.0

**Zooming and panning a vector map is fast.** The world map sample zooms and pans at a fraction of a millisecond
of renderer time a frame, where it took tens to hundreds.

- **A transform set each frame moves and zooms what's inside in place.** Setting an element's transform to pan or
  zoom it (a map, a canvas, a zoomable diagram) rewrote its whole frame each time when it held clips, masks or
  vector shapes. Once the renderer sees one change, it keeps the bounds of what's inside loose enough to move,
  and after a zoom it draws the shapes inside from their outlines, made for a range of sizes: the frames after
  only rewrite the transform. The outlines are made again once each time the zoom doubles or halves. In the map
  sample's scripted zoom and pan, the renderer's time fell from 18.2 s to 1.0 s, its full rebuilds from 465 to
  29, and the frames over 16 ms from 272 to 27.
- **A page with thousands of vector shapes no longer floods the atlas.** Past about six million texels of shape
  masks in one frame, the rest are drawn from their outlines, which need no room: the world map's 1,231
  countries no longer filled the atlas and were rasterized again on every rebuild.
- The world map sample opens where it's meant to, instead of easing into place over its first frames.

## 0.195.0

**Games' controls: custom controls take the gamepad, UI can belong to a player, and touch scrolling glides as a
phone's does.** The Custom controls sample's emote wheel shows the first, aimed with a stick.

- **Custom controls take the gamepad.** A focused element the app defined has the gamepad first:
  `Behavior::pad` gets each button going down and coming up, and `Behavior::stick` where each stick is, from -1
  to 1. Before, a stick reached it only as four arrow keys, too coarse to aim with, and a button's release never
  did. While it takes them, the left stick doesn't move the focus and the right one doesn't scroll. A C host
  owns its pad input already: while its control has the focus, it keeps the sticks to itself.
- **The emote wheel works as a game's does.** The Custom controls sample's wheel is now a ring of eight wedges
  with the aimed emote named in the middle, on two pages of original icons. Hold A, aim with either stick and
  let go; or tap A, aim and let the stick go back. The bumpers turn the pages, and the mouse, touch and the keys
  work it too. The knobs turn by the right stick.
- **Touch scrolling carries on after the finger lifts.** A box that scrolls one way dropped a fling on its first
  frame when the finger had drifted the other way at all, as fingers do; an axis with nowhere to go now stops
  alone. A swipe goes to the box that scrolls the way it moves, keeps to one axis unless it's slanted, and carries
  on about as far as a phone's. A second quick flick adds to the first, and a drag past a list's end flings the
  page.
- **Snapping lists settle as a phone's do.** A touch holds a list gliding to a snap position, which goes on to the
  nearest when it's let go. A thrown list settles from the speed it had; a flick goes on to the next item, and a
  slow drag to the nearest. The library sample's shelf swipes and settles on a game.
- **`scroll-behavior: smooth`.** Keys, a scrollbar's page, the focus, `scroll_to` and `scroll_by` glide.
  `Document::scroll_to` before the first update opens a list there.
- The playground's pane keeps the parts of a pixel its browser won't scroll by, and in the web playground what a
  click or a wheel starts on a page at rest runs from then, not from its last frame.
- **UI can belong to a player.** The `player` attribute says which player an element and all it holds belong to,
  as a split-screen view does, and `Document::player_of` reads it back. `Document::set_player_input` chooses what
  other players' mouse, touch and keyboard may do there: anything (`PlayerInput::Shared`, the default), act as
  that player once they press into it (`Follow`, for testing every player from one window), or nothing (`Owner`,
  for a split-screen game as shipped). With either of the last two, Tab, the arrows and the d-pad move a player's
  focus only through their own UI and what's no one's. `acting_as` and `set_acting_as` read and move whom a
  user's input acts as. The playground's Play as menu follows the player you press into.
- A conic gradient's stop takes a math function of percentages, such as `calc(var(--turn) * 75%)`. It was refused,
  so the Custom controls sample's knobs drew no arc.
- **The web playground comes back after a GPU crash.** When the browser's GPU process ends, Ruin starts afresh in
  new canvases and draws again. Before, it restarted but its canvas stayed blank until the page was reloaded.

## 0.194.0

**An app can own its window, as a game's UI does.** `ruin::window::run_app` gives the app an `AppFrame` each
frame, in place of the clock alone:

- The input the window had (`AppInput`: keys, pointer moves and buttons, the wheel, touches, the mouse's own
  motion, focus, resizes and close requests), each marked with whether the page took it. The pointer over a
  `canvas`, an `img` showing an app's texture, the page's background or an element with `pointer-events: none` is
  the app's, and a press's release goes to whoever took the press. `is_down("KeyW")` says what's held that the page
  didn't take.
- On the GPU, the window's device and queue (`frame.gpu()`), and `frame.set_texture` to bind a texture the app
  draws to an `Image::external` image on the page, a new size and its texture together.
- The window to command: the cursor locked, confined or hidden, fullscreen, the title, decorations, dragging the
  window by a title bar the page draws, minimizing, maximizing and closing, and `frame.window()` for the rest.

The window's options cover what an app's window needs: `title`, `icon`, `fullscreen`, `decorations`, `resizable`,
`min_size`, `max_size`, `maximized`, `transparent`, `always_on_top` and `confirm_close`, where the close button asks
the app first. `Canvases::frame` lets a renderer draw before Ruin each GPU frame, and an external texture whose size
no longer matches its image shows nothing rather than stopping the renderer. `examples/window/game.rs` is a game run
this way.

- Breaking: `run_app`'s `MakeApp` and `FrameFn` closures take `&mut AppFrame` where they took the time; the time is
  `frame.time()`.
- Breaking: Escape no longer closes a window, and nothing is printed of what the page's controls and drops do,
  unless the new `escape_closes` and `log_events` options are on, as `ruin view` has them. `Options` gained fields,
  so build it with `..Options::default()`.

The web playground compiles its shaders in the background, so the browser keeps going while they compile.

## 0.193.0

Feedback for a game's UI sounds and shakes:

- An arrow, the d-pad or the stick with nowhere to go returns `KeyOutcome::Blocked { node, toward, wall }` (C:
  `RUIN_OUTCOME_BLOCKED`), logs one `EventKind::NavBlocked` (C: `RUIN_EVENT_NAV_BLOCKED`) for each hit rather
  than each repeat, and leaves `:nav-blocked` and `:nav-blocked(up|right|down|left)` on the focused element. Each
  hit restarts its keyframe animations, so a shake plays on every bump.
- Breaking: a `nav-*` route to the element itself, which returned `Pressed`, and the page's edge, which returned
  `Ignored`, now return `KeyOutcome::Blocked`; at the page's edge it still isn't taken.
- The `navscope` attribute keeps the arrows, d-pad and stick inside an element and stops them scrolling what's
  around it. Tab still leaves.
- UI cues: `Document::set_cues` and `take_cues` give the host one `Cue` for each thing a sound answers (the focus
  moved, hit a wall, a button was confirmed, a control changed, a select opened or closed), kept across updates
  until taken. `push_cue` adds the app's own. C: `ruin_document_set_cues` and `ruin_document_take_cue`.
- `Document::restart_animations` (C: `ruin_document_restart_animations`) starts an element's keyframe animations
  again from the top.
- Script blocks can listen for `nav-blocked`.
- Breaking: the C ABI version is 20, and `RuinEvent` is 104 bytes (see below).

**Controls of the app's own.** A page can hold elements an app defines, raise events of its own on them and style
them by custom states, from Rust and from C.

- An element whose name has a hyphen in it, as a custom element's does (`<my-knob steps="5">`), is taken with
  any attribute and no diagnostic, and styled by its tag. `ruin-` names stay Ruin's.
- `Document::emit(user, node, "knob-change", detail)` logs `EventKind::Custom { name, detail }`, and `ui!` takes
  it by name: `on:knob-change = |doc, e| ..`. `On::Custom` is the same for `Ui::on_event`.
- `:state(name)` matches while the app has turned that state on with `Document::set_custom_state`
  (`has_custom_state` reads it), as a custom element's `states` set does on the web. It restyles what reads it, as a
  fresh frame has it.
- **From C,** `ruin_document_emit` raises `RUIN_EVENT_CUSTOM`, whose name is in `name` and `name_len`, added to the end
  of `RuinEvent` (now 104 bytes), and whose detail is in `text`. `ruin_document_set_custom_state` and
  `ruin_document_has_custom_state` drive `:state()`, `ruin_document_register_property` registers a custom property
  as `@property` does, and `ruin_document_custom_property` reads an element's computed custom property back after an
  update.
- `Document::define_element(name, ElementDef)` defines an element as `customElements.define` does: each one in the
  page, there now or inserted later, is filled in once from its template (a `<slot>` takes its own children), gets
  its default attributes and its style sheet, and matches `:defined`. Its `Behavior` takes presses, drags, keys and
  the wheel before Ruin does. From C, `ruin_document_define_element` with `RUIN_DEFINE_FOCUSABLE` and
  `RUIN_DEFINE_CAPTURE`, and `ruin_document_is_defined`.
- Script blocks hear the app's own events by name too: `on(knob, "knob-change", |e| ..)` in Rhai, with the detail in
  `e.detail`. `ruin::script::event_name` gives a custom event's own name, and `is_event_name` says what `on` takes.
- **Custom controls sample.** `controls.html` in the playground is a mixer of knobs you drag round, scroll or turn
  with the arrow keys, and an emote wheel that lights the slot you point at and says it when you let go: two
  elements the app defines (`controls_demo.rs`), with their own events and `:state()` styles.

**Checkboxes in their line.**

- Breaking: checkboxes and radio buttons are inline by default (`display: inline-flex`), as in browsers:
  `<label><input type="checkbox"> Sound</label>` puts the box and its text on one line. Before, they were blocks, so
  the text dropped to the line below.
- A checkbox's tick or a radio button's dot stays centered when the control is given `display: inline-block` or
  `display: block`. Before, it was drawn against the left edge.

**Profiling in Tracy.** Ruin marks its work for profilers, on the game's own timeline (see docs/profiling.md):

- Each CPU stage (reading a page, styles, layout, text, paint, building and patching draws, uploads, recording and
  presenting a frame) is a zone named "ruin ...", through the `profiling` crate, so Superluminal, puffin, optick and
  `tracing` see them too, and an app's own `profiling::scope!` zones sit beside them. With no profiler on, the
  markers compile to nothing.
- The `tracy` feature adds Tracy's client, a GPU timeline called "ruin" with each pass the renderer times
  (`Renderer::set_gpu_timing`), named as RenderDoc shows them, and a frame mark each time `ruin::window` presents.
  It compiles C++ and listens for a viewer from the start, so leave it out of what ships.
- `cargo xtask tracy examples/map.html` opens Tracy beside a page, fetching the matching viewer (0.14.0, its
  checksum checked) the first time; `--capture file --seconds n` records without a screen.

## 0.192.0

**Screen readers.** Every page has an accessibility tree, `Document::access_tree(user)`: each element's role
(from its tag and `type`, or a `role` attribute naming one of ARIA's), its name by ARIA's rules (`aria-labelledby`,
`aria-label`, a `<label>`, `alt`, `title`, then its text), description, value, states, range, bounds and the
actions it takes. `role` and 33 `aria-*` attributes are read; `aria-owns`, `aria-relevant` and the rest are warned
as planned, and an unknown role is a warning. `AccessTree::changes` says what differs between two trees and
`Document::access_action` does what a screen reader asks. With the new `access` feature the window speaks the tree
to Narrator, NVDA, VoiceOver and Orca through AccessKit, in both window modes, sending updates only when a frame
changed something; `AccessTree::to_accesskit` gives the updates to a host of your own.

**Accessibility lints.** `ruin check --access` adds what a screen reader or a finger can't use: a control, image
or heading with no name (`access-unnamed`), text under WCAG's 4.5:1 contrast against what's behind it, 3:1 when
large (`access-contrast`), and buttons smaller than 24px a side (`access-target-size`). They're opt-in, so pages
that check clean still do.

**Testing pages.** `ruin::test::Page` opens a page and drives it as a user would (`click`, `type_text`, `press`,
`tab`, `advance` time), finds controls by role and name, label or text, reads their state, and compares the
accessibility tree to a text snapshot. It needs no window or GPU, so it runs in `cargo test`.

**A field inside its label.** A block inside an inline element gets its box. An `<input>` in a `<label>`, as in `<label>Name <input></label>`, had none before: Ruin read it as part of the label's text, so it wasn't laid out, drawn or hit, and no diagnostic said so. The same went for any block-level box (a `div`, a `display: block` element, an absolutely positioned box) inside a `span`, `b`, `a` or other inline element.

- An inline element that holds a block-level box is laid out as a block of its own. The text before the box and the text after it go on lines of their own around it, as a browser splits an inline box around a block inside it. Its inline borders, padding and background are drawn around the whole block, not around each line.
- Fields, checkboxes and radio buttons are blocks in Ruin unless styled otherwise, so one in a label goes on a line of its own. `display: inline-flex` on it puts it on the text's line, where browsers have it.

**The playground on a phone.** The [web playground](https://azazel-labs.github.io/Ruin/) fits a phone's screen:
its header is one row (the sample menu and More, which holds the other controls), the drawing starts alone until
code is shown, and the page no longer lays out wider than the screen. 30 samples reflow to the width they're given
with media and container queries, among them the dashboard, store, character sheet, settings, music player,
journal, leaderboard and heroes: columns stack, grids lose tracks, side panels move above or below.

- **Play as** picks which player the page's mouse, touch and keyboard drive on a sample made for several players
  (the split-screen stash search and the players lobby); each player keeps their own focus, hover and keyboard.
  **Ruin keyboard** no longer switches the keyboards a sample gives its players itself, so split-screen players
  keep their own on-screen keyboards whatever it's set to.
- The split-screen sample stacks its four views on a phone, each as wide as the screen.
- A tab put away lets go of held keys, buttons, fingers and pads; shown again, Ruin draws its frame again, as a
  browser may clear a canvas it put away. When the browser takes the GPU device away (a phone's may, with a tab
  put away a while), Ruin finds it as it draws and loads afresh on a new device.

**Drawing the map.** The map sample's grid costs less to draw: its fill no longer shades every tile its lines
cross, a big stroke's pieces are cut to where it covers, and a stroke's straight runs between crossings draw as
plain fills (the map's path fragments go from 34K to 15K). Pages with `backdrop-filter` and looping masks, the
map at rest and the clips page among them, redraw only what changed in a window instead of the whole frame every
vsync. Zooming the map is still slow.

**Ruin runs no scripting language, so it favors none.** Script blocks go to the runtimes a host registers, in the
language a game already has.

- Breaking: the `rhai` feature is gone. The Rhai runtime that 0.191.0 built in is now a sample, `examples/rhai` (crate
  `ruin-rhai`, a workspace of its own, not published): copy it, or depend on it by path, and register it with
  `scripts.register(&["text/rhai"], ruin_rhai::Rhai::new())`. It works as before and has a counter page to run.
  Rhai, smartstring and their dependencies are no longer in Ruin's dependency tree, and the `.as_str()` that
  smartstring's `Add` for `String` called for is no longer needed.
- **A window runs its page's scripts.** `window::Options::scripts` takes a `ScriptSetup` that registers runtimes;
  the window then starts the page's blocks on its first frame, gives them each frame's events and ticks, reloads a
  block when its `src` file changes and, when the page reopens, moves the blocks' state to it. Problems are printed.
- `<script>` is a supported element (it was a planned one, and a warning).
- `Document::attr` reads an element's attribute by name.

**C# bindings.** Ruin's C API has C# bindings, `crates/ruin-capi/bindings/csharp`. `cargo run -p ruin-capi-gen`
writes `Ruin.g.cs` beside `ruin.h`, and the check that fails on a stale header fails on stale bindings too. The
generated file holds every function as a `DllImport`, the structs in their C layout, an enum for each typed group
of constants (`RuinStatus`, `RuinDamage`, ...) and the struct sizes Rust asserts. `Ruin.cs` adds a `Document`
class over a safe handle, with UTF-8 strings, errors as `RuinException`, input, the event log and the CPU
renderer. The bindings build for .NET Standard 2.1 and .NET 8, and C# 9, so Unity can compile them.

- A .NET test drives the library through the bindings: a click read back as an activation, Unicode text, typing,
  the CPU renderer, an effect painted through C# callbacks, the render core's passes, and every export and struct
  size checked against Rust. CI runs it.
- New sample: `examples/unity`, a Unity package whose `RuinOverlay` component shows a Ruin page over any scene.
  It passes on the mouse, touches, keys, text, copy and paste, and gamepads, says whether the page took the input,
  raises the page's events, and draws with the CPU renderer into a texture only when the page changes. It hasn't
  been run in Unity yet, and its README says so; the GPU path, IME composition and the on-screen keyboard on
  phones are next.

**A stable line on crates.io.** From this release, main's releases are GitHub's only, as often as ever, and
crates.io gets a minor release once a month, whose notes say how to upgrade from the one before, with fix-only
patches between from its `stable/X.Y` branch. 0.191.0 is the newest on crates.io until the first of them, early
in January. RELEASING.md has the steps, and `scripts/upgrading.py` drafts a month's upgrade notes from the
`- Breaking:` lines since the last.

## 0.191.0

**Script blocks in any language.** A page can carry `<script type="...">` blocks in whatever language the host
registers a runtime for; Ruin runs none itself. `ruin::script` (feature `script`, no dependencies) finds a page's
blocks, reads their code inline or from `src`, gives the frame's events to the listeners they add, bubbling up
from each event's element, and runs a tick each frame. Blocks reload live, keeping their state: from a `src` file
that changed (`Scripts::poll_files`), from code a host's own watcher pushes (`Scripts::reload`), or when the page
itself reopens (`Scripts::reopen`). New code the runtime refuses changes nothing: the old code keeps running and
the error is a problem with its line.

- **Rhai.** Feature `rhai` adds `ruin::script::Rhai`, a runtime for `text/rhai`. Blocks find elements, set text,
  attributes and classes, handle events with closures, run code each frame and print, and keep a `state` map across
  reloads. `Rhai::set_max_operations` gives code that isn't trusted a budget. It adds Rhai 1.27 and its
  dependencies, all MIT or Apache-2.0 but smartstring, which is MPL-2.0.
- **State in a game's own saves.** `Scripts::save_all` and `Scripts::restore_all` hand every block's state to the
  host and back, by block. Ruin keeps script state only in memory and never writes it anywhere.
- With feature `rhai` on, Rhai's string type adds an `Add` for `String`, so `string + &other_string` may need
  `other_string.as_str()` in code built with it.

## 0.190.0

Flex layout matches Chrome on every flex case of the conformance suite, 2800 of 2800, and grid on 2392 of 2400.
Before, 2736 flex and 2364 grid cases matched. 92 more cases pass and none fewer. The 8 grid cases left come from
two pages that build their track lists in JavaScript, which Ruin doesn't run. Unit tests cover the same layouts
with the CSS written out.

- A flex container sized to its content (absolutely positioned, floated, or shrink-to-fit) is as wide or tall as
  its items' content, not their flex bases. A `flex-basis: 0` item that grows no longer shrinks the container to
  nothing. Negative margins are counted as they are, not clamped. When the content is wider than the space it has,
  the container shrinks no further than its items' min-content size.
- A wrapping column flex container with an auto height and a `max-height` wraps its items at that max height.
- A percentage `row-gap` or `column-gap` is zero when the container's size on that axis isn't definite.
- Text in a flex or grid item aligned with `align-items: baseline` lines up by its first line's baseline. Before,
  it lined up by the bottom of its box.
- Columns are sized a second time for grid items whose height is a percentage of their row, for example a square
  item with `height: 100%; aspect-ratio: 1`. A grid sized to its content gets as wide as those items. Before, such
  columns came out as narrow as if the items had no height.

## 0.189.0

**On-screen keyboard layouts.** `Document::set_keyboard_layout(user, layout)` picks how each player's on-screen
keyboard lays out its letters, and `ruin-keyboard` carries the layout's name as `data-layout`. The regional
layouts are QWERTY (the default), AZERTY, QWERTZ, Spanish, Nordic, Danish, Norwegian, Dvorak, Colemak, Russian and
Greek. Two grids are made for a pad, which types one key at a time: `abc`, a to z then 0 to 9 in rows of six as TV
apps lay them out, and `dpad`, which keeps the letters that follow one another in English beside one another and
starts on `e`, at about 3.2 presses a character against 4.3 for `abc` and 4.9 for QWERTY. Shift capitalizes every
alphabet. `ruin view` and `ruin record` take `--keyboard-layout NAME`.

- Each keyboard stays inside the view that clips its field, so split-screen players' keyboards open in their own
  quarter of the screen, above the field when there's no room below.
- `ruin record` scripts drive several players at once: `player N` starts a player's own steps, `pad south` presses
  a pad button, and `spell "iron"` walks the player's keyboard with the d-pad and presses each key.
- New example and README clip: four split-screen players search their stashes at once, each with their own pad
  and keyboard (`examples/splitscreen.html`).

## 0.188.0

Block layout matches Chrome on every block case of the conformance suite: 1156 of 1156, up from 1120. 58 more
cases pass across the suite, flex and grid among them, and none fewer.

- Margins that collapse through a box with a fixed height, or through an empty one, count toward its parent's
  height when the parent is sized to its content (an absolutely positioned box, a float, a shrink-to-fit box).
  The parent came out short by those margins before.
- A `height: 0` box with text in it is not collapsed through: its line keeps the margins above and below it apart.
- Percentage side margins count as zero toward a shrink-to-fit width, as browsers have them, instead of resolving
  against the viewport. They resolve against the width found.
- The conformance runner measures each box from its offset parent, as the pages were measured in Chrome, so pages
  with a `position: static` box between an element and its containing block compare the right boxes.

## 0.187.0

Faster drawing on the GPU and the CPU. Pixels match 0.186.0's within rounding.

GPU:

- Svg `clipPath` rects, circles and ellipses clip exactly instead of through masks, and a clip path that is one
  rect clips the way rounded corners do. Big path masks are cut around the corners of the rounded clips they sit
  in, so the pieces between the corners test no clip: goat-garden draws 36% faster, loader 7%, clips 4%.
- Clips that are scaled or flipped along the axes, and not turned, hold the draws inside their sides and clear of
  their corners, so those draws test no clip: title-screen draws 17% faster, map and vector-images 14%.
- Fills and gradients in boxes rounded to circles draw the octagon around the circle, and their corners aren't
  shaded: music draws 8% faster, hud 1.5%.

CPU renderer:

- Gradient fills set up their line, center and stops once per fill, and pixels inside the box and every clip skip
  coverage and clip tests.
- Blurs take only the taps inside the page, run on all threads when they're big, and don't clear a page-sized
  layer each time. A drop shadow blurs only its source's alpha when nothing mixes its color in, so a page of drop
  shadows renders in about a third of the time.
- A box-shadow skips the pixels its box covers whole.

## 0.186.0

More of CSS, across ten areas, each with smoke-test tiles:

- **Multi-column layout.** `columns`, `column-count` and `column-width` lay a block's content out in columns,
  balanced or filled in order with `column-fill: auto`. `column-rule` draws a line down each gap, `column-span:
  all` sets a child across every column, and text and blocks break between columns as `break-before`,
  `break-after`, `break-inside`, `orphans` and `widows` say. Content that doesn't fit a box of a set height goes
  on in more columns past its side. Text in columns is hit-tested and selected where it's drawn.
- **Text spacing and wrapping.** `text-wrap-style: balance` and `pretty`, `text-wrap` and `text-wrap-mode`,
  `white-space-collapse` (with `white-space` as their shorthand), `tab-size` with real tab stops, `text-indent`
  (with `each-line`), `word-spacing`, `text-align: justify` with `text-align-last` and `text-justify`, and
  `hyphens` with `hyphenate-character`: a line broken at a soft hyphen ends in a hyphen. `line-break: anywhere`
  breaks between any two characters. Intrinsic sizes count indents, spacing, tabs and hyphens.
- **Text trimming.** `text-box`, `text-box-trim` and `text-box-edge` trim a block's first and last lines to
  their text's edges instead of the line box, so a button's padding measures from its label's capitals to its
  baseline. Ruin's own `ink` edge trims to the glyphs actually drawn on each line.
- **Text decoration.** `text-underline-offset`, `text-underline-position` and `text-decoration-skip-ink` (gaps
  where glyphs cross underlines and overlines, cut from the glyph outlines), `text-emphasis` and its longhands
  (marks over or under each character, upright beside vertical text) and `caret-color`. At `auto`, an underline
  thicker than the font's grows down from the font's underline position, as CSS has it.
- **Backgrounds.** `background-clip` (border, padding or content box, or only through the element's `text`),
  `background-origin`, `background-position-x` and `-y`, `background-attachment: fixed` and `local` (scrolling
  patches only those boxes), and `background-blend-mode` in all sixteen modes on CPU and GPU alike.
  `box-decoration-break` is reported as unsupported, with why.
- **Motion paths.** `offset-path` (`path()`, `ray()`, `circle()`, `ellipse()`, `inset()`, `polygon()` and a
  `<coord-box>`), `offset-distance`, `offset-rotate`, `offset-anchor`, `offset-position` and `offset` move and
  turn a box along a path, after `translate`, `rotate` and `scale` and before `transform`. `offset-distance` and
  `offset-rotate` transition and animate by repainting, without restyle or layout. `transform-box` picks the box
  transforms are of, for boxes and svg shapes.
- **Scroll-driven animations.** `animation-timeline` plays keyframes along scrolling with `scroll()`, `view()`
  and named timelines from `scroll-timeline`, `view-timeline` and `timeline-scope`; `animation-range` plays over
  part of a timeline, including view timelines' named ranges. Scrolling costs no restyle. `animation-composition:
  add` and `accumulate` combine keyframes with the element's own value, and the `animation` shorthand resets the
  timeline and range.
- **Selectors.** `:empty`, `:scope`, `:any-link`, `:link`, `:visited`, `:defined`, `:dir()`, and form states:
  `:required`, `:optional`, `:read-only`, `:read-write`, `:default`, `:indeterminate`, `:valid`, `:invalid`,
  `:user-valid`, `:user-invalid`, `:in-range` and `:out-of-range`, checked against required, email and URL
  syntax, min, max, step and minlength. `Document::set_target` drives `:target` and
  `Document::set_indeterminate` drives `:indeterminate`, with C `ruin_document_set_target` and
  `ruin_document_set_indeterminate`.
- **Math functions.** `round()` with its strategies, `mod()`, `rem()`, `abs()`, `sign()`, `sin()`, `cos()`,
  `tan()`, `asin()`, `acos()`, `atan()`, `atan2()`, `pow()`, `sqrt()`, `hypot()`, `log()`, `exp()` and
  `progress()`, with `e`, `pi`, `infinity` and `NaN`. Math works on angles and times, so `rotate: calc(1turn / 8)`
  and `transition-duration: calc(1s / 4)` work, and `opacity` takes `calc()`. `sibling-index()` and
  `sibling-count()` give an element's place among its siblings and follow as children are added, removed or
  moved. `random()` is reported as planned.
- **Media, color and environment.** The media features `color`, `color-index`, `monochrome`, `color-gamut`,
  `dynamic-range`, `grid`, `overflow-block`, `overflow-inline`, `update`, `scripting`, `prefers-contrast`,
  `forced-colors`, `display-mode` and `device-width`/`-height`/`-aspect-ratio` (hosts set the screen with
  `Document::set_media_screen`; `RuinMediaPreferences` gains `contrast` and `forced_colors`). `color-scheme`
  and `light-dark()`, `contrast-color()`, `alpha()`, and `env()` with the safe-area, keyboard and title bar
  variables a host sets with `Document::set_env_variables`. `accent-color` tints checkboxes, radios and sliders.
  `print-color-adjust` and `forced-color-adjust` are parsed and inherited.
- **Image scaling.** `image-rendering: crisp-edges` never blends, at any size, and `pixelated` draws each
  image pixel as a square of whole screen pixels, blended only where two squares meet. `object-fit` takes
  `scale-down` with `contain` or `cover` in either order; `cover scale-down` draws at most at the image's own size.

Each feature's differences from browsers are in design.md's Status and the compatibility report. Properties every
major browser ships went from 73% supported to 88%.

Masks:

- `mask-size`, `mask-position`, `mask-repeat`, `mask-origin`, `mask-clip`, `mask-mode` and `mask-composite`, and
  the full `mask` shorthand, place and size a mask's one layer.
- Masked-out parts of an element or svg shape, and what a box's `clip-path` cuts away, no longer take hovers and
  clicks.

GPU debugging and timing:

- GPU debuggers such as RenderDoc, PIX and Nsight show every frame's GPU work in named, nested blocks: the frame
  (`ruin frame N (WxH)`), its uploads, each render pass by target and kind (layer, mask, filter, blur, canvas,
  backdrop copy) with its size and place, each backdrop with its copy and filter passes, and each composited
  layer, image, effect and canvas. Textures, pipelines, bind groups and encoders have labels. On Vulkan, start
  with `WGPU_DEBUG=1` so wgpu passes the labels on; on DX12 they're always there. `Renderer::set_debug_name` names
  a renderer's frames, as the inspector's do.
- `Renderer::gpu_frame_time` times more of a frame where the GPU can write timestamps inside encoders: the
  uploads, each backdrop's copy, what a canvas draws, the kept frame's copy, and a 3D view's solids. Each span is
  named as the debugger shows it, and `GpuFrameTime` prints as a table. Hosts ask for the features with
  `ruin::gpu::timing_features(&adapter)`.
- `ruin view --gpu-passes` (`Options::gpu_passes`) prints that table twice a second, and `--fps` adds the GPU's
  time for a frame to the window's title.


## 0.185.1

- Ruin is published to crates.io. 0.185.0 published only ruin-macros: ruin's upload stopped on a ruin-macros
  checksum taken from the copy packed beside it rather than the one on crates.io.

## 0.185.0

**Sprig is now Ruin.** Every crate, type, function, C symbol, environment variable, element and file is renamed to
match: `sprig.h` is `ruin.h`, `SPRIG_OK` is `RUIN_OK`, the command is `ruin`, the plugin is RuinUnreal, and the
components' class and custom property prefix `sp-` is `ru-` (`ru-button`, `--ru-accent`). The library is one crate,
`ruin`, with each stage a module (`ruin::paint`, `ruin::gpu`, `ruin::window`, ...) and its optional parts features;
`ruin-macros` is published beside it, and the CLI is `ruin`'s binary behind the `cli` feature.

Faster GPU drawing, measured as interleaved before/after frame-time ratios on an Intel Arc laptop GPU:

- Opaque boxes from 32 by 32 pixels up hide what's under them, not just those from 128 by 128, and opaque
  gradients and turned or scaled boxes hide what's under them too: loadout and ruby draw 21% faster, heroes 15%,
  players 12%, hero 5%, store and dashboard 5%.
- Shadows and borders skip their clear inside when they're scaled, flipped, turned or slanted, as untransformed
  ones already did: hero draws 9% faster, library 3%.
- Glyph and path masks are trimmed to their ink before they go into the atlas: text-styles and lists draw 7%
  faster, journal and input 6%, map 3%.
- Path programs use 8 pixel tiles, and keep them on paths up to 96 tiles across: map draws 8% faster, molecule
  and orbits 5%, city 4%, library 3.5%, radar 3%.
- Radial gradients that fade out draw only the octagon around their ellipse, and vignettes skip their clear
  middle: achievements draws 2% faster, library and map 1.5%.
- Box shadows sample their blur along the box's longer side, cross it once per sample, and take their weights
  from fixed numbers or a recurrence: a quarter fewer crossings and a third fewer exp on the HUD, closer to the
  true blur, and 2% faster on HUD and journal.
- Gradient-painted path masks under a transform are drawn in pieces too.

Fixes and CPU work:

- A path edge exactly a tile margin past a tile's side counts toward that tile's winding again. Both renderers
  had drawn the few pixels there wrong.
- Renderers after the first in a process reuse the paint and effects shaders it parsed: `Renderer::new` drops
  from about 26 ms to 15 ms.
- Restyling a box no longer walks up past its parent to find the inline elements that fade it.

## 0.184.0

Faster drawing and faster frames, measured on an Intel Arc laptop GPU and by counting the work done:

- Big path masks are drawn only over the tiles they reach, and tiles with nothing in them are skipped. Masks
  under a transform share their tile edges exactly, so filtered masks show no seams. The world map shades 14%
  fewer fragments (4.15M to 3.57M); title-screen, store and dashboard shade a little less too.
- A box that covers the whole view and hides the page's background becomes the frame's clear color instead of a
  full-screen draw. The city map's estimated GPU fill drops 12% (4.00M to 3.52M fragments).
- A new renderer compiles its six pipelines at once, one thread each, so `Renderer::new` takes about 32 ms of CPU
  instead of about 51 ms on Arc over Vulkan (a first
  measurement on a busy machine).
- Hit testing skips the texts and boxes a pointer isn't on before reading their spans or placing their
  transforms, which was most of a hover frame's cost.
- A renderer patch looks over the commands that changed once, not twice (13,498 fewer reads per restyle frame on
  the bench dashboard).
- Relayout reads each text's unwrapped size from its leaf instead of its paragraph (4,500 fewer lookups per
  resize frame on the bench dashboard).

## 0.183.0

- **Vertical writing.** `writing-mode` (`horizontal-tb`, `vertical-rl`, `vertical-lr`, `sideways-rl`,
  `sideways-lr`) lays a box's lines down the page: its blocks stack across from the right or the left, its text
  runs in columns, and a vertical box in a horizontal page (or a horizontal one in a vertical page) is sized as
  CSS sizes orthogonal flows. `text-orientation` stands Chinese, Japanese and Korean characters upright
  (`mixed`), every character (`upright`) or none (`sideways`), and `text-combine-upright: all` fits a run such
  as a two-digit number into one cell. Hit testing and selection follow the turned text.
  `examples/writing-modes.html` shows them together.
- Flow-relative properties (`margin-block-start`, `padding-inline`, `inset-inline-end`, `border-block`,
  `inline-size`, `scroll-padding-block`, the corner radii and the rest) follow the box's `writing-mode` as well
  as its `direction`.
- `overscroll-behavior-inline` and `-block` follow the writing mode: in vertical writing, `-inline` is the y axis.
- Ruby: `<ruby>` with `<rt>` sets half-size annotations over the text before each one (`<rp>` fallback is hidden,
  and `rt`, `rp` and `rb` end themselves), or under it with `ruby-position: under`. Each base and its annotation
  share a column as wide as the wider; `ruby-align` (`start`, `center`, `space-between`, `space-around`) places or
  spreads the text in it, and `ruby-merge: merge` (or `auto`, when an annotation is wider than its base) lays a
  ruby's annotations side by side over all its bases. A ruby sits on its bases' baseline in its line, and
  `display: ruby` and `ruby-text` give any element these boxes. `inter-character` annotations, `rtc` and breaking a
  ruby across lines aren't supported.
- Text after an `inline-block` (or a ruby) moves when the box changes width with a live text change. Before, it
  kept its place until the next fresh frame.
- `image-orientation`: `none` shows a photo as its file stores it, without the turn or flip its EXIF orientation
  records; `from-image`, the default, keeps turning it upright. It's inherited and applies to every image an
  element shows: an `img` (whose natural size turns back with it), backgrounds, border images (sliced as stored)
  and list markers. The deprecated `<angle> || flip` form is a warning. `ruin_image::Image::orientation` says
  how a decoded image was turned, and `Image::as_encoded` gives its pixels as stored.
- SVG markers: `marker-start`, `marker-mid` and `marker-end` (properties, and svg attributes; the `marker`
  shorthand sets all three) put a `marker` element's drawing on the vertices of a `path`, `line`, `polyline` or
  `polygon`. A marker draws in its `markerWidth` by `markerHeight` viewport and `viewBox`, with its `refX`, `refY`
  on the vertex, turned by `orient` (an angle, `auto` along the path, or `auto-start-reverse`) and scaled by the
  stroke's width unless `markerUnits="userSpaceOnUse"`, so arrowheads point where their lines go. `paint-order`
  puts the markers under the fill or stroke, and what a marker draws is hit as its shape.
- CI checks every push with one quick smoke test, a page that puts most of Ruin on screen, drives it and draws it
  on the CPU and GPU; the whole suite runs nightly.

## 0.182.0

- `overscroll-behavior`, with `overscroll-behavior-x`, `-y`, `-inline` and `-block` (`auto`, `contain`, `none`):
  a scroll container at its edge passes what it can't take on to the scroll containers around it and to the
  host (`auto`), or keeps it (`contain`, `none`), along each axis. Wheels and touchpads, touch drags and their
  flings, scroll keys and a gamepad's right stick all stop at it, so a list scrolled to its end no longer moves
  the panel or the page behind it. Ruin draws no bounce or glow at an edge, so `contain` and `none` act alike.

## 0.181.0

- The CSS report and [backlog](docs/css-backlog.md) show what most browsers ship, not only what all of them do: a feature at least three of Chrome, Edge, Firefox and Safari have counts as **most**, and the backlog names the browser that lacks it. The backlog opens with every gap most browsers ship, module by module, and the report gets a "Gaps most browsers ship" button and a coverage view for them. Vendor-prefixed spellings (`-webkit-`, `-moz-` and the like) are left out of coverage, the gap lists and the backlog, since each has a standard spelling of its own; the report's full list still has them.

## 0.180.0

- Font features: `font-feature-settings`, `font-kerning`, and `font-variant` with its `-ligatures`, `-caps`,
  `-position`, `-east-asian` and `-alternates` (`historical-forms`) longhands turn the font's OpenType features
  on and off in HTML and svg text, and `font` takes `small-caps`. Settings apply last, over the variants, and a
  font without a requested feature keeps its default glyphs: small caps and sub/superscripts aren't synthesized.
  Named alternates such as `stylistic()` warn until `@font-feature-values` lands.

## 0.179.0

- Scroll snapping: `scroll-snap-type`, `scroll-snap-align`, `scroll-snap-stop`, `scroll-padding` and
  `scroll-margin` (with their longhands and logical forms) make a scroll container come to rest where its items
  line up. Keys, a scrollbar's page, `scroll_by` and `scroll_to` land on a snap position at once; a wheel, a
  touchpad or a stick snaps once it's been still a moment; a touch fling glides to the position it would have
  reached, and a slow release to the nearest; a dropped thumb snaps where it's let go. `scroll-snap-stop: always`
  can't be passed, and `proximity` snaps only near a position.

## 0.178.0

- `vector-effect: non-scaling-stroke` (a property, and an svg attribute) strokes a shape's outline on the page:
  its width and dashes stay as they say however the svg's viewBox or the shape's `transform` scales it, a
  gradient on it stays where it was, and it's hit where it's drawn.

## 0.177.0

- `paint-order` (a property, and an svg attribute) draws a shape's or svg text's stroke under its fill, and HTML
  text's `-webkit-text-stroke` under its glyphs: `paint-order: stroke` gives outlined text that keeps its letters'
  full shape.

## 0.176.0

- An svg shape's geometry is CSS: `cx`, `cy` and `r` of a circle, `rx` and `ry` of an ellipse or a rect's corners,
  and `x` and `y` of a rect or a nested svg. Rules set them over the attributes (`circle:hover { r: 12px }`), and
  they transition and animate, moving and sizing the shape and where it's hit.
- `ruin spec` lists `@font-face` among the at-rules.

## 0.175.0

- `@font-face` rules bring a page's own fonts: TrueType, OpenType and WOFF2 files by `url()`, with `font-family`, `font-weight` (a weight, or a range a variable font draws across), `font-style`, `unicode-range` and `font-display`. `Document::open` reads them beside the page; hosts that keep files elsewhere use `load_fonts_with`, or `wanted_fonts` and `load_font` (`ruin_document_load_font` in C), and the browser component asks for them as `Font` requests. A rule's files are tried in order, and a rule none of whose files loads is a `missing-font` error. Text in a face still loading is drawn in the next font of its `font-family`.
- A family's faces with `unicode-range`s each draw only their characters, newest first, so a font split into script subsets draws whole.
- `Document::add_font` and `ruin_document_add_font` take WOFF2 files too.

## 0.174.0

- Hit testing finds the shapes inside an svg where they're drawn: `hit_test`, hover and clicks land on the topmost shape whose fill (by its fill rule) or stroke (its width, joins, caps and dashes) is under the pointer, through transforms, clip paths and nested viewports, and on the `svg` itself where none is. A shape with `pointer-events: none` lets the one under it be hit, and what a `use` draws is hit as the `use`. Before, the whole `svg` was hit as one box.
- The world map sample picks zones by their outlines through Ruin's hit test, in place of its own point-in-shape code.

## 0.173.0

- Big SVG shapes filled with a gradient, and big shapes whose outline is too ragged to split into a few rectangles, now skip the parts of the screen they don't touch instead of running their path program over their whole bounding box. Zooming into the world map sample does about a third less GPU work.

## 0.172.0

- 3D views redraw fast while their camera moves. A stroke that fades where solids hide it was tested against every solid in the view, at hundreds of points along each of its lines. Now each line is tested only against the solids that can come between it and the eye. In the city sample, panning took 70ms a frame on the CPU and now takes under 1ms, with the same pixels.
- `ruin render --overdraw` and `ruin capture` count the edges that paths' fragments read, the work each path fragment does on the GPU.

## 0.171.0

- **3D scene nodes take input.** A view with a scene sends its pointer events to the node under the pointer, as `EventKind::Scene { node, event }` events after the page's own: `SceneEvent::Press`, `Drag`, `Release`, `Click` (a press let go without a drag), `ContextMenu` and `Wheel`. A drag and its release go to the node the press was on, and nodes `pointer-events: none` leaves out aren't hit. Apps no longer pick on a release and track drags themselves: the planet sample lost its own picking code.
- **Nodes have hovered and pressed looks.** `Scene::set_state_style` and `set_state_property` (`NodeState::Hover`, `NodeState::Active`) set values that show while a pointer is on a node, or on a node in it, and while it's pressed, between the overrides and the node's own values. `scene!` writes them `hover:stroke = "white"` and `active:opacity = 0.8`, checked as it compiles.
- **Handlers on scene nodes.** With `Ui`, `on_scene_click`, `on_scene_event`, `on_scene_hover` and `on_scene` put handlers on nodes, and an event goes up the node's groups to them before it goes up the page from the view. `scene! { ui, doc, view; .. }` writes them as `ui!` does: `on:press = |doc, e| ..` and the other pointer events, `on:hover = |doc, over| ..`, and `=> handler` after a node for its click.
- **From C,** scene events are `RUIN_EVENT_SCENE`, with `scene_node` and `scene_event` (`RUIN_SCENE_PRESS` and the rest) added to `RuinEvent`, which makes it 88 bytes. `ruin_scene_set_property` takes a layer (`RUIN_SCENE_OWN`, `RUIN_SCENE_OVERRIDES`, `RUIN_SCENE_HOVER`, `RUIN_SCENE_ACTIVE`) in place of its `overrides` flag, and `ruin_scene_states` says whether a node is hovered or pressed. `RUIN_ABI_VERSION` is 19.

## 0.170.0

- **`ui!` calls components of the app's own.** A function given the `Ui`, the page, the parent and its arguments, returning the element its children go into, is called by its path (`parts::card("Quests", gold)`) or by its bare name once it's listed after the values (`[gold] use [card]`), with children and a `=> handler` as an element takes them. A name that's neither a widget, an element nor a listed component is still a compile error, with the nearest name. The quest board sample builds its rows with one.
- **`ui!` handles more than activation.** `on:press`, `on:release`, `on:drag`, `on:key`, `on:text`, `on:focus`, `on:edit`, `on:submit`, `on:contextmenu`, `on:wheel` and the drag-and-drop events run a handler for the events that come to an element or up to it from inside (`Ui::on_event`, `On`), and `on:hover = |doc, over| ..` is told when the pointer comes and goes (`Ui::on_hover`). A misspelled event is a compile error.
- **`ui!` writes style declarations.** `style:margin = "0 auto"` is checked as it compiles, as `css!` checks a sheet; `style:width = percent(share.get())` follows its value with the property still checked. `px`, `percent`, `em`, `rem`, `vw`, `vh` and `deg` write CSS lengths from Rust.
- **`scene!` writes a 3D view's scene as a tree,** as `ui!` writes a page: a shape by its name, classes after a dot, its arguments, then its properties by their CSS names (`sphere.moon([0.0; 3], World(0.5), fill = "var(--moon)", name = "Io")`), with what it holds in braces, `name @` to keep a node's handle, and `for`, `if` and `let` between nodes. A value written as text is checked as the app compiles, by the parser the scene itself reads it with; a shape or property that doesn't exist, or the wrong number of arguments, is a compile error naming the nearest. The planet sample builds its scene with it.

## 0.169.0

- **3D views can show a scene.** `Document::scene3d_mut(view)` gives a view a scene: a tree of nodes the app builds once and changes where something changed, instead of drawing every frame. A node is a group or one of `draw3d`'s shapes, placed by its own transform (a move, a turn and a scale) inside its group's, with a name and classes to find it by. How it looks is its properties, named and written as CSS writes them (`fill`, `stroke`, `stroke-width`, `stroke-dasharray`, `stroke-linecap`, `stroke-linejoin`, `hidden-line-opacity`, `opacity`, `visibility`, `pointer-events`), with `var()` reading the view element's custom properties, so a page's theme colors its scene. Each property comes from the node's overrides, its own values, its named material, then its group. `pick_scene3d` says which node a click hit, and `pin3d_to` pins a label to a node so it follows it. The C API has the same as `ruin_scene_*`.
- **The planet sample is built on a scene.** `examples/orbits.html` builds its planet, moons, rings and orbits once and only moves each moon's group and turns the meridians each frame; a test checks it draws the same frames it drew before. Its planet's color and the picked moon's gold come from the page's CSS.
- **The 3D design note says where 3D stops.** docs/scene3d.md plans meshes with custom UVs and loading glTF models for 3D maps, and lists what Ruin's 3D will not grow into: shadows, PBR, custom shaders, post effects, skinning and physics.

## 0.168.0

- **The world map sample is an MMO's world map.** `examples/map.html` with `examples/rust/map_demo.rs` is now the map of Aldermere, a continent of ten zones that the app paints into SVG: forests, fields, fens, dunes, mountains, snow, a cinder coast and isles, each zone's border shared with its neighbors, rivers, roads and fog over what the player hasn't explored. Each zone is named with its level range, colored by how hard it is at the player's level; hovering one lights it and shows a card with how much of it has been explored, its quests and its dungeon. A click or the wheel opens a zone, which zooms to fill the window, shades the rest and shows its villages, inn, vendor, graveyard and quest givers; a right click, a click on the sea or the breadcrumb goes back out. Flight paths, dungeons, the capital and the party are pinned on the map with cards, the quest log lights a quest's area on hover and opens its zone on a click, filters hide each kind, and the footer shows the player's and the cursor's coordinates.

## 0.167.0

- **The city sample is a game's map screen.** `examples/city.html` with `examples/rust/city_demo.rs` is now a full-screen map of Saltmere seen from above at a slant: districts named on the ground, a coast with shallows, icons for story beats, safehouses, shops, services, travel and sights with cards on hover, and a player arrow. A click on an icon or on a street sets a waypoint, and a route is drawn along the streets to it with its distance and drive time; a right click clears it. Drag to pan, and the wheel or the + and − buttons zoom toward the pointer; the legend hides and shows each kind of place. In the playground as City and in the README.
- **A wheel event for what doesn't scroll.** A wheel turned over something that doesn't scroll by it (a map, a 3D view, a canvas) now sends a `Wheel` event to the element under the pointer with its position and its delta, so a page can zoom with it. From C it's `RUIN_EVENT_WHEEL`, with `dx` and `dy` added to `RuinEvent`, which makes it 72 bytes: `RUIN_ABI_VERSION` is 18.
- **Big shapes cost the GPU far less.** A big shape in one color (the ground of a map, as big as the screen) was covered from its edges over its whole rectangle, at every pixel of it. It's now drawn in pieces: the tiles its edges reach still read its edges, the tiles it covers whole are plain fills, which also hide what's under them, and the tiles it doesn't reach aren't drawn. Pieces split their pixels exactly, so the frame is the same; a camera that glides over the shape patches its pieces in place. The city sample shades 14.8 million fragments a frame at 2560x1440 instead of 21.9 million, its shapes 5.7 million instead of 14.7.
- **3D solids shade only where they are.** The image a 3D view's spheres, capsules and blocks are drawn into covered the whole view; it now covers only the part they can reach, in 32 pixel steps so it keeps its size while they move. With rounded panels now hiding what's under them too, the molecule sample shades 7.2 million fragments a frame at 2560x1440, down from 11.3 million.
- **Rounded opaque boxes hide what's under them.** A big opaque fill with rounded corners now counts as covering the part of it inside its corners, so what's drawn under that (a page's background under a panel) is left out, as it was for square ones.

## 0.166.0

- **Fixed a crash in the glyph atlas.** After a big page grew the glyph atlas, opening a smaller page started it again smaller; if that page then filled it, letting the least recently used pages go looked through glyph tables kept from the bigger atlas and panicked with an index out of bounds. It now looks only through the tables in use.

## 0.165.0

- **Blocks and gable roofs in 3D views.** `d.block(center, [w, h, d])` draws a box lit flat face by face by the view's light, `.along(across, up)` turns it, and `.taper(share)` narrows its top down to a ridge, so a tapered block on a box is a house's roof. Opaque blocks are drawn with depth with the spheres and capsules, on the CPU and the GPU alike, hide the lines behind them, and pick; a translucent one is its faces in sight. From C it's `ruin_view3d_block`. See the guide's [3D views](docs/guide.md#3d-views).
- **A city map sample.** `examples/city.html` with `examples/rust/city_demo.rs` lays out Saltmere, an original port city of towers, warehouses, houses under red roofs, a river park and a lighthouse whose beam sweeps the bay, with boats and cars moving. Drag to turn it; a click on a building or a district in the list flies the camera there and tells its story. It's in the playground as City and in the README.

## 0.164.0

- **Arrow keys go back the way they came.** An arrow that's the opposite of the last one takes the focus back where that one came from, as a console's menus do: down from a key onto the on-screen keyboard's wide space bar and up again lands on the key you left, not the one over the bar's middle, and a walk across a menu retraces itself. Each user remembers eight moves; any other focus change forgets them, and a move whose element has gone or is no longer that way goes to the nearest as before. See [docs/input.md](docs/input.md).

## 0.163.0

- **Anchor positioning, step 4: scrolling and `position-visibility`.** A tooltip or menu whose anchor is in a scroll container it isn't in now follows the anchor as it scrolls, without laying anything out again: a tag beside a list item stays beside it. `position-visibility` hides the box when its anchor is gone (`anchors-valid`), scrolled out of sight (`anchors-visible`, the default) or when it fits nowhere it's tried (`no-overflow`); `always` keeps it. A hidden box draws nothing and isn't hit. Only boxes whose overflow isn't visible count as hiding the anchor. See [docs/anchor.md](docs/anchor.md).
- **Tooltips and menus sample.** `anchors.html`, in the playground's game screens and the README, is an inventory whose item tooltips and menus open beside their slots and flip at every edge and corner, beside a quest log whose tracked quest keeps its tag as it scrolls.
- **A crash when one popup replaced another.** Moving the pointer from one item to the next, when each shows a positioned tooltip whose containing block is the page, could crash the next update: the new tooltip took the old one's place among the page's top-level boxes, and the display list was patched as if it were the same box. It is drawn again now.
- **Escaped anchor names.** `anchor-name`, `position-anchor`, `anchor-scope`, `anchor()` and `@position-try` refused a name written with a CSS escape, such as `\2d -menu` for `--menu`; they read the name it spells now.

## 0.162.0

- **3D views that change every frame make no new GPU memory.** A 3D view drawn on the GPU draws into the texture it drew into two frames before, with the depth texture and buffers it used then, instead of making new ones each frame and destroying the old. A GPU test checks that a view drawn into old textures shows the new frame, the same as a fresh renderer's. `node scripts/web-gpu-memory.mjs` also waits now until each sample's memory stops changing before it counts.

## 0.161.0

- **Anchor positioning, step 3: fallbacks.** A positioned box that doesn't fit where it's put can try other places, the first that fits winning. `position-try-fallbacks: flip-block` moves a tooltip from under its button to over it near the bottom of the screen; `flip-inline` swaps left and right, `flip-start` swaps the axes, and they combine. An option can be another `position-area` (`position-try-fallbacks: top, left`) or a named `@position-try` rule with its own insets, margins, sizes, alignment, anchor and area. `position-try-order: most-width` or `most-height` (and the logical `most-inline-size` and `most-block-size`) tries the roomiest first, and `position-try` sets both. Anchor functions move with the insets they're in. If nothing fits, the box keeps its own place. See [docs/anchor.md](docs/anchor.md).
- **GPU memory no longer piles up in the browser.** A 3D view drawn on the GPU made new textures and buffers for each frame it changed, and in a browser a texture that's only dropped stays on the GPU until the garbage collector runs: the playground's molecule sample left the GPU process holding over 6 GB, which stayed after leaving it. The renderer now destroys every texture and buffer it lets go of (3D view images, layer textures, grown buffers, replaced atlases, staging) once no frame can still use it, and when it's dropped. After the molecule, the playground holds about 170 MB. `Renderer::gpu_memory` says what a renderer holds.
- **A new page starts small.** `forget_glyphs`, which a host calls when it opens another page, now also takes the atlases and buffers back to their starting sizes, so one big page doesn't keep its memory for every page after it. A GPU test goes from the HUD through the radar, the map and a 3D view and back, and checks the HUD then holds the same memory and asks the same work of the GPU as the first time; `node scripts/web-gpu-memory.mjs` checks the same in the browser playground, locally.

## 0.160.0

- **Anchor positioning, step 2.** `position-area` puts a positioned box in a cell of the 3×3 grid around its anchor, which becomes its containing block: `position-area: bottom` sets a tooltip under its button and centers it there, and `position-area: right span-bottom` starts a menu beside the button and lets it run down. Physical, logical (`inline-start`, `block-end`, `x-`, `y-`, `self-`) and `span-` keywords work, and an overflowing box is kept inside the original containing block. `justify-self` and `align-self` take `anchor-center`, which centers a box on its anchor. `anchor-scope` keeps anchor names to a subtree, so each list item's tooltip finds its own item's button. `position-try`, for flipping when a side runs out of room, is next; see [docs/anchor.md](docs/anchor.md).
- **Right-to-left pages.** A root element with `direction: rtl` now makes the initial containing block right-to-left, as in browsers, so positioned boxes against it start from the right.
- **`ruin render`, `view` and `capture` run the 3D samples' code.** The radar, molecule, orbits and carousel examples got their scenes from code that only `ruin record` and the playground ran, so the other commands drew their 3D views empty.
- **Web vs native comparison.** `node scripts/web-parity.mjs` builds the web playground, draws every sample in headless Chrome with WebGPU, renders it natively, and compares the two with the GPU parity test's measure, writing both images and a difference for any that differ. It runs locally, not on CI; every sample matches.

## 0.159.0

- **Anchor positioning.** `anchor-name` names a box an anchor, and an absolutely or fixed positioned box places itself against one with `anchor()` in its insets and `anchor-size()` in its sizes, insets and margins, also inside `calc()`, with `position-anchor` as its default anchor: `top: anchor(--menu bottom); left: anchor(--menu left); width: anchor-size(width)` puts a dropdown under its button at the button's width, and it follows the button as the page changes. Anchors are resolved in the pass that places positioned boxes, so there's no second layout. `position-area`, `anchor-scope` and `position-try` come next; see [docs/anchor.md](docs/anchor.md).
- **Arabic and Hebrew everywhere.** Hosts can give pages fallback fonts of their own with `Document::add_fallback_font`, looked in before the platform's and drawn at the text's weight. `ruin` and the web playground give every page Noto Sans Arabic and Noto Sans Hebrew (the web build fetches them the first time a page needs them), so the Both directions sample draws its Arabic on the web, where there are no installed fonts to fall back to, instead of boxes.
- **Backdrop blur on the web.** The WebGPU canvas now allows copies, which `backdrop-filter` needs to read what's under it: the Animated glass sample blurs on the web as it does natively.
- **Achievements sample.** The triangle badge's tip reached past the top of its box, where nothing is painted, so it was cut flat. The triangle now sits in its box in line with the other badges, with an even rim and its skull in its widest part.
- **Playground.** The bar says Ruin and the version it runs, linked to this changelog. Blend modes mix on the web too (they read the backdrop as the glass blur does).

## 0.158.0

- **Depth in 3D views.** Opaque filled spheres and capsules are drawn with depth: each pixel shows the nearest one, sampled four times a pixel, so where two cross or a rod enters a ball they meet along the right line whatever order they were drawn in. The GPU renderer draws them in a depth-tested pass of its own and the CPU traces the same rays; both draw the same. A view's solids are drawn as one image where its first solid was recorded, so lines and text recorded after them are still drawn over them and hidden lines still fade. Translucent ones are drawn in order as before. The Molecule sample no longer pops where bonds pass atoms as it turns. See [docs/depth3d.md](docs/depth3d.md).
- **Popups stay clear of the screen's edges.** Menus, submenus, pickers, context menus and tooltips, in both Rust front ends, open on the other side of what they came from when their side has no room (a submenu opens left of its item at the right edge; a tooltip goes over its button at the bottom), and line up with their header's far edge, or open leftward from the pointer, instead of running off the side. Where both sides have room, a popup opens away from the other open popups. `components::place_popup` now takes the box it opens from, a `PopupSide`, a gap and the boxes to avoid, and returns where it went.

## 0.157.0

- **The conformance report leads with CSS coverage.** It opens on how much of CSS Ruin supports, module by module, then layout conformance against Chrome, then every feature.
- **Library sample.** Long game titles such as TIDEWARDENS shrink to fit inside their card's padding (`text-fit: shrink`) instead of running off its edge.

## 0.156.0

- **Faster turning 3D views.** A 3D view's shapes change every frame it turns, so they're no longer rasterized into atlas masks on the CPU each frame: both renderers cover them from their edges, dashed strokes included. The Orbits, Molecule and Radar samples went from 57 to 96 masks a frame to at most one.
- **`user-select: none` wins over Ruin's defaults.** Ruin makes labels, headings, paragraphs and list items selectable by default, but a page's own `none` now keeps everything inside it unselectable, as in a browser, unless the page says `text`. Game screens such as the Library no longer select their titles when dragged across. The 3D scenes and music player samples are unselectable too.
- **Context menus don't scroll the page.** Showing an element in a `position: fixed` box, such as a context menu's first item when it opens, no longer scrolls the containers around the box, which never moved it. Right-clicking the Gallery's button no longer jumps the page to the top.
- **Character sample.** Hovering a slot shows its own item, not its neighbor's.
- **CSS coverage at a glance.** The conformance report shows how much of each CSS module is supported, as bars of supported, differs, planned and missing, for what every major browser ships or for everything. Pick a module to list its features. A checked-in [CSS backlog](docs/css-backlog.md), generated from the same data, lists every feature still to do, and CI fails when it's stale. The report no longer counts the duplicate `<head>` some test pages have, which Chrome ignores too.
- **Classic scrollbars.** `Document::set_scrollbar_width(width)` lays a page out for scrollbars that take room, as desktop browsers draw them: an `overflow: scroll` box keeps that much room beside its content for its bar, unless `scrollbar-width: none`. Ruin's own scrollbars still overlay the content by default. `overflow: auto` is now told apart from `scroll`; it takes no room (a browser takes it once the content overflows). Conformance lays pages out with Chrome's 15px bars, and layout now matches Chrome in 97.4% of its cases, up from 95.4%.
- **Properties can't quietly slow restyles.** A test holds the computed style's size to a bound, and rare properties go in shared groups.
- **Design note for depth in 3D views** ([docs/depth3d.md](docs/depth3d.md)): solids drawn with per-pixel depth on both renderers, so crossing shapes hide each other correctly in any order, including many views on screen at once.

## 0.155.0

- **`mix-blend-mode`.** All sixteen modes, from `multiply`, `screen` and `overlay` through the dodges and burns, `difference` and `exclusion`, to `hue`, `saturation`, `color` and `luminosity`. An element with one is drawn as a layer and mixed with what's under it, as CSS Compositing says, on the CPU and GPU alike. On the GPU, what's under the layer is copied into a pass of its own and the composite reads both. A blended element mixes with the nearest layer below it or the page: unlike in a browser, a `z-index` or a transform doesn't isolate it (`isolation: isolate` with an opacity below 1 does). Inline elements aren't blended, and `ruin check` says so. `plus-lighter` and `plus-darker` aren't supported yet.
- **Blend modes sample.** The same glowing rings and letters drift over the same sunset in sixteen tiles, one per mode. It's in the playground and the README.

## 0.154.0

- **Hidden lines drawn faded in 3D views.** Filled spheres and capsules now hide the lines behind them: each segment, polyline, ring, arc, grid and arrow stroke drawn after them is split where it goes out of sight, and that part is drawn with 0.3 of its stroke's alpha. `Stroke::hidden(share)` sets the share (0 leaves those parts out, 1 draws them as if in sight), and `view3d::HIDDEN` is the default. The outlines of spheres, capsules and text aren't split. The CPU and GPU renderers draw the same. From C: `ruin_view3d_hidden_lines` and `RUIN_HIDDEN_LINES`.
- **Orbits sample.** A ringed planet with four moons, its grid, rings and orbits fading where they pass behind it, the moons' names set in 3D. A click on a moon follows it in the panel, and buttons switch the hidden lines between faded, left out and drawn whole. It's in the playground and the README.

## 0.153.0

- **Text in 3D views.** `Draw3d::text(at, text, size)` sets text in the view element's font and draws its glyph outlines as a shape in the scene, filled and outlined in the recorder's style, each line centered on its point with the first's baseline through it. It faces the camera (a `Px` size stays the same at any distance, a `World` one shrinks with it), and `.along(across, up)` lays it in a plane, such as the ground. A click anywhere in its box picks it, and it's drawn the same by the CPU and GPU renderers. From C: `ruin_view3d_text`. `View3d::add_with` and `Document::letters3d` record text outside `Document::draw3d`.
- **The radar sample labels its rings.** Range labels and the cardinal points lie on the ground of the scope.

## 0.152.0

- **Lit spheres and capsules in 3D views.** `Draw3d::sphere(center, radius)` and `Draw3d::capsule(a, b, radius)` are solids shaded by one far light, set with `Draw3d::light(toward)`, with a highlight where they face both the light and the eye. A sphere is its exact outline as the camera sees it, filled with a radial gradient over the ellipse it projects to; a capsule is shaded across as a rod. Both are picked inside their outline, and drawn the same by the CPU and GPU renderers. From C: `ruin_view3d_sphere`, `ruin_view3d_capsule` and `ruin_view3d_light`.
- **A molecule viewer sample.** `examples/molecule.html` with `examples/rust/molecule_demo.rs` draws caffeine in a 3D view, its atoms and bonds sorted back to front each frame: drag it round, click an atom to read about it with its name pinned over it, and ease between ball and stick, space filling and sticks. It's in the playground (Molecule) and has a README clip.

## 0.151.0

- **Labels pinned to 3D points.** `Document::pin3d(label, view, point, anchor)` keeps an element on a scene point of a 3D view: each update moves it where the point is seen, whichever way the camera turns, with nothing restyled or laid out. It's markup, styled and hit as any other. The radar sample's callsigns ride over their contacts this way.
- **3D views from C.** `ruin_view3d_set_camera`, then a frame recorded between `ruin_view3d_begin` and `ruin_view3d_end` (segments, polylines, rings, arcs, discs, sectors, grids and arrows, each in the last `ruin_view3d_style`), `ruin_view3d_pick` for what a click hit and `ruin_view3d_pin` for labels. In Rust, `View3d::add` records more shapes after those a view has, and `Document::set_shapes3d` sets them whole.
- **`ruin record` drives the examples' apps.** Recording one of the repository's own `examples/*.html` that comes with a small Rust app (the radar, the hero carousel) runs the app too, as the playground does. The README has a clip of the radar.

## 0.150.0

- **3D views.** An element's content box can have a camera of its own: `Document::set_camera` makes it a 3D view and `Document::draw3d` records what it draws each frame, segments, polylines, polygons, rings, arcs, discs, sectors, grids and arrows, projected exactly onto the page on the CPU and GPU (curves as curves, within 0.05 px). Lengths say what they're measured in: `Px` stays the same on screen, `World` shrinks with distance, `View` is a share of the view's height. What's behind the near plane is cut away, a fill closing along it, so a floor under the camera still draws; a dashed loop's dashes come out whole. `Document::pick3d` says which shape a click hit and `Document::project3d` where a scene point falls in the box. A frame that draws the same repaints nothing. See "3D views" in the guide.
- **Radar sample.** `radar.html` in the playground is a tactical radar game screen: drag the scope to look round it, click a contact there or in the list, or an axis of the gizmo to look along it (`radar_demo.rs`).

## 0.149.0

- **The hero carousel spins by hand.** In the playground, a drag across `carousel-3d.html`'s stage turns the ring under the pointer and lets it go with a throw, settling on the hero in front; picks by card, pip or key turn the short way round. Its Rust is a small app beside the markup (`carousel_demo.rs`). Cards showing their backs no longer lift under the pointer, and the header stays over the ring.
- **Game screens don't select text.** The game samples set `user-select: none`, so dragging across them doesn't select their labels.

## 0.148.6

- **A drag selection no longer flips while the pointer crosses a gap.** Between two paragraphs, the text nearest the pointer could be another column's (a sidebar beside the gap), which turned the selection round until the pointer reached the next paragraph. A drag now keeps to the text of the element under the pointer when it has some.

## 0.148.5

- **Outlined text is outlined once.** `-webkit-text-stroke` stroked every contour of a glyph, and a variable font keeps a glyph's strokes as contours that overlap, so an R, A or P showed boxes and lines inside it where its leg, bar or bowl crossed its stem. Strokes now follow the outline the contours make together (`ruin_text::merged_outline`), and big outlined text is drawn from that outline's own distance field (`ruin_text::stroke_field`), which also clears the faint specks it had.

## 0.148.4

- **Software GPUs draw plain items with the small shader.** A software rasterizer (llvmpipe, Direct3D's WARP) runs every branch of the page's shader for every pixel and switches pipelines for almost nothing, so on a CPU adapter every run of plain fills, glyphs and gradients now takes the plain shader however short it is (`RenderCore::set_plain_run`). Plain runs draw each item's four corners rather than the ten-vertex ring that goes round a border's hollow.
- **`ruin capture` counts the cleared fill as free.** The opaque fill the renderer clears the window to is listed as left out ("cleared to") rather than as the costliest draw, and `WGPU_ADAPTER_NAME` picks the adapter to time on by name (`"basic render"` for WARP).

## 0.148.3

- **A full frame on the GPU shades the window once less.** The fill under everything, an opaque canvas color or a page's background that covers the whole view, was drawn over the window like any box; the window is now cleared to its color instead and the fill left out, the same frame for about half the fragments on a page of small widgets. `RenderCore::root_clear` gives any backend the color and the instance.

## 0.148.2

- **A part of the window drawn again on the GPU draws only what lies inside it.** Each rectangle of a kept frame drawn again used to issue every draw of the page and let the scissor drop the rest; it now issues only the instances whose place meets the rectangle, so hovering a button in a page of 128 draws its 10 instances instead of 1,409. `RenderCore::root_runs_in` gives any backend those runs.

## 0.148.1

- **Pages where many small things change at once no longer pay to work out where.** Finding what to draw again merged every changed rectangle one pair at a time, which took milliseconds when hundreds of labels ticked together, only to draw the whole frame anyway. Many rectangles are now gathered by area of the window first, and the whole frame is chosen as soon as they cover half of it.

## 0.148.0

- **Ruin's windows and the web playground draw again only what changed.** The GPU renderer keeps the frame it drew and copies it into the window, drawing the page again only inside the rectangles where something changed: a counter that ticks, a button hovered, a caret blinking or an animation playing shades a few small pieces instead of the whole window. Builds, scrolling, and anything the renderer can't place (a host's canvas, a backdrop filter, a 3D face) still draw the whole frame. `Renderer::set_retained` turns it on for your own renderer (it needs a backdrop and a target it can copy into), and the render core's `set_root_damage` and `root_damage` give any backend the rectangles. Kept frames match fresh ones pixel for pixel through patches, animations, scrolling and every example.

## 0.147.3

- **3D transforms (`cards-3d.html`) is a playground sample**, on the web too: cards flip in perspective, each face hidden while it is turned away, beside a swaying quest log.

## 0.147.2

- **Text on a 3D card face that turns into view stays crisp on the GPU.** A face hidden while turned away (`backface-visibility: hidden`) that turned back into view kept the text it had while hidden, drawn flat instead of from glyph fields; that frame now builds again, and draws as a fresh one does.

## 0.147.1

- **Right to left (`directions.html`) is a playground sample**, on the web too, like the other pages the README shows clips of.

## 0.147.0

- **CSS animations play on the shapes inside an svg.** `transform`, `opacity` and `stroke-dashoffset` animate and transition on paths, groups and every other shape. A shape's CSS transform takes the place of its `transform` attribute, about a `transform-origin` of `0 0` in its user units unless one is set, as browsers draw them. The clock repaints an svg only while one of its shapes' values moves, and a live frame matches a fresh one.
- **`pathLength`** measures a shape's dashes along it by the length given, so `pathLength="1"` with `stroke-dasharray: 1` and a `stroke-dashoffset` animated from 1 to 0 draws a line on from end to end.
- **New sample: the goat garden.** The Azazel Labs banner, one inline SVG animated by CSS keyframes: stems draw on, leaves unfurl, flowers bloom, and a goat walks in, eats a weed and blinks (`examples/goat-garden.html`, also in the web playground).
- **The design notes list HDR as planned (G23):** floating-point color with emissive values past white, true HDR output where the display has it, and synthetic bloom scaled by the display's headroom where it doesn't.

## 0.146.1

- **Moving or resizing a Ruin window no longer crashes the GPU viewer.** When the surface reported a frame as suboptimal, the viewer configured the surface again while still holding that frame, which wgpu rejects. It now configures it before the next frame is taken.

## 0.146.0

- **The inspector opens in a window of its own beside the page**, so it never covers what it inspects. Picks and outlines still show on the page. Into page docks it in the page and Window sends it back out; `ruin view --inspector-in-page`, or `Options::inspector_window = false`, starts it in the page as before.
- **The inspector's sections are tabs under a toolbar that stays put.** Elements, Properties, Cascade, Events, Motion, Draw and Problems are panels of a dock, stacked as tabs when narrow and side by side from 900 pixels wide, while Pick, Painted, Focus, Widgets only, the problem count and the filter stay above them. Properties shows attributes and computed style as tables, every section says what it waits for while empty, and Ctrl+Tab and Ctrl+Page Down walk the tabs. The panel sizes from any edge, and Expand fills the window with it.

## 0.145.0

- **Docked panels follow per-panel options.** Apps choose what each panel allows with `PanelOptions`: a close button on its tab, floating, auto-hide, moving, reordering, and the groups of stacks it may go in. Refused drops show no hint and change nothing, and `DockLayout::set_locked` freezes the arrangement while tabs still switch and splitters still size. The defaults keep the dock as it was.
- **Panels hide to side tabs.** A stack whose panels may auto-hide gets a pin: unpinned, it collapses to tabs along the dock's nearest side, and a click or a resting pointer slides it out as a flyout.
- **Tabs have a menu.** A right click (or Context Menu, Shift+F10) on a tab offers Close, Close all but this, to the left, to the right, Close all, Float or Dock, Auto-hide or Pin. Apps add items, hide built-in ones, turn the menu off and veto closes; `close_others`, `close_left`, `close_right` and `close_all` do the same from code.
- **Floating dock windows resize from any edge or corner**, with matching cursors.
- **C hosts set all of it with `ruin_ui_dock_with`**: `RuinDockOptions` carries `RUIN_DOCK_*` flags for every panel and for named panels, groups, the layout lock, the tab menu switch, hidden `RUIN_DOCK_ACTION_*` items, and `tab_menu` and `may_close` callbacks.

## 0.144.0

- **Text fields ask for the keyboard they want.** `inputmode`, `type`, `enterkeyhint`, `autocapitalize` and `autocorrect` now reach every keyboard a field can open:
  - **Ruin's on-screen keyboard** (the one a gamepad opens) changes its layout to suit the field: a digit pad for `numeric`, a phone pad with `+ * #`, digits and a point for `decimal`, letters with `@` and `.` for email, and `/` and `.com` for a URL. Its Enter key reads Next, Go, Search, Send or Done and does that. Shift turns on by itself where a name's words start.
  - **System keyboards** get the same hints. The web host sets them on its hidden input, so phones open the matching keyboard. The desktop host passes them to the input method. `Document::input_hints` returns them for an engine's own keyboard: Steam's, a console's, or iOS and Android.
  - **The C API** has `ruin_document_input_hints`. C ABI 17: recompile against the new header.
  - `FieldKind`, `TextInput::kind` and `Action::Done` are removed. Use `TextInputHints` and the Enter key's action instead.
- **examples/input.html has a Keyboards card** with one field for each kind of keyboard.
- **`ruin record --on-screen-keyboard`** records clips in which Ruin's own keyboard opens when a field is clicked.

## 0.143.0

- **The web playground opens with game and app screens.** Two new menu groups:
  - **Game screens:** a title screen around a Lottie animation whose layers carry effects and masks, with backdrop blur, `@property` animation and `linear()` easing; a 3D hero carousel; a store with grid areas, sale badges and countdown rings; a character sheet; and a world map with SVG terrain, pulsing pins and a `:has(:checked)` layer panel.
  - **App screens:** a quest journal (float drop cap, textarea, styled scrollbars, `@layer`, `@supports`, nav routes); a music player (text stroke, an animated equalizer, range sliders); and a server browser built in Rust that lists 250,000 servers in a VirtualList, searched, filtered and sorted as you type.
- **The README's hero and showcase pages draw in the playground**, since its images are now built in.

## 0.142.8

- **Very large SVG shapes draw on the GPU at high pixel ratios.** A shape whose mask would pass a million texels, such as a map's continent or a full-page fog layer at 2x, is now covered from its edges instead of rasterized into the atlas. Before, one frame's big masks could fill the atlas and the GPU renderer dropped the rest without a word, so fog and a minimap's land went missing at 2x. The CPU renderer makes the same choice, so the two still match.
- **The design notes list touch game controls as planned (G22):** virtual sticks, buttons and pads that are modular, resizable and themeable.

## 0.142.7

- **Frosted glass over an unchanged page reuses last frame's blur:** when nothing under the glass changed, the copy and blur passes are skipped and the blur from the previous frame is composited again. Everything feeding the glass is checked first: its records, the passes and layers before it, the clear color, and no images, canvases, effects or clock-driven draws under it. A new GPU test draws every step twice against the CPU. GPU time: hero.html −21%, decoration.html −52%.

## 0.142.6

- **`backdrop-filter` works in windows and on the web:** the window's and the web canvas's surfaces didn't allow copying, so glass on the root pass blurred nothing. Captures and tests draw into copyable textures, which is why it didn't show there. Allowing the copy costs nothing measurable.

## 0.142.5

- **Draws inside clips skip the clip tests on the GPU when every clip holds them whole.** Rounded corners and translated clips count, so pages in fractional or rounded clips, such as docked editors, draw much faster. GPU time against a fixed reference:

  | Scene | Change |
  |---|--:|
  | editor.rs | −44% |
  | gallery.rs | −19% |
  | hud.rs | −11% |
  | stress.html | −6% |

  Frame captures show these draws at clip depth 0, with their clips marked as skipped by the shader.

## 0.142.4

- **Lottie in a moving box keeps playing:** a `<lottie>` whose layers have effects (blur, drop shadow) or masks, inside a box a translate or scale animation moves, held the frame it showed when the box started moving. Boxes that only moved now still redraw their Lottie and SVG content.

## 0.142.3

- **The CPU renderer splits work into better-sized bands on several threads:**
  - A whole page is drawn in bands about four times taller, so each drawing command is walked for far fewer bands.
  - A small change, such as a hovered button, is drawn in bands thin enough for every thread to get about three.
  - The one-thread path is unchanged, and so are the pixels.

  Median frame times from the same runner, head against base:

  | Scene | Before | After | Change |
  |---|--:|--:|--:|
  | Spinners 2x | 1734 µs | 1376 µs | −21% |
  | Hover 2x | 113 µs | 101 µs | −10% |
  | Resize 2x | 4658 µs | 4269 µs | −8% |
  | Spinners 1x | 802 µs | 756 µs | −6% |
  | Hover 1x | 49.7 µs | 49.0 µs | about even |
  | Resize 1x | 1776 µs | 1831 µs | +3% |

## 0.142.2

- **The inspector outlines elements where they're drawn:** a window an app has moved with a translate, as ruin-im's windows are when dragged, is now outlined over the window. Before, it was outlined at the spot where the window was laid out. This applies to the pick's outline, the dashed outline for a pointed outline row, and the position in the details, in `ruin view`, the web playground and C hosts. Picks already found the right element.

## 0.142.1

- **The web playground shows Ruin starting:** until its first frame, the pane shows the WebAssembly download with its size and a progress bar, then "Compiling shaders" while WebGPU builds Ruin's pipelines (or "Starting the CPU renderer" where there's no WebGPU adapter). If Ruin can't start, the pane says why.

## 0.142.0

- **The web playground opens Ruin's inspector:**
  - It's the same panel `ruin view` opens: the page's outline, each element's box, attributes and computed style, and the page's problems. Ruin draws it into a canvas over the drawing, in the worker or in the page, with WebGPU or the CPU.
  - Open it with the toolbar's Inspector button, or Alt+Shift+W anywhere on the page (browsers keep Ctrl+Shift+W on Windows and Linux). Ctrl+Shift+W also works on macOS, and in full screen, where the page asks for the W key.
  - Picking, hovering and editing work as they do natively. The panel stays over the visible part of the pane as it scrolls, and after an edit reloads the page it re-finds the selected element.
  - A markup location it links to is selected in the editor, and a Rust one opens its tab near the line.
  - It adds about 230 KB, compressed, to the WebAssembly.

## 0.141.0

- **The Lottie player follows the Lottie Animation Format 1.0.1 specification:**
  - The parser is built on the spec's schema, and a test walks the schema to measure coverage. Every spec property is read. Everything is drawn except names, a group's property count, and unknown shape types, which get a warning.
  - Keys outside the spec are read as named extensions (effects, text, fonts, glyphs, the repeater transform, text animators). Any other key gets a warning naming it.
  - The spec's defaults are drawn: round caps and joins, and mask mode "i".
  - New: precomposition clips, auto-orient, slots, and warnings for newer spec versions and audio layers.
- **Merge paths:** they add, subtract, intersect or exclude the shapes before them, exactly at any size. A stroke on a merged path gets a warning.
- **Tritone effects** map shadows, midtones and highlights to three colors, on the CPU, the GPU and C backends (C ABI 16).
- **Animated effects:** a tick that changes only a filter's parameters rewrites them in place on the GPU. A filter that can't hold the new values is rebuilt once, with room for the next change.
- **Lottie text:**
  - Text set in the page's fonts is shaped a line at a time, so it's kerned and its ligatures and marks join.
  - Text animators move, turn, scale, fade, recolor, stroke and track the glyphs their range selectors pick. Anchor points, skew, 3D turns, HSB changes, random order, expression selectors and text on a path are reported rather than drawn.
- **Suite against ThorVG:** 65 of 65 cases pass, plus 2 differences that are on purpose.
- **Notices.md** lists the vendored Lottie 1.0.1 schema and the Community Specification License 1.0 it's used under.

## 0.140.1

- **WebGPU in browsers draws again:**
  - 0.140.0's path shader wrote the largest f32 as the decimal `3.40282347e38`, which is just past it. Browser WGSL compilers reject that, so the playground failed to build its pipelines on WebGPU. Native drivers rounded it and were unaffected.
  - The constant is now written exactly, as the hex float `0x1.fffffep+127f`.
  - A new test scans every WGSL file Ruin ships and fails on any decimal float literal outside f32's range.

## 0.140.0

- **SVG paths, Lottie shapes and clip paths stay sharp at any zoom or in perspective:**
  - When a path is magnified or seen in perspective, it's now covered exactly per pixel from its edges, with no atlas mask. Its strokes and clip paths from `path()` or an SVG `clipPath` are covered the same way.
  - Shapes drawn as they are, moved, turned or shrunk still use atlas masks. A mask texel then covers at most one pixel, so these are just as sharp and two to three times cheaper on the GPU.
  - The CPU renderer, the GPU and clip programs all choose the same way, so an incremental frame matches a fresh one.
  - What still falls back to a mask, and is never dropped silently: dashed strokes, shapes too busy for their tiles, clips with more than 8 parts, and cuts past their edges.
- **GPU cost:**
  - Exact paths draw with a pipeline of their own, so the page shader doesn't carry their loops. Pages without paths cost the same as before.
  - Tiles that no edge reaches, and pixels well inside a stroke, skip the edge work.
  - Animated pages upload only the gradient stops a frame adds or changes.
- **C API, ABI 15:** names the path instance kind and the clip path programs.
- **C example:** the build lines link `user32` and `advapi32`, which the screen density lookup needs.
- **Playground:** a hitch is now a frame more than 1.5 times the steady frame interval late, and at least 1.5 times a 60 Hz frame (25 ms). New UI on a near-empty page running at a fast refresh rate no longer counts as hitching.

## 0.139.1

- **Less GPU work on still and scrolling pages:**
  - A still page's frame uploads nothing to the GPU. Setting the renderer's view to the one it already has writes no uniforms.
  - Runs that hold 3D projections or clip paths are now spliced in place when a page scrolls or gains rows, instead of being rebuilt.
  - Lightning's wide, faint halo follows every fourth point of a bolt. The effects page's GPU time drops by about 28%, and the look is the same.
- **Tools and examples:**
  - `ruin capture --gpu-time` times every kind of draw, including effects, canvases and backdrops, so the rows per kind add up to the whole frame.
  - The C example's software renderer draws exact clips: polygons, cuts, ellipses, rounded insets, and parts combined or inverted.
  - The Lumina example draws trimmed pass items, scissored to their rectangles, when it isn't batching textures.

## 0.139.0

- **Hovering costs about a third of what it did on the CPU:**
  - Restyles keep the styles that elements share, so a button that's hovered and then left doesn't build either of its styles again.
  - The cascade looks names up again only when the document has new ones.
  - Elements with `transition: none` skip transition bookkeeping.
  - Hit testing skips working out lengths for boxes that nothing moves.
- **Small changes redraw faster on the CPU renderer:**
  - It keeps count of what kinds of commands a page has, and keeps each group's contents between drawings while nothing in the group moves.
  - A small change inside clips, transforms and opacity is measured on its own, opening only the groups around it, instead of walking every command.
  - It stores the color of an opaque box that nothing draws over, inside borders too, without drawing it.
- **Fix:** when a drawing command is patched into one that draws nothing, such as the start of a group, the CPU renderer now redraws the pixels the old command covered.

Same runner, against 0.138.2, median µs:

| Scene | Update | Render | Frame |
|---|---|---|---|
| Hover 1x | 15.3 → 4.5 | 42 → 34 | 57 → 39 |
| Hover 2x | 18.7 → 5.8 | 72 → 64 | 91 → 74 |
| Resize 1x | same | 1200 → 1080 | 1340 → 1230 |

## 0.138.3

- **The playground's hitch count matches what you see:**
  - A hitch is now a frame presented late: more than 1.5 times the steady time between frames, which means the display showed the previous frame again.
  - Before, a frame counted as a hitch whenever Ruin's own time for it jumped past its usual time. On fast pages, a 2 ms frame at 120 Hz counted, even though it was well inside the 8.3 ms frame.
  - A change in refresh rate is absorbed rather than counted, and the gap after a hidden tab comes back isn't counted either.
  - The count shows only where there's a frame rate, so not for server round trips.

## 0.138.2

- **GPU time drops on pages with soft glows, round shadows and effect lines:**
  - Gradients that fade out before their box's edges, such as soft glows, shade only the box around what they color.
  - A round box's shadow, border or inset shadow leaves the square inside its circle unshaded, not just the band between its corners.
  - Effect lines and lightning shade only as far as they color. A segment's quad no longer reaches twice its width past each end.
- Output is unchanged.

| Page | GPU time change |
|---|---|
| Effects | −32% |
| Achievements | −6% |
| Leaderboard | −7% |
| Library, heroes, HUD | −3 to −4% |

## 0.138.1

- **C hosts can draw an instance that is mostly under opaque panels only where it shows,** as the built-in renderer has since 0.130.1. Use `RUIN_ITEM_TRIMMED`, `ruin_core_pass_items_trimmed` and `ruin_core_pass_trims`.

## 0.138.0

- **`preserve-3d` cut edges are antialiased.** Where planes of a 3D scene pass through each other, the line they cross along is smooth, while a plane's own pieces still meet with no seam. This lifts a limit noted in 0.129.0.
- **A turning 3D scene patches the renderer every frame.** Planes that draw nothing of their own take no place in the commands, so faces that change order keep the same size, and cut clips through projections patch in place.
- **Pages with 3D scenes splice and slide their lists** as other pages do. A scene turning inside a scrolling list redraws in place.
- The C ABI is now 14.

## 0.137.3

- **The CPU renderer keeps no page-sized pixel buffer while everything it draws is drawn in bands,** saving about 16 bytes a pixel: about 33 MB at 1920x1080. The buffer is allocated only when something can't be drawn in bands, such as an isolated layer.

## 0.137.2

- **The CPU renderer writes columns where only the page's background shows straight into the image,** with no per-pixel drawing. Resize is 3–7% faster at 2x and 2.6% faster at 1x.
- **The CPU renderer steps over parts of a path's mask that cover nothing,** four pixels at a time.

On the same runner as 0.136.0, with 0.137.1's threading included, 2x resize is about 11% faster and 1x resize about 14% faster. 2x resize now matches ThorVG 1.1.4, and Ruin draws ahead on spinners, numbers, scrolling and 1x resize. Hover still takes about 2.1–2.3x ThorVG's time.

## 0.137.1

- **The CPU renderer hands work to its threads more cheaply.** Each thread takes the next band until none are left, so a thread slow to start leaves its share to the others. Work split across threads now runs partly on the calling thread, which spins briefly for the rest rather than sleeping. Layout work split across threads gains from this too. On the same runner, 2x hover is about 9–12% faster and spinners 3–16% faster.

## 0.137.0

- **A change inside a `preserve-3d` scene redraws just that scene.** The rest of the page patches as usual. When the redraw has as many commands as before, it is written over the old ones and the renderer patches in place.
- **Hit testing uses the scene as drawn,** with no rebuild per query.
- **Planes that draw nothing of their own,** such as a cube's own box, no longer cut the faces around them. A turning cube now draws whole faces, and on half its steps the renderer patches 452 bytes rather than rebuilding 3992.

## 0.136.2

- **Animated blurs run shrunk too.** Each frame, the GPU picks the passes its blur's current size calls for, so a frosted panel fading in costs no more than a still one.

## 0.136.1

- **Big blurs shrink in two one-way passes and grow back inside the composite that shows them, on the GPU.** The composite has a small fragment shader of its own. A frosted pause menu's GPU time drops by about a fifth on top of 0.130.0's savings (10.9 to 8.5, relative units), with other pages unchanged.

## 0.136.0

- **The CPU renderer is faster on small changes and resizes:**
  - It works out what the first box paints over, and what each clip covers whole, once per drawing, rather than once per piece.
  - Narrow changes draw in taller bands.
  - Box and border edges are covered a row at a time.
  - A small change looks only at the commands near it.

  On the same runner, against 0.135.1:

  | Scene | Change |
  |---|---|
  | Hover | 9–11% faster |
  | Resize | 8–13% faster |
  | Spinners | 3–6% faster |

  Against ThorVG 1.1.4, hover goes from 1.87x to 1.55x ThorVG's time at 1x, and from 2.7x to 2.2x at 2x. Resize at 2x goes from 1.42x to 1.33x. Ruin draws ahead on spinners, numbers, scrolling and 1x resize. Output is bit-identical.

## 0.135.2

- **The CPU renderer's backdrop filters read nothing past the page's edges,** as the GPU's do, whatever the page's background. Frosted glass touching an edge of the window no longer darkens or tints there.

## 0.135.1

- **Feathered Lottie masks fade their edges,** blurred by the feather as After Effects shows them.

## 0.135.0

- **Lottie text layers draw.** They use the glyphs the file carries, or else the page's fonts chosen by family and style, laid out as ThorVG does:
  - Size and tracking apply.
  - Lines break at line breaks, and at spaces where the next word would leave the text box.
  - Lines align to the start, middle or end.
  - A stroke is drawn over the fill unless the file says otherwise.
  - Text that changes over time shows the latest version that has started.
  - A family the page lacks falls back to the default font, with a warning.
- **Not yet drawn, and reported in diagnostics:** text animators, text on a path and justified alignment. Text in the page's fonts isn't kerned and has no ligatures yet.

## 0.134.0

- **Each `<lottie>` element can be controlled while it plays,** from Rust and C:
  - Rust: `Document::pause_lottie`, `play_lottie`, `seek_lottie`, `set_lottie_speed`, `play_lottie_segment` (a stretch of frames), `play_lottie_marker` (a named marker) and `lottie_playback`.
  - C: the matching `ruin_document_lottie_*` functions, plus `ruin_document_load_animation` for an animation the host read itself.

## 0.133.0

- **Lottie image layers draw their images,** whether embedded in the file or loaded from beside it, the same way the page loads images.
- **Lottie layer effects draw, as ThorVG does:** Gaussian blur, drop shadow, fill, tint and stroke. They reuse Ruin's own blur, color matrix and shadow steps. Unsupported options are reported in diagnostics: the stroke effect's hardness, paint style and spacing, and the fill effect's mask, invert and feather.
- **An animated effect keeps its filter while the effect changes nothing,** so a tick repaints just the animation.

## 0.132.1

- **Lottie `loopOut`, `loopIn`, `wiggle` and `time` expressions play, with no script engine.** They cover the cycle, ping-pong, offset and continue loop types. Other expressions are reported as ignored in diagnostics; their properties keep their keyframed values.

## 0.132.0

- **Lottie shape modifiers draw.** These shapes and modifiers were ignored before:
  - Rounded star and polygon points, and the partial point of a star whose point count isn't whole.
  - Round corners, which curve the sharp corners of the shapes before them and round a sharp rectangle.
  - Pucker and bloat.
  - Zig-zag, with sharp or smooth ridges.
  - Offset paths, which grow or shrink shapes and join their corners as the file asks.
- **Lottie mask expansion,** so a mask can grow past its path or shrink inside it.

## 0.131.0

- **Lottie is checked against ThorVG 1.1.4.** A conformance suite draws one small animation per feature with Ruin and with ThorVG and compares the frames. CI fails when a case that matched stops matching. 59 of its 63 cases now match.
- **Lottie repeaters draw their copies.** Each copy is stepped on by the repeater's transform and faded from its start opacity to its end.
- **Lottie paths marked to run the other way keep their points' order,** as players draw them, so trims along them start where they should.
- **Round stroke joins draw only the wedge outside each turn,** so dashes along a curve keep their butt ends square. This applies to SVG strokes too.

## 0.130.3

- **Inset shadows skip the clear middle of their hole.** More than five blur radii inside the hole, clear of its largest corner, an inset shadow leaves less than 1/512 of its color. Both renderers now draw nothing there, which never moves an 8-bit channel by half a step. On the GPU that middle becomes the ring's hollow, as with borders and outer shadows. A game HUD's GPU time drops by about 9%. The CPU renderer, which blends in floating point, changes by one level in a few pixels.

## 0.130.2

- **Gradients draw with the small plain shader.** Linear, radial and conic gradients that are sampled once per pixel, untransformed and unclipped, now join the plain shader's runs that plain fills and text already use. Repeating linear gradients and gradient tiles with gaps keep the full shader. A game menu's GPU time drops by about a quarter.

## 0.130.1

- **Backgrounds partly under opaque panels are drawn only where they show, on the GPU.** An opaque box now hides what is under the union of later opaque boxes, including panels moved by a translate or inside moved rectangular clips. A mostly covered background is drawn as up to four scissored pieces when that saves at least 128x128 fragments. An editor layout's GPU time drops by about 15%, and a table's by about 8%. C API hosts still receive these draws whole.

## 0.130.0

- **Big blurs run at a half, quarter or eighth of the size on the GPU.** Large `filter: blur()`, `backdrop-filter: blur()` and blurred shadows shrink their source with a proper filter, blur it at the smaller size with a radius scaled to match, and grow it back. The level is chosen so the result matches a full-size blur within 3 levels per channel. A frosted pause menu's GPU time drops by about two thirds, from 33 to 12 (relative units) at 1280x720 and from 66 to 19 at 1920x1080. Small blurs and animated blurs keep the full-size path.

## 0.129.0

- **`transform-style: preserve-3d`: boxes share one 3D space.** This finishes 3D transforms (G19).
  - Planes in a scene are sorted back to front by splitting them against each other, so planes that cross cut cleanly.
  - Each piece still draws directly through its own projection, with no offscreen layer.
  - A plane that crosses the viewer's eye is cut at the near plane, not wrapped.
  - `backface-visibility` and hit testing use the accumulated 3D matrix, and hit testing follows the sorted order.
  - As CSS requires, opacity below 1, filters, clip paths, masks, overflow clips and isolation flatten a box.
  - Two limits remain: cut edges are not antialiased, and any change inside a scene rebuilds the page's commands.
  - `examples/cube-3d.html` shows a spinning cube and two crossing cards.
- **Polygon clip paths can cut by whole pixels,** so two pieces cut apart along the same edge meet with no seam.

## 0.128.1

- **Scrolling on the CPU renderer moves pixels instead of redrawing them.** When a scroller has moved by whole pixels and everything else that changed moves with it exactly, the CPU renderer shifts the drawn rows, in parallel bands, and draws only the strips that come into view. A scaled transform, rounded or fractional clips, a see-through or changing background under the scroller, or content that changes on its own falls back to an ordinary redraw. Scroll frames on the cloud bench drop from 207 to 29 µs, about a tenth of ThorVG's time.

## 0.128.0

- **The CPU renderer skips what opaque boxes hide.** A box drawn later hides what is under it when it is a solid fill, fully opaque, at least 256 px, and not faded, layered, filtered or shaded per pixel. Commands and whole groups that sit entirely under such a box are not drawn, and partly hidden fills and borders skip the hidden part of each row. Rounded clips and see-through boxes hide nothing. Pixels are identical to drawing everything.

## 0.127.1

- **The CPU renderer does less work per band.** A rectangular clip's fully covered area is worked out once when the clip opens, not on every row. A run of one color is converted to 8 bits once instead of pixel by pixel. The commands that draw in a band are found once for all of that band's pieces. On the cloud bench, numbers, resize and spinners frames take 11–16% less time.

## 0.127.0

- **The CPU renderer is 4–60x faster, with identical pixels.** It is what draws every window without a GPU, so this is what those machines see. It fills the fully covered middle of every box at once and works out box edges once per box instead of every row; converts pixels to 8 bits several at a time; draws big pages and changes in bands of rows on several threads (`cpu::Renderer::set_jobs`) and small changes in cache-sized pieces; and skips clearing what the page's background covers whole. On the cloud bench it now beats ThorVG's CPU engine on the numbers, scroll and spinners scenes (0.4–0.8x its time) and is within about 1.05–1.3x on resize and 2x on hover; before, it took 6–33x as long.

## 0.126.1

- Long runs of plain fills and one-color text draw with a small shader of their own, which shades up to 2.5x faster per pixel on integrated GPUs than the full paint shader: dashboard pages draw about a fifth faster on the GPU, stacked translucent panels nearly 3x. Runs switch only when they shade enough pixels to pay for the switch. C embedders: regenerate the shader with the header (the ABI is unchanged).

## 0.126.0

- Borders and box shadows no longer shade the inside they leave untouched: they draw as a ring around it. A big panel's border or shadow costs only its edge, cutting GPU time by 30–50% on pages of bordered panels (gallery and table at 2x on an Intel Arc iGPU: about half). Frame stats, capture fragment counts and the overdraw map count the ring. C embedders: instance ranges can draw `RUIN_RING_VERTICES` vertices from `RUIN_RING_FIRST_VERTEX` to get the rings; four vertices from 0 still draw the whole quad. Regenerate the shader with the header (the ABI is unchanged).

## 0.125.2

- `ruin capture --gpu-time` holds still while the GPU's clock changes: each run draws a fixed reference workload in the same submission and reads times against it. It reports what each render pass (labeled with its element), each kind of draw and each top finding really costs. Captures of samples include the app's canvases, layers that read the glyph or path atlas are no longer reported as drawn again every frame, and draws that composite filters, layers or masks say they can't be timed alone. `Renderer::gpu_frame_time` gives a frame's GPU time pass by pass.

## 0.125.1

- `bench/local.py`, and the VS Code task "Ruin: benchmark against everyone on this GPU", time everything the cloud bench compares on your own machine: Ruin's GPU and CPU renderers, Dear ImGui, egui, RmlUi through GL3 on the GPU, and ThorVG's CPU engine. It builds each runner (RmlUi with CMake; ThorVG with Meson, installed into `bench/results/meson-venv` when missing) and writes `bench/results/<time>/summary.md`, led by one table of every library's completed frames per scene. `--smoke` checks everything draws, without timings. The runners take `--local` for these runs.

## 0.125.0

- `opacity` works on inline elements, such as a `span` in a paragraph, still or animated by transitions and keyframes (the animation plays on the GPU from the clock). It fades the element's text, underlines, shadows, outlines, backgrounds and borders on every line it spans, and the inline elements and inline-blocks inside it. Each draw is faded on its own, as for a box without `isolation: isolate`.
- `ruin check` warns when an inline element sets something it can't use: a transform, a width or height, `aspect-ratio`, a filter or backdrop filter, an effect, a clip path or mask, `isolation: isolate`, or `position: relative` insets. Each warning suggests `display: inline-block`. The Unreal demo's blurred word is an inline-block now, so its blur draws.

## 0.124.3

- `radial-gradient()` and `repeating-radial-gradient()` accept explicit sizes, such as `circle 120px`, `ellipse 70% 45% at 50% 30%` and `400px 200px at 10px 20px`, with the shape before or after the size, drawn the same on the CPU and GPU. Forms CSS rejects (`circle 50%`, one length for an ellipse, negative radii) are errors. The shader is unchanged.

## 0.124.2

- The features that did nothing are removed: ruin-host's `software` (the CPU renderer is always in) and ruin-ui's `fx` (effects are always in, as `ruin::fx`). A manifest that still names either fails to resolve; drop the name.

## 0.124.1

- **Every window falls back to Ruin's CPU renderer.** The CPU renderer is no longer an optional backend: an app built with `window` alone now draws with it where there's no GPU, or where the only adapter is a CPU standing in for one (WARP on Windows, lavapipe or llvmpipe on Linux), instead of freezing for minutes while the stand-in compiles the paint shader. `Renderer::Gpu` still takes the stand-in, for pages that need canvas nodes or external textures. `window-software` is now a window with only the CPU renderer and no wgpu; ruin-host's `software` feature is kept for older manifests and does nothing.

## 0.124.0

- Restyling a page of thousands of elements is about 17% cheaper: toggling a dark theme on 1,500 cards went from 1.46 to 1.21 ms on CI, about 29% under Dear ImGui's 1.72 ms for the same scene. Node ids compare as one number, and repainting finds recolored and moved elements by walking its lists in step instead of searching them for each element.
- Pages with many running animations paint about 8% faster: each element's running tracks, its transform's included, are found with one search. Moves inside culled scroll windows are checked by walking alongside them, a resize works out each card's coordinate origin once, and forgetting text no longer on the page no longer walks the whole text cache each layout.

## 0.123.2

- Text turned far away in perspective no longer sits in a faint box behind each glyph: distance-field glyphs soften their edges over at least one pixel, however small they're drawn. C embedders: the shared shader changed; regenerate it with the header (the ABI is unchanged).
- The README shows three new clips: a leaderboard whose rows slide to their new places when it's sorted, a game library's cover flow in perspective, and an achievements screen whose badges, cut exactly by clip-path shapes, morph from one shape to the next. The 3D cards clip is recorded again, sharper. Their pages are in `examples/` (`leaderboard.html`, `library.html`, `achievements.html`).

## 0.123.1

- Boxes, rounded corners, borders, rounded clips and clip-path shapes under a 2D transform antialias their edges over one device pixel, as untransformed ones do. An element scaled up used to come out with blurred edges (about four pixels soft at `scale(2)`), and one scaled down came out jagged; turned and skewed elements that were also scaled were off the same way, some edges softer than others. Dotted borders' dots scale their antialiasing with the transform too. The GPU renderer, the CPU reference and the C example backend all match. C embedders: the shared shader changed; regenerate it with the header (the ABI is unchanged).

## 0.123.0

- Frame capture, so nobody has to wonder why a frame took 10 ms. Every update records its stage times and why it took the paint path it did (patch, splice or rebuild, and what forced a rebuild) in an always-on ring of the last 240 frames, with no allocation per frame; `Document::set_frame_history(false)` turns it off.
- The inspector's new Frame section (Ctrl+Shift+W) captures a frame by value and lists findings ranked by estimated cost, each phrased as the change to make: full rebuilds and their cause, text laid out every frame, heavily overdrawn regions, mostly transparent full-screen gradients, oversized shadows, and layers drawn again and why. What the renderer already skips (clips that cut nothing, draws hidden under opaque boxes, layers kept from the last frame) costs nothing in a capture and isn't reported. A scrubber replays the frame draw by draw, and clicking a pixel lists every draw that shaded it, bottom to top, with its coverage, color and the element and declaration behind it.
- `ruin capture <page|sample|file.ruincap>` does the same from the command line: it saves and reopens captures, writes replay and heat-map images, and with `--gpu-time` reports what each top finding really costs on the GPU, or that it's within noise. `ruin render --overdraw` draws a heat map of how often each pixel is shaded, and `RenderCore::frame_stats` counts what a frame asks of the GPU.
- C hosts can save captures with `ruin_document_capture_next_frame` and `ruin_document_save_frame_capture`.
- `ui!` writes `img`, `input`, `br` and `hr` without an end tag, so pages built with it no longer warn about them.

## 0.122.0

- Gradients with five or more color stops draw from a color strip baked when the page is built, instead of checking every stop at every pixel. Eight-stop skies and six-stop radial glows draw about 15–25% faster with the same colors, hard stops still exact. Recolored and animated gradients rewrite their strip in place, so only it is uploaded.
- Mostly transparent gradients, such as star fields of `radial-gradient` dots in `background-size` tiles, skip their transparent pixels before any shape or clip work: such star layers draw in under half the time.
- C embedders: render ABI 12 adds `RUIN_GRADIENT_RAMP`; rebuild with the new header and shader together.

## 0.121.0

- A window can draw an app's own canvases under its UI: give a painter for a `<canvas>` in `Options::canvases` and it records its own GPU pass between Ruin's, or paints with the software backend. `ruin render`, `record`, `view` and the playground pass sample canvases through too.
- The HUD sample now draws its game world (sky, stars, moon, mountains, floor, rift, embers and vignette) in one shader pass under the UI, as a game would, and keeps only the real HUD in the page. At 2x on an integrated GPU its frame drops from about 29 ms to about 10 ms. The README's HUD clip is re-recorded with it.

## 0.120.0

- Offscreen layers (projected, filtered, isolated and masked content) are kept from frame to frame and drawn again only when something they draw changes, so a static projected floor under a live HUD no longer costs a redraw every frame. Patches that rewrite a buffer only redraw the layers whose part of it really differs. It takes no memory beyond what `set_layer_budget` already allows. Hosts can ask `RenderCore::passes_changed` and `targets_changed` which layers need drawing. With 0.119.1 and 0.119.2, the HUD sample's GPU frame at 2x is about 35% shorter on an integrated GPU.

## 0.119.2

- What a big opaque box covers (a solid fill or opaque gradient drawn later in the same pass) is no longer drawn under it. It shows again as soon as the box moves, animates or turns translucent. Engine hosts get this through `RenderCore::draw_items` and `ruin_core_pass_items`.

## 0.119.1

- Clips that can't cut anything, such as whole-pixel `overflow: hidden` boxes around content that fits inside them, are skipped when drawing. A HUD nested in three such clips draws about 4 ms faster at 2x on an integrated GPU, and pages look exactly the same. Content that moves out of such a clip turns it back on.

## 0.119.0

- Boxes turned in 3D and seen in perspective (`perspective` with `rotateX`/`rotateY` and friends) now draw directly through their projection, sharp at every depth, instead of being drawn flat to a layer and then warped. Tilted cards cost 20–30% less on the GPU and stay crisp up close. C embedders: render ABI 11 adds perspective transform records; rebuild with the new header and shader together.

## 0.118.0

- Adding or removing children in ordinary containers, such as lines in a feed or log, now redraws only the container that changed instead of rebuilding the whole page's drawing. Boxes that drew nothing before are placed in exact paint order, and text that comes out in a different number of commands redraws its own box. The HUD sample re-uploads its whole drawing 28 times in 12 seconds instead of 66, and a splice frame uploads about 40% less than a full one.

## 0.117.2

- Renderers that draw frames from a mirrored copy of the drawing no longer leave stale content after a splice, for example in a scrolled list. That covers the C API's frames, the host's pipeline thread, the software renderer and the inspector. A splice now carries what changed in place as well as what was cut and added.

## 0.117.1

- The headless device (`headless_device`, used by `ruin render --gpu` and tests) is one device per process, and `headless_renderer(format)` hands out renderers on it that share one compile of the paint shader per format. That compile takes many seconds on FXC and software Direct3D, so tests and tools that make renderer after renderer no longer pay it each time. A process that compiles the paint shader many times gets a one-time warning pointing at `Renderer::sibling`. Renderers aren't matched up by device behind the scenes: wgpu tells devices apart only within one instance, so a device from another instance would be handed pipelines it can't draw with.

## 0.117.0

- The web playground runs Ruin in a Web Worker that owns the canvas, so style, layout, paint and drawing (WebGPU, or the CPU fallback) all happen off the page's thread. The status line shows which mode is running, e.g. "WebGPU · worker". Browsers that can't give a worker a canvas run Ruin in the page as before, and `?main-thread` forces that mode.
- The page sends input and small edits to Ruin as compact messages: set text, set or toggle a class, set a style property, insert markup, remove a node. Nodes are named by `#id` or by a handle Ruin hands back. A new Gameplay sample drives its page from JavaScript this way.
- The playground's GPU time is measured on the worker's own WebGPU device and shows in both modes.
- Moving the keyboard from a Ruin text field to something else on the page no longer pulls it back. Returning to the canvas puts it back in the field.

## 0.116.0

- The playground's status line shows how long the GPU takes to draw a frame on WebGPU (`gpu X ms`), next to layout and draw, which are CPU time. It's measured with timestamp queries, from the start of the frame's first render pass to the end of its last. Browsers without timestamp queries show `gpu latency` instead: the time from submitting a frame until the GPU says it's done. The HUD sample's Performance panel shows the same GPU time, averaged since the panel last updated.
- Native hosts can time frames on the GPU too: `Renderer::set_gpu_timing` turns timestamp queries on where the adapter has them, and `Renderer::gpu_time` gives the newest frame's time. The time is read back without waiting for the GPU.

## 0.115.1

- Boxes that appear from nothing, such as damage numbers, hit markers and other faded-in elements, are drawn into the frame as it is instead of rebuilding the whole drawing, also when they're positioned absolutely, lifted by `z-index` or beside empty elements. Animated HUDs that pop elements in and out have fewer frame-time spikes: the HUD sample's whole rebuilds fall from 63 to 42 in 12 seconds.

## 0.115.0

- Clip paths made of basic shapes (`ellipse()`, `circle()`, `inset()` and `polygon()`, on boxes or svg elements), and svg viewport and mask-region clips, are worked out exactly for each pixel, on the GPU and in the CPU renderer alike. They stay sharp at any zoom, pixel ratio or rotation, take no room in the mask atlas, and are updated in place when they change. Up to 8 parts and polygons of up to 16 edges combine by union, subtract, intersect and difference, inverted or faded, as masks do. `path()`, svg `clipPath` children and Lottie masks still draw from atlas masks.

## 0.114.1

- The playground's Hide code button gives the drawing the whole width, to try a sample's UI rather than read its markup, and a link with `?hide-code` opens the playground that way. Full screen shows the drawing alone on the whole screen.

## 0.114.0

- Busy animated HUDs draw much faster. Boxes that come and go with their own fade, clip or transform, such as damage numbers and kill feed lines, are spliced into the renderer instead of every GPU buffer being rebuilt, and this still works while transitions move other transforms.
- Text that outgrows the room it was drawn with is redrawn in its place, and gradients whose stops didn't change keep them, so those patches no longer rebuild every buffer either.
- Laying out a box with thousands of positioned children no longer looks through all of them to place each one.
- Together these cut the HUD x16 bench frame from 4.1 to 2.7 ms on CI, with upload 41% and layout 67% faster.

## 0.113.4

- A page laid out to grow to fit (`auto_height`, as the web playground and `ruin render --size 800xauto` do) keeps the viewport's height for its initial containing block, as a browser's window does: `html, body { height: 100% }`, full-screen layouts and boxes positioned with `inset: 0` fill the pane instead of collapsing to nothing. The page itself still grows to fit taller content, and a short page is as tall as its content as before. The HUD sample now draws in the web playground, where it was a blank pane.
- A clip path bigger than the atlas of masks can grow to, such as one across a wide page at a high pixel ratio or under a small `set_atlas_budget`, draws from a mask kept at a lower resolution, softer at its edges, instead of being left out with everything it clips.

## 0.113.3

- In immediate mode, a field that opens for editing (a drag number typed into, a picker's search box) has the focus and its text selected on the frame it appears, instead of one frame later. The same goes for focus moved by keys in list boxes and tree views, and for focus going back to a menu's button as it closes.

## 0.113.2

- Inside `navkeys="dpad"`, Left and Right turn a checkbox off and on, as a pad's settings switch does, and keep the focus on it. Before, they moved the focus off the checkbox to whatever was beside it.
- The HUD example's pause menu now runs on the built-in pad navigation (`navkeys="dpad"`, with `nav-up` and `nav-down` routes between the tabs and their panes) instead of about a hundred lines of its own key handling. The keys work the same: Up and Down walk the rows, Left and Right adjust them, and the tabs switch as the focus reaches them.

## 0.113.1

- The README's settings clip shows the subtitles growing and shrinking smoothly when their size changes, now that `font-size` animates.

## 0.113.0

- Style sheets parse faster and with about a third fewer allocations: each at-rule's block is found once, rules share one scratch list for their declarations, selectors are built in place, short integers skip the float parser and property names are found by hash. A 540 KB application sheet parses about 23% faster.
- Documents that use the same big style sheet (2 KB or more, such as an app's sheet linked from every panel) share one parse of it. Each still gets its own sheet, names, source and diagnostics, the same as parsing it alone, so opening 30 panels that link one big sheet takes about 62% less time.
- The bench has three new Ruin-only scenes for big sheets: `parse-sheet` (the parse alone), `parse-frame` (a panel's first frame) and `parse-many` (30 panels).
- API: `parse_sheet_shared` and `SharedSheet` are new in `ruin::style`, and `Atoms::adopt`, `Atoms::names` and `AtomMap` in `ruin::dom`. `Rule::declarations` is now an `Arc<[Declaration]>`.

## 0.112.1

- Taking an element out of a page without a `<body>` (its elements directly in the document) left its drawing on screen when nothing else moved, such as an absolutely positioned box; elements added there were missed the same way. The layout is now made again for them.

## 0.112.0

- Touch adjustment: a touch that lands on nothing tappable, just beside a small button, link, field, checkbox label, select option or element with a `tabindex` or `draggable`, presses the nearest one its contact covers, as browsers do for taps. The area is the size the host reports for the contact, or about 4 mm (12 CSS px when the screen's density is unknown), capped at twice that. A touch that lands squarely on something keeps it, and only targets hit testing can reach there count, so covered, clipped and `pointer-events: none` elements are passed over. The press, `:active`, focus, click and a slider's drag go to the adjusted target; scrolling, `touch-action` and gestures go by the real point. Mouse and pen are unchanged.
- `Document::set_touch_adjustment(false)` (C: `ruin_document_set_touch_adjustment`) turns it off. `EventKind::TouchAdjusted` (C: `RUIN_EVENT_TOUCH_ADJUSTED`) records where the touch really was, and the inspector's event history shows it.

## 0.111.0

- Game-style HUDs with thousands of moving parts build and patch their display lists far faster. The HUD sample at its heaviest load (×16) drops from about 6.7 ms to 3.2 ms a frame on CI, with paint about 4× faster; the bench has that scene now (`HUD x16`).
- A box that is only translated, or moved by a transform animation, has just its transform rewritten in the display list.
- A box that gains or loses a transform, a fade's layer or a clip, or fades in from nothing, is drawn again in place instead of the whole list being built again.
- Moving or animating what's inside a fully transparent box patches in place.
- Boxes moved with clips or clip paths inside them (a health bar's track, a shaped body) patch the GPU's records in place instead of uploading the whole page again.
- Pages with many running animations look them up much faster: only for the kinds of property some animation runs, in a compact sorted list, and comparing shared keyframes by identity.

## 0.110.1

- `font-size` transitions and animates. Each frame restyles the element at its size of the time, so lengths in `em`, its text and the sizes its children inherit follow it, and the page lays out again; nothing restyles once it stops. Keyframes take any font size (`2em` is of the parent's, as in CSS), reversing a transition shortens it, and an animation doesn't override `!important`. It runs on the same path as `@property` transitions, so a live frame mid-flight is the frame built from scratch at the same time. `letter-spacing` still doesn't animate, and says so.
- The settings example's subtitles grow and shrink smoothly when you change their size.

## 0.110.0

- Style sheets register custom properties with `@property` (`syntax`, `inherits`, `initial-value`). Registered
  values are computed, have initial values, can stop inheriting, and fall back to the initial or inherited value
  with a diagnostic when invalid at computed-value time. They transition and animate with `transition` and
  `@keyframes`, and every `var()` that reads them follows frame by frame. Unregistered custom properties are as
  fast as before.
- Supported syntaxes are `*`, `<length>`, `<number>`, `<percentage>`, `<length-percentage>`, `<color>`, `<angle>`,
  `<time>`, `<integer>`, `<resolution>` and custom idents, with `|`, `+` and `#`. `<image>`, `<url>`, `<string>`
  and transform syntaxes are reported as unsupported.
- Hosts can register properties with `Document::register_property`.
- New example `examples/property.html` and README clip: cooldown rings, a spinning conic-gradient border, a
  pulsing glow and stat meters, all driven by animated registered properties.

## 0.109.5

- Inside `navkeys="dpad"`, moving the focus up or down into a radio group, from any control, lands on its
  checked button, as Tab enters a group, so Left and Right move the check from where it is.
- New example `examples/settings.html` and README clip: a pad-driven options screen where `navkeys="dpad"` walks
  sliders, radio buttons, a drop-down, switches and a text field, and a preview scene and help box answer each
  setting through `:has()`, with no code.

## 0.109.4

- `navkeys="dpad"`: inside it, a slider, a closed drop-down, a radio button and a one-line text field keep Left and
  Right, and Up and Down move the focus on, as a game pad's d-pad does in a settings menu; with nowhere to go they
  leave the control alone. Enter, a pad's confirm button, toggles a checkbox or radio button. A text area keeps
  its arrows, and outside `navkeys="dpad"` controls take every arrow, as in a browser.

## 0.109.3

- The hero select example draws each hero as an inline-SVG silhouette (a dark fill, a rim in the hero's color,
  glowing eyes and props) under `drop-shadow` filters, faded out with a `mask-image` gradient and cropped by its
  panel until the panel grows. The README clip is re-recorded.

## 0.109.2

- `Document::focus` on an element that a change not yet styled shows (a class taken off a hidden menu, say)
  focuses it at once, as a browser styles the page before it focuses. If the next update leaves it hidden, the
  focus goes back where it was. Before, the focus failed until an update had run, so a menu opened in the same
  frame as a key press couldn't take that key.
- The HUD sample drops its wait-a-frame focus workaround.

## 0.109.1

- New example `examples/heroes.html` and README clip: a hero select screen where hovering a panel transitions
  `flex-grow`, and each panel's name (`cqi` units), stats and lore (`@container`) follow its width while it
  animates. Picking a hero is a radio and `:has()`, with no code.

## 0.109.0

- Layout properties transition and animate: `width`, `height`, `min-`/`max-` sizes, `top`/`right`/`bottom`/`left`
  (`inset`), `margin`, `padding`, `row-gap`/`column-gap` (`gap`), `flex-basis`, `flex-grow` and `flex-shrink`, by
  their own or logical names (`inline-size`, `padding-inline`, …), in `transition` and `@keyframes`. The page lays
  out again each frame they move, so parents and siblings follow, and so do container queries and container
  units: a panel that slides narrower changes its cards' layouts mid-flight.
- Lengths and percentages mix as a linear `calc()`, so a percentage keeps following its container mid-flight.
  `em`, `rem` and viewport units resolve when the value changes. `auto` and other keywords switch halfway, in
  transitions only with `transition-behavior: allow-discrete`. Sizes, padding and gaps don't go below zero on an
  overshooting curve.
- These properties no longer warn `not-animated`. `font-size` and `letter-spacing` still do: they inherit, and
  animating them would restyle all the text below them every frame.
- The squad example's roster folds with a `width` transition, and its README clip shows the cards changing
  layout as it slides.

## 0.108.4

- Positioned boxes with no `z-index` draw in tree order, as in browsers: a `position: relative` box now draws
  over an absolutely positioned sibling that comes before it in the page. Before, an out-of-flow box was always
  drawn after its in-flow siblings, so it covered a relative box (background, border and text) that should be
  over it.

## 0.108.3

- New sample, `hud.rs`, live in the playground (`#hud.rs`) and in `ruin view`: a game's HUD over a CSS
  battlefield that the app writes every frame. It has health, shield and mana bars with damage trails, a boss
  bar with phases and an enrage timer, and eight ability slots with cooldown sweeps. A radar turns with moving
  blips, foes carry nameplates, and damage numbers and crits float up. A kill feed, a combat log in a
  `VirtualList`, a party frame, objectives, a crosshair with hit markers and toasts fill out the screen.
  ×1/×4/×16 buttons raise the load to thousands of elements changed a frame, and a performance panel graphs
  what each frame costs, stage by stage.
- Esc or the Menu button pauses into a settings menu over a backdrop blur: Graphics, Audio and Controls tabs of
  sliders, toggles and dropdowns, walked row by row with the arrow keys or a d-pad, that change the HUD behind
  it live.
- `ruin_web::Page::report_timing` passes the host's measured update and draw times to the page's app, as
  WebAssembly has no clock in `std` for it to read.
- The playground labels non-Rust source tabs read-only and notes apps that ship markup. README clips are encoded
  with libwebp's `minimize_size`, about a fifth smaller where most of the frame moves.

## 0.108.2

- Container units: `cqw`, `cqh`, `cqi`, `cqb`, `cqmin` and `cqmax` are of the nearest query container's content
  box, so `font-size: 6cqi` or `gap: 2cqw` scales with the panel rather than the window. An `inline-size`
  container gives widths only (heights fall back to the viewport, as in CSS), a `size` one gives both, a
  `::before` or `::after` reads its own element, and with no container they're the viewport's. They work in
  `calc()` and `style` attributes too.
- What uses them follows its container as it resizes, in the same frame, live as afresh. A page with no
  container units pays nothing for them.

## 0.108.1

- New example, `examples/squad.html`: a game's squad screen where one unit card takes three layouts, each
  chosen by `@container` from the width of the panel it sits in. Folding the roster (a checkbox and `:has()`)
  turns its cards compact while the mission board's spread into two columns; narrowing the window changes
  each panel's cards at their own widths. The README has a clip of it.

## 0.108.0

- Container queries: `@container [name] (width > 400px) { ... }` styles an element by the size of the container
  around it rather than the window's, so a card, a sidebar or a HUD panel lays itself out for the room it's
  given. `container-type: inline-size | size` makes a box a container (with the size containment of 0.107.2),
  `container-name` names it, and `container: name / type` sets both. Queries take `width`, `height`,
  `inline-size`, `block-size`, `aspect-ratio` and `orientation`, with min/max, ranges and `not`/`and`/`or`, and
  nest in each other and inside style rules. Each is answered by the nearest container with its name whose type
  sizes the axes it reads; a `::before` or `::after` asks its own element.
- Sizes come from layout: when a layout changes what a container answers, what's in it is styled and laid out
  again in the same frame, as many times as containers inside containers need (at most eight), and live updates
  match a fresh frame. A page with no `@container` rules does none of this.
- `style()` and `scroll-state()` queries, comma-separated condition lists and an invalid prelude are reported;
  `cq` units are still the viewport's for now.

## 0.107.2

- `contain` takes `size`, `inline-size` and `strict`: a size-contained box is sized as if it had no content in
  the axes it holds (its given size, else its padding and border, within its minimum and maximum), and its
  content is laid out in that size. A contained flex item or float shrinks to its padding and an automatic
  height collapses under `contain: size`, as in browsers. It was an unsupported value before; this is the
  layout container queries are built on.

## 0.107.1

- New example, `examples/loadout.html`: a game's loadout screen where `:has(input:checked)` styles each card,
  a counter of the checked cards and the Equip button, every color is `oklch()` or made from one with
  `color-mix()` and relative colors, and the rules nest. The README has a clip of it.

## 0.107.0

- `:has()` styles an element by what's inside or after it: `.card:has(> img)`, `form:has(input:checked)`,
  `li:has(+ li.active)`, `.panel:has(.error) .submit`. It takes relative selector lists starting with a
  descendant relation, `>`, `+` or `~`, is strict like `:not()`, and counts its most specific argument. A nested
  `:has()` or a pseudo-element inside one is an error, as Selectors 4 has it.
- Live documents keep it right: a class, ID, attribute, state or checked change, or an element added, moved or
  removed, restyles the anchors that could see it and what their selectors style from them, and the frame
  matches a fresh one. `@supports selector(:has(...))` is true now.

## 0.106.0

- Colors take CSS Color 4 and 5's syntax: `hwb()`, `lab()`, `lch()`, `oklab()`, `oklch()`, `color()` in the
  predefined spaces (`srgb-linear`, `display-p3`, `rec2020`, `xyz` and the rest), `color-mix()` in any of those
  spaces with hue interpolation, and relative colors (`oklch(from var(--brand) calc(l + 0.1) c h)`). Each is
  converted to sRGB once as it's parsed, gamut mapped as CSS Color 4 maps it, so painting costs nothing more.
- `rgb()` and `hsl()` take the modern space-separated form with `none` and calc channels, through the same parser.
- The compatibility audit lists CSS nesting (`&`), which shipped in 0.105.0.

## 0.105.0 — CSS nesting

- Style rules nest as CSS nesting writes them:
  `.card { color: red; &:hover { ... } .title { ... } > img { ... } @media (width < 600px) { ... } }`. `&` is the
  parent's selectors, as `:is()` with its specificity; a selector without `&` is relative to the parent; and
  `@media`, `@supports` and named `@layer` blocks inside a rule apply to it. Declarations after a nested rule
  stay after it.
- Nesting is flattened as the sheet is read, so a nested sheet restyles as fast as the flat one it stands for,
  and a sheet without nesting isn't touched.
- What can't nest is reported: other at-rules and anonymous `@layer` inside a rule (`invalid-nested-at-rule`),
  rules over 30 deep (`nesting-too-deep`), and selectors that `&` would grow past 4096 tokens
  (`nested-selector-too-long`).

## 0.104.12 — Clip: pointing at rows

- The README's code inspector clip ends by pointing along the filtered outline, each widget outlined on the page,
  dashed, as the pointer reaches its row.

## 0.104.11 — Element state

- The inspector's details say what the picked element is right now, in words: `focused` or `focusable`,
  `hovered`, `disabled`, `hidden` or `not displayed`, `clips`, and `passes the pointer` for
  `pointer-events: none`. `Details::state` holds them.

## 0.104.10 — Follow focus

- The inspector's **Focus** button makes the selection follow the page's keyboard focus: each time focus moves,
  the element it moved to is picked, so Tab and the arrow keys can be watched walking the page. A pick in between
  holds until focus moves again. `Reflector::set_follow_focus` sets it from code.

## 0.104.9 — Pick what's painted

- The inspector's **Painted** button makes picks find what's drawn under the pointer, so labels, badges and
  overlays with `pointer-events: none` can be picked; off, picks find what takes the pointer, as a click would.
  `Reflector::set_pick_painted` sets it from code.
- `Document::painted_at` is `hit_test` counting `pointer-events: none` boxes.
- The inspector's mode buttons wear the theme's button style, and the bar wraps instead of squeezing them.

## 0.104.8 — Point at a row

- Pointing at a row of the inspector's outline outlines its element on the page, dashed in yellow, without picking
  it, so the page can be searched from the tree as well as the tree from the page. `Reflector::pointed` says which
  element that is.

## 0.104.7 — Opens picking

- Ctrl+Shift+W opens the inspector already picking, as a widget reflector does: point at the page to see what's
  under the pointer, click to keep it. Escape stops picking (a second closes the inspector), and **Pick** starts
  it again. In Ruin's window, `ruin record`, the C API, Godot and Unreal alike.
- The README's inspector clips are recorded again to show it.

## 0.104.6 — One inspector input

- Ruin's window routes the inspector's input through `InspectorInput`, the routing engines and the C API use,
  instead of a copy of its own, so the shortcut, presses that cross the panel's edge, picking and Escape behave
  the same everywhere. An input method's text now reaches the panel's fields in the window too.
- `InspectorInput::set_page_offset` tells it how far a host scrolls the page itself, so picks land on what's
  drawn; `InspectorPanel::start_picking` and `Reflector::start_picking` turn Pick on from code.

## 0.104.5 — Widgets only

- On a UI built in code, the inspector's **Widgets only** button shows just the widgets the code built, nested
  as they are in each other, without the elements each is made of; picks then select the widget under the
  pointer, not a label or icon inside it. `Reflector::set_widgets_only` does the same from code.

## 0.104.4 — Inspector clip

- The README has a clip of the inspector over the game editor, which is built in Rust: Pick follows the pointer,
  the outline opens to each widget with the line that built it, and the filter finds what one line built.
- The inspector's outline no longer scrolls sideways (long names are cut instead, so the picked row isn't hidden
  under a scroll bar), and its rows indent a little less.

## 0.104.3 — Open in editor

- Click the inspector's **Built at** line, or the **Authored at** line of markup from a file, to open it in your
  editor at that line and column. Ruin's window runs `RUIN_EDITOR` (`{file}`, `{line}`, `{column}` filled in),
  VS Code's `code -g` when it's unset.
- Hosts of their own take the click with `InspectorPanel::take_open_request` and can open it with
  `ruin::reflector::open_in_editor`; C hosts call `ruin_document_inspector_take_source` after each update.

## 0.104.2 — Outline tree

- The inspector's outline is a tree: each row's arrow closes and opens what's in it, a pick opens the rows it's
  in, and the arrow keys walk it (Left and Right close, open, go out and go in).
- A filter box keeps the rows whose element or code line holds what's typed, with the rows they're in dimmed
  around them. `Reflector::set_open`, `set_filter` and `rows` do the same from code.
- `ruin-widgets` re-exports `tree_key`, `TreeRow` and `TreeMove` for trees of your own.

## 0.104.1 — Live picking

- The inspector's Pick follows the pointer: whatever is under it is selected, outlined and shown in the outline as
  you move, and the page doesn't see the hover. A click keeps it; Escape stops picking and keeps the last element,
  and a second Escape closes the inspector. `Reflector::hover` and `stop_picking` give hosts of their own the same.

## 0.104.0 — Code sites

- **The widget inspector shows which line of the app's code built each widget**, as it shows where markup
  was authored. The outline puts a widget's file and line beside it; the details say `Built at
  examples/editor.rs:243:16`, say which widget a part (a label, a rail) belongs to, and list the containers
  around it with their lines.
- **Rust records it for you.** Immediate-mode widgets, retained widgets and every item of the `ui!` macro are
  `#[track_caller]`, so a site is where the app called the widget (in `ui!`, the widget's own name), never a
  line inside Ruin, including the parts a widget builds later. `Ui::site` names a site of your own for the
  next immediate-mode widget, and `Document::set_site` and `Document::site` set and read any node's.
- **C passes it**: `RUIN_UI_SITE(ui);` before a widget, or `ruin_ui_site(ui, RUIN_HERE)`, gives the file,
  line and function; C++20's `ruin_site()` uses `std::source_location` and adds the column.
  `ruin_document_set_site` and `ruin_document_site` set and read any node's site. A widget built from C
  without one records none, rather than the binding's line in Rust.
- Pages that never set a site pay nothing for them; a site is kept once however many nodes it built, and
  copies keep their original's.

## 0.103.8 — A floating inspector

- **The widget inspector floats as a window.** Drag its title bar off the right edge, or press Float, and it
  becomes a window over the page with a title bar to move it by and a corner to size it by, kept where its bar
  can be grabbed when the screen shrinks; Dock puts it back. A Close button closes it as Ctrl+Shift+W does. It
  works the same in Ruin's window, in `ruin record` and through the C API, and hosts can read and set where
  it is with `InspectorPanel::place` and `set_place`.
- The README's inspector clip is recorded over the README's poster instead of the reflowing cards: docked,
  then torn off into a window, sized, moved and docked again.
- The panel's title and hint can no longer be selected by dragging them.

## 0.103.7 — A new README

- **The README is a short showcase**: badges (CI, the latest release, the playground, how many layouts match
  Chrome, the performance history, Rust, C, Godot, Unreal, the web and the license), what Ruin is in a few
  lines, the clips, the three ways to write a UI, how it goes into an engine, this release's numbers against Dear
  ImGui and egui (losses included), and a link to the compatibility report instead of a list of what's
  supported. Everything else it held (the Rust API, immediate mode, widgets, binding, effects, embedding from C,
  the development tools, conformance and benchmarks) moves unchanged to [docs/guide.md](docs/guide.md).
- The Pages site publishes `conform/badge.json`, the README's live count of layouts that match Chrome.

## 0.103.6 — Browser availability in the compatibility report

- **The compatibility report says whether every major browser ships each feature**, from the web-features
  project's Baseline data (3.50.0, pinned and checked like the W3C catalog): widely available, newly available
  or limited, with the first Chrome, Edge, Firefox and Safari versions and a link to webstatus.dev. A new filter
  and a "Gaps browsers all ship" button list what Ruin is missing that the web already has everywhere, and the
  summary counts them. `scripts/update-css-baseline.py` updates the data.

## 0.103.5 — `text-fit: shrink box`

- **Text can wrap again at the one size that fits its box**, with Ruin's own `box` mode: `text-fit: shrink box`
  (or `grow box`, with an optional limit) searches for the largest single font size at which the text, wrapped
  at that size, fits both its width and its box's height. A paragraph of tips translated into German shrinks
  until every word is shown instead of being cut off. Inline boxes keep their size, and text with inline boxes
  is fitted to its width alone. CSS has no such mode; design.md's Status says how it works.
- The text-fit example and README clip add a long tip under each menu: cut off on the left, fitted on the right.

## 0.103.4 — `text-fit`

- **Text can grow or shrink to fit its width** with `text-fit` (CSS Text 5's draft): `grow` or `shrink`, then
  `consistent` (every line by the same factor, the default), `per-line` (each line on its own, the last kept) or
  `per-line-all`, and an optional limit, so `text-fit: shrink 50%` never goes below half the font size. A label
  translated into a longer language stays on its button instead of ending in `…`. Inline boxes keep their size;
  a `normal` or unitless line height scales with the text, a length doesn't. Fitting is off beside floats, and
  limits out of range are a warning. design.md's Status lists where it differs from the draft.
- A new example and README clip, `text-fit.html`, shows a pause menu in English and German with and without it.
  The layout and dashboard clips are re-recorded with `line-clamp` and tabular figures.

## 0.103.3 — `line-clamp`

- **A block can keep just its first lines** with `line-clamp: 3` (or `-webkit-line-clamp`). It's as tall as the
  lines it keeps, and the last ends in `…` when more were cut, after its last letter if there's room or cutting
  into it if not. Unlike in browsers, it needs no `display: -webkit-box`, which is now a warning saying so. The
  flex cards example clamps its descriptions to two lines.
- The README's ellipses and dashes, written garbled in an earlier edit, read properly again.

## 0.103.2 — `font-variant-numeric`

- **Figures can be tabular, lining or old-style, and fractions, ordinals or slashed zeros**, with
  `font-variant-numeric`. It turns on the font's OpenType features for just the text it applies to, so a
  counter, clock or table column set in `tabular-nums` keeps every digit the same width and stops shifting as
  it changes. A font without a feature draws its usual figures, as browsers do. The grid dashboard example's
  numbers now use it.

## 0.103.1 — `translate`, `rotate` and `scale`

- The individual transform properties: `translate` (up to three lengths), `rotate` (an angle, about `x`, `y`, `z` or
  any axis) and `scale` (up to three factors). They apply in that order before `transform`, draw and hit test as
  one transform with it, and transition and animate in keyframes (together with `transform`, as design.md's
  Status says).

## 0.103.0 — Logical properties

- The logical box properties: `margin-block`/`-inline`, `padding-block`/`-inline`, `inset-block`/`-inline` and their
  `-start`/`-end` sides, `border-block`/`-inline` with their sides and `-width`/`-style`/`-color`, the four
  `border-*-*-radius` corners, and `inline-size`, `block-size` with their `min-`/`max-` forms. Block sides are top and
  bottom; inline sides are left and right, swapped by `direction: rtl`, which applies before them. Changing a box's
  direction moves them like a fresh frame. Writing modes other than horizontal aren't laid out (design.md's Status).
- The default style sheet indents lists with `padding-inline-start` and `dd` with `margin-inline-start`, as browsers
  do, so right-to-left lists indent on the right with no extra rule.
- `examples/directions.html`: a messages app that turns into Arabic, right to left, from one checkbox and one style
  sheet. The README shows it.

## 0.102.1 — `order`, and a live dashboard clip

- Flex and grid items take `order`: lower first, equals in document order, for flex lines (`row-reverse` too) and
  grid auto-placement. Changing it lays the container out again. Items still paint in document order (design.md's
  Status).
- `examples/grid-dashboard.html` goes from four columns to two at a tablet's width and one at a phone's, with its
  chart moved first by `order`, and its bars move like live data. The README shows it reflowing.

## 0.102.0 — 3D transforms

- `transform` takes `translateZ`, `translate3d`, `scaleZ`, `scale3d`, `rotateX`, `rotateY`, `rotateZ`,
  `rotate3d`, `perspective()` and `matrix3d()`, and boxes take `perspective`, `perspective-origin` and
  `backface-visibility`. A box turned off the page draws as it would flat and lands where the projection puts each
  pixel, on the CPU and the GPU alike, with its corners where Chrome puts them; hit testing and element geometry go
  back through the same projection.
- 3D transforms transition and animate with keyframes; a card flipping with `backface-visibility: hidden` hides
  each face as it turns away.
- Each box is flattened into its parent (`transform-style: flat`); `preserve-3d` is still planned. See design.md's
  Status for the limits.
- `examples/cards-3d.html` flips a hand of game cards beside a turned quest panel, and the README shows it.

## 0.101.7 — Clean glass clip, record to any folder

- The backdrop-filter example now slides its glass over hard-edged stripes and labels, so only what's behind the
  glass softens; its old soft gradient made the whole clip look blurred.
- The README's lossy clips (glass, effects, Lottie) are encoded by libwebp's own animation encoder
  (`scripts/webp-anim.py`): ffmpeg's lossy animated WebP left blocks of earlier frames behind wherever fine detail
  changed. `ruin record --help` notes this under `--quality`.
- `ruin record -o` writes PNG frames into a folder named with a trailing slash or one that already exists, even
  when its name has a dot in it.

## 0.101.6 — README clips: basics first, sharper encoding

- The README's clips open with layout matching the browser, 100,000 rows, 14,400 animations and everyday
  controls (fields, menus, drag and drop, the control gallery), with effects, glass and Lottie last.
- The effects, Lottie and backdrop-filter clips are encoded at WebP quality 90 instead of 75 to 80, so their text
  and edges stay sharp, and the stress clip is lossless (smaller than it was lossy).

## 0.101.5 — Flavors in the README

- `ruin view gallery.rs` paints a dusky game scene behind the HUD flavor. The flavor leaves the page see-through
  for the game to show behind, so over the window's white its menu and status bars read as pale bars.
- The README shows the gallery going through every flavor from its Flavor menu.

## 0.101.4 — A table of 100,000 rows

- `ruin view table.rs` opens a new sample built in immediate mode: a table of 100,000 assets, built a screenful
  at a time, to sort by any column (again to turn it around), size by its headings' edges, filter by name or kind,
  and pick from, with a status bar counting the rows and naming the sort and the pick. It's in the playground's
  samples and the README shows it.
- VS Code's "Ruin: run a sample" task offers `editor.rs`, `gallery.rs` and `table.rs` too.

## 0.101.3 — A clearer inspector

- The inspector's style list writes computed values as CSS: `padding: 6px 14px`, `color: #3b6cf6`,
  `flex-direction: row`, `transform: rotate(15deg) scale(0.7)`, where it wrote Rust's debug text before. A border
  whose style is `none` reads `0`, as CSS computes it.
- An element's box reads to a tenth of a pixel (`73.2 × 27.7 at 228.1, 242`).
- Picking an element on the page scrolls the outline to its line.
- The README shows the inspector at work.

## 0.101.2 — The inspector in clips

- `ruin record` opens the widget inspector with `key Ctrl+Shift+W`, over the page as `ruin view` does. Its
  input goes to the panel or the page by the inspector's own routing (Pick, then a click on the page, selects
  what's there), each frame draws the panel over the page, and steps aim into the panel first, so
  `click "Pick"` presses its button. Escape closes it.
- The README shows the stress page's 14,400 animations playing at once.

## 0.101.1 — Clips that resize

- `ruin record` takes a `resize W H [S]` step: the page narrows or widens to W by H over S seconds, laid out
  again at every frame's size, drawn at the clip's top left over a dark backdrop with an edge where it ends. The
  clip keeps `--size`, and a resize bigger than it is an error.
- A new README clip shows cards wrapping as a page narrows to a phone's width and widens again
  (`flex-cards.html`).

## 0.101.0 — Floating panels

- Docked panels float: let a tab go over its own panel's middle, or off the dock, and it floats in a window of its
  own over the dock, the ghost showing a window while it would. A floating window's bar moves it (enough of it
  kept in the dock to grab), its corner sizes it, and letting go of its bar puts it on top. Its tabs dock back
  like any other's, into a stack's middle, edge or tabs, and a window left empty goes. With every panel floating,
  the empty dock takes one back.
- Immediate mode, retained widgets and C all float panels. `DockLayout` keeps the windows (`floating`,
  `floating_mut`, `float`, `raise`, `dock_alone`), and its text writes each after the dock as
  `;f<left>,<top>,<width>,<height>[panels]`, so saved layouts with floating windows read back.
- **Changed:** a tab let go over its own stack's middle used to change nothing; it now floats the panel. Letting
  go on its own tab still changes nothing. `drop_target` takes the dock's element, `show_ghost` whether the drop
  would float, and `DockDrop::stack` returns an `Option`.
- The dock's components are in `CONTROLS`, so their parts and theme are checked with the rest.


## 0.100.2 — Docking from C

- `ruin_ui_dock(ui, id, layout, panel, data)` docks panels in C's immediate mode. The layout is its saved
  text in a `RuinString` the host keeps (`h0.25([Hierarchy],v0.7([Scene|Game],[*Log]))`); the dock rewrites it
  when a tab is clicked or dragged or a splitter moves, and sets the response's `changed`. `panel` builds each
  shown panel, given its name. Text that isn't a layout fails with `RUIN_ERROR_FORMAT`, saying where. These are
  new functions; the ABI is unchanged.

## 0.100.1 — Retained docking

- Retained widgets dock: `ui.dock(doc, parent, &layout, |ui, doc, body, name| ...)` draws a `Var<DockLayout>` with
  the same tabs, drags, drop hints and splitters as immediate mode's `dock`. Each panel's content is built the
  first time it's docked and moves with its panel, so its widgets keep their state; a closed panel's content is
  kept for when it comes back. Clicking a tab or dragging a splitter changes the layout without building
  anything again; the frame is rebuilt only when the layout's shape changes, and leaves nothing behind.
- Immediate and retained docking share one drop-target and hint implementation in `ruin::components::dock`.

## 0.100.0 — Docking

- `ui.dock(id, &mut layout, |ui, panel| ...)` in immediate mode draws panels in stacks of tabs inside splits. A tab's
  click shows its panel; dragged onto another panel's edge it splits it, onto its middle or between its tabs it
  joins the stack there, and along its own strip it moves. While it's dragged a hint shows where it would land and
  a ghost of the tab follows the pointer. Splitters share the room out as before.
- The layout is a `DockLayout` the app owns: `dock`, `dock_at`, `select`, `add` and `remove` change it from code,
  and it saves as one line of text (`v0.74(h0.2([Hierarchy],[Viewport]),[Log|Stats])`) that `parse` reads back.
- A panel keeps its widgets' state (open sections, typed text) when it moves to another stack.
- The editor sample is docked, with View → Reset layout, and the README has a clip of it.
- Retained widgets and the C API don't dock yet.

## 0.99.14 — Clean lossy recordings

- `ruin record --encoder builtin --quality N` encodes what changed as whole 16-pixel blocks. A frame that changed
  a line of a pixel or two (a counter's digit, a moving edge) had come out as green streaks.

## 0.99.13 — Record by what a page says

- A `ruin record` step can aim at an element by its text: `click "Post quest"`, `move "Complete":2` for the second
  one drawn. Hidden elements don't count, and a missing or short match is an error naming the text. The README's
  widgets and editor clips use it, so they don't depend on where a button happens to be drawn.

## 0.99.12 — Ruin in action

- **`ruin record`** plays a page or a Rust sample as a user would and writes an animated WebP of it: a script
  (`--script FILE`, or `--do "move #play; click"`) glides the pointer to elements or points, clicks, drags,
  types, presses keys and scrolls, eased as a hand would, with the pointer and click ripples drawn on top.
  `--gpu` draws with the GPU renderer; `--quality N` makes it lossy. The WebP goes through ffmpeg's libwebp when
  it's installed (`--encoder`), else Ruin's own encoder, which stores only what changed; `-o frames/` writes
  PNGs instead.
- **The README shows Ruin in action**: eleven clips recorded with it, of effects, a game editor, every control,
  immediate mode, retained widgets, drag and drop, fields, a game menu, keyframes, Lottie and backdrop filters.
  `scripts/readme-clips.sh` records them again.

## 0.99.11 — Drop to move

- **`drop-action="move"` on a `dropzone`** takes in a page element dropped on it, placed where it was let go:
  before the first of the target's draggable children after the drop point (read across a row of them, or down
  a column), or after the last of them. Boards of cards, lists to reorder and inventories work from markup, with
  no code. The drop is still reported, after the move; any other value is an `unknown-drop-action` error.
- The drag example's cards now move between its columns.

## 0.99.10 — Measured against ThorVG

- **The bench compares Ruin with ThorVG**, the vector graphics engine, through its CPU engine (partial rendering,
  worker threads) against Ruin's CPU renderer: the same buttons, hover, changing labels, scrolling list and
  resize, placed by hand since ThorVG has no layout. The [history page](https://azazel-labs.github.io/Ruin/history/)
  shows it as ThorVG (CPU). See [bench/thorvg](bench/thorvg/README.md).
- **A spinners scene in completed frames**: 100 Lottie spinners turning, from the same file in Ruin and ThorVG,
  with egui and Dear ImGui stroking the same arcs.

## 0.99.9 — JPEG, GIF and WebP images

- **JPEG, GIF and WebP files show** wherever an image can: JPEG baseline or progressive, in grayscale, color or
  CMYK; GIF; WebP lossy or lossless, with alpha. They're decoded with zune-jpeg, gif and image-webp.
- **Photos are turned upright** by their EXIF orientation (JPEG, WebP and PNG), as CSS's default
  `image-orientation: from-image` shows them.
- **An animation shows its first frame**, and `Image::is_animated` says it was one: a page that loads an animated
  GIF, WebP or PNG gets an `animated-image` warning where it names the file.

## 0.99.8 — SVG files as images

- **An `img`, background or list marker that names an SVG file draws its shapes**, sharp at any size and scale,
  instead of failing as an image Ruin couldn't decode. The file is built once and replayed wherever it's shown.
- Its `width`, `height` and `viewBox` size it as CSS does: one without a size of its own is 300 by 150 in an
  `img`, fits the area as a background and fits 1em as a list marker. `preserveAspectRatio="none"` stretches it.
- What the file has that Ruin doesn't draw, and a border image that names one (not drawn yet), are `svg-image`
  warnings where the page names the file. See the new SVG images example.

## 0.99.7 — An experimental Browser component

- **Browser, experimental and opt-in (feature `browser`).** `ruin::components::browser::Browser` shows pages
  written for browsers: it loads the style sheets and images they link to, follows clicked links with a history
  to go back and forward through, and runs no scripts unless the host plugs in an engine of its own
  (`Browser::set_scripting`). What Ruin can't show is left out of the page and kept in `Browser::diagnostics`.
  Its API may change in any release.
- **The host fetches.** `Files` reads this machine's files and `Web` (feature `web`, with ureq) reads `http:` and
  `https:` pages, following redirects. A host with an HTTP stack of its own makes `Browser::queued()`, takes
  its `Request`s and answers each in its own time, from any thread, through a `Responder`.
  `Document::wanted_images` and `wanted_stylesheets` say what a page still waits for.
- **From C:** `ruin_browser_*` and `ruin_responder_*`, in a ruin-capi built with `--features browser`;
  ruin.h declares them when `RUIN_FEATURE_BROWSER` is defined. The browser's page is a `RuinDocument` that
  keeps its pointer whichever page is shown, and the host's fonts and settings carry from page to page.
- `ruin render`, `check` and `dump` take `--browser` to read a page written for browsers, or an http(s) address.

## 0.99.6 — Hover decorations spliced in

- **A hover that shows or hides a background, border or shadow is spliced into the display list**, rather than
  the whole list being built again.
- Rows slid in a scroll container no longer move the empty places at the end of the row before them.

## 0.99.5 — Cheaper recoloring

- **Recoloring a box does less.** It no longer looks up its border's color transitions when the border is too
  thin, or not solid, to hide its fill.

## 0.99.4 — Display-list commands back to 96 bytes

- **Display-list commands are 96 bytes again, as in 0.98.** A gradient's tile, which only gradients that don't
  fill their box have, is shared rather than stored in every command, so building and patching a frame copies
  less.

## 0.99.3 — Back toward 0.98's frame times, and the bench on every old release

- **The bench measures old releases.** Today's bench builds and runs against every release back to 0.12, adapting
  to what each one had: a scene a release can't run is recorded as unavailable, with the reason, rather than
  failing the build, and one it runs in an older form is marked adapted. The performance history can now be
  filled in for any hardware from today's scenes.
- **Restyling is cheaper again.** Restyling an element no longer builds its shadow and filter lists just to see
  that they're unchanged: switching theme in the bench's immediate-mode dashboard makes 10,063 allocations a
  frame instead of 22,063. Elements that aren't list items no longer cascade a marker style that was thrown away
  (the built-in `::marker` rule matches every element). Whether an element takes part in counters or quotes is
  worked out once per style rather than per element, and most elements no longer touch the set of those that do.
- **Painting and layout do less per frame.** Display-list commands are 104 bytes instead of 120, as seam
  underlays are shared rather than stored in each command. Repainting restyled text skips the search for a
  `-webkit-text-stroke-width` transition when none runs, and layout finds outside list markers from a short list
  instead of reading every element.
- **An idle update skips directional focus.** Which users a `nav-*` route focused is now one mask, checked once,
  instead of a look through every user.

## 0.99.2 — Update timings, and fast theme switches again

- **Switching a theme while many elements transition is fast again.** Since 0.99.0 each border side transitions
  on its own, so a widget's `border-color` transition became four tracks, and each transition that started or
  stopped moved every running one after it. New and stopped transitions now go in and out in one pass, and an
  element's values are read once for all its tracks: the bench's immediate-mode dashboard, switching theme every
  frame, takes 14 ms a frame instead of 113 ms on the same machine.
- **Update timings by stage.** `Document::set_update_timing(true)` has each `Document::update` time its stages,
  and `Document::update_timings()` returns the last update's `UpdateTimings`: style, animate, layout, paint and
  the total, with `other()` for the rest. Every stage runs on the thread that calls `update` (ruin-host's page
  thread), so hosts can see what a frame costs before the render thread takes it. Off by default; on, it reads
  the clock a few times per update and allocates nothing.
- **Update timings from C.** `ruin_document_set_update_timing` and `ruin_document_update_timings` give C hosts
  the same stages in nanoseconds, in a `RuinUpdateTimings`. These are new functions; the ABI is unchanged.

## 0.99.1 — Ruin's CPU renderer in place of a software GPU

- **Windows without a GPU draws with Ruin's own CPU renderer.** Where the only GPU adapter is the CPU standing in
  for one (WARP on Windows, lavapipe or llvmpipe on Linux), the window's automatic renderer now uses Ruin's CPU
  renderer when the `software` backend is compiled in, as `ruin view` has it. The stand-in spent seconds
  translating the paint shader before the first frame. `Renderer::Gpu` (`--renderer gpu`) still takes the
  stand-in, for pages that need canvas nodes or external textures.

## 0.99.0 — Inspector, cascade layers and media queries

- **Cascade:** `@layer` with layer rollback, user stylesheets, `!important` priority and `revert` as real origin
  rollback. The `all` shorthand resets supported properties while keeping direction and custom properties. CSS
  escapes are accepted the same way everywhere.
- **Conditional styles:** `@supports`, and `@media` on viewport size, `prefers-color-scheme`,
  `prefers-reduced-motion`, `pointer`, `hover`, `any-pointer`, `any-hover` and `resolution`. Hosts supply
  preferences and capabilities through Rust or C; stylesheet `media` attributes and preference changes restyle
  the live page.
- **Selectors:** sibling combinators with incremental restyling, attribute case flags, `:nth-child(… of S)`
  filters, complex selectors inside `:is()`, `:not()` and `:where()` after live edits, and `:lang()` with
  inherited language ranges and canonical tags.
- **Text:** `text-decoration-thickness` (lengths, percentages, `auto`, `from-font`), `white-space: pre-line`,
  preformatted markup defaults, paragraph `direction` and the `dir` attribute, `-webkit-text-fill-color`
  and `-webkit-text-stroke` with animated colors. Glyph outlines draw from cached masks and distance
  fields. Text lays out with Glyphux 0.14.1's shared paragraph metrics.
- **Generated content and lists:** language-aware `quotes` and `<q>` marks, scoped CSS counters with reversed
  starts, anonymous and named `@counter-style` rules, localized predefined counter styles, and native list
  markers.
- **Paint and motion:** animated shadows, filters, backdrop filters and rounded content on every backend;
  `linear()` easing; independently timed border colors and corner radii; `background-repeat: space` in one draw
  per layer; correct border-image spacing and gradient border images; filtered repeating gradient boundaries.
  Transition lifecycle events reach Rust, C and the inspector.
- **Widgets:** multiline text controls, keyboard menus with type-to-search, keyboard context menus that restore
  focus, select typeahead, mouse and pen range selection in list boxes, and numeric spin boxes, in Rust and C.
  CSS `nav-up`/`-right`/`-down`/`-left` route directional focus. Page keys no longer scroll surrounding content.
- **Inspector:** an optional widget inspector (Ctrl+Shift+W in Godot and Unreal) shows markup locations, matched
  declarations and their sources, inherited values traced to their origin, the base cascade, bounded event
  history, live animation clocks, keyframe sources and transition samples.
- **Hosts:** native windows sleep between events and wake for background work and app deadlines, and can render
  without a GPU. Software rendering is bounded to the viewport and retains scaled scenes. C hosts can choose
  serial execution or their own job scheduler, hand owned frame packets to a render thread, register class
  handles, and use reactive markup models with translation callbacks. Lumina and other bindless backends batch
  images and composites. Unreal draws through Slate, native canvases or existing surfaces, with custom effects.
- **Rounded clips that animate:** a clip whose corners a transition or animation changes has its radii worked out
  once a frame by the render core, not per pixel by the shader, which also makes the paint shader far quicker to
  compile on software Direct3D (WARP).
- **Renderers:** `Renderer::sibling` makes another renderer on the same device and format that reuses the
  first's compiled pipelines, so a second view, an overlay or the inspector compiles no shader of its own (which
  takes seconds with FXC or software Direct3D).
- **Memory:** a first paint gives back glyph and index room it doesn't use.
- **C ABI change:** version 10 (was 4). `RuinTrack` grows to 128 bytes, `RuinEvent` to 64 and
  `RuinAnimationEvent` to 40; `RuinImageSource`, `RuinTextureSource` and `RuinClass` are new. Rebuild hosts
  against the generated header.

## 0.98.0 — Logical selectors

- `:not()`, `:is()` and `:where()` take compound selector lists, including nested functions, attributes,
  structural tests and per-user interaction states. `:is()` and `:not()` use the most specific argument;
  `:where()` adds no specificity.
- Forgiving `:is()` and `:where()` lists keep valid branches and report discarded ones. `:not()` rejects
  an invalid argument list. Combinators and pseudo-elements remain outside these functions.
- Nested class, ID, attribute and state changes restyle the right descendants. Structural edits and generated
  content match fresh frames; positive alternatives stay indexed by class, ID or type. Compounds containing
  two different IDs correctly match nothing.

## 0.97.0 — CSS-wide keywords

- Every supported CSS property accepts `inherit`, `initial` and `unset`, including shorthands, inline styles,
  SVG presentation attributes and keyframes. `revert` is an explicit alias for `unset` in Ruin's subset.
- Explicit inheritance copies computed values: parent-relative lengths remain stable with a different child
  font size, while percentages keep their basis. Inherited viewport lengths update on resize.
- Custom properties can inherit or reset; resetting to `initial` enables `var()` fallbacks. The property
  specification and playground completions include the keywords. Live repaint and resize tests match fresh frames.
- Correct the C ABI version to 4 for the enlarged pass item introduced in 0.96.0; the previous release
  mistakenly retained version 3. Hosts must rebuild against the new header.

## 0.96.0 — Typed effect inputs and engine textures

- Rust and C hosts can set per-element numeric, pixel-length and color effect inputs directly, without CSS
  parsing or layout. Overrides take precedence over CSS transitions, can be cleared, and survive compatible
  live reloads. Invalid writes leave the input unchanged; repeated writes do no work.
- Engine textures can be named by image addresses and used by markup images, backgrounds, sprites and
  nine-slice borders. The shared render core emits texture-bound image draws; wgpu and Lumina sample the host
  texture directly. Texture contents can change without a document update, atlas copy or GPU readback.
- **C ABI change:** `RuinPassItem` grows from 24 to 32 bytes with a 64-bit texture key and gains
  `RUIN_ITEM_IMAGE`. Recompile backends against the generated header and implement the new draw item before
  registering external images. Godot and Unreal do not expose external texture registration yet.
- Lumina demonstrates an animated engine render target in a rounded markup image, alongside typed custom
  effect inputs. GPU/CPU tests cover live texture updates, references, clipping, tint, repeats and nine-slice
  composition. The existing C examples now compile and run in C99 and C23 modes in CI, with C++11 checks too.

## 0.95.0 — CSS line heights

- Glyphux 0.13.0 lets explicit line heights be smaller than the font's ascent and descent, including zero.
  Negative half-leading places the baseline as CSS specifies, so compact rows and columns no longer drift.
- Regression tests cover ASCII, shaped text, wrapping, multiple lines and ink outside the line box. CPU
  incremental repaint and GPU rendering retain that ink; all 6490 browser-layout cases still pass.

## 0.94.0 — Immediate UI and custom effects from C

- C and C++ hosts can build immediate-mode UI beside retained markup in the same document. The API includes
  text and numeric fields, menus, trees, layouts, virtualized tables and logs, stable widget IDs, scoped callbacks
  and growable UTF-8 strings. Markup gains live value editing, attribute/text reads, themes, scrolling and hit tests.
- Custom effects can be registered through C with typed CSS inputs, reach and paint callbacks, and explicit host
  data lifetime. Shape builders expose antialiased lines, tapered polylines, discs, rings, arcs, pies and rounded
  rectangles with gradients, dashes, feathering, glow and additive light. Registrations survive C live reload.
  Built-in lightning is available too. CPU rendering over a specified backdrop preserves additive light.
- Lumina now replays effect draws using Ruin's shared shader math, including offscreen layers and animated
  updates. Its demo combines markup, immediate UI and custom C++ effects. Host triangles have switchable analytic
  AA with an adjustable width. The GPU self-test checks two animation times and hard/antialiased triangles.
- New C99 examples and regression tests cover mixed UI input, virtualized collections, custom effects, callback
  failures, host-data release and live reload. The generated header and integration guide document the contracts.

## 0.93.1 — Smaller modules, with the same behavior

- Split the six Rust files nearest the 1500-line limit by responsibility: the window host, GPU uploads and
  capture, C document input and density, SVG parsing, text-field keyboards, and GPU parity tests. Rendering,
  input and the C ABI keep the same behavior, and every existing parity test remains.
- Rust callers of `ruin-capi` now find pointer, key, text and gamepad calls in `input`, drag calls in `drag`,
  and screen-density calls in `density`, instead of `document`. The generated C header retains the same
  declarations, organized into those sections.

## 0.93.0 — Focus domains

- **Documents can share each user's focus in a `FocusDomain`, apart from documents that keep their own.** An
  editor's panels, each its own document, join one domain: when an element is focused in one, that user's focus
  leaves the others, so at most one panel has it. A game's UI playing inside the editor goes in another domain,
  or in none, and focuses its own widgets without moving the editor's focus. Without a domain, every document
  keeps its own focus, as before. The document that lost the focus reports `focused(user) == None` at once. Its
  element lets go of `:focus`, editing and its on-screen keyboard at its next `update` or `input`. Users stay
  apart, and the domain is a thread-safe handle. A dropped document lets go of its focus, and live reload carries
  the domain and its focus over to the new page. See [input](docs/input.md).
- **Focus in the C API.** `ruin_focus_domain_new`, `_free` and `_is_focused`, `ruin_document_join_focus_domain`,
  and two calls C hosts didn't have: `ruin_document_focused` and `ruin_document_focus`.

## 0.92.1 — Text on Direct3D with FXC again

- **0.92.0 drew no text on Direct3D when shaders were compiled with FXC.** FXC is the older Direct3D compiler, which
  wgpu uses when DXC isn't there and which the Windows CI runners use. The joined-side test 0.92.0 added to the
  image case, a comparison and a select, made FXC drop every glyph and distance-field draw from the shader. The
  test is now steps and mixes, which FXC compiles correctly. Text parity passes on WARP with both compilers.
  0.92.0 was never tagged.

## 0.92.0 — Border images without seams, and game and editor UI in the hero

- **A border image's nine pieces meet without a seam.** Each piece was its own image, antialiased on all four
  sides, so where two met at a fraction of a pixel or at an angle (a turned panel, a frame drawn at a width its
  cut doesn't divide) each covered the pixels along the cut only partly and what was under the frame showed
  through as a line at every cut. `Cmd::Image` now carries `joins`, the sides another image meets edge to edge.
  A pixel on a joined side goes wholly to the piece its center is in, so the two split it between them exactly.
  Only the frame's outer sides are antialiased. This holds on the GPU and in the CPU reference, and through
  `space` and no-`fill` frames, whose gaps and open middles still end antialiased. In the C API, the image flags
  in `aux1[2]` gain `RUIN_IMAGE_JOIN_TOP` and the three after it.
- **The README's picture shows textured and editor UI.** The pile now has these pieces:
  - A quest panel framed by one small texture cut in nine.
  - A MOBA ability bar made entirely of painted textures: a frame and the slots' frames cut in nine, icons from
    one sprite sheet by `#xywh=`, a portrait in a gold ring, cooldowns swept by a conic gradient.
  - An inspector window in the editor flavor's look, with a hierarchy tree, vector fields, a drag slider,
    checkboxes, a color field and a combo.
  
  `scripts/hero-art.py` paints the textures.

## 0.91.1 — The HLSL shaders compile again

0.91.0 wasn't released: the antialiased tile edge it added picked between vectors on a vector of bools, which
naga writes as a ternary HLSL doesn't take, so the C API's shaders didn't compile. Each axis is picked on its
own now. This release carries 0.91.0.

## 0.91.0 — Fills that meet borders cleanly, and presses read where they land

- **A fill against its parent's border shows nothing between.** Each shape is antialiased on its own, so where a
  child's opaque fill met its parent's solid border edge to edge (a progress bar's fill in its track, a
  slider's), the two covered the pixels along the seam only partly between them and the track showed through, a
  light line along a turned bar. A box whose border hides what's under it (solid, opaque, 2px or more all round)
  now lays the border's color under the edges of each opaque child touching its padding edge, before its clip,
  so a child its `overflow` cuts gets it too. Changing such a child patches its parent with it.
- **Background layers end antialiased.** A layer that doesn't repeat (`linear-gradient(...) 0 0 / 52% 100%
  no-repeat`) ended hard at its tile's edge, stair-stepped on a turned box; it now ends antialiased, on the GPU
  and in the CPU reference alike.
- **Presses map into boxes the way hit testing does.** A color picker in a moved window put its thumb up and to
  the left of the pointer by the window's offset: `Document::set_translate` isn't a CSS transform, so the
  picker's fixed popup is drawn without it, but `drawn_rect` walked the element's DOM ancestors and added it,
  placing the popup off its swatch and mapping the press back by the same amount. `drawn_rect` and
  `element_rect` now walk the boxes an element is drawn inside, as paint and hit testing do. New:
  `Document::point_in(node, x, y)`, a page point (as `Press` and `Drag` carry) in the element's own border box,
  and `Document::fraction_in(node, x, y)`, the same as fractions across and down it, held to 0..1, so a widget
  reads its value with no pixels to get wrong (`ruin_document_fraction_in` in the C API). Sliders, the color
  square and strips, and splitters in ruin-widgets and ruin-im use it; ruin-components drops `along`, and
  `split_fraction` takes a fraction.
- **A box that starts or stops clipping its overflow is drawn again.** Turning `overflow: hidden` on or off kept
  the list as it was, clip and all; it builds again now.
- **The hero's bars and slider** are plain fills in bordered tracks again.

## 0.90.2 — The hero held to the CPU reference

0.90.1 wasn't released: its new hero failed the check that the GPU draws each example as the CPU reference does.
A blurred card crossed the page's top edge, and the CPU reference blurs only what's inside the target (reading
transparent past it) where the GPU blurs what's drawn up to the blur's reach; the card stays on the page now, and
the difference is on the roadmap. This release carries 0.90.1 and 0.90.0.

- **The hero's bars and slider** draw their fills as background layers under a ring drawn over them, out of the
  way of the edge where a child's fill meets its parent's border.

## 0.90.1 — Linked sheets in page order, seamless hard shadows, more HTML elements, a new hero

0.90.0 wasn't released (its CI failed a format check); this release carries it.

- **No seam between a border and its shadow.** A box's outer shadow is cut out under the box, and its
  background is painted under its border, each along the same antialiased edge as the border: two layers that
  each cover part of an edge pixel add up short of the whole, so a hard shadow the border's color showed a light
  seam along it, plainest on a rotated card. When the edge is opaque (a solid background, or solid borders 2px
  wide or more all round) the shadow's hole is a pixel smaller, and under such a border so is the background,
  each edge hidden under solid paint. A border that turns see-through brings the background back out to it.
- **Linked style sheets cascade in the page's order.** A `<link rel="stylesheet">` loads after the page opens,
  and its sheet used to go after every `<style>` block, so a `<style>` written after a link lost to it. Each
  link's sheet now takes its place among the blocks (`StyleLink::after_blocks`), as in a browser; a host's own
  `set_stylesheet` still goes last.
- **More HTML elements.** Inline: `kbd` and `samp` (monospace), `var`, `cite` and `dfn` (italic), `mark`
  (highlighted), `s` and `del` (struck through), `u` and `ins` (underlined), `abbr` (dotted underline with a
  `title`) and `time`. Blocks: `blockquote` and `figure` (indented 40px each side), `figcaption`, `dl`, `dt`,
  `dd` (indented 40px) and `address` (italic). They were drawn as plain runs with a warning before.
- **A new README hero and social card,** one page drawn by Ruin (`examples/hero.html`, rendered at 2x for the
  README and 1x for the card): the three ways to write a UI (HTML and CSS, immediate mode, declarative widgets)
  beside a bin of every kind of UI, with `filter: blur()` and a `backdrop-filter` glass panel in the pile.
- **The design doc's pipeline is an illustration** (`docs/pipeline.svg`) of the three threads, the four stages
  with their dirty bits, the frame delta and the GPU scene.

## 0.90.0 — List boxes: `select multiple` and `size`

- **List boxes.** A `select` that's `multiple`, or has a `size` over 1, shows its options all the time: `size`
  rows of them (4 by default) in a `ruin-list` box that scrolls, groups and disabled options as in the
  drop-down's list. Its chosen options match `:checked`, and the one the keys are on has class `active`.
- A click chooses an option, and only it. In a `multiple` one, a Ctrl (or Command) click adds an option or lets
  it go, and a Shift click chooses the run from the last clicked. The arrow keys, Home and End choose as they
  move; with Shift they choose a run, and with Ctrl they only move. Space adds or lets go, and Ctrl+A chooses
  them all. The option the keys reach is scrolled into view.
- `Document::selected_options`, `option_selected` and `set_option_selected` read and set the choice, and C has
  `ruin_document_option_selected` and `ruin_document_set_option_selected`. `select_option` adds to a
  `multiple` select's choice; `value` is the first chosen option's.
- Options added, removed or changed remake the list, keeping its scroll offset and what's still there; setting
  `multiple` or `size` turns a drop-down into a list box and back. Live reload keeps all a `multiple` select
  chose.
- `examples/input.html` has a Choices card with a drop-down and a list box.
- Not yet: typing to jump to an option, and dragging to choose a run.

## 0.89.0 — Text wraps around floats

- **Text wraps around floats.** A paragraph beside a left or right float sets its lines in the room the float
  leaves, line by line, and lines below the float's bottom get the whole width back. A word too wide for the
  room beside a float moves down past it. `text-align` aligns each line within its room.
- Text is now laid out in its parent's block formatting context, so floats from earlier siblings reach it, and a
  child whose top margin collapses through its parent no longer measures floats from the wrong height.
- Moving, resizing or removing a float, or changing the text beside it, lays the text out again, and updates
  match a fresh frame.
- Not yet: `float: inline-start` and `inline-end`, floats inside inline content, and inline boxes in a line
  beside a float.
- Glyphux 0.12.0 sets the lines (`paragraph::layout_around_into` with `Band`s).

## 0.88.0 — `::before` and `::after`

- **Generated content.** `::before` and `::after` (and the one-colon `:before` and `:after`) end a selector and
  count as a type in its specificity. `content` takes `normal`, `none`, strings (with CSS escapes, `"\2713"`)
  and `attr(name)`. A pseudo-element with content that isn't `display: none` is a box laid out as the element's
  first or last child: inline text in its line, or a block, flex or grid box of its own. `content: ""` with a
  size and a background makes a decorative bar or dot.
- Their styles inherit from the element and are kept in its computed style (`ComputedStyle::generated`), so a
  restyle that changes them changes the element. The document makes each a node tagged `::before` or `::after`
  whose parent is the element but which is in none of its lists of children (`Tree::generated`,
  `Tree::rendered`): selectors, the tree's own walks and the C API don't see it. A box made or taken away is a
  splice; one restyled or retexted (an `attr()` whose attribute changed) changes in place, and updates match a
  fresh frame.
- A pointer over generated content is over its element.
- Not yet: transitions and animations on them (a warning says so), quotes, counters and images in `content`.
- `examples/inline.html` has a card drawn mostly from generated boxes.

## 0.87.0 — Inline padding, borders and margins move text

- **An inline element's padding, border and margin** at its start and end take room in its line: the text after
  them moves over, and lines break as if they were glyphs. A tag or `code` span no longer has its background
  painted over its neighbors.
- Broken over lines, an inline element is sliced: its start padding, border and rounded corners only on the line
  it starts on, its end's only on the line it ends on.
- Percentages of inline padding and margins resolve to nothing.
- Glyphux 0.11.0 lays the edges out (`Span::edges`).

## 0.86.0 — vertical-align

- **`vertical-align`** moves text and inline boxes off the baseline: `sub`, `super`, `middle`, `text-top`,
  `text-bottom`, `top` and `bottom`, plus lengths and percentages of the line height. Nested spans add up, and
  a raised piece makes its line taller instead of overlapping the line above.
- `sub` and `sup` elements are new in the markup, drawn smaller and lowered or raised.
- Glyphux 0.10.0 places the raised pieces (`Span::vertical_align`).
- Raised text's background, borders and decorations still sit on the line's baseline, not its own.

## 0.85.3 — Combo boxes center their text

- A combo box (the widgets' and components' picker) centers its choice up and down in its button, in every
  flavor; it sat at the top.

## 0.85.2 — Inline images and icons

- **An `img`, `svg`, `canvas` or `lottie` styled `display: inline` or `inline-block`** sits in its line of text
  as an inline box, its bottom edge on the baseline, and lines break around it. They stay blocks by default
  (a browser makes them inline), so existing pages don't change.

## 0.85.1 — Text paint back to one pass

- Text with no inline boxes copies its glyphs in one pass again; since 0.85.0 every glyph of every text was
  checked for an inline box's placeholder.

## 0.85.0 — Inline boxes

- **`display: inline-block`, `inline-flex` and `inline-grid`** (G10). The box sits in its line of text, and lines
  break around it as they do around a word.
  - It's as wide as its content, up to the room the line has, unless it has a width (shrink to fit, as in CSS).
  - It sits on the line's baseline: an inline-block by its last line of text (however deep), an inline-flex or
    inline-grid by its first item's (that item's bottom edge if it has no text), and one with no text, or that
    clips, by its bottom margin edge. A box taller than the line makes the line taller.
  - Floated, absolutely positioned, or in a flex or grid container, it's a block, as in CSS.
  - `vertical-align` is still to come.
- New sample: `inline.html` (keyboard keys, badges and a person chip in a paragraph).
- `ruin_text::TextRun` has a new `inline_box` field (`Option<Box<ruin_text::InlineBox>>`), and
  `ruin_layout::InlineText::has_boxes` says whether a text holds inline boxes. This needs Glyphux 0.9.0.

## 0.84.2 — Animation stress page 20× faster

- **Thousands of animations play many times faster.** On the playground's animation stress page (4,800 tiles,
  14,400 animations) a frame's update took 23 ms on the bench and now takes 1.1 ms; no other scene moved.
  - `Document::set_time` marks which tracks the painted commands draw with once, instead of searching every
    animated command for each transform track (a cost that grew with the square of the page, since 0.40.0).
  - Buffer writes that follow on from the last write of the same records join it: the page's 4,800 transform
    writes are one copy a frame, not 4,800 (each one a WebGPU call in a browser).
  - Animation events find each animation's report by walking the reports in element order.
- **The playground's CPU drawing moves with GPU-played animations.** Without WebGPU, a page whose every animation
  plays from the clock on the GPU never redrew. `ruin_web::Page::cpu_behind` says when the CPU must draw again.
- The bench has a Ruin-only `stress` scene: the stress page as the playground runs it.

## 0.84.1 — Popups placed before they're seen, dragged cards on top

- **A popup is unseen until it has been placed by its size.** A color picker opened near the bottom of the window
  used to show below its chip for a frame and then jump above it. Now it's first seen where it belongs. Until its
  first placement the popup has the class `ru-placing`, which the theme draws at `opacity: 0`, so it still takes
  focus and clicks in its first frame.
- **A dragged element paints above the page.** The UA sheet gives `:dragging` `position: relative` and the top
  `z-index`, so a dragged card stays over its neighbors and the other columns.
- The drag sample's tasks have a six-dot grip, which turns blue on hover and while dragging.
- A watched leaf (text that changes) keeps each recorded answer in 28 bytes instead of a whole layout output.
  Live numbers holds 192 KB less (−3.1%); no scene is slower.

## 0.84.0 — Word breaking

- **`overflow-wrap` and `word-break`** (G9), inherited as in CSS. `word-wrap` is read as `overflow-wrap`.
  - `overflow-wrap: break-word` breaks a word too wide for its line where it overflows. `anywhere` does the same,
    and also lets the word's letters count alone when the box sizes to its content (`min-content`, a shrinking flex
    item).
  - `word-break: break-all` breaks words anywhere to fill each line. `break-word` reads as `overflow-wrap:
    anywhere`, and `keep-all` as `normal`.
- **A word too wide for its line now overflows it by default, as in CSS.** Earlier versions always broke it. To
  get that back, set `overflow-wrap: break-word` on the page (`html { overflow-wrap: break-word }`). A `textarea`
  still breaks words, as browsers' do.
- `ruin_text::ParagraphParams` has a new `break_words` field (`ruin_text::BreakWords`), and `ruin_text::widest_cluster`
  gives the min-content width of text that breaks anywhere. This needs Glyphux 0.8.0.
- Conform: 6490 cases pass (4 more: blocks in fixed grid cells whose words no longer break).

## 0.83.2 — Leaves keep no layout cache

- Boxes holding only text no longer keep a layout cache of their own: their text already keeps what it measured.
  Only boxes that hold other boxes take one, the first time it's used. Scrolling holds 3.0 MB less (−6.4%), Idle
  0.7 MB less (−4.4%), and Restyle and Resize 0.7 MB less each, with no scene slower.

## 0.83.1 — Left-out end tags

- End tags HTML lets a page leave out are read as HTML reads them: `<li>a<li>b` is two items and
  `<select><option>red<option>green</select>` two options, not one inside the other. The same goes for `option`
  before `optgroup`, `dt` and `dd`, `tr`, `td` and `th`, and `p` before a block (`div`, a list, a heading, another
  `p`). Each is a warning, `implied-end-tag`, and so is one closed by its parent's end tag or the end of the page.

## 0.83.0 — Big and scaled text from distance fields

- **Big text draws from multi-channel distance fields.** A glyph run at 48 device pixels and up (its font size
  times its transform's scale, without blur) samples one field per glyph, 64 texels to the em, kept in the image
  atlas beside images. One field serves every size and zoom, so headings and zoomed text stay sharp without a
  coverage mask per size. Smaller text keeps hinted masks. The CPU reference and the GPU sample fields the same way.
- Glyphs whose strokes overlap (A's apex, the notch of M, the bar of $) are merged into the outline of what they
  fill before their field is made, so crossings leave no specks or holes. This needs Glyphux 0.7.1, which fixes
  merging where curves cross at a shallow angle.
- The C API names the new instance kind `RUIN_KIND_FIELD`, and the HLSL port draws it.
- **Faster restyles that only change colors.** A box restyled in its colors alone (a theme switch, a hover color)
  has its fill and border colors rewritten in place instead of being painted again: Restyle is about 11% faster and
  uses 0.8 MB less. Boxes with shadows, images, filters, transforms or scrolling are still patched whole.
- A page is searched for form fields only when it has an `input`, `select` or `textarea` tag (Startup −1.6%).
- `ruin_style::StyleChange` has a new `recolor` field, and `ruin_paint::patch` takes the recolored nodes.

## 0.82.0 — Live reload keeps what users did

- **`Document::keep_state_from(old)`** carries what users did in an earlier version of a page over to a new one,
  before its first update: scroll offsets, each user's focus (shown as keyboard focus if it was), the text
  selection, and what's been typed, checked and picked. Elements are matched by `id`, or by their place under the
  nearest element with one, so an edit elsewhere in the page doesn't lose them. A control whose markup changed
  (its `value`, its text, its options) takes the new markup's value.
- `ruin view` reloads this way, and the C API has it as `ruin_document_keep_state_from`.

## 0.81.0 — Data binding in markup

0.80.0 wasn't released, as its checks failed: its text areas come out in this release.

- **`ruin_bind::Model`** lets a page's markup say what it binds. Name values (`Model::value`), records whose fields
  markup reads (`Model::record`) and lists (`Model::list`, of any `Record`), then `Model::bind` a subtree:
  - `{{expr}}` in text shows the expression.
  - `data-if="expr"` hides the element (`hidden`) unless the expression is true.
  - `data-class-NAME="expr"` keeps a class on while it's true; `data-attr-NAME="expr"` sets an attribute (`false`
    leaves it off, `true` sets it empty).
  - `data-value` and `data-checked` bind a text field's, slider's, select's or text area's value, or a checkbox's
    or radio button's check. When the expression is a bare name, they bind both ways through
    `Bindings::take_events`, made from the control's value by `ToValue::from_value` (so a slider writes an `f32`).
  - `data-for="item, i in items"` copies the element once per record where it was, adding and taking away copies
    at the end as the list grows and shrinks. Lists next to each other keep their order. A list inside another
    isn't bound yet, and controls inside a list bind one way.
- **Expressions** have names and fields (`item.name`), numbers, quoted text, `true` and `false`, arithmetic (`+`
  joins text), comparisons, `&&`, `||`, `!`, `?:`, parentheses, and `t(key, ...)`, `fixed(x, digits)` and
  `round(x)`. A list's name alone is its length.
- **Localization hook:** `Model::translate` takes a function that writes a key's text; `data-t="key"` and
  `t('key', args)` show it, with `{0}`, `{1}` filled from the arguments (the key itself when there's no text).
  `Model::locale_changed` runs every translation again at the next flush.
- What can't be bound (an expression that doesn't parse, a name the model doesn't have, a field read from a plain
  value) comes back in `Bound::errors` with its node, and the rest of the page is bound.
- Each binding is an ordinary binding: it runs only when what it read changes, and the document's setters skip
  what's unchanged.
- `Document::take_template` takes an element out of the page as a template.
- **Less memory per box and per text:** paint records take 36 bytes (were 72), text positions in the paint index
  8 (were 16), text cache entries 104 (were 128) and layout caches 176 (were 192), with debug builds checking the
  places worked out again. The scrolling page holds about 2.4 MB (4.8%) less; timings are unchanged.

## 0.80.0 — Text areas

- **`<textarea>`** is a text field over several lines, edited by each user apart as fields are.
  - Its value wraps in its box, keeping line breaks and tabs, and the textarea is a scroll container: it
    scrolls to keep the caret in view when a caret moves, and otherwise stays where the wheel or its scroll bar
    put it.
  - Enter types a line break. Up and Down move the caret a line, as near its x as that line has; on the first
    line Up goes to the start, and pressed again there it moves the focus on (Down likewise), so a d-pad can
    leave. Home and End go to the ends of the caret's line. A click lands on the line under it.
  - A selection over several lines is drawn as up to three boxes: the first line's end, the lines between and
    the last line's start. Each caret is as tall as its line.
  - Its text in markup is its starting value: tags in it are text, character references are read, and a line
    break right after `<textarea>` is left out, as in HTML. That text is kept in a hidden `ruin-default` box,
    which a copy (`insert_clone`) starts from; text put into it later becomes the value until a user edits.
  - `placeholder`, `maxlength`, `disabled`, `Document::value` and `set_value`, pastes (with their lines) and
    input method compositions work as in a field. The user-agent sheet sizes it 180 by 2.4em (two lines); size
    it with CSS, as `rows` and `cols` aren't read.
  - Words too long for a line run past it, as Ruin doesn't break words yet.

## 0.79.0 — Editor controls in every front end

- **Color pickers** (`color`, `color3`): a chip and its hex code, opening a square of saturation and value, hue and
  opacity strips, the channels as drag fields and the hex code to type.
- **List boxes** with one or many chosen (`list_box`, `list_box_multi`): a click, Ctrl and Shift clicks, the arrow
  keys, Home and End (Shift extends the choice).
- **Tables** (`table`): a heading's click sorts, its edge sizes its column, and a press selects a row. Only the rows
  in view are built. In immediate mode a cell holds any widgets; `ruin::widgets` tables take `TableVars`, sit on
  `VirtualList` and show their rows in the order a compare function puts them.
- **`ruin::widgets` has every tool control immediate mode has**: drag fields and vectors, toggles, searchable
  pickers, menu bars and context menus, splits and panes, panels, tabs, toolbars, status bars, tooltips, property
  grids, tree views and logs, and `ui!` writes them.
- Tool buttons and tree rows take inline SVG icons, with a set in `ruin_components::icons`. Popup placement, search
  matching, split sizes and log levels are shared by every front end.

## 0.78.0 — Drop-down lists

- **`<select>`** is a drop-down list of its `<option>`s, which `<optgroup>`s group under a heading (`label`).
  - It shows its chosen option's `label` or text. The chosen one is the last with `selected`, or else the first
    that isn't disabled, and it matches `:checked`.
  - A click, Space or Enter opens its list (`:open`): fixed under it, or over it when there's no room below,
    drawn above everything and outside its scroll containers' clips, and following it as the page scrolls. A
    click on an option, or Enter on the highlighted one, chooses it; Escape, Tab or a press anywhere else closes
    the list without choosing. Disabled options, and those in a disabled group, can't be chosen.
  - Closed, the arrow keys choose the option before or after, and Home and End the first and last. Open, they
    move the highlight (class `active`).
  - Each choice is a `KeyOutcome::Edited` of the select. `Document::value` is the chosen option's `value` (or
    its text), `set_value` chooses by value, and `selected_option`, `select_option` and `is_open` read and set
    the choice. In C: `ruin_document_selected_option`, `ruin_document_select_option` and
    `ruin_document_is_open`.
  - Options added, removed or relabeled, and `selected` set, are taken in by the next update, an open list
    included.
  - The box, its arrow and its list are elements the user-agent stylesheet draws (`ruin-shown`, `ruin-arrow`,
    `ruin-picker` with `ruin-option`s and `ruin-group`s), for a page to restyle.
  - One choice at a time: `multiple` and `size` list boxes aren't there yet.
- The C API's checkbox functions moved to the header's new controls section, with the select ones.

## 0.77.1 — Less memory per box

- Boxes that draw no background, border, border image, shadow or backdrop skip working out their shape: Restyle
  is about 3% faster.
- Layout boxes (104 bytes, from 136), text leaves (184, from 200), layout caches (192, from 208) and DOM nodes
  (152, from 160) take less memory: Scrolling uses about 4% less and Idle about 3% less.

## 0.77.0 — Checkboxes, radio buttons and sliders

- **`<input type="checkbox">`, `type="radio"` and `type="range"`** are controls now, not text fields with a
  warning.
  - A click, Space (toggling on the way up, as a button activates) or a gamepad's press toggles a checkbox and
    checks a radio button. Checking one unchecks the rest of its group: the radio buttons with its `name` in its
    `form`, or outside any. The arrow keys move the check through a group, skipping disabled ones, and the focus
    goes with it.
  - A `<label>` activates the checkbox or radio button it names with `for`, or else the first it holds.
  - A slider reads `min` (0), `max` (100, never below `min`), `step` (1, or `any`) and `value` (halfway when
    left out), and keeps its value in bounds and on a step: `step="0.1"` reads `0.3`, not
    `0.30000000000000004`. A press jumps it to the pointer and a drag follows, past the ends too; a touch moving
    along it moves it, and one moving across scrolls. Its arrow keys move it by a step, Page Up and Down by a
    tenth of its range, Home and End to its ends.
  - Each change is `KeyOutcome::Edited` and `EventKind::Edited`. `Document::checked` and `set_checked` read and
    set the check, `value` and `set_value` a slider's number as text, `Document::range` its bounds as numbers.
    The `checked`, `value`, `min`, `max` and `step` attributes set them too.
  - `:checked` matches. The marks are elements, so a page restyles them: `ruin-check` in a checkbox or radio
    button, and `ruin-track` holding `ruin-fill` and `ruin-thumb` in a slider. The check and the dot are
    sized as shares of their box, so a bigger checkbox gets a bigger check.
  - An input whose `type` changes from one kind to another is made again, live frame equal to a fresh one.
- **C API:** `ruin_document_checked` (1, 0, or -1 for a node that's neither) and `ruin_document_set_checked`;
  `ruin_document_value` reads a slider's number. The ABI is unchanged; these are new functions.
- **Fixed:** a copy of an `input` (`Document::insert_clone`) held its original's text box beside a new one.
- `select` and `textarea` come next.

## 0.76.0 — Editor controls and flavors

- **Tool controls in `ruin-im`**, for game editors and tools:
  - drag fields (`drag`, `drag_int`: Shift scrubs 10 times faster, Alt 10 times slower; click or Enter types a
    value, Escape cancels);
  - `vec2`/`vec3`/`vec4` with colored axes, and `toggle`;
  - pickers (`combo`, `combo_enum`, `combo_with`) that grow a search box past nine items;
  - `menu_bar`, `menu` with submenus, `menu_item`, `menu_check` and `context_menu`;
  - `tabs`, `split_h`/`split_v` with `pane`, `panel`, `toolbar` with `tool`, `icon` and `tool_separator`,
    `status_bar` and `tooltip`;
  - property grids (`props`, `prop`, `prop_group`, and `inspect` for anything implementing `Inspect`);
  - `tree_view`/`tree_item` with arrow keys, Home and End, building children only while open;
  - `log`, which builds only the lines in view and stays scrolled to the end.
- **Flavors:** the components read every color, type size and row height from tokens on `.ru-root`, and
  `components::set_flavor(doc, Flavor)` swaps them all at once:
  - `Editor`: dark and dense, neutral grays so a viewport's colors read true, one blue accent, 12 px type, 20 px
    rows, square corners, no transitions;
  - `EditorLight`: the same sizes on light grays;
  - `App` and `AppDark`: 14 px type, 32 px rows, soft corners and a focus halo;
  - `Hud`, for in-game menus: a see-through page, translucent panels, 16 px type and 40 px rows for a couch, an
    amber accent, and 3 px focus rings for controller focus;
  - `Base`: the look from before flavors.

  docs/design.md compares the controls with what Dear ImGui and Slate offer, as a roadmap, and gives each flavor's
  reasons.
- **Samples:** `ruin view editor.rs` is a game editor (menus, toolbar, hierarchy, viewport, inspector, log,
  status bar and a flavor picker), and `gallery.rs` shows every control. `ruin render`, `check` and `dump` take
  the Rust samples too.
- **Core:** `EventKind::Key` and context-menu events reach widgets; `Document::modifiers(user)` gives the keys
  held; `navkeys="app"` keeps the arrow keys, Home and End for the app's own widget instead of moving focus.
  Drag-field scrubbing and tree keys live in `ruin-components`, so immediate-mode and retained controls share them.
- **Fixed:** hiding or removing one scroll container while another is shown panicked in a live frame; it paints
  the frame afresh now. `line-height: calc(var(--row) - 2px)` and other math of lengths were dropped as invalid.

## 0.75.1 — Unreal Engine 5.8 example

- **Unreal Engine 5.8 example** (`examples/unreal`): Ruin pages as a Rust UCLASS through Ferreal. They draw with
  Ruin's paint shader as an Unreal global shader, through a render-graph backend that uploads only what changed,
  `backdrop-filter` included. Input is forwarded. `-RuinSelftest` checks every frame against the CPU renderer:
  19 frames, worst channel difference 2. `-RuinShot=<png>` saves a screenshot. Custom effects and host canvases
  aren't drawn in Unreal yet; CI can't build the example, since that needs an Unreal install.
- The generated HLSL has no typedefs, so Unreal's shader preprocessor compiles it; `ruin-capi-gen` refuses shader
  math that would bring them back (arrays built in a function, where a vector does).
- `scripts/bump.sh` also moves the lockfiles of the bench and the Godot and Unreal examples.

## 0.75.0 — Game art: sprites, tints and border images

- **Sprites:** any image address takes a media fragment, `#xywh=x,y,w,h` (pixels, or `pixel:` / `percent:`), and
  names that region of the file: `<img src="ui.png#xywh=32,0,16,16">`, `background: url("ui.png#xywh=0,16,8,8")`,
  `border-image: url("ui.png#xywh=48,0,24,24") 8`. The file is loaded once for all its regions. A sprite is as big
  as its region (an `img`'s natural size), and blending at its edges never reaches the next sprite on the sheet,
  in any mip level.
- **`image-tint: none | <color>`** multiplies an element's images (its `img`, background images and border image)
  by a color: a hover flash, a team color, a disabled gray, or `currentColor` for one-color icons that follow the
  text. It's set instantly; it doesn't transition yet.
- **`border-image`** and its longhands (`-source`, `-slice` with `fill`, `-width`, `-outset`, `-repeat` with
  `stretch`, `repeat`, `round` and `space`): a nine-slice frame drawn in place of the border whenever its image is
  loaded, as CSS Backgrounds draws it. A gradient source is taken but not drawn yet.
- `Cmd::Image` has the image's `region` and a `tint`. The paint shader takes the region through the atlas corner
  and size it already had and the tint in the image instance's last word (`aux1.w`, rgba8), so hosts that build
  their shader from Ruin's HLSL get both with no change; the instance layout and the C ABI are the same.
- `Media::images` and `Media::sprite` give a `Sprite` (an image and its region) in place of a bare image.
- The GPU matches the CPU on sprites (scaled, pixelated, tiled, from a smaller mip level), tints and every kind of
  border image, at 1x, 1.5x and 2x.
- Faster (from the cloud perf hunt): restyles share styles by their matched-rule set rather than comparing rules
  (Restyle about 6% faster); fills and borders that only change color are recolored in place when patching (Restyle
  about 17% faster); buffer writes are staged straight into mapped memory (Resize about 6% and Startup about 8%
  faster); recycling a frame's commands touches only those holding paths (Resize about 2% faster).
- `examples/godot`: Ruin pages in Godot 4.4+ through godot-rust (gdext), drawn on Godot's RenderingDevice with
  the paint shader translated to SPIR-V; input, `backdrop-filter` (glass over the 3D scene through a
  `RuinView.scene` SubViewport), and a self-test that checks 14 pages against the CPU renderer on Vulkan and D3D12.
- G5 is done.

## 0.74.1 — One list-keeping helper

- `ScaledList` (ruin-document, and the `ruin` facade): a front end's display list at its device scale, brought
  up to date by each frame's `Damage`. `update` says what the renderer does with the frame (`ListChange::Time`,
  `Patch`, `Splice` or `Full`). ruin-host, the web playground and the C API used to work that out with three
  copies of the same code; now they all use it, and so can an engine integration.
- `Document::set_text` takes an element too, and sets its first text child's text, as the C API's
  `ruin_document_set_text` does. Before, it did nothing for an element.

## 0.74.0 — Backdrop filters

- `backdrop-filter` works, with the same functions as `filter`: what's under an element is filtered in its border
  box, cut to its rounded corners, under its background. Frosted glass is `backdrop-filter: blur(8px)` with a
  half see-through background.
- It blurs everything under it: the page, the host's drawing in canvases, effects, and the engine's frame or
  backdrop color under the page.
- On the GPU, the target is copied at the moment the glass is drawn. A new pass item, `PassItem::Backdrop`, ends
  the render pass, copies the box's clip (grown by the filter's reach) out of the target into a pass of its own,
  draws the filter's passes after it, and goes on drawing over what the target holds. Those passes are `late`:
  backends draw them at the item, not with their target's other passes. The result composites inside the box's
  clip and fades.
- **Hosts:** the target needs to allow copies out (`COPY_SRC` in wgpu, transfer source elsewhere); one that
  doesn't shows nothing under the glass. ruin-wgpu's layer textures allow copies out now.
- **C API, ABI 3:** `RUIN_ITEM_BACKDROP`, `ruin_core_backdrop_copy` (`RuinBackdropCopy`: the rectangle, where
  it lands, whether to clear first, and the passes to draw), and `RuinPass::composited` 2 for the late passes.
  The C example does it on the CPU (and draws blur passes and color matrices now); the Lumina host with a
  texture copy.
- The CPU renderer copies what's under the box, as far as the filter reaches, and runs the same steps (one step
  runner for `filter` and `backdrop-filter` now). Redrawing only what changed, a change under a backdrop redraws
  the backdrop where it reads it.
- The GPU matches the CPU on every backdrop, under transforms, opacity and clips, at 1x, 1.5x and 2x, patched,
  and over host canvases. The decoration example has a row of glass.
- G4 is done.

## 0.73.0 — Filters

- `filter` works: `blur()`, `drop-shadow()`, `brightness()`, `contrast()`, `grayscale()`, `hue-rotate()`,
  `invert()`, `opacity()`, `saturate()` and `sepia()`, in any number and order.
- The element draws into a pass the size of what it draws, grown by the filter's reach and cut to what can show.
  What clips the element cuts the filtered result, not what goes into it. The color functions in a row become one
  4x4 matrix, applied by the composite that reads the pass, so `filter: grayscale(1)` costs one layer.
- A blur is two more passes, along x then y (taps to three sigmas, 512 pixels at most). A drop shadow is one pass
  more: the content blurred, moved and colored, with the content over it. The color functions next to a blur fold
  into it, as linear steps commute with a Gaussian blur.
- The CPU renderer draws filters with the same taps and matrices, including when it redraws only what changed: a
  change inside a filter redraws as far as the filter carries it. Its steps run only over what the filter's
  contents drew, grown by each step's reach, not the whole page.
- The GPU matches the CPU on every filter, under clips, transforms and opacity, nested, at 1x, 1.5x and 2x, and
  patched (new `ruin-wgpu` parity tests; the shared helpers moved to `tests/common`). The decoration example has a
  row of filters.
- Changing a filter's functions redraws its pass in place. Turning one on or off builds the list again. Filters
  don't transition yet.
- C contract: `RUIN_KIND_BLUR` (12) with its flag `RUIN_BLUR_DOWN`, and `RUIN_LAYER_MATRIX` on a layer
  composite, whose matrix is the cold record its `stops` names. Both reuse the layer texture binding, so a backend
  binds nothing new. The HLSL is regenerated.
- A pass that two others read (a drop shadow's content, read by its blur and by the composite over it) is placed
  deeper than both, so it's drawn before either.

## 0.72.1 — A C host that draws canvases

- The C example draws two canvases: stripes of its own, in a flat canvas straight in its target (the render pass
  break) and in a rounded one in a layer, composited inside its corners by the shader's `RUIN_KIND_HOST`. It
  checks the stripes show, and compares the rest of each frame with the CPU renderer. That finishes G3.

## 0.72.0 — See-through by default

- A page with no `html` or `body` background is see-through: what's under it shows, an engine's frame or the
  desktop. `DisplayList::canvas` is the root's or the body's background as it is, or transparent. Before, it was
  laid over white.
- A canvas color is the root pass's first instance, drawn over what the root target held, so a backend no longer
  clears to it. A host drawing over its own frame now gets the page's background too, half see-through when it's
  half see-through. Recoloring it writes four bytes.
- `ruin_wgpu::Renderer::set_backdrop` clears the root target first. With none, the default, it's loaded. Ruin's
  window, the playground, the CLI's PNGs and the benchmarks use white, as a browser does.
- On the CPU, `cpu::render` is see-through too. `cpu::Renderer::set_backdrop` draws over a color, and
  `Image::over` lays a finished image over one.
- The C contract's step 4 loads the backend's own target or clears it to the host's backdrop. `ruin_core_canvas`
  is the page's color, for a host that wants to know it. The C and Lumina examples follow.
- Fixed: a change to the canvas color alone (the body's background, say) was `Damage::None`, so a GPU kept the old
  color until something else changed. It's a `Damage::Paint` with no ranges now.

## 0.71.1 — Less for a C host to write

- `ruin_key_name_glfw`, `ruin_key_name_sdl` and `ruin_key_name_win32` give the UI Events name of a key from
  GLFW's, SDL's (2 or 3) and Win32's codes, for `ruin_document_key`. Letters come back lower case, and
  punctuation as it is on a US layout.
- `ruin_document_wheel_lines` takes a wheel's notches: `RUIN_WHEEL_LINE` (40) CSS pixels each, what Ruin's own
  window and browsers scroll. In Rust, `ruin_document::WHEEL_LINE`.
- `ruin_screen_density_for_window` measures the screen a native window is on from its EDID, as Ruin's own
  window does. It takes an `HWND` on Windows. On other systems it says the density is unknown for now.
- `RuinHostPlace::target` names the target a canvas is drawn in: 0 for the backend's own, else a layer. A backend
  whose layers have another format than its own target picks its pipeline by it. It fills the struct's padding,
  so the struct's size and the ABI are the same.
- The OS code that asks a screen for its size moved from `ruin-host` into a crate of its own, `ruin-screen`,
  which needs no window library. Both `ruin-host` and `ruin-capi` use it.
- The header generator writes `f32` constants.
- The Lumina example uses all four.
- 0.71.0 was never tagged: its CI stopped on a lint of the workflow file. This release carries it.

## 0.71.0 — Shaders an engine can take

- The paint and effect shaders come apart into the math and its bindings. `paint.wgsl` and `fx.wgsl` read the
  frame's records only through `ruin_*` accessors (`ruin_globals`, `ruin_clip`, `ruin_stop`, `ruin_atlas`,
  `ruin_xform`, `ruin_cold`, `ruin_image`, `ruin_layer`, `ruin_mask_layer`) and are entered by `ruin_vertex` and
  `ruin_fragment`; `paint_wgpu.wgsl` and `fx_wgpu.wgsl` bind them for wgpu. `ruin_render::SHADER_CORE` and
  `ruin_fx::SHADER_CORE` are the math alone.
- The math comes in HLSL too, translated from the WGSL by naga when `cargo run -p ruin-capi-gen` writes the
  header: `crates/ruin-capi/shaders/ruin_paint.hlsl` and `ruin_fx.hlsl`, with hand-written bindings beside them
  (`ruin_paint_bindings.hlsl`, `ruin_fx_bindings.hlsl`) that mirror wgpu's slots and flip y for Vulkan under
  `RUIN_CLIP_Y_DOWN`. The HLSL compiles with dxc as HLSL 2021 and 2018, to DXIL and to SPIR-V, and with slangc;
  CI's `hlsl` job checks it on Windows. An engine writes only its accessors and entry points, about 80 lines,
  instead of porting 900.
- From C: `ruin_shader_wgsl_core`, `ruin_shader_hlsl` and `ruin_shader_hlsl_bindings`, and the same for
  effects (`ruin_fx_shader_*`), next to `ruin_shader_wgsl`. They live in the new `shaders` module.
- The render contract in `ruin.h` is stated in terms of the data rather than wgpu's bind groups: what each
  accessor reads, then how the wgpu renderer binds it, the clip space (+y up), and that every pass is begun and
  cleared even when all it holds is a host canvas.
- The Lumina example's `RuinPaint.slang` is bindings only, around the generated HLSL; its self-test still matches
  Ruin's CPU renderer.
- The WGSL picks per component where it used to pick whole vectors, which HLSL 2021 can't do. Frames are the same.

## 0.70.1 — The C header compiles as C++

- `ruin.h` compiles as C++ again. `ruin_document_insert_template` and `ruin_document_drop_template` called their
  template parameter `template`, which is a C++ keyword. The parameter is now named `source`. Only the name changed;
  the ABI is the same.

## 0.70.0 — The C API catches up

- A C host builds the page without markup: `ruin_document_body`, `ruin_document_create_element` (with its
  attributes as `RuinAttr`s), `ruin_document_create_text`, `ruin_document_insert_html`, `ruin_document_move`,
  `ruin_document_remove` and `ruin_document_insert_clone`; `ruin_document_template`,
  `ruin_document_insert_template` and `ruin_document_drop_template` copy a parsed element in with no parsing,
  for lists. `ruin_document_parent`, `first_child`, `next_sibling` and `tag` walk the tree.
- `RuinNode` is 64 bits, the node's generational id, and the C API's version is 2. A handle stays its node's
  while the node is in the page; once removed, it names nothing and calls fail with `RUIN_ERROR_RANGE`, even
  after the node's slot is reused. Before, a document kept a table of every handle it had handed out, which only
  grew. `ruin_core_host_place` no longer takes the document.
- The event log from C: `ruin_document_set_event_log`, then `ruin_document_event_count` and
  `ruin_document_event` (`RUIN_EVENT_ACTIVATED`, `_PRESS`, `_DROP` and the rest, positions in target pixels)
  once a frame; `ruin_document_animation_event` for where keyframe animations got to.
- Fonts and typing from C: `ruin_document_add_font` takes a face from memory, static or variable;
  `ruin_document_set_system_fonts`; `ruin_document_compose` for an input method's composition;
  `ruin_document_text_input` for the field being edited, its kind and its caret, to place a system keyboard or a
  candidate window; `ruin_document_commit_text` for a console's text prompt; and `ruin_document_cursor` for the
  mouse pointer to show.
- `NodeId::to_bits` and `NodeId::from_bits`, for handing a node across a boundary and taking it back.
- docs/engines.md covers building and reading the page from C. Engine textures sampled as images wait for L2 in
  docs/design.md; an engine draws into a `<canvas>` slot today.
- Every Rust file is under 1500 lines, split into modules by what their parts do, and `scripts/long-files.py`
  keeps it so in CI.

## 0.69.0 — Positioning as CSS does it

- `position: static` is its own value again, and the initial one: a static box's insets do nothing, and it doesn't
  hold absolute boxes. Before, `static` meant `relative`, so every box held what was absolutely positioned inside
  it. An absolute box is placed against its nearest positioned ancestor now, or one with a transform, an effect or
  containment, or else the viewport. A page that leaned on every box being positioned needs `position: relative`
  on the box it meant.
- `position: fixed`, placed against the viewport, unless a transform, an effect or containment holds it.
- `z-index`, with stacking contexts. Boxes with a negative `z-index` are drawn under their stacking context's
  in-flow content, positioned boxes over it, and those with a `z-index` of 0 or more over those, lifted out of
  boxes that don't make a stacking context. A flex or grid item's `z-index` counts when it isn't positioned.
- Paint and hit testing follow it: an out-of-flow box is drawn under its containing block, so a scroll container
  or a clip between them neither scrolls nor clips it, and a fixed box stays put as what's under it scrolls. Text
  changed inside such a box still lays out in place. Where it differs from a browser is in docs/design.md.
- examples/lumina: Ruin drawn natively in Lumina, a C++ engine on Vulkan with a bindless RHI, through the C API
  and a Slang port of the paint shader; docs/engines.md is what integrating into a foreign engine takes, and the
  gaps it found.
- The conformance suite passes 6486 of 6800 cases, 14 more.

## 0.68.0 — Screen density

- Ruin knows, or says it doesn't, how big a CSS pixel is on the glass. `ScreenDensity` is CSS pixels an inch with a
  `DensitySource`: `Measured` from the screen's own report of its size, `Guessed`, or `Unknown`, which is CSS's
  inch of 96 pixels, so there's always something to go by. `Document::set_screen_density`, `screen_density` and
  `inches(0.15)`, for a gesture measured in inches rather than pixels that are tiny on a dense phone.
- Input distances are inches now (`InputDistances`, `Document::set_input_distances`): how far a press moves before
  it drags, a finger's slop before it scrolls, and how near clicks land to count together. The defaults are the
  4, 8 and 4 pixels they were, on a screen of CSS's inch, so nothing moves until a host says the screen is denser.
- The winit window measures it: the monitor's EDID from the registry on Windows, CoreGraphics' display size on
  macOS, the EDID in `/sys/class/drm` on Linux. It tells the document when it opens, when its scale changes and
  when it moves to another screen, and throws away a size that disagrees with the screen's pixels. It prints what
  it found; `Options::screen_density` overrides it. The playground guesses (150 on a coarse pointer, 96
  otherwise), and `Playground::set_screen_density` takes what a page knows better.
- From C: `ruin_document_set_screen_density` with `RUIN_DENSITY_MEASURED`, `_GUESSED` or `_UNKNOWN`,
  `ruin_document_screen_density`, `ruin_document_inches`, `ruin_document_set_input_distances`, and
  `ruin_edid_size_mm` for an engine that has a monitor's EDID bytes. Android and iOS helpers come with a mobile
  host (see docs/input.md for what each system offers).

## 0.67.2 — Transforms at any display scale

- Animated transforms turn about their own boxes again in a native window on a display scaled past 100%. The
  threaded host sends each frame to its render thread as a `FrameDelta`, which scaled the commands to device pixels
  but not the running animations, so their pivots stayed in CSS pixels: every turning box swung about a point
  pulled toward the page's corner (the stress sample streaked across the window). The browser and the unthreaded
  host scaled them already.
- A `translate()` in `@keyframes` is drawn at the display's scale too, on the GPU and the CPU alike; before, it moved
  by CSS pixels on a scaled display. `Track` has a `scale`, applied to the keyframes as they're read, so they stay
  shared rather than copied each frame.

## 0.67.1 — Native samples

- `ruin view im.rs`, `widgets.rs` and `both.rs` run the samples built from Rust in a real window, as an app runs
  them: the page and the app on a thread of their own, drawn on another. Before, they ran only in the browser's
  playground, held to its frame rate. `ruin_host::run_app` (`ruin::window::run_app`) runs any such app: it's
  made on the page's thread and builds before each update.
- `--fps` (`Options::show_fps`) shows frames a second and the mean and longest frame times in the window's title.
  `--no-vsync` (`Options::vsync` off) draws as fast as frames go, to see how fast Ruin is.
- VS Code tasks in `.vscode/tasks.json` run the samples in release builds: "Ruin: run a sample" picks one, capped
  at the display's refresh or uncapped, and there are tasks for immediate mode, the widgets, both together, drag
  and drop, and the stress page uncapped.

## 0.67.0 — Drag and drop

- Drag and drop, one system for elements dragged on the page and the system's drags coming over the window (files
  from the desktop, text or a link from another program). `draggable="true"` lets the mouse or a pen drag an
  element once it moves 4 px; it follows the pointer, painted alone, and goes back when the drag ends. It carries
  an item of kind `drag-type` with value `drag-value` (its `id` when left out). `dropzone="files image/*"`,
  `dropzone="task"` and the like make an element a drop target for what its list names: `files`, `text`, `url`,
  a MIME type, an extension or a `drag-type`.
- `:dragging`, `:drop` (`:drop(valid)`) and `:drop(active)` style the element dragged, every target that takes
  it, and the one it would land on.
- The event log has `DragStart`, `DragEnter`, `DragLeave`, `Drop { x, y }` and `DragEnd { dropped }`. A drop
  answers `KeyOutcome::Dropped(target)`, and `Document::dropped(user)` has what landed until the next update.
- `Document::drag(user)` inspects a drag before it lands: where it came from (`DragSource::External` or an
  element), what it carries (`DragData`: `DragItem`s with a `DragKind`, MIME type, file name and path, text or
  value), where it is and what it's over. `set_drag_data` changes what an element's drag carries, and
  `cancel_drag` calls one off, as Escape and losing the keyboard do.
- Hosts send the system's drag as `Input::DragEnter`, `DragOver`, `DragLeave` and `Drop`; the response's `taken`
  says whether a target there takes it, for the cursor. The window passes winit's file drags in. winit 0.30 doesn't
  say where they are, so it uses where the pointer was last seen and tells a drop at the first move after it. The
  playground passes the browser's drags in. From C it's `ruin_document_drag` with `RuinDragItem`s,
  `ruin_document_dropped_count` and `ruin_document_dropped_item`, and `RUIN_OUTCOME_DROPPED`.
- `examples/drag.html`, in the playground's menu too: a board of tasks to drag between columns, and a target for
  images from the desktop.

## 0.66.1 — Sliders move without style text; fields in moved windows

- A text field in a window placed with a translate (every immediate-mode window), or scaled or turned, works where
  it's seen. Before, the on-screen keyboard opened next to where the field would be without the transform, a click
  put the caret by the wrong character, and a host's input method box was off by the same amount. A click is now
  taken back through the transforms, as hit testing takes it. `Document::drawn_rect(node)` is an element's box
  moved by the transforms it's drawn through, its own and its ancestors'. `element_rect` still leaves transforms
  out.
- On WebGPU in a browser, the GPU renderer stages its uploads in two buffers the queue writes into, taking turns.
  Before, it used a staging belt, whose mapped chunks come back only after a round trip to the browser's GPU
  process. Every frame the clock moves writes something, and when no chunk was back yet, that meant a new mapped
  buffer. Native builds keep the belt.

- `Document::set_offset(node, Some(Translate::percent(40.0, 0.0)))` moves a box by pixels and percentages of its own
  size, as CSS's `translate` would, painted alone: no style text, no parsing, no restyle. `Translate::px` is
  `set_translate`'s pixels, and `Document::offset` reads either back.
- Sliders' and progress bars' fills, in immediate mode and the widgets, move this way. Before, each value change
  wrote `style="transform: translateX(..%)"`, parsed and restyled again.
- `set_translate` no longer searches the frame's moved boxes for the one it moves: they're sorted and deduplicated
  once at the update, so moving many boxes a frame (a virtual list's rows) costs each the same.

## 0.66.0 — Every front end reads every event

- The event log is no longer drained: `Document::events()` lists what input did since the last update, the same
  for every reader, and each update starts the next frame's list. Immediate mode, the widgets and the app's own code
  on one page each see every click; before, the first to drain took them all. `Document::animation_events()`
  lists where animations got to in the last update, until the next. `drain_events` and `drain_animation_events`
  are gone.
- `EventCursor` is where a reader got to: one that runs more than once a frame reads each event once with
  `cursor.read(&doc)`. Immediate mode and the widgets keep one each. It's plain data, so it goes wherever its
  document goes.
- A new playground sample, `both.rs`, puts both on one page: a game menu built once with `ui!`, under an
  immediate-mode debug overlay that shows what each costs a frame (immediate mode's widgets built, the menu's
  bindings run, none in a quiet frame) and writes the menu's volume from its own slider.

## 0.65.5 — Nodes built without markup; a lighter playground frame

- `Document::create_element(parent, before, tag, attrs)` and `Document::create_text(parent, before, text)` build
  the page without markup: nothing is parsed, and what's made draws as the same markup would, ids and classes
  read, an `input` a field. The widgets' text and block anchors and the components' `body` are made with them.
- Marking a node to restyle when it's already marked is a lookup, not a search through the marked ones, which made
  a frame that changed many widgets quadratic in them.
- The playground did page work on every frame that only needed doing when something changed: it rebuilt the
  problems list and the editor's marks, rewrote the status line, and asked the page for its diagnostics as text.
  Now the page sends its diagnostics only when they differ from the last ones sent (`null` otherwise), the list
  and marks are rebuilt only then, the canvas is resized only when its size changes, and the status line updates
  four times a second. The status line also shows the frame rate the browser is drawing at.
- `Document` is checked to be `Send` as Ruin compiles, so a page can always move to a thread of its own.
- The design notes open the roadmap with "one core, equal front ends": typed node building, typed transforms
  and classes, see-through pages by default, events every front end reads, and the rest, ahead of new
  milestones, with the rules handles keep to across threads.

## 0.65.4 — Style sheets written in Rust; widgets are calls

- `ruin::css!` (with the `components` feature, which `im` and `widgets` bring) is a style sheet written as CSS
  in Rust, with Rust comments, giving its text for `Document::set_stylesheet`. It's parsed as it compiles, and
  what Ruin would leave out at run time (an unknown property, a value it can't read, a refused selector,
  `!important`) is a compile error on the token it starts at, with the fix when Ruin knows one. Where Rust
  can't read CSS as tokens, write it with a space: `2 em` for `2em`, `# "3ecf8e"` for `#3ecf8e`; or pass one
  string, which is checked as it is.
- The quest board sample styles itself with it.
- In `ui!`, a widget is always written as a call, `separator()`, `row() { .. }`, so widgets read apart from plain
  elements (`div.quest { .. }`) and editors color them as calls. A widget without its parentheses is a compile
  error that says how to write it.

## 0.65.3 — A click while typing goes through

- In the playground, clicking a button while typing in a text field pressed nothing: the hidden text box that
  takes the keyboard was hidden as the field let go of focus, the browser handed focus to the page, and the page
  read that as leaving the canvas, letting go of the press. The canvas now takes the keyboard back before the
  text box hides, and focus moving nowhere is checked once the browser settles it.

## 0.65.2 — Splices restyle siblings, not their subtrees

- When the selectors that test a child's place among its siblings test it only of the element they style
  (`li:nth-child(odd)`, `p:last-child`, not `li:first-child span`), adding, removing or moving a child matches
  just its siblings again, and restyles what's in them only for what they inherit, instead of matching the
  parent's whole subtree again.

## 0.65.1 — `:nth-child` in linear time

- Matching `:nth-child()` and its family remembers positions over a cascade: each sibling's is the one before's
  plus one, and counting from the end takes the parent's count once. Striping a list of n rows walked n²/2
  siblings; it now walks n.

## 0.65.0 — UIs without markup, `:nth-child`, and the Rust behind the playground

- Immediate mode and retained widgets need no markup: `Document::new()` is an empty page, and
  `ruin::im::Context::new(&mut doc)` and `ruin::widgets::Ui::new(&mut doc)` make the UI the whole page, on its
  `<body>` (made if a page has none), which the theme fills the view with in its colors. `ui.at(x, y)` places an
  immediate-mode window where it starts out, instead of in the cascade. `Document::body()` finds the body.
- `:nth-child(an+b)`, `:nth-last-child()`, `:nth-of-type()`, `:nth-last-of-type()`, `:first-of-type`,
  `:last-of-type` and `:only-of-type`, with `odd`, `even`, `3`, `2n+1` and `-n+3` (not the `of S` form). A child
  coming, going or moving restyles its parent's subtree, as `:first-child` did, and only while some rule uses one.
- Spinners is back to 0.59's speed: a path mask drawn again (as an animation's are, frame after frame) is found
  inline where paths are drawn, and only a miss goes through the atlas's evict-and-retry path, which 0.60 had
  put in front of every lookup.
- An effect or engine-drawn element on a page taller than the GPU target no longer sets a scissor past the
  target's edge (a wgpu validation error).

- The playground shows the Rust behind a sample in read-only tabs over the markup, highlighted: the effects page
  shows the source of each effect it names, and the menu groups the samples into pages built from Rust, effects
  and plain pages. An address like `#effects.html/orbit.rs` opens a sample at a tab.
- Two samples are Rust apps with no markup that run in the web playground every frame: an immediate-mode
  party, settings and performance panel (`examples/rust/im_demo.rs`, with `ruin::im`), and a quest board built
  once with the `ui!` macro that follows its values and brings its own style sheet from Rust
  (`examples/rust/widgets_demo.rs`, with `ruin::widgets`). Click, type and drag their windows. The local server
  draws them as a still.
- Two more effects, each under a hundred lines of `Fx` calls: `orbit`, comets circling an element with fading
  tails, and `sparkle`, stars twinkling in and out (`examples/rust/`). The effects page shows each under its own
  heading, with hovers that ease their custom properties.

## 0.64.0 — Background images

- `background-image: url(tile.png)` (and `background`) draws an image as a background layer, among gradients in
  any number of layers. `background-size: auto` is the image's own size, one length keeps its shape, and `cover`
  and `contain` scale it to the padding box; `background-position` and `background-repeat` (`repeat-x`,
  `no-repeat`, `round`) place and tile it, and `image-rendering: pixelated` applies.
- An image is found by its address for an `img`'s `src` and a background's `url()` alike: `Document::load_image`,
  `set_image` and `remove_image` (and the C API's) change both, and the next update repaints just the boxes that
  show it. `Document::load_images` loads what the style sheets and inline styles name too, whether a rule matches
  yet or not, so a hover's image is ready before the hover.
- The tokenizer reads an unquoted `url(...)` as one token, as CSS does, so `url(icons/a.png)` and `url(1x.png)`
  parse; `fill`, `mask` and `clip-path` take it as before.

## 0.63.0 — Embedding from C

- `ruin-capi` embeds Ruin in C, C++ or anything that calls C: a static and a shared library, and a header,
  `crates/ruin-capi/include/ruin.h`, generated from the crate's own source (`cargo run -p ruin-capi-gen`; CI
  fails when it's stale). Its 67 functions make and update documents (from HTML or a file, style sheets, the
  clock, element edits, values, diagnostics, the CPU renderer), take every kind of input (pointers, the wheel,
  keys, text, gamepads, users) and answer with what it did, and drive the render core: `ruin_core_update` does only
  the work a document's change needs (nothing, a patch, a splice or a full build), and the backend copies the
  writes and draws the passes.
- The backend contract is written out in the header: every buffer, record (with its size asserted in C and Rust),
  binding, vertex location, instance kind and flag, and the four steps a backend takes each frame. A test reads
  the shaders and checks every number against them.
- Images reach C too: `ruin_document_load_image` decodes a file's bytes, `ruin_document_set_image_rgba` takes
  pixels the host has, and the core's `ruin_core_image_writes`, `ruin_core_image_atlas_size`,
  `ruin_core_set_image_atlas_budget` and `ruin_core_image_atlas_stats` fill the image atlas at binding 6.
- Every call checks its pointers and strings, catches panics (the handle a panic left is refused after, with
  `RUIN_ERROR_STATE`), and reports why it failed through `ruin_last_error`. `unsafe` is allowed in this crate
  alone, each block with its reason.
- `examples/c/main.c` is a complete backend in plain C99: it drives a page through hover, a click, typing,
  scrolling and a scale change, draws each frame on the CPU from the core's records, and checks it against
  Ruin's CPU renderer. A new CI job builds it with gcc and clang and runs it.
- `README.md` says how: link the library, make a document and a core, update both each frame, draw.

## 0.62.0 — Layout conformance

- Conformance passes 6472 of its 6800 Chrome-measured cases, up from 5838, with none going down: block +66, flex
  +256, grid +276, block-in-grid +16, float +12, and a few elsewhere.
- `flex-wrap: balance` (`wrap balance`, `wrap-reverse balance`, in either order, through `flex-flow` too) shares a
  wrapping container's items out so its longest line is as short as it can be, and `flex-line-count: <integer>`
  asks for at least that many lines, dividing a definite cross size between them.
- `flex-basis: content`, alone or in the `flex` shorthand, sizes an item from its content, ignoring its width or
  height.
- `self-start` and `self-end` in `align-self`, `align-items`, `justify-self` and `justify-items` follow the item's
  own `direction`: a right-to-left item in a left-to-right container aligns to its right edge. They used to be read
  as `start` and `end`.
- A percentage height inside a box whose height comes from its content (a flex item that isn't stretched, an
  absolutely positioned or keyword-sized box) acts as `auto`, as browsers do.
- Zero-width spaces break words for min-content widths, so text that breaks only at them shrinks to its widest
  word.

## 0.61.0 — Images

- `<img src="...">` draws images. A new crate, `ruin-image`, decodes PNG, QOI, BMP, TGA, DDS and KTX2 files (told
  apart by their first bytes), the last two with their block-compressed BC1–BC5 and BC7 textures and their own mip
  levels. An `Image` is shared as an `Arc`; each mip level is made the first time something draws at that size
  (decoded from its blocks, or halved from the level above) as premultiplied, sRGB-encoded RGBA8, so an image drawn
  small never decodes its full size.
- An `img` is sized by its `width` and `height` attributes, then its CSS size, then the image's own, keeping the
  image's shape when only one side is given; with no image yet it's empty. `object-fit` (`fill`, `contain`,
  `cover`, `none`, `scale-down`), `object-position`, `border-radius` and `image-rendering` (`pixelated` and
  `crisp-edges` sample the nearest texel) work. It's a block for now, not inline.
- `Document::open` loads the images a page names, from beside it, and says which it couldn't (`missing-image`).
  A host gives its own with `Document::load_image(src, bytes)` or `set_image(src, Arc<Image>)`, and takes one
  back with `remove_image`; changing an `img`'s `src` shows what's loaded under the new one.
- The CPU renderer and the GPU draw the same pixels: bilinear sampling, or the nearest texel when an image is
  drawn pixelated and not shrunk. On the GPU, images go into an atlas of their own (RGBA8, binding 6 of the
  shader), packed in 256-texel pages as glyphs are, each level once however many boxes draw it. Its texture is made
  only once a page draws an image. It grows to a budget, `RenderCore::set_image_atlas_budget` (also on `Renderer`,
  and `Options::image_atlas_budget` for a window), 64 MiB to begin with; there, a full build lets go of the least
  recently used pages it doesn't draw from. A level bigger than the whole atlas draws from a smaller one.
- A backend copies `RenderCore::image_writes()` into its image atlas (`image_atlas_size()` on a side) as it does
  `atlas_writes()`; each borrows the image's own pixels, so nothing is copied on the way.
- The glyph atlas and the image atlas share one page packer.

## 0.60.0 — Atlas budget and eviction

- The atlas of glyph and path masks is held to a budget: `RenderCore::set_atlas_budget(bytes)` (and
  `Renderer::set_atlas_budget`, and `Options::atlas_budget` for a window), `ATLAS_BUDGET` = 16 MiB to begin with,
  a 4096-texel texture. It used to double whenever it was half full, up to the device's largest texture (256 MiB on
  many GPUs), and empty itself whole when full.
- The atlas is made of 256-texel pages. Masks are packed on shelves within a page; one bigger than a page takes a
  block of them. Glyphs and an animation's paths keep to pages of their own.
- At its budget, a build that runs out of room stamps the pages holding everything it has drawn so far, lets go of
  the least recently stamped of the rest until a quarter of the pages are free, and carries on. Nothing on screen
  is rasterized again; a mask that went is rasterized when something draws it later. Below the budget the atlas
  still grows, letting go only of an animation's old pages. Emptying it whole is the last resort, for a frame
  whose own masks don't fit.
- `RenderCore::atlas_stats` (and `Renderer::atlas_stats`) give its size, limit, pages in use, masks, pages let go
  of and times emptied, for a project to tune its budget by.
- The faces' glyph tables (a CPU-side cache of the atlas's slots) start again past 256 faces, so a page that zooms
  through many font sizes doesn't keep a table for each.
- A backend may now see a mask written over one the core let go of: its texel of padding isn't written, so nothing
  may sample past a mask's own texels (Ruin's shader doesn't).

## 0.59.2 — Exact edge coverage

- Rounded rectangles' edges are anti-aliased with the exact area of the pixel inside a straight edge, on the CPU
  and the GPU alike, rather than a one-pixel ramp along the distance to it. Edges at an angle (a rotated card) get
  what a box filter gives them; level edges are as before. Through a transform, the edge's distance and
  direction are taken into device pixels with the inverse matrix, not scaled by one factor.
- The bench draws frames that only move the clock: the `effects` scene measured idle frames until now.

## 0.59.1 — Faster effect strokes

- Effect strokes cost less to make each frame. `Fx` measures a polyline's segments once (twice only for a
  gradient) and with a square root rather than `hypot`. It packs a stroke of one color once. It rounds colors
  without calling into libm. Lightning, which strokes every bolt three times a frame, spent most of its time
  there in the `effects` bench scene's profile.

## 0.59.0 — Effect inputs transition

- An effect's inputs transition like any animatable property: `transition: --lightning-reach 0.6s ease-out`
  (`transition-property` takes custom property names, case kept, and `all` covers them) eases a number or length
  from where it was to the value its custom property has now, and mixes a color premultiplied. The effect's
  params type them, so no `@property` is needed. Going back partway takes as long as it took to get there, as CSS
  has it, and delays, steps and overshooting curves work as for other properties.
- A running transition of an input is a `ruin_fx::effect::Ramp` on the element's `Call` (`Call::ramped`,
  `Call::with_inputs_at`): the effect is drawn each frame with that moment's values, so frames in between change
  nothing but the time, on the CPU and the GPU alike. Its reach covers both ends. `Media::ramps` keeps those
  running.
- The GPU renderer patches an effect whose inputs changed (set live, or a transition starting or ending) in place,
  where it used to build the page again.
- `examples/effects.html` fades a card's lightning in on hover and swells another's with an overshooting curve.
  The bench has an `effects` scene (Ruin only, run by key): 48 cards with lightning, rows warming up in turn.

## 0.58.0 — Registered effects

- Effects are registered, not built in: `Document::register_effect(name, effect)` (or `set_effects` with a whole
  `ruin_fx::effect::Effects`) and a page names one in CSS, `effect: <name>` (a list draws several), to draw it
  around the element every frame at the document's time. An `Effect` declares its inputs (`Param::number`,
  `length`, `color`), says how far past the border box it reaches, and paints a frame into an `Fx` from the box,
  the time, a seed of the element's own and its inputs, keeping no state, so every renderer draws the same frame.
- Inputs are custom properties, `--<name>-<input>`: they cascade and inherit, so a class, `:hover` or an inline
  style changes them live; lengths take any unit, colors `currentcolor`; one the page leaves out, or sets to
  something it can't read, takes its default. `lightning::Lightning` is lightning as such an effect (color,
  core, arcs, strikes, rate, reach, span, aura, width, glow, brightness).
- Both renderers draw effects. The CPU renderer redraws only effects when only the clock moved; the GPU renderer
  makes their shapes each frame into a buffer of their own (`Buffer::Effects`, `Buffer::EffectGlobals`,
  `PassItem::Effect`, `RenderCore::effect_place`) and draws them with `ruin_fx::SHADER` between its own
  instances, in order. Effects move with patches and transforms without a new build, are clipped to their clip's
  bounds, and fade with the opacities around them. `Document::is_animating` is true while the page draws one.
- `ruin::fx` is always in: the `fx` feature does nothing now. The playground, `ruin render` and `ruin view`
  register lightning, and the playground has `effects.html`.

## 0.57.0 — Effects

- New: `ruin-fx`, the `fx` feature of `ruin` (`ruin::fx`): vector effects drawn by the thousand. Lines,
  polylines (round joins that cover each pixel once, so translucent ones don't darken at their corners, and
  widths that change along them), discs, rings, arcs, pies and rounded rectangles, filled or outlined, are each
  one GPU instance whose shader works out its coverage: no tessellation, no path rasterizing, nothing cached.
  Strokes take round, butt or square caps, dashes, gradients along their length, glow, additive light and a
  softer edge; lines thinner than a pixel fade instead of breaking up.
- `FxRenderer` (feature `wgpu` of `ruin-fx`, on with `ruin`'s `wgpu`) draws them into a canvas's target from
  `capture_with` and `render_with`, or into a pass of your own; `ruin_fx::cpu::render` draws them on the CPU,
  the reference the GPU's are tested against (within 3 of 255 on every kind of shape).
- `lightning::bolt` and `lightning::crackle`: lightning between two points, and around an element, as a game
  draws its particles but kept nowhere. Each frame is a function of the time, so it's built afresh each frame: arcs
  that crawl along the outline, bowing out, bolts that strike out with forks, sparks where they touch, and an
  outline that glows, charged and flickering. `cargo run -p ruin-fx --features wgpu --example lightning`
  draws it around a button.
- Playground: a long press on the drawing is the page's, as in a game or an app: no text selection, callout or
  context menu from the browser. If Ruin panics, the playground names the panic (what, and where) in the
  status and the problems list and loads Ruin again, rather than freezing with every animation stopped. A frame
  the canvas can't take is skipped rather than stopping the drawing; only a second of them in a row is an error.

## 0.56.0 — Reflector

- New: `ruin-reflector`, the `reflector` feature of `ruin` (`ruin::reflector`): Ruin's inspector. `outline`
  lists a page's elements in order with their depth and a label (`h1#title “Hello”`), `details` gives one
  element's selector, where it's drawn, its attributes, the computed style that matters most and its text, and
  `problems` lists the page's diagnostics.
- `Reflector` shows them in a panel built with the widgets, in a document of its own, so inspecting changes nothing
  of the page: an outline to pick from, by click, keyboard or gamepad, a Pick button for pointing at the page
  instead, the picked element's details and the page's problems. `Reflector::highlight` is where the host
  outlines the picked element over the page, and an element removed from the page is let go.
- `ui!`: a tag that's also a widget's name (`button`, `label`, `progress`) is the plain element when a class
  follows it, so `button.line { .. }` is a `<button>` and `button("Go")` stays the widget.

## 0.55.1 — Safe alignment

- `justify-content`, `align-content`, `align-items`, `align-self`, `justify-items`, `justify-self` and the
  `place-` shorthands take `safe` and `unsafe` before a positional keyword: `justify-content: safe end` puts a
  row whose items overflow it at its start instead of past its left edge, where it couldn't be scrolled to.
  `unsafe` keeps the alignment however much overflows; with neither, an absolutely positioned box is kept inside
  its containing block when it fits.
- In a right-to-left flex row whose only content is text (a button's label, say), the text now starts at the
  right edge, as the row's items do.
- 36 more of the browser layout tests pass: the `safe` and `unsafe` cases.

## 0.55.0 — Right to left

- `direction: rtl` lays a box out right to left: flex rows run from the right edge, grid columns count from the
  right, and `start`, `end`, `flex-start` and `flex-end` mirror. `direction` is inherited, and the `dir="rtl"` and
  `dir="ltr"` attributes set it, as in a browser.
- Text inside an RTL box aligns to the right by default, and `text-align: start` and `end` follow the direction.
  Glyphs within a line are still set left to right: there is no bidi reordering yet.
- `text-align` takes `-webkit-left`, `-webkit-right` and `-webkit-center` (and the `-moz-` spellings), which also
  align block children, not just text, as in a browser.
- About 2000 more of the browser layout tests pass: the right-to-left copies of the flex, grid and block cases now
  pass as often as the left-to-right ones.

## 0.54.0 — Retained widgets

- New: `ruin-widgets`, the `widgets` feature of `ruin` (`ruin::widgets`): a tree of widgets built once, whose
  text, state and structure follow `Var`s. `Ui::mount` puts it on an element; its methods build buttons,
  checkboxes, radio buttons, sliders, progress bars, text fields, windows that drag by their title, collapsing
  sections, tree nodes, plots, rows, groups, grids and plain elements, all of them `ruin-components`, so they
  look like immediate mode's. `Ui::update`, once a frame before the page's update, handles the input and changes
  only what follows a value written since: a frame where nothing was written runs nothing.
- `Ui::show_if` builds part of the tree while a condition holds, and `Ui::each` builds a row per item of a list,
  keyed, so a reordered list moves its rows and keeps their elements and state. What a part built (elements,
  bindings, handlers and parts of its own) goes with it.
- Events bubble: `Ui::on` puts a handler on an element, and an event goes from the element it happened to up the
  tree until a handler returns `Reply::Handled`. A button's click and a slider's drag are handlers like any other.
- The `ui!` macro writes the tree as markup-like Rust: widgets, plain elements with classes, static and bound
  attributes and classes that come and go (`div.card(id = "hp", class:low = hp.get() < 20)`), text, `if`, keyed
  `for` and handlers after `=>`, cloning the values each closure reads into it. An unknown widget or element
  (with the nearest name), the wrong number of arguments, children for what holds none and `on...` attributes
  are compile errors where they're written.
- Fixed: a two-way text field binding (`Bindings::input`) given to `Bindings::remove` kept writing what was typed
  to its value.

## 0.53.0 — Components

- New: `ruin-components`, the `components` feature of `ruin` (`ruin::components`): Ruin's components (a
  button, a checkbox, a radio button, a slider, a progress bar, a text field, a window, a collapsing section, a
  tree node, a plot, rows, groups and grids), each its markup and where its parts are, and `THEME`, the default
  theme that styles them. A page that writes the same markup by hand looks the same as immediate mode's widgets.
- `components::Kit` parses their templates into a page once, puts copies in (`Kit::insert`) and finds their parts:
  the text node of a label, the element children go in, a slider's fill and knob. Components of your own get
  their templates parsed the first time they're put in.
- Breaking: immediate mode's widgets are built from these components, so their classes are `ru-` instead of
  `im-` (`ru-button`, `ru-window`, `ru-root`), the theme's colors are `--ru-accent` and the rest instead of
  `--im-`, and the theme's style sheet is named `ruin-components` instead of `ruin-im`. `ruin_im::THEME` is
  still there, the same sheet. The `im` feature turns `components` on.

## 0.52.0 — Data binding

- New: `ruin-bind`, the `bind` feature of `ruin` (`ruin::bind`): data binding for any page, markup written by
  hand included. A `Var<T>` is a value that knows who reads it, and a binding is a closure that keeps a node's
  text (`Bindings::text`, `text_with`), a class (`class`), an attribute (`attr`) or a field's value (`value`) what
  it returns. A binding depends on whatever values it read the last time it ran, so one that reads one value or
  another follows the right one.
- Writes only mark bindings. `Bindings::flush`, once a frame before the update, runs those marked, each once
  however many of its values changed, through the document's own setters. A frame where nothing was written runs
  no closures and the update is `Damage::None`.
- `Bindings::input` binds a text field both ways: give `Bindings::take_events` the document's events and what's
  typed is written to the value. `Bindings::effect` runs any code of yours when what it read changes. The `bind!`
  macro clones the values a closure reads into it.

## 0.51.0 — Your own clipboard in the window

- The window's system clipboard is now a default feature, `system-clipboard`, of `ruin-host` and of `ruin-ui`.
  Turn it off and arboard isn't compiled: the window keeps a clipboard of its own.
- New: `window::Options::clipboard` takes a clipboard of your own (an engine's, an app framework's, a test's),
  any `Clipboard` wrapped in a `window::SharedClipboard`. Clones share one clipboard, so the host can keep one to
  read what the page copied. `ruin_host::Clipboard` is re-exported.
- Breaking: `window::Options` is no longer `Copy` (it's still `Clone`), now that it can hold a clipboard.

## 0.50.0 — Named grid areas

- Grid lines can be named: `grid-template-columns: [full-start] 1fr [main-start] 60ch [main-end] 1fr [full-end]`,
  inside `repeat()` too. Items are placed by name (`grid-column: main-start / main-end`), by the nth line of a
  name (`2 col`, `-1 col`), or by spanning to a name (`span col`).
- `grid-template-areas` lays a grid out as named areas, one string per row (`"head head" "side main"`, `.` for an
  empty cell), and `grid-area: side` places an item in one. Each area also names its edge lines (`side-start`,
  `side-end`). A template whose areas aren't rectangles is invalid and reported, as in a browser.
- `grid-template` sets the rows, the columns and the areas together: `none`, `<rows> / <columns>`, or the area
  strings, each with its row's height and line names, then `/ <columns>`.
- `grid-row` and `grid-column` given just a name use it for both ends, as `grid-area` does, so `grid-row: side`
  covers the side area's rows.
- 11 more of the browser layout tests pass: the named line, named span and named area cases.

## 0.49.0 — Shared inline styles

- Faster: elements with equal `style` attributes now share one computed style, as elements matching the same
  rules already did. A page built from inline styles starts about 2.6 times faster (a dashboard of them:
  36 ms to 14 ms) with a fifth of the allocations. Elements without a `style` attribute find their shared
  style as quickly as before.
- Restyling no longer copies a whole computed style for each element it visits: a new style waits in the
  cascade's scratch until it's stored. On some processors that copy had made Restyle about a third slower.
- The playground's status line holds still: timings are fixed width to two decimals and smoothed by a Kalman
  filter, a hitch count stands beside them, and the page's input and animation events moved to its tooltip.
- Bench: a new Ruin-only scene, Inline startup (`--scene inline-startup`), builds the dashboard with every
  style in a `style` attribute. Compare and Profile name the runner's processor in their summaries.

## 0.48.1 — Smaller scroll chunks

- Scroll containers cull in 32 pixel chunks instead of 128, so a list scrolled steadily moves a row or two into
  the drawn window each frame instead of several rows every few frames. The slowest frames of a long scrolled
  list are about a third shorter.
- A scroll container's window reaches 32 pixels past its scrollport instead of 128. A child is drawn only when
  something it draws reaches that window, as before.

## 0.48.0 — Splices on the GPU

- Faster: when a scroll container's window slides into another chunk, the GPU renderer now splices instead of building every instance again. `Document::update` returns the new `Damage::Splice`, which lists the commands cut, the commands added and the commands changed in place. The renderer takes the cut rows out of the draw order, builds only the rows that came, appends them, and uploads only what it appended. A chunk crossing now costs as much as the rows that moved, not the whole list. Rows wrapped in their own transforms splice too.
- What splices leave behind is compacted by a full build once it outgrows what's drawn, or 4096 instances. A row that came in holding a clip, a layer or a canvas is still built whole.
- New: `Renderer::splice` (and `RenderCore::splice`), and `DisplayList::splice_scaled`, which applies a splice to your scaled copy of the list. Frame deltas carry splices to a renderer on another thread, and `Mirror` applies them. `ruin-host` and `ruin-web` use splices on their own.
- Breaking: `Damage` has a new variant. A host that matches on it should handle `Damage::Splice` with `splice_scaled` and `splice`, or treat it as `Damage::Full`. `Document::give_back_damage` returns any of a damage's buffers.

## 0.47.0 — No built-in find and replace

- Removed: `Document::delete`, `find`, `replace_next`, `replace_all` and `FindOptions`, added in 0.46.0. An app's Find and Replace are its own to build, on `Document::select`, `selection`, `value` and `insert_text`. Copy, cut, paste and select all stay.

## 0.46.0 — Find, replace and the system clipboard

- `Document::find` finds text and selects the match, for an app's Find. It searches after the user's selection and wraps past the end. In the field being edited it searches the field; otherwise it searches the text on the page the user can select, and scrolls its scroll containers to show it. `FindOptions` searches backwards and matches case. It returns the element the match is in, for a host that scrolls the page itself.
- `Document::replace_next` replaces the selected match in a field and selects the next one. `replace_all` replaces every match and returns how many. Password fields are never searched.
- `Document::delete` deletes the selection in a field, for an Edit menu's Delete.
- `ruin view` copies and pastes through the system clipboard, so text moves between a page and other programs. Where there's no system clipboard, it keeps one of its own.
- Isolated layers have a memory cap. Once a frame's `isolation: isolate` layers and masks use the budget (32 million texels, 128 MiB, by default), later isolated layers fade each thing they draw, as plain `opacity` does. A page with many isolated layers in motion can no longer run the GPU out of memory. `RenderCore::set_layer_budget` (or `Renderer::set_layer_budget`) changes the cap.

## 0.45.3 — Cuts merged

- Faster: cutting children out of the list merges cuts that meet into one first. A slide's rows leave from one end, one after another, so moving every command place after them now searches one or two cuts, not one per row.

## 0.45.2 — Runs found past a slide

- Faster: a full GPU build moves a glyph run that only moved from the instances it was drawn with last time, even when commands before it were taken out of the list or put into it, as a sliding scroll container's rows are. It looks for the run's last record near where the last run it found was, instead of only at the same command index, so after a slide no run has to look up each of its glyphs again.

## 0.45.1 — Smaller chunks

- Changed: a scroll container's culling chunk is now 128 pixels, rather than half the scrollport. Crossing into a chunk draws only the children that came into it (since 0.44.2), so a smaller chunk means fewer children drawn per crossing, and shorter frames when it happens. The 10,000-row Scrolling scene's slowest frames (p99) drop by about half.
- Faster: cutting children out of the list finds how many commands went before each place by a binary search over running totals, rather than by summing over every cut.

## 0.45.0 — Cheap opacity and a pluggable clipboard

- `opacity` now multiplies the alpha of everything an element draws, nested ones multiplied together, instead of drawing the element into an offscreen layer. A thousand fading elements cost about what a thousand elements cost, and animating opacity still runs on the GPU from the clock. The difference from a browser: parts that overlap inside a translucent element show through each other.
- `isolation: isolate` gets the browser's behavior back for an element: its `opacity` draws it and its contents into one layer and fades that. Use it where overlapping parts must fade as one, such as a card being cross-faded. SVG groups (`<g opacity>`) work the same way. A color's own alpha, as in `rgb(0 0 0 / 50%)`, works as before and needs neither.
- The animation stress page no longer stalls on load or runs out of GPU memory. Each of its 4800 fading, turning tiles used to be a layer the size of the page.
- `Document::set_clipboard` plugs in a clipboard, any type that implements `Clipboard`: the system's, an engine's, or your own. Ctrl+C, Ctrl+X and Ctrl+V (and Shift+Delete, Shift+Insert) then copy to it and paste from it with no other host code, in fields and for text selected on the page. Without one, the `Copied`, `Cut` and `Paste` outcomes work as before.
- `Document::copy`, `cut`, `paste` and `select_all` do what those keys do, for an app's Edit menu or context menu. `paste` types the text you give it, such as from a browser's paste event.
- `ruin view` copies and pastes through the new clipboard API, with a clipboard of the window's own that survives a reload.

## 0.44.4 — Drawn in one go

- Faster: the children a slide or splice draws in are now drawn in one go, in the order they go in, and the commands already in the list move once, rather than once per child drawn. The paint index is lent to the builder once rather than per child.

## 0.44.3 — Spans walked

- Fixed: sliding a window, or splicing rows into a list, walked every child of every scroll container once for each child drawn in, as well as the children above it to find where it goes. On the 10,000-row list that made 0.44.2's chunk crossings slower than the rebuilds they replaced. Now only the children of each window's span are walked, since none outside it can be drawn.

## 0.44.2 — Sliding windows

- Scrolling into a chunk that shows other children slides the window along instead of rebuilding the paint. The commands of children that left the view are cut from the display list, and only children that came into view are drawn, each where it goes. On the 10,000-row list this draws about a third as much on the frames that cross a chunk, and those frames set the scene's p99. A child coming into view that holds a scroll container that clips still rebuilds the list, since its window would be new.
- Fixed: when several children were drawn into a list at once (a splice adding rows next to each other), each one pushed back the end of the one drawn before it. A later change that cut those rows could then cut the wrong commands.

## 0.44.1 — Smaller node links

- A node id keeps its generation as a `NonZeroU32`, so an `Option<NodeId>` takes 8 bytes instead of 12. Each DOM node keeps five of them for its links, so it shrinks from 176 to 152 bytes. A page of 10,000 rows parses into 9.3 MB instead of 10.5 MB.

## 0.44.0 — Selectable text

- `user-select` works: `none`, `text`, or `auto` for the parent's value. The user-agent sheet makes the page unselectable, as an app's UI usually is, and its text blocks selectable: `p`, `h1` to `h6`, `li` and `label`. Buttons and fields stay `none`.
- Over selectable text, a mouse or pen drags a selection, a double click selects a word and a triple click the whole paragraph. The cursor shows `text` there. A drag that selects something isn't a click, so a link dragged over isn't followed. A click elsewhere takes the selection away.
- Outside a field, Ctrl+A selects all the selectable text and Ctrl+C copies it: the key's outcome is `Copied` and `Document::copied` has the text, as for a field. `Document::page_selection` reads a user's selection and `Document::clear_page_selection` takes it away.
- Each user has their own selection, drawn under the glyphs in that user's selection color. A selection keeps to its text while the page is laid out again or scrolled. Changing it redraws only the texts whose highlights changed.
- The playground copies text selected on the page to the clipboard.

## 0.43.1 — Feed lists

- `VirtualList::insert` and `VirtualList::remove` add and take away items. The rows showing items after them keep those items and move. When the change is above the view, the list turns which row shows which item, so the rows in view keep theirs. A feed that takes a new item at the top moves every row down by a translate and binds one row.
- The Feed benchmark builds Ruin's feed with a `VirtualList`, with rows only for what's in view, as the other libraries' clippers do.

## 0.43.0 — Moving keyframes

- `@keyframes` can animate `transform` now. A percentage in a stop, as in `translateX(-100%)`, is of the element's own box, and is worked out again when the box changes size. Stops with different functions are blended as matrices, turning the short way round.
- With the event log on, `Document::drain_animation_events` reports where each animation got to since the last update: its start, each new iteration, its end, and its cancel when its name leaves the element's style. Ruin im has `Context::animation_events` for the last frame's. The user agent's own animations, such as the caret's blink, aren't reported.
- Links inside a line of text take the pointer: hovering one shows the hand cursor and its `:hover` style, and clicking it activates it. Before, the pointer was over the paragraph around it. Links are underlined by default, as in a browser.
- `ruin render --time` draws animations at that time. Before, it drew each one at its start.
- The playground has two new samples. Animation shows keyframes and transitions. Stress animates 4,800 tiles with 14,400 animations; turn on Compare with browser to see a browser draw the same page beside it. The status line shows the last animation event.

## 0.42.6 — Docs build

- The API docs build again: 0.42.4 left a link in them that doesn't resolve.

## 0.42.5 — Rows styled alike

- Block layout reads what it needs of a child's style once for a run of children styled the same, such as the rows of a list, and copies it for the rest.

## 0.42.4 — Handed-on texts

- A full layout pass hands each text that stays the same on to the new layout, rather than sharing it again and letting the old layout's copy go. The old layout keeps only where the text was, which is all that comparing the two needs. A list of rows that changes shape each frame no longer touches the shared count of every text in it twice per frame.
- A splice asks the old layout about a box's children only where the old and new children don't line up, and merges the texts of the rows it draws into its sorted list instead of sorting the whole list again.

## 0.42.3 — Reaches kept

- A splice moves a drawn row's reach along with the row when nothing inside it moved relative to it. Before, it worked the reach out again from everything the row draws, as it now does only for rows that changed inside.
- The patch that follows a splice takes the reaches the splice just worked out, rather than working out those of every row it moves again.

## 0.42.2 — Texts that only moved

- A text that only moved, such as one in a row pushed down by a row added above it, now has its glyph runs moved in place. Before, it was shaped and drawn again. Rows whose height isn't a whole number of pixels hit this every time they moved, because a group's corner snaps to the whole pixel and the text inside lands a fraction away from where it was.
- A splice now looks up where each box and text went in a table rather than searching its seams, so matching a long list costs less.

## 0.42.1 — Fewer allocations at startup

- Starting a Ruin im page now takes 20,000 allocations instead of 34,000. Frames after the first allocate what they did before, which for an idle UI is nothing.
- Widgets given classes with `Ui::class` share one copy of each class string, however many widgets have it. A string that no widget has any more is let go of, so classes made up per row don't pile up.
- An element keeps up to six classes in place, with no allocation of its own. Adding a second class used to allocate. The new `ruin_hash::Packed` list does this, and is `ruin_dom::Classes` for elements.
- Ruin im keeps a container's first six widgets in place too. A container that grows past that reuses the memory of lists let go of before making its own.
- Flex and grid layout keep the measurements a box needs past its first three in one list for the whole tree, reused from layout to layout, instead of a box each. `ruin_flow::Cache` takes the tree's `CacheSpill` in `get`, `store` and `clear`.

## 0.42.0 — Spliced rows

- Adding rows to a scroll container or removing them, as a feed does, no longer rebuilds the display list. Paint cuts out the commands of rows that left the window and builds only the rows that came into it. It splices those in where they belong and patches the rows that moved.
- Each row in a scroll window remembers its run of commands, so it can be taken out without walking the rest of the list.
- Anything the splice can't handle falls back to a full build and leaves nothing half-changed. Examples are a clip inside a row, a window nested in another, or a frame that also restyles the root. A test runs feeds, scrolls, mid-list inserts and removals, and a shadow reaching far outside its row, and compares each against a fresh frame.
- The renderer still uploads the whole list after a splice; splicing on the GPU side comes next.

## 0.41.1 — Sorted windows

- A scroll container's children are kept in drawing order with where they reach, so when its window moves into another chunk, only the children near the old and new windows are looked at. Before, every child was walked, which cost the most in long lists.
- A full build that keeps the layout reuses the previous children as they were, updating only the ones near the window.
- A child that draws far outside its place, such as a shadow reaching many rows away, sends its container back to looking at every child until the order holds again. A test checks this against fresh frames.

## 0.41.0 — Keyframes

- `@keyframes` and the `animation` properties: `animation-name`, `-duration`, `-timing-function`, `-delay`, `-iteration-count`, `-direction`, `-fill-mode`, `-play-state`, and the `animation` shorthand. They animate `color`, `background-color`, `border-color` and `opacity` with any number of keyframes, each easing to the next with its own `animation-timing-function`. Animations can repeat forever, alternate, wait out a delay, hold their first or last keyframe, and pause where they are. Keyframe values are worked out per element, so `currentColor`, `em` and `var()` work in them.
- Animations run on the GPU, like transitions: while one plays, nothing is restyled, laid out, painted or uploaded but the clock. The CPU renderer draws the same frames, and the GPU matches it to within rounding.
- An animation that keeps running doesn't count as a change: `Document::update` returns `Damage::None` for a frame where only the clock moved.
- The caret's blink is now one of these animations, and the user agent stylesheet's `ruin-caret-blink` keyframes can be restyled. The caret stays solid while it moves or you type, and starts blinking once it's still, as before. Nothing runs on the CPU to blink it.
- `Document::wakes_at` is gone. Hosts draw every frame, as any UI does; a frame where nothing changed records nothing and uploads nothing. `ruin view` draws at the display's refresh rate instead of waking for the caret, and the playground no longer sets a timer for it.
- A keyframe that sets a property Ruin doesn't animate is a warning naming what does animate. A `@keyframes` rule with no name, or a keyframe selector that isn't `from`, `to` or a percentage, is a warning, and is skipped.

## 0.40.2 — Counters change length in place

- Text that keeps changing length, such as counters, clocks or live numbers, no longer forces a full repaint every few dozen frames. When a patched glyph run outgrows its place it now moves with room to grow by half again. After that its glyphs grow and shrink in place inside that room, so dead glyphs stop piling up until a rebuild. In a table of 1,000 live numbers this removes the full rebuild that came every 31 frames.

## 0.40.1 — Cheaper chunk changes

- Scrolling a long list into another chunk is much cheaper. Rebuilding the paint used to reset index arrays sized to every box and text in the document: about 3 MB of writes for a 10,000-row list. Now it resets only the entries the last build wrote, so the cost follows the rows drawn, not the rows that exist.

## 0.40.0 — Transform transitions

- `transform` transitions. A box can now transition its `transform` the same way it already transitioned colors and opacity: rotations, scales, translations and skews, including to and from `none`, about its `transform-origin`. Lists with the same functions in the same order mix one function at a time, so `rotate(0deg)` to `rotate(720deg)` turns twice. Other pairs mix as matrices taken apart into translate, rotate, skew and scale, and turn the short way. Turning back halfway returns from where it is, as quickly as it came.
- A running transform transition repaints nothing. Each frame, `Renderer::set_time` works out the moving transform once on the CPU and uploads only the 64-byte records it changed. Clips and layers inside a moving box still clip and fade correctly. A box with a mask, clip path or canvas inside is repainted at each frame instead.
- Hit testing follows a moving box: clicks land on where it is drawn at the document's time.
- `RenderCore::uploaded` now also reports what `set_time` wrote.
- The buttons in `examples/input.html` shrink smoothly when pressed.

## 0.39.0 — Immediate mode

- New `ruin-im` crate (the `im` feature of `ruin`): build UI from Rust every frame, as in Dear ImGui, with `ui.button("Save").clicked()`, and get a styled HTML page out of it. Each widget is a plain element with an `im-` class. It's kept between frames and changed only where it changed, so a frame that builds the same UI costs no layout and no upload. Widgets: text, buttons, checkboxes, radio buttons, sliders, progress bars, text fields, separators, space, rows, grids, groups, draggable windows, collapsing sections, tree nodes, line plots, and HTML of your own. Ids come from labels (`##` and `###` work as in Dear ImGui), with `Ui::id` and `Ui::scope` for lists. Duplicate ids are reported with the line that built them. The default dark theme is a stylesheet any page can restyle.
- Templates: `Document::template` parses markup for one element once, and `insert_template` copies it in without parsing again.
- The event log: `Document::set_event_log(true)`, then `drain_events` lists what input did since you last asked. That covers activations, edits, submits, focus changes, presses, drags and releases, each with the user and the node. Code that builds its UI each frame reads input this way.
- The playground draws every frame, as any UI does, and a frame where nothing changed costs next to nothing. The Play button and the Time box are gone: transitions and animations just run, from when the markup loads.
- The bench runs Ruin's immediate mode as a fourth library in every scene.

## 0.38.0 — Scrollbars and fields

- Scroll containers draw scrollbars. They sit over the content, as on phones, so they never take room from it or cause a new layout when content starts to overflow. Each axis with somewhere to scroll gets a rounded thumb sized to the share of the content in view. A mouse or pen drags the thumb, and a press on the lane beside it pages by most of the view. The standard `scrollbar-width` (`auto`, `thin`, `none`) and `scrollbar-color` (thumb, then track) properties style them. Scrolling redraws only the thumb, along with the one transform it already rewrote.
- `overflow-x` and `overflow-y` now compute together the way CSS specifies: a `visible` axis next to one that scrolls also scrolls. A list with `overflow-y: auto` scrolls sideways when a row is too wide.
- Text in an `<input>` is centered top to bottom, as in browsers, whatever the field's height.
- The caret blinks. It shows again whenever it moves or the field is typed into. `Document::wakes_at` returns when the next blink is due, so a host that sleeps while nothing animates still wakes for it. `ruin view` and the playground do this.
- A real keyboard keeps typing while Ruin's on-screen keyboard is open. Its arrows move the caret instead of the on-screen keyboard's focus, Space types a space, Escape closes the keyboard, and Tab moves on. In the playground, keys typed on the page reach the field in on-screen keyboard mode too.

## 0.37.0 — Input

- Every host now passes its input to the page through one call, `Document::input(user, Input)`. The response says whether the page used the event, what it did (activated, edited, focused, copied and so on), how much scrolling went past the page, and any pinch. A game passes on whatever the UI didn't use. [docs/input.md](docs/input.md) shows how to connect an engine.
- Touch: a tap focuses and clicks. Past an 8-pixel slop a drag scrolls, and letting go while moving flings the content until it stops or hits the end. Two fingers pan and pinch. The new `touch-action` property (`auto`, `none`, `pan-x`, `pan-y`, `pinch-zoom`, `manipulation`) keeps a drag or pinch for elements that want it, such as drawing surfaces or virtual sticks.
- Pens: pressure, tilt, twist and the eraser come through to the page. `Document::pointer` and `pointers` read them back.
- Keys use the web's key and code names on any layout. Ctrl+A selects all on a Cyrillic layout too, AltGr types, dead keys wait for their letter, and Command+Left and Right go to the ends of a field. In a field, Ctrl or Alt with the arrows moves by word, and Ctrl+Backspace and Ctrl+Delete delete by word. Page Up, Page Down, Home and End scroll the scroll container under the focus or the pointer.
- Text fields: a double click selects a word, a triple click selects everything, and dragging selects text. Copy, cut and paste work through the host's clipboard; a password is never copied. `Document::text_input` gives the field's box, the caret and the field type, so a host can open a system keyboard or prompt in the right place; `commit_text` returns its value.
- Input methods: a composition shows in the field, underlined, until it's committed or cancelled. The underline is a `ruin-preedit` element that CSS can restyle. The composition stays put when another user types elsewhere in the field. Password fields turn input methods off.
- Gamepads: the d-pad and left stick move the focus, repeating while held. A chooses, B goes back, the bumpers move through the Tab order, the triggers page, and the right stick scrolls. Each controller can be its own user.
- `ruin view` takes touch, touchpad gestures, every mouse button and the system's input method, with the candidate window kept at the caret. It also shows each element's cursor.
- The web playground now handles input: hover, clicks, touch, pens, the wheel, pinches, keys, the browser's input method and on-screen keyboard (through a hidden text box over the field), the clipboard and gamepads. There's a new Input sample, and a Ruin keyboard option to type with Ruin's own on-screen keyboard instead.

## 0.36.3 — Rows kept culled

- Scrolling a long list into a chunk that shows other rows no longer marks every row it doesn't draw again: rows that stay hidden keep the marks they had, and only rows drawn or hidden anew are marked. For a 10,000-row list this was the biggest part of each such frame.

## 0.36.2 — Tighter scroll windows

- Scroll containers draw about half as much beyond their view: from the start of the chunk the scroll offset is in, through one view's height past that chunk's end. A chunk is now half the view, and at least 128 pixels. Redraws of long lists (adding or removing rows, scrolling into a chunk that shows new rows) draw and upload about half as much.

## 0.36.1 — Chunk changes kept cheap

- Scrolling into the next chunk of a scroll container no longer redraws anything unless a child comes into view or leaves it. When one does, the redraw reuses where each child was last known to draw rather than working all of them out again. On the 10,000-row list this removes the occasional slow frame that 0.36.0 brought in.

## 0.36.0 — Culled scroll containers

- Scroll containers draw only the children near their view: the visible area, plus one chunk on each side. A chunk is the size of the visible area, and at least 256 pixels. Shadows, outlines and transforms are taken into account, so nothing that reaches into view is left out. In the Feed scene, the 200-row list now draws about 60 rows and uploads 37 KB a frame instead of 122 KB.
- Scrolling into another chunk draws the list again only when a child comes into view or leaves it, so virtual lists never redraw this way. Changes to children that stay out of view aren't drawn at all.

## 0.35.1 — Fewer allocations

- Structure edits and full redraws allocate less. The renderer keeps its working lists between builds, and its instance buffers no longer shrink and regrow from one frame to the next. In the Feed scene a frame now allocates about 12 times instead of 23.

## 0.35.0 — Edits in place

- Adding, moving and removing elements no longer redoes the whole page. The next update styles only what changed and splices it into the layout it kept, so only the new boxes and the ones holding them are measured again. In the Feed scene a frame now allocates 23 times instead of 110.
- Virtual lists add their rows the same way when the view grows taller.

## 0.34.0 — Structure edits

- Elements can be added, moved and removed from Rust: `insert_html` parses markup into a parent, `insert_clone` copies an element, `move_node` moves one and `remove` takes one away, each refusing bad edits with an `EditError` that says why. Removing an element lets go of the hover, press and focus inside it, along with its fields, keyboards and scroll offsets. For now an edit redoes the whole page at the next update.
- The benchmark has a new scene, Feed: a 200-row list that gains a row at the top and loses one at the bottom every frame.

## 0.33.2 — Layout scratch let go of

- Laying out a container with thousands of children no longer leaves its working memory held for good. Layout keeps its scratch lists between passes, but now lets go of any over 256 KB. The 10,000-row list holds about 3 MB less, and the hover and live-numbers scenes about 0.5 MB less each.

## 0.33.1 — Smaller patch work

- A restyle that changes most of a page holds less: a patch keeps the list of edits it makes in half the room, 380 KB less on the dashboard.

## 0.33.0 — Smaller display lists

- Display list commands are 88 bytes instead of 120, so every page's list takes about a quarter less memory. The dashboard scenes hold 3 to 4% less memory in all, and the 10,000-row list 2.5% less. Restyling and resizing the dashboard are about 2.5% faster.
  - `Cmd::Border` keeps its four colors as `Rgba8`, straight-alpha RGBA8, the form the GPU renderer already drew them in. The CPU renderer now draws borders in exactly the colors the GPU does.
  - A stroke's dash pattern is shared: `Stroke::dash` is an `Option<Arc<Dash>>`, so `Stroke` and `PathStyle` are no longer `Copy`. An animation whose dash lengths don't change makes its pattern once and shares it across every frame.
- `ruin_paint::Rgba8` packs and unpacks a color as the GPU draws it.

## 0.32.1 — CPU redraws only what changed

- `ruin_paint::cpu::Renderer` draws a page again only where it changed. It keeps the last frame, the glyph and path masks and the layer memory between frames. Given the command ranges an update changed, it draws again only the area where those commands were or now are, and leaves the rest of the frame as it was. The result is checked against a fresh draw, pixel for pixel.
- The web playground uses it when the browser has no WebGPU, so a frame where little changes costs little. It also no longer copies the whole frame for each draw.

## 0.32.0 — Shared layer textures

- Layers at the same depth share one texture. Composited layers (opacity, filters, masks) at the same nesting depth are packed side by side into one texture, and each texture is drawn in a single render pass, with a scissor rectangle and offset for each layer. The masks demo page went from 20 render passes to 2.
  - `RenderCore::targets` lists the shared textures' sizes, and each `Pass` gives the `target` it draws into and its `offset` there. A pass with a host canvas still gets a texture of its own.
- A frame of a masked Bodymovin animation allocates less: 108 allocations per frame instead of 412.
  - Animation masks reuse their part lists and paths from frame to frame, instead of building new ones each frame.
  - The wgpu backend stages small atlas writes in the staging memory it keeps for buffer writes, instead of having the queue create a staging buffer for each write. Large writes, like the first frame's, still go straight to the queue, so the staging memory stays at its normal size.
- `ruin_paint::lottie::Scratch::recycle_cmd` takes back the path or clip parts a command holds, for reuse.

## 0.31.0 — Less memory, and masks that don't stall

- Memory is measured. `cargo run --release -- --memory` in `bench/` reports, per scene and library, the heap held at the end of the scene's frames and the most held at once. The bench workflow adds that table to its summary.
- Ruin holds less. A dashboard of 1,500 cards holds 16.7 MB, down from 21.1 MB; a document of 10,000 rows holds 70.9 MB, down from 97.8 MB.
  - Layout reserves a box per element, not per node.
  - A parsed tree gives back the room its first guess made for end tags.
  - The display list and the renderer's instance arrays size themselves from the last build, and give back what a first build's guess left unused.
  - The text engine's cache keeps its shaped paragraphs in a dense list, not in the spare room of a hash map.
  - Layout's box ids are 32-bit.
  - Block layout reserves room for all of a block's items at once, rather than growing the list by doubling.
  - Layout grows its per-block records as blocks need them, rather than reserving one for every other box.
- Animations with masks no longer stall every second or so. A frame of a masked Bodymovin animation used to allocate about 700 KB; now it allocates about 70 KB, and its occasional spikes fell from 7.5 MB to about 10 KB.
  - An animation's path masks have their own shelves in the glyph atlas. When the atlas fills, those masks are dropped and the glyphs stay, instead of the whole atlas being cleared and every glyph rasterized again.
  - Path and clip masks are rasterized into buffers the renderer keeps, rather than into new ones for each mask.
  - The wgpu backend reuses its layer textures for passes of any size up to their own, rather than only for an exact match. Each pass draws within its own corner of the texture, and textures unused for 120 frames are freed.
  - The wgpu backend keeps each masked layer's bind group until its mask texture changes, rather than building it again every frame.
- `ruin_paint::cpu::path_mask_with` and `clip_mask_with` rasterize into a `MaskScratch` that keeps its memory from mask to mask.
- `Tree::elements` counts the live elements, and `Tree::shrink_to_fit` gives back unused node room. `ruin_paint::fit` trims a list's spare room.

## 0.30.1 — Live numbers pass the fastest

- A table of live numbers updates about 7% faster than in 0.30.0. Text whose characters keep changing now holds its own content and paragraph in the layout and is changed in place, with no check of who else holds them. Paint skips checking each glyph's style for a paragraph laid out as one run. The renderer looks up a run's glyph page, and snaps its baseline, only when they change. Text origins are rounded without a branch.
- `TextLayout::content` and `TextLayout::paragraph` are now `Held<T>`: shared (`Held::Shared(Arc<T>)`) or the layout's own (`Held::Own(Box<T>)`). Both deref to the value as before. Compare them with `Held::ptr_eq`, or with `Held::is` against an `Arc`.
- `Paragraph::one_style` says whether every glyph is known to share the first glyph's font, size and style.

## 0.30.0 — The playground on WebGPU

- The published playground runs Ruin the way a game or an app does. It used to start from nothing for every frame: a new WebAssembly instance, the page parsed and laid out again, and every pixel drawn on the CPU, which cost around 200 ms. Now it keeps one page between frames and updates only what changed. A frame of a playing animation moves the clock and uploads only what it repainted, and Ruin's GPU renderer draws it with WebGPU. Where a browser has no WebGPU, the same kept page is drawn on the CPU.
- `ruin-web` is now a wasm-bindgen module for `wasm32-unknown-unknown`, built with WebAssembly SIMD. `ruin playground --export DIR` expects `ruin_web.js` and `ruin_web_bg.wasm` beside its `index.html` (see the README).
- Ruin's shader parenthesizes a comparison it mixed with `&`, which the browser's WebGPU rejected.
- When the same texts change again, with nothing else changed since, layout reuses where it found them last time. A table of live numbers updates about 7% faster than in 0.29.0.
- Changing text in one color now uploads only its instances. The colors are written only when one changed, which cuts the GPU bytes uploaded per frame by about 11%.
- Releases attach no built copies: Ruin is used from source. A release checks its tag, then publishes the changelog section as the notes.

## 0.29.0 — Threads for big batches

- An update can split a big batch of like work across threads. When thousands of texts change at once, each is checked and shaped on a worker, and the results are applied in order afterward, so the frame is the same however many threads made it. A worker is a shaper of its own on the engine's shared fonts, learning the pairs of characters it meets as the engine does. Text it can't lay out (text needing the platform's fonts, or running right to left) is left for the engine to lay out after.
- New crate `ruin-jobs`, in `ruin` as `ruin::jobs` (with `Jobs` and `Pool` at the top): the one-method `Jobs` trait (run a batch, return when it's done) and the `Pool` a document splits work with. Give a document your engine's job system with `doc.set_jobs(Pool::new(jobs))`, or keep updates on their thread with `Pool::serial()`. `jobs::Scoped(n)` runs a batch on scoped threads, for hosts with no pool and for tests. The default feature `threads` uses rayon's global pool; `default-features = false` leaves rayon out.
- Waking a pool's threads costs about what laying out a thousand numbers does on four-core machines, so a batch is split into runs of at least 2048. A table of 1,000 live numbers stays on the calling thread and is as fast as before.
- Bench: the start from nothing to the dashboard's first frame is now the "Startup" scene, held to a 33 ms budget (two frames at 60 Hz) rather than raced. The run prints whether each library is within it. Every other scene sets each library up before timing.

## 0.28.2 — Leaner glyphs, cheaper changing text

- A laid out glyph is 32 bytes, down from 40: its cluster offset is kept as 32 bits (`Glyph::cluster` is a `u32`). Every paragraph's glyphs take a fifth less memory.
- A glyph run whose text changed is written to the GPU whole the next time it changes, without hashing its glyphs to compare with what was there. A text that changes every frame, such as a counter or a clock, no longer pays for a comparison that always fails. A text that changed once and then only changes color has its instances rewritten rather than its colors alone.
- A patched glyph run's origin is rounded once, not twice. With the two changes above, a resize of the dashboard is about 5% faster and a frame of 1,000 live numbers about 1% faster.

## 0.28.1 — Leaner layout boxes and GPU buffers

- A cold start of the 1,500-card dashboard is 2.7% faster. Each layout box no longer carries a 56-byte copy of the input it was last laid out with. Only boxes of a fixed size keep one, in a side table, since they are the only ones laid out again on their own.
- GPU buffers that outgrow their room are made an eighth bigger than what the build fills, or twice their old size if that's more. Before, they were rounded up to the next power of two. A first build far past the starting size no longer makes, and clears, up to twice the memory it uses: the dashboard's instance buffer is 1.4 MB, down from 2 MB.

## 0.28.0 — The window as a pipeline of threads

- The window runs as a pipeline of three threads, as an engine runs: `ruin view` and `ruin::window` take the system's events on the window's thread, run the page (input, hit tests, styles, layout, the display list) on a second, and upload and present on a third. A long restyle or layout no longer holds up the window's events, and the GPU's work no longer holds up the next frame. `Options::threads` (on by default) or `ruin view --one-thread` turns it off.
- The page's thread sends a frame delta only when something changed, an animation plays, or the system asks for the window again. The render thread hands deltas back after presenting, so the display's vsync paces the page: with two in flight, a busy page never gets more than one frame ahead.
- New: `RenderCore::forget_glyphs` and `Renderer::forget_glyphs` empty the glyph atlas for a display list from another text engine, whose font numbers may name other fonts. The window calls it when it reloads a page.
- The window's input handling is one `Page` type driven by both modes, and is tested without a GPU or a window: input in, frame deltas out, checked against a document of the test's own.

## 0.27.0 — A render core for any GPU API

- New: `ruin::render`, the GPU renderer's core, with no GPU API attached. A `RenderCore` builds and patches a display list's draw data: instance records, atlas coverage, passes and one WGSL shader (`ruin::render::SHADER`). An engine with a renderer of its own (a console's, Unreal's, a custom Vulkan or D3D12 one) owns seven buffers, an R8 atlas and a texture per layer. After each call it grows what the core says to, copies the listed writes, and replays the passes. The crate docs give every binding.
- Writes are byte ranges of the core's own copy of each buffer, so nothing is copied twice. Glyph and path coverage waits in one pooled arena instead of a new allocation per mask.
- `ruin::gpu` (wgpu) is now a thin backend over the core, under 900 lines, and the model for writing your own. Its API is unchanged; `Renderer::core` exposes the draw data it draws.
- The wgpu backend stages all of a frame's writes in one piece of staging memory, patches included (they used one slice per write before).
- A new test replays every write the core lists into plain memory after each kind of change (hover, recolor, text, transforms, transitions, page growth, view moves) and checks that it matches the core's records. It needs no GPU, so a patch that forgets a write fails on any machine.

## 0.26.0 — One crate

- Ruin is one crate from outside: depend on `ruin-ui` and write `use ruin::Document`. It re-exports every stage as a module (`ruin::dom`, `ruin::style`, `ruin::text`, `ruin::layout`, `ruin::paint`).
- Features: `wgpu` adds the GPU renderer as `ruin::gpu`, and `window` adds the live-reloading window as `ruin::window`. With no features, no GPU or windowing code is compiled, for engines that draw with a renderer of their own from the display list or from frame deltas.
- Breaking: the crate that held `Document` is now `ruin-document`, an internal part of Ruin. Code that used `ruin_ui::` uses `ruin::` instead.
- The CLI, the web renderer, conformance and the bench now use `ruin-ui` alone, as any user would.
- Docs: Speedline isn't a dependency. Only its testing method (a CPU reference that the GPU output is compared against) shaped Ruin, and `<scene>` is still planned.

## 0.25.0 — Threads, and the playground plays animations

- Threads: a document and its renderer can run on threads of their own, as a pipeline, so the thread that runs the game loop does no layout at all. After each update, `Document::record_delta` copies what changed into a `FrameDelta`: the commands the update changed, their glyphs, the clock and transitions, and the fonts the text engine gained. The renderer's thread applies it to its `Mirror`, its own copy of the list and glyphs, then patches or prepares from that. Neither thread waits on the other. Both sides cost what changed, not the page's size. Two deltas passed back and forth reuse their buffers, so a steady stream of frames allocates nothing. A skipped delta panics instead of drawing a stale frame.
- Renderers take glyph outlines from any `GlyphSource`: the document's `TextEngine`, or a `Glyphs` of their own on another thread, which shares the fonts' data without copying it. `Renderer::prepare`, `Renderer::patch` and the CPU renderer used to need the document's `&mut TextEngine`, which kept rendering from overlapping the next update. Existing calls that pass the engine still compile.
- `DisplayList` has a `Default`: an empty white page.
- Playground: a page with an animation or transition running plays by itself, as a browser shows it. A one-shot animation stops at its end; Pause holds it until another sample is chosen. Render results say whether the page is `animating`.

## 0.24.0 — Text entry and on-screen keyboards

- Text entry: `<input>` is a one-line text field with `value`, `placeholder`, `maxlength` and `type="password"`. `:placeholder-shown` matches while the placeholder shows. Other `type`s are a warning and act as text.
- Up to eight users edit fields apart, even the same field at once. Each has their own caret and selection, in their own color. One user's typing shifts the others' carets instead of moving them. `Document::value`, `set_value`, `editing`, `selection`, `select`, `selected_text` and `insert_text` drive it from the host.
- In a field, the arrow keys, Home and End move the caret (with Shift, they select), and Backspace, Delete and `Key::SelectAll` edit. Up and Down still move the focus. A click puts the caret by the point. The text scrolls to keep the caret in view. Enter is `KeyOutcome::Submitted`, and edits are `KeyOutcome::Edited`.
- On-screen keyboard: `Document::set_keyboard_mode(user, KeyboardMode::OnScreen)` makes Enter or a click on a field open Ruin's keyboard for that user alone, below the field. It has Shift, a symbols page, Back, space and Done. The user's d-pad stays among its keys, and other users can't focus them. Local players type at once, without a console's own keyboard pausing everyone's input. `ruin view --on-screen-keyboard` turns it on.
- Carets, selections and keys are elements (`ruin-caret`, `ruin-selection`, `ruin-keyboard`, `ruin-key`), so pages restyle them with CSS. Moving a caret repaints only the caret.
- `ruin view` types into fields. It also activates buttons and links on click, and Escape leaves a field before it closes the window.
- Fix: an absolutely positioned inline element (a `span` with `position: absolute`) is laid out as a block, as in CSS. It used to get no box at all.
- Fix: `button` is `box-sizing: border-box`, as in browsers, so `width: 100%` buttons fit their cell.
- `examples/players.html` is a four-player character select, with a name field per player in their own color.

## 0.23.0 — Transitions on the GPU

- CSS transitions: `transition` and its longhands `transition-property`, `-duration`, `-delay`, `-timing-function` and `-behavior`, on `color`, `background-color`, `border-color` and `opacity`. Easings are the named ones, `cubic-bezier()` and `steps()` with every step position. Text that inherits a transitioning color follows it.
- Transitions run on the GPU from the clock. Starting one paints only what the change itself would have painted. After that, a frame where only time moved restyles, lays out and paints nothing, and the GPU renderer uploads four bytes (`Renderer::set_time`). The CPU renderer draws the same frames from `DisplayList::time`, and the two are image-compared along a transition.
- A transition turned back halfway returns from where it is, as quickly as it came (CSS's reversing shortening). One also stops when its property changes without a transition, or when `transition-property` stops covering it. `Document::transitions` lists those running, and `is_animating` stays true while any runs, so `ruin view` keeps drawing until they end.
- Naming a property Ruin doesn't transition yet in `transition-property` is a warning. That property changes at once. `linear()` easing with stops is a warning too, naming what to use instead, and the declaration is ignored.
- `examples/menu.html` fades its buttons' and panel's colors.

## 0.22.1 — Play in the playground

- The playground has a **Play** button: time runs with the clock from the **Time** box, so Lottie clips and CSS animations play. Each frame is drawn as soon as the one before it is shown, so a slow drawing skips frames rather than falling behind; typing a time while playing plays on from it, and a renderer that fails stops playback.

## 0.22.0 — Users, focus and keys

- Users: a document tells up to eight people apart (players at one screen, each with a cursor and a controller), and each has their own pointer, press and focus. `Document::set_hovered(user, element)` and `set_pressed(user, element)` move one user's, and an element stays `:hover` (or `:active`) until every user has left it. `:hover-by(n)`, `:active-by(n)`, `:focus-by(n)`, `:focus-visible-by(n)` and `:focus-within-by(n)` style one user's state, numbered from 1. `set_hovered` takes the user in place of the element it moves from.
- Focus and keyboard navigation, per user. Each user can focus one element, and two can focus the same one: buttons, links with an `href`, text fields and anything with a `tabindex` can take it, unless they're disabled or not rendered. `Document::focus`, `focused`, `is_focusable`, `focus_next` (Tab order, as HTML has it: positive `tabindex`es first, then document order, wrapping around), `focus_toward` (the nearest focusable element in a direction, for arrow keys and a gamepad's d-pad) and `focus_at` (what a click focuses). Moving the focus scrolls the scroll containers it's in as little as shows it, and `element_rect` says where it is for a host that scrolls the page.
- `Document::key_down` and `key_up` take a user's Tab, Enter, Space and arrow keys, acting on that user's focus alone. Enter activates the focused button or link, Space a button when it's let go (`:active` while it's down), and the host is told which with `KeyOutcome::Activated`.
- `:focus-visible` (focus from the keyboard, or from a script after it, not from the pointer) and `:focus-within`. The user-agent style sheet rings focused buttons and links with `:focus-visible`.
- `ruin view` moves the focus with Tab, Shift+Tab and the arrow keys (the arrows scroll the page while nothing is focused), focuses what you click, and prints what Enter or Space activates. `examples/menu.html` is a game menu to try it on.
- The `tabindex` attribute is known, so it isn't reported as a mistake.

## 0.21.2 — One staging piece per frame

- The renderer stages a frame's buffer writes in one piece of staging memory rather than one for each buffer, so a first frame (whose writes outgrow a staging chunk) makes one staging buffer, not several.

## 0.21.1 — Grid items laid out once

- Text in a box with padding or a border is measured at the width its content box has, not its whole width. Before, text a little too wide for its content box could be measured as one line while it was laid out on two, so its box (a card in a grid, say) came out a line short and the text spilled out of it.
- Grids start faster. A grid item that lays out the same whether or not its height is given (a block of text, labels and buttons) is laid out once as its row is sized, rather than measured for the row and laid out again in it.
- Pages start faster when they have no `<svg>` or `<lottie>` tags: the tree is no longer searched for them.

## 0.21.0 — Playground editor with Ruin-aware completion, and a steady drawing

- The playground's editor is Monaco, loaded from a CDN, with a plain text box kept for when it can't load. HTML and CSS are highlighted. Completions and hovers come from `ruin spec`, so they offer what Ruin supports: elements and attributes in the markup; properties in style sheets and `style` attributes, with planned ones marked; each property's keywords and functions; colors; the page's own custom properties; and pseudo-classes in selectors. Diagnostics show as squiggles too.
- The playground's drawing no longer flickers or shows scrollbars that come and go. It is exactly as wide as its pane, measured in fractional pixels (the rounded width could be up to half a pixel too wide), and the scrollbar's room is kept. It's only drawn again when the pane's size really changes. The status line can no longer wrap the header and resize the pane.
- The published playground draws pages that have diagnostics again. Before, any warning or error made it say "can't draw", because the diagnostics spanned several lines of what should have been one.
- Changing text is faster. Glyphs already in the atlas are written in a loop of their own and snapped to the pixel grid with one conversion. Layout marks the boxes it has already gone up through instead of searching the path it took before.
- Benchmark: cold starts upload with no staging memory or buffers for every library, as Ruin's renderer does with each new start, and the other libraries' font textures are uploaded too.

## 0.20.1 — Every library's GPU upload timed the same way

- The benchmark times every library's upload to the GPU the same way: the immediate mode libraries' vertices and indices are written into a wgpu staging belt and copied into GPU buffers inside their timed frames, as Ruin's own upload always was, and each library's commands are submitted after its frame. Before, only Ruin's frames included an upload.

## 0.20.0 — System fonts

- System fonts: `Document::set_system_fonts(true)` (or `--system-fonts` for `render`, `view`, `check` and `dump`, `Options::system_fonts` in ruin-host) finds font families among the fonts installed on the machine, as a browser does. Faces are matched by family name, weight and style, with italic faces and variable weight axes; `serif`, `monospace` and `system-ui` stand for the platform's own families; and characters the chosen font lacks (CJK, Hangul, Devanagari, symbols) are drawn from the platform's fallback fonts. Fonts the host adds come before installed fonts of the same name. It's off by default, so every machine draws a page the same way with the built-in Inter.
- The installed fonts are found by one scan of the platform's font directories per process, which reads only each file's name, OS/2 and fvar tables; a font's file is loaded when a page first names it.
- The local playground has a **System fonts** box, and with it ticked the browser pane draws the markup with the same installed fonts.
- The playground's asset route builds on Rust 1.93 again.

## 0.19.0 — Playground on the web

- The playground is on the web at https://azazel-labs.github.io/Ruin/: the samples to edit, drawn as you type by Ruin built as WebAssembly, in a worker in the page. The Pages workflow builds and publishes it on every push to main, with the conformance report at `conform/`.
- **Compare with browser** shows the same markup as the browser draws it, in a third pane that scrolls along with Ruin's. The font names Ruin draws with its built-in Inter (`sans-serif`, `system-ui`, `Segoe UI`, `Arial` and the like) stand for Inter there too, so the two differ by what each engine does, not by which fonts are installed. It works in `ruin playground` too.
- `ruin playground --export DIR` writes the playground as a static site that draws in the browser, given `ruin-web.wasm` beside it. `ruin-web` is the CPU renderer as a plain WASI command (arguments in, the page on stdin, JSON and RGBA out), so the web build needs no bindings and no unsafe code.
- A restyle in a document with no `svg` element no longer looks for SVG roots to lay out again.

## 0.18.1 — Animations drawn in place

- A list of animations (spinners, say) draws each frame over what it drew. With nothing restyled, an animation that draws as many commands as it did writes them straight into the display list, changing only what differs, instead of drawing every copy afresh and comparing it: a hundred spinners take an eighth less a frame.
- Paths snap to quarter pixels by converting to integers rather than calling floor and round, which are calls into a math library on targets without those instructions.
- The GPU renderer looks up the last few path masks it used before its atlas map, as copies of one animation draw the same few paths over and over.
- A scroll container's scroll range is kept between frames and taken in from what moved in place. A long list whose rows move as it scrolls reads the few rows that moved, not every box it holds, falling back to reading them all when the row that reached furthest no longer does.
- A text that changes is asked first for the sizes that need it unwrapped, so a layout that can't be reused is found before any wrapped line is shaped. A long list that scrolls shapes half as many lines a frame.
- The Profile workflow can match a function by its whole name (`=name` in `within`), so a bench's timed closure isn't matched by the generic named after it.

## 0.18.0 — Text that changes in place

- Plain text that changes in place (a table of live numbers, a clock, a counter) takes a lane of its own. When only text nodes changed, each one plain, in one style, on one line, and still within the size its layout allowed for it, layout shapes the new text straight into its paragraph and leaves every box around it alone, and painting writes the new glyphs straight into the text's command. Text that leaves its envelope, wraps, or is restyled goes the usual way.
- The GPU renderer writes nearby instance records that changed in one copy instead of a copy each, as when a resize changes two records in every row, and places a glyph run's glyphs that the atlas already holds in a tight loop of their own.
- Text that has changed before gets half as many glyphs again to grow into, and three at least, rather than as many again: a table of numbers uploads a quarter less each frame.
- A first frame makes room for its display list and its GPU instances once, from how many boxes, commands and glyphs it has, instead of growing into them.
- glyphux-gpu 0.6.5, which shapes plain ASCII lines in one pass.
- The Profile workflow can show where the time in a function comes from by the Ruin functions that called it (`^name` in `within`), for page faults, the allocator and copies, whose callers are mostly inlined.

## 0.17.8 — Group origins once

- A restyle works out each group's origin once rather than once per box in it, and checks a group's transform by its move alone.

## 0.17.7 — Inline transform checks

- Drawing inside a group costs what it did before groups: the checks for whether a transform only moves things, and the bounds through one, are inlined into the GPU build where every instance and glyph uses them, as is the rounding that snaps each glyph.
- A restyle no longer looks at each element again to tell whether it still draws nothing: whether it's an svg or a canvas is kept from the build, and the media that's playing is only looked up when some is.
- The Profile workflow can profile a base commit on the same runner beside head, with both runs' times, as runners differ more than versions do.

## 0.17.6 — Lighter restyle patches

- A restyle patches each box with less work: a group's transform that's as it was isn't rebuilt and compared, a box with no clip path or mask, before or now, skips building one, and only a box that drew nothing is checked for whether it still draws nothing anywhere.

## 0.17.5 — Cheaper drawing in groups

- Drawing inside a group costs less: on the GPU, culling and placing what's drawn through a transform that only moves from its parent's takes the parent's bounds with the move added, without composing the two, and a group's corner is rounded down inline rather than through a call into libc.

## 0.17.4 — Boxes that draw nothing stay put

- A box that draws nothing and opens nothing (a paragraph in a card: no background, border, shadow, outline, clip, mask or drawing of its own) isn't drawn again when a relayout moves or resizes it, as when a resize widens every card. One restyled to draw something is.

## 0.17.3 — Restyles join across groups

- A restyle that changes every card (a theme) hands out one range again, not one for each card: changed ranges with only the transforms around groups between them are joined, and the GPU renderer passes over a transform in a range that didn't change. `Damage::Paint` ranges can take in those few unchanged transform commands.

## 0.17.2 — Scrolling skips its rows

- Scrolling a list whose rows are groups is cheap again: a patch on the GPU composes again only the transforms that aren't offsets from the one around them (a scroll container's), not one for each row, and works out a row's when something asks for it.

## 0.17.1 — Rows keep their transforms when scrolled

- Scrolling a list whose rows are groups uploads one transform again: on the GPU, a transform that only moves, with none inside it (a row's, a card's), is kept as an offset from the one around it, so a scroll rewrites only the scroll container's record. A patch now uploads only the transform records that changed, not every one after the first.

## 0.17.0 — Retained groups

- Retained groups: a box with two or more children that doesn't clip, scroll, transform or mask draws its background, border and contents in its own coordinates, through a translation to the whole pixel at its corner. When it moves (a resize that reflows cards, a row pushed down by the one above), only that translation is rewritten: what's inside keeps its commands, and on the GPU, its instances.
- Commands inside a group are in the group's coordinates. `DisplayList::flattened` gives the list with those translations folded in, in page coordinates.
- On the GPU, a glyph run drawn through a transform that only moves is placed all at once when the clip holds it, as one with no transform is, and a full rebuild moves its instances from the last upload.
- The CPU renderer places a canvas inside a transform once, where it was placed twice.
- On the GPU, a canvas drawn straight into its pass moves with a transform a patch rewrites, with no rebuild.

## 0.16.11 — Flex text measured from its paragraph

- A flex row's text (a button's label, say) is measured from the paragraph it already keeps, so laying the page out again (a resize) doesn't look its text up again.

## 0.16.10 — One-pass text shaping

- Text that changes each frame is shaped straight into its glyph list in one pass, with no list in between (Glyphux 0.6.4).

## 0.16.9 — Patches skip the carry-over check

- A new paint list no longer looks for text to carry over from a list that isn't there.

## 0.16.8 — Text read as UTF-8 once

- A text that changes (a counter, a clock) is read as UTF-8 once per frame instead of six times: short strings now compare, hash, measure and copy by their bytes.

## 0.16.7 — Colors packed without casts

- Colors are packed for the GPU without a float-to-integer conversion per channel: the four channels are rounded together, in one register. A channel exactly halfway between two 255ths now rounds to the even one.

## 0.16.6 — Paint list emptied in place

- Rebuilding the display list empties the old one in place: only an animation's or svg's path commands are moved out, to keep their path memory, and the rest are dropped where they are rather than each copied out first.

## 0.16.5 — Smaller paint commands

- Display list commands are 120 bytes instead of 144, small enough to copy inline: a gradient brush is shared, and kept in its path's own coordinates, so moving or scaling a path's command (a lottie frame drawn somewhere new, a page drawn at another scale) no longer rebuilds its gradient.

## 0.16.4 — Cheaper glyph run keys

- The GPU backend tells a glyph run that only moved or changed color from one with other glyphs with half as much hashing: a glyph and its place along the line make one word, and the baselines go to a second hash beside it.

## 0.16.3 — Glyph room in one step

- The GPU backend makes room for a run of glyphs that may grow in one step, not an instance at a time.

## 0.16.2 — Texts read out in place

- Reading the layout of moved boxes out again writes each of their texts' layouts over the last one in place. A text with the same content and lines as before keeps what it shares, without dropping and counting it again.

## 0.16.1 — Smaller paint index

- Rebuilding the display list (on a resize, or anything else that moves boxes) writes a third as much per box: where each box's commands are is kept as 32-bit positions, without an `Option` around each. Boxes without an outline skip its corner math.

## 0.16.0 — Fonts learned once per process

- glyphux 0.6.3: what one document's text engine learns of how plain ASCII shapes in each font (the font's analysis, and the kerning between letter pairs) is shared with every document made after it in the process. A second window, a game's next menu or a reloaded page lays out its labels without analyzing the font or shaping letter pairs through the full shaper again. Only the first document to use a font pays for it.
- A minor version: the 0.15 series added floats and `clear`, `contain`, and a long run of speedups to live text, cold starts and restyles.

## 0.15.80 — Shared layout styles

- Building the layout tree, elements that share a computed style share one layout style: the boxes of a page of repeated cards are styled without converting and comparing a style for each. Anonymous text boxes share the default style the same way. Styles with lengths kept for their element (math functions with percentages) or in viewport units are still converted for each.

## 0.15.79 — Paragraph ids per thread

- Each laid-out paragraph gets its id without an atomic operation: a thread takes a block of ids at a time.

## 0.15.78 — Lines added in place

- Text lines are added to a paragraph in place, so a one-line label no longer moves its line in and out of a temporary.

## 0.15.77 — Last face

- The GPU renderer remembers the face its last glyph run drew in, so runs side by side in one font and size (a table of numbers) skip looking their face up again.

## 0.15.76 — Glyphux 0.6.2

- Text uses glyphux 0.6.2, whose one-line path for the usual label or number checks the text, finds its script and shapes it in two passes instead of six: a number that changes every frame is laid out sooner.

## 0.15.75 — Floats

- `float: left | right | none` and `clear: left | right | both | none`, in ruin-flow. Clearance follows CSS 2.2 section 9.5.2, forced clearance included. A block that's its own formatting context (`flow-root`, `overflow` other than `visible`, `contain`) fits beside floats, and a formatting context's root grows to hold its floats. A floated element is blockified, so a floated `span` takes its width and height. A float paints after the in-flow boxes beside it, in the box holding it.
- `contain: none | content | [layout || paint || style]`: layout and paint containment make a box its own formatting context, and paint containment clips as overflow does. `size`, `inline-size` and `strict` report an unsupported value.
- Not yet: text doesn't wrap around floats (a paragraph beside one sets its lines across its whole width), `inline-start` and `inline-end` report an unsupported value, and a float inside an inline element is laid out with the inline's text, with a warning.
- Pages with no floats keep every cached and incremental layout path. While any box floats or clears, a block in another box's formatting context is laid out afresh each time it's asked, since its cache doesn't know which floats came before it.
- Conformance: 3807 of 6800 cases pass, up from 3641 (floats 166 of 200, up from 32).

## 0.15.74 — Fewer calls per box

- Painting a box no longer goes through an array's `map` for its corner radii, border widths and border colors, a loop the compiler left as a call of its own for each: they're built side by side in place. A box with square corners (most boxes) skips working out its radii.
- Glyph runs round their origin with `round_px`, the same result as `f32::round` for every input but in a few instructions, instead of a math library call (a CPU without SSE4.1 has no rounding instruction).

## 0.15.73 — Inlined accessors

- The small accessors other crates call on every element and glyph (the tree's node, parent, child and sibling lookups and its child iterator, a style's lookup, length and color resolution, a layout's box lookups, glyph snapping) can be inlined across crates, so an application built without link-time optimization doesn't pay a call for each.

## 0.15.72 — Single-line glyph runs

- A run of text on one line with nothing cut is painted straight from its glyphs, without checking each glyph for a line break or a cut.

## 0.15.71 — Fewer cold-start allocations

- Every text engine shares the built-in fonts' bytes instead of copying both into each new document, and a paragraph laid out on the ASCII path makes room for its glyphs at once instead of growing their list glyph by glyph. A cold start makes about 2,800 fewer allocations.
- The bench's cold start lets go of each used renderer after timing, as it already made each one beforehand: destroying pipelines is the GPU backend's cost.

## 0.15.70 — Quicker glyph placement

- Glyphs snap to the nearest quarter pixel in one step, counting quarters, and a run finds the slots its glyphs already have without leaving the loop that places them.

## 0.15.69 — display: flow-root

- `display: flow-root`: a block that starts a formatting context of its own, so its children's margins don't collapse through it. 8 more conformance cases pass (3641, 53.5%); most of the rest also float.

## 0.15.68 — Stretch sizes

- `width: stretch` and `height: stretch` fill the space a box is in, less its margins. 48 more conformance cases pass (3633, 53.4%).

## 0.15.67 — Paged glyph slots

- A face's glyph slots are kept in pages of 128 glyph ids, made as runs first draw in them, so fonts whose digits and letters sit at high glyph ids (Inter) find them in the table too. Glyphs snap with a truncating conversion instead of libm's `floor` and `round`.

## 0.15.66 — Implicit grid tracks

- `grid-auto-rows` and `grid-auto-columns` size a grid's implicit tracks (one or more sizes, used in turn). 38 more conformance cases pass (3585, 52.7%).

## 0.15.65 — Implicit head end

- As in HTML, `<body>` closes a `<head>` left open (its end tag is optional), and a second `<head>` inside the first is left out with a `duplicate-head` warning, instead of the whole body ending up in the head. 26 more conformance cases pass (3547, 52.2%).

## 0.15.64 — Dense glyph slots

- The GPU renderer finds a glyph's atlas slot by its id and subpixel offset in a table for its run's font, size, skew and blur, instead of hashing the whole key for every glyph, and rounds a run's origin once instead of per glyph.

## 0.15.63 — ruin playground

- `ruin playground` serves a local page with an editor beside Ruin's drawing of it, redrawn as you type (on the GPU when there is one), with the diagnostics under the editor (click one to select its text), a menu of samples to start from, a time box for animations and a switch to the CPU reference renderer. Edits are kept per sample until Reset.
- Five new examples: flex cards, a grid dashboard, text styles, decoration (gradients, shadows and radii) and transforms.
- `Document::load_links_with` and `load_animations_with` load a page's files from a reader instead of a folder.

## 0.15.62 — CSS roadmap: M6

- `float`, `clear`, `vertical-align`, `filter`, `backdrop-filter`, `perspective` (with `perspective-origin`, `transform-style` and `backface-visibility`) and `content` are planned for a new milestone, M6, and `animation` joins transitions in M3. `ruin check` and `ruin spec` report them as planned instead of unsupported. M6 also plans vello-rendered svg and lottie layers for drawings too large or too animated for the path atlas.

## 0.15.61 — One-pass ASCII lines

- The usual label or number, one run of printable ASCII with no width to wrap in, is shaped and placed in one pass straight into the paragraph (Glyphux 0.6.1's `ascii_line`), skipping the line breaker and the copy from Glyphux's glyphs into Ruin's.

## 0.15.60 — No svg walk without an svg

- `Document::set_text` no longer climbs every ancestor of the text looking for an `svg` on a page without one (about 4% of a Live numbers frame): the document notes whether it has an svg whenever nodes are added.

## 0.15.59 — Every character reference

- Markup decodes every named character reference HTML has (all 2,125, such as `&ZeroWidthSpace;` and `&NotEqualTilde;`, two code points), not a short list; the table is written from the WHATWG's list by `scripts/gen-entities.py`.
- Numeric references read as browsers read them: zero, a surrogate or a number past the last code point is U+FFFD, and 0x80 to 0x9F is the Windows-1252 character there.
- 132 more conformance cases pass: 3,521 of 6,800 (51.8%).

## 0.15.58 — Conformance report fix

- The conformance report reads its results again: a measurement that rounded to a whole number (5.9996 to `6.`) was written as JSON no reader accepts.

## 0.15.57 — Doc fixes

- The API docs build without warnings again, as CI checks: broken doc links in ruin-hash and ruin-flow and a malformed table in ruin-flow are fixed.

## 0.15.56 — Conformance suite

- A conformance suite, in `conform/`, checks Ruin's layout against Chrome's. It holds Taffy's 1,717 test pages, which cover block, flexbox, grid, floats and more, each laid out by Chrome in four variants: border-box or content-box, left-to-right or right-to-left. Ruin lays out each page in its 6,800 cases and compares every element's border box with Chrome's, to the pixel. `cargo run -p ruin-conform --release` prints pass rates by group and variant and the warnings on the most failing cases. It also writes `target/conform/index.html`, a page for browsing the results that draws Chrome's boxes over Ruin's for each case. Today 49.8% of cases match: 74.5% left-to-right and 25% right-to-left, since Ruin doesn't read `direction` yet. `conform/passing.txt` lists the cases that pass, and `cargo test` fails when one stops passing. CI runs the suite on every push, puts the tables in the run's summary and keeps the page as an artifact. `ruin spec` lists the properties Ruin leaves out on purpose under `left_out`, each with what to use instead.

## 0.15.55 — First-build reserves

- A first build sizes its buffers up front instead of growing them as it fills them. This covers the text leaves, the shaping cache, the blocks' elastic records, the layout's lists of texts and items, the display list's glyph buffer and its index of text runs. Building the benchmark dashboard now allocates 17.9 MB instead of 20.5 MB, in 12.4k allocations, and none of these buffers is reallocated along the way. Later builds already reuse the buffers they grew.

## 0.15.54 — smaller layout caches

- A box's layout cache keeps three of its nine measurements in itself and the rest in a box made the first time a node is measured more ways than that, which none of the benchmark's are: the cache shrinks from 392 bytes to 184, and building the benchmark dashboard allocates 2 MB less (22.4 MB to 20.5 MB). Which measurements are kept, and which make way, is as before.

## 0.15.53 — one glyph buffer

- A display list's glyphs are in one buffer, `DisplayList::glyphs`, and a `Cmd::Glyphs` run holds where its are (a `GlyphRun`, read with `DisplayList::run`), rather than a vector of its own: building the benchmark dashboard makes 4,500 fewer allocations (17k to 12.5k), and a renderer reads every glyph from one place. A patch rewrites a run in place when it keeps its glyph count and adds it at the end otherwise; the list is built again once more glyphs are in no run than in runs (and more than 16k). `DisplayList::patch_scaled` copies a patch's commands into a scaled list, in place of scaling each command, and `Cmd::scaled` is no longer public. Two lists are equal when they draw the same glyphs, wherever those are in their buffers.

## 0.15.52 — pooled layout scratch

- Flex and block layout take their item and line vectors from per-thread pools and give them back, so laying a tree out again allocates nothing once the pools hold a vector for each level of nesting: steady frames of Resize and Spinners allocate nothing at all, and Long list's layout nothing.

## 0.15.51 — letter spacing

- `letter-spacing` (`normal` or a length, negative too) spaces page and svg text, where it was planned: it goes after each character, so a ligature or a letter with its marks takes it once, and wrapping, alignment and decorations see the wider text. An `em` is of the font size where it's declared, and descendants inherit those pixels, as in CSS. Changing it lays the text out again. Glyphux 0.6.0 spaces the glyphs as it shapes them. `TextRun` has a new `letter_spacing` field.

## 0.15.50 — Ruin's own box layout

- Ruin lays out with its own crate, `ruin-flow`: a copy of taffy 0.16 (MIT, its notice kept in the crate) cut to the block, flexbox, grid and `calc()` paths Ruin uses. Its lengths are plain 64-bit values rather than tagged pointers, so it has no `unsafe` code, and taffy is no longer a dependency. Layout is unchanged; owning it is what lets its scratch come from pools next.

## 0.15.49 — Conic gradients

- `conic-gradient()` and `repeating-conic-gradient()`, with `from <angle>`, `at <position>` and stops at angles or percentages, in backgrounds (tiled like any layer) and `mask-image`, where they were warnings. The shader takes an angle per pixel, so a cooldown sweep or a pie of any size is one item. New `GradientKind::Conic` and `Paint::Conic`.

## 0.15.48 — Dotted borders

- `border-style: dotted` and `outline-style: dotted`, where they were warnings: round, antialiased dots a border width across, one at each end of a side and a whole number of steps of about two widths between. `Cmd::Border`'s `dashed: [bool; 4]` is now `dash: [Dash; 4]` (`Solid`, `Dashed`, `Dotted`).

## 0.15.47 — Background tiles

- `background-size` (lengths, `auto`, `cover`, `contain`), `background-position` (one or two values) and `background-repeat` (`repeat`, `no-repeat`, `round`, `repeat-x`, `repeat-y`), per layer and in the `background` shorthand, where they were warnings. Each layer's gradient is drawn in its tile by the shader, so a grid, stripes or dots of any size are one item. `Paint::Linear` and `Paint::Radial` have a `tile: Option<Tile>`. `space` and positions from an edge are warnings that say what to use instead.

## 0.15.46 — Decoration styles

- `text-decoration-style` and the `text-decoration` shorthand take `double`, `dotted`, `dashed` and `wavy`, where they were warnings. Double lines sit a thickness either side of the solid one, dots and dashes are a repeating gradient started on a whole pixel, and a wavy line is a stroked path. `Decorations` lines are now `Decoration { color, style }`.

## 0.15.45 — set_class in place

- `Document::set_class` spells the `class` attribute again in place, rather than through a list and a joined
  string: switching a theme class on and off allocates nothing.

## 0.15.44 — Wrapped layouts reused sooner

- Text dropped from the cache gives its wrapped layouts straight back for the next text that wraps, rather than
  when its entry is filled again: a scrolling list makes a fifth fewer allocations a frame.

## 0.15.43 — Pooled damage ranges

- `Document::give_back` (and `PaintIndex::give_back`) take back the ranges a `Damage::Paint` handed out, once
  drawn, for the next update to fill: a host that gives them back makes no allocation for them frame to frame.
  The window host and the bench do. A spinning, steady page now allocates nothing per frame.

## 0.15.42 — Background layers

- Background layers: `background` and `background-image` take any number of gradients, split by commas, the
  first on top, with `background`'s last layer also taking the color. `ComputedStyle::background_image` is now
  a list. `background-color: none`, which was quietly dropped, is now an invalid value warning, as in CSS.

## 0.15.41 — Repeating gradients

- `repeating-linear-gradient()` and `repeating-radial-gradient()`, for backgrounds and masks: the stops, from
  the first to the last, repeat across the whole box. One whose stops span less than half a pixel draws as
  their average color. `Paint::Linear` and `Paint::Radial` gain `repeat`, and `Gradient` gains `repeating`.

## 0.15.40 — Fewer allocations

- Cold start allocates less than half as often (about 49k allocations to 23k on the benchmark dashboard).
  Short strings (text nodes, attribute values, laid-out text and the shaping cache's keys) are kept in place
  in a new `SmallString` up to 22 bytes, and an element's classes and attributes keep one in place with
  `Few`, now in `ruin-hash` and re-exported from `ruin-dom` and `ruin-text`. A text cut for an ellipsis
  reserves its glyphs at once instead of growing. `NodeKind::Text`, `Attr::value`, `InlineText::text`,
  `Element::classes` and `Element::attrs` change type; they read as before through `Deref`.

## 0.15.39 — Border styles

- Border and outline styles `double`, `groove`, `ridge`, `inset` and `outset`, per side. Double draws two
  lines a third of the width each; the 3D styles shade their sides a third darker or lighter, and black still
  shows a bevel. `border-style: dotted` now gives the reason it's refused, as the longhands did.

## 0.15.38 — Text overflow

- `text-overflow: ellipsis`: a line that runs past the end of a container with `overflow: hidden` or
  `scroll` keeps the glyphs that fit and ends in `…`, its shadows and decoration lines cut the same way. Text
  that fits draws as before, and a container that grows, stops clipping or drops the property draws its text
  whole again. A string value is a warning saying why.

## 0.15.37 — Text shadow

- `text-shadow`: any number of shadows, offset and blurred, under the text and drawn even where the text is
  transparent. A blurred glyph is rasterized once and cached like a sharp one, on the GPU and the CPU renderer
  alike. Lengths compute where they're declared, so `em` shadows keep their size in smaller or larger text.
  Svg text reports them, since it doesn't draw them.

## 0.15.36 — Outline

- `outline`, `outline-width`, `outline-style` (`solid`, `dashed`, `auto`), `outline-color` and `outline-offset`:
  a ring outside the border box, its corners following the box's, drawn after the element's children and
  outside its clip. Inline elements ring each line fragment over their text. Changing one repaints in place.

## 0.15.35 — Font shorthand

- The `font` shorthand: style and weight in either order (or `normal`), then the size, an optional
  `/line-height` and the family list, resetting what it leaves out as CSS does. `small-caps`, font stretches
  and system fonts (`caption`, `menu`...) are warnings saying why.

## 0.15.34 — Text transform

- `text-transform: uppercase | lowercase | capitalize` draws text in another case, in page and svg text. A word
  goes on across inline elements, so `<b>wor</b>ld` capitalized is "World". Changing it lays the text out
  again, and new text set in a transformed element is read again rather than copied as written.
  `full-width`, `full-size-kana` and `math-auto` are warnings.

## 0.15.33 — Text decoration

- `text-decoration` draws underlines, overlines and line-throughs: the shorthand (lines, `solid`, a color) and
  the `text-decoration-line`, `-color` and `-style` longhands. As in CSS, an element's lines reach the text of
  its in-flow descendants in the color it declared them in, and not an absolutely positioned box's.
  Underlines and overlines go under the glyphs and line-throughs over them, each snapped to whole pixels; the
  underline's position and thickness come from the font. A text's lines changing color repaint in place;
  lines that come or go draw the text again. Other line styles and `blink` are warnings, as is a decoration
  declared on an svg element, whose text doesn't draw them.

## 0.15.32 — One line held in place

- A paragraph's lines are held like its runs: a single line in place, more in a list (`Paragraph::lines` is now
  `ruin_text::Few<Line>`, which reads as a slice and iterates like one). Most texts are one line, so a frame of
  changing numbers allocates about a third less and a large page about 3,000 fewer times.

## 0.15.31 — One run held in place

- A text's runs and run styles, and the text cache's copy of its runs, hold a single item in place instead of in
  a list of their own (`ruin_text::Few`, also exported by `ruin_layout`; `InlineText::runs` and `run_styles`
  are now `Few`, which reads as a slice). Most texts are one run in one style, so building a large page
  allocates about a fifth less.

## 0.15.30 — Paths compared by identity

- Comparing a repaint with the last one no longer reads a shared path point by point: one path held by both
  lists is equal at once. A Lottie frame that draws a path just as the frame before did keeps that frame's
  path, so a screen of spinners compares each unchanged shape once per copy by identity alone.

## 0.15.29 — Room made up front

- A first build makes room up front for what it's about to hold: the page's nodes (about one per `<` in its
  source), its text leaves, and its display list's commands. Building a large page no longer copies these lists
  over and over as they grow, and an element's first attribute takes room for one, not four.

## 0.15.28 — Names looked up once

- Parsing a page looks up each distinct tag and attribute name among the ones Ruin knows once, not at every
  use: a page of many elements no longer scans the element and attribute lists for each tag. Unknown and
  planned names are still reported every time they appear.

## 0.15.27 — Intrinsic widths without wrapping

- A text's min-content width, when that's all layout asks for (a grid sizing fr columns, a flex row its
  minimums), is its widest word: the text is no longer wrapped at that width just to measure a height nobody
  reads.
- A block's sizes under a min-content and a max-content height, which block layout never tells apart, are
  worked out once.

## 0.15.26 — Plain text changes skip the inline walk

- Text whose characters alone change (a number counting, a label rewritten) takes its new characters straight
  into its leaf, without reading the leaf's inline content again, when nothing was restyled, the leaf is that one
  text node, and the text is printable ASCII that no `white-space` rule changes.

## 0.15.25 — Grids of equal columns laid out directly

- Grids of equal columns (`repeat(4, 1fr)`, `repeat(6, 40px)` and the like) filled row by row are laid out
  without taffy's general grid algorithm: one column share, one height per row, each item placed in its cell. The
  boxes come out exactly as taffy places them; grids of any other shape still go to taffy.

## 0.15.24 — Text moved, not drawn again

- Repainting a page in full (a resize, say) moves the glyph runs of text that only moved from the last display
  list, rather than reading every glyph of every paragraph again. Paragraphs now carry an `id` that changes
  each time they're laid out, which is how paint tells.

## 0.15.23 — Text moved by whole pixels

- A paragraph's text starts on a whole device pixel: its glyphs keep their quarter-pixel spacing from there,
  so text that moves by a fraction of a pixel no longer shimmers. A full build (a resize) moves the instances of
  each glyph run that only moved, all placed in one go, without looking up its glyphs in the atlas again. SVG and
  Lottie text is still placed to a quarter pixel, so it animates smoothly.

## 0.15.22 — Changed text patched a run at a time

- Text that changes is patched a run at a time: a glyph run with other glyphs than before goes straight into its
  slots, with one bounds check for the run, when its room holds every glyph and its clip holds them all. Text
  under a transform, or cut off by a clip, is still placed glyph by glyph.

## 0.15.21 — Glyph runs placed at once

- A glyph run built afresh is placed in its pass all at once when its clip holds every glyph, instead of one
  glyph at a time: one bounds check, one drawn-area update and one draw range per run.

## 0.15.20 — Direct glyph records

- Glyphs go straight to their compact GPU record instead of being built as a full instance and split, so building
  and patching text no longer copies and compares the 64 bytes a glyph doesn't have.

## 0.15.19 — Compact instances

- GPU instances are split into a 32-byte record every instance has, its color, and a 64-byte record with the rest
  that only shapes, borders, shadows, gradients and composites need. A text glyph is now 36 bytes instead of 96,
  so text that changes every frame uploads about a third as much, and full builds write less. A patch reuses an
  instance's own record for the rest and uploads it only when it changed.
- Layout reserves its box arrays for the whole tree before building, and the readout reserves its output, so a
  cold start no longer grows them step by step.

## 0.15.18 — Elastic blocks

- Blocks whose contents only stretch with them now resize without layout. When every box in a block stretches
  across it (auto width, fixed margins and padding, text that no longer wraps at that width) or is a leaf as wide
  as its content with room to spare, like a button, the block keeps a record of its last layout. At any other
  width the record holds for, the boxes in it keep their place and only their widths change. A window resize of a
  page of cards lays out the grid and skips the cards.

## 0.15.17 — Shared box styles

- Layout boxes with the same style share one copy of it. A style is 552 bytes, and a page of 1500 cards has about
  ten thousand boxes but only a few styles, so taffy now reads them from cache instead of walking megabytes of
  copies. Styles are refcounted: one no box has any more is let go of and its place reused.

## 0.15.16 — Glyph runs patched without comparing

- A glyph run patched with other glyphs writes its instances without comparing each with the one it replaces,
  and empties the room it no longer fills in one go.
- The glyph atlas keeps the glyphs it last looked up in a small table ahead of its map: a run of text asks
  for the same few again and again.

## 0.15.15 — Numbers within their envelope

- A number that changes again within its envelope (still one line, as tall, and within its grid column) takes
  it without the questions its box was asked being asked again one by one: what was laid out from its
  answers holds. Any new question it's asked drops the envelope.
- Patched glyph runs upload their room to grow into again: written side by side, runs make one copy, which
  costs less than a copy each of only what they fill.

## 0.15.14 — Patched glyph runs upload what they fill

- A glyph run patched in place uploads its instances only as far as they're filled, or were: the room it keeps
  to grow into, empty on the GPU already, isn't written again. Live numbers uploads about half as much a frame.

## 0.15.13 — Clipped content stays off automatic pages

- What a box that clips its overflow holds (a scroll container's content) no longer reaches the bottom of a page
  of automatic height, as a browser's page doesn't scroll to it: a virtual list of a million rows no longer
  makes the page millions of pixels tall. The root element's and the body's overflow is the viewport's, and
  clips nothing.

## 0.15.12 — Animations found once

- What each `lottie` element plays is found when its `src` or `loop` changes, or an animation loads, not every
  frame: the clock and paint look it up instead of reading attributes. Copies of an animation find whether their
  frame moved once.
- Paths with different keys compare unequal without reading their segments.

## 0.15.11 — Texts on pages of automatic height read out in place

- A text that moves boxes on a page of automatic height reads out again only what it moved, as it already did on
  a page of a set height, unless what moved may have been the page's bottom. The page grows to a new bottom lower
  than the rest. A virtual list's rows that scroll into view no longer lay out the whole page.

## 0.15.10 — Styles counted plainly

- Computed styles live in one store, held by id with plain counts, instead of each in an `Arc`: a restyle of
  thousands of elements took and let go of two atomic references an element, a tenth of a theme change. An element
  reads its parent's style where it is, without holding it.

## 0.15.9 — Glyph patches compare words

- A patch compares each glyph's new instance with its old one word by word, inline, rather than copying both and
  calling out to compare their bytes; changed text was spending a tenth of its frame there.
- Whether a changed text is in a drawing no longer looks `svg` up by name each time.

## 0.15.8 — Wrapped labels shaped the short way

- Glyphux 0.5.9: one-span ASCII text that wraps is broken into lines and shaped from what was already measured,
  without the general paragraph path's script, bidi and item analysis. Min-content sizing of flex text, which
  wraps at every word, gets cheaper with it.

## 0.15.7 — Texts that move boxes read out only what moved

- When a text change moves boxes but the layout keeps its shape (a fixed-height page, the same elements, the same
  viewport), the update reads out only the boxes taffy changed and the texts inside them, in place, instead of the
  whole layout and a diff of old against new. A virtual list whose rows rebind each frame no longer pays for the
  rows that stayed put.

## 0.15.6 — Scroll ranges found once a layout

- The scroll ranges an update finds as it keeps scroll offsets in bounds are kept for scrolling until the next
  layout, so a list scrolled every frame doesn't walk its content twice a frame to find how far it scrolls.

## 0.15.5 — Borders recolor in their color

- A border whose sides are all one color keeps it in the instance's color, so a theme that changes border colors
  uploads four bytes for it, as for a background, rather than the whole instance; colors a few instances apart
  are written in one copy.

## 0.15.4 — Recolors upload colors alone

- The GPU renderer reads each instance's color from a buffer of colors alone. A patch that only recolors (a
  theme switch, a hover) uploads four bytes for each instance it recolors instead of the whole instance, and an
  instance that comes out the same as before isn't uploaded at all.

## 0.15.3 — Animations repaint only their frames

- A box whose animation moved to its next frame, or whose svg drawing changed, repaints only what it draws in its
  content box; its transform, clips, mask, background and border are kept as they were.
- Animations are found by their `src` with a faster hash, and a looping animation's frame is found without a
  call into a software `fmod`.

## 0.15.2 — Labels laid out in one step

- glyphux 0.5.8: a one-span ASCII label whose kerning pairs are known is laid out straight from the font's
  advances, without the paragraph's runs, items and line breaking, so text that changes every frame (a table of
  live numbers) costs less to lay out again.

## 0.15.1 — Styles side by side

- Layout keeps the boxes' styles, caches and layouts in arrays of their own instead of in one record per box, so
  going through a box's children reads them close together: laying out a page of many boxes again (a resize)
  spends less time waiting on memory.

## 0.15.0 — Translates that don't restyle

- `Document::set_translate` moves a box by an offset the host gives, before its own `transform`, as CSS's
  `translate` property does. Nothing is restyled or laid out: the next update rewrites the box's transform, and
  hit testing follows it. `Document::translate` reads it back.
- A virtual list places its rows this way, so a row that moves to the other end of the list no longer has its
  `style` attribute rewritten and restyled; only showing or hiding a row changes its style.

## 0.14.1 — Rows that lay out alone

- An absolutely positioned box whose width and height are set, or fixed by its insets, is laid out on its own
  when something inside it changes: the boxes holding it keep their layout. A virtual list's rows get the
  template's height set on them, so binding a row lays out that row, not the page, and scrolling the Long list
  scene allocates about 14 times a frame instead of 47.
- A virtual list's rows now sit in the block that gives the list its height, which is their containing block, so
  they're as wide as the list's content box wherever the list is on the page.
- Text layout keeps the paragraphs it lets go of to lay out into again, and layout keeps its text buffers between
  updates.

## 0.14.0 — Virtual lists, and inline styles that don't allocate

- `VirtualList` shows a list of any length in a scroll container with a screenful of rows: copies of the
  container's one element child, placed by transforms and reused as the list scrolls, bound to their items by a
  callback. A scroll that crosses one row rewrites one row. It finds the item under a hit, scrolls to an item,
  rebinds items whose data changed, and grows rows when the view grows taller.
- A new bench scene, Long list: a million rows, scrolled as the Scrolling scene's 10,000 are, against Dear ImGui's
  list clipper and egui's `show_rows`.
- A `style` attribute is parsed with lists the cascade keeps, keywords and units are lowercased without
  allocating, and a `transform` list is gathered on the stack and kept in one allocation: restyling an element
  through its `style` attribute went from about 22 allocations to 1.
- `Tree::clone_subtree` copies a node and what it holds.

## 0.13.2 — Restyles that don't read the element

- An element's matched rules are kept with whether it has declarations of its own (a `style` attribute, or an svg
  element's presentation attributes). An element restyled only for its parent's sake that has none is styled
  without reading the element at all.
- The Profile workflow's callers list every function that matches, each with its callers.

## 0.13.1 — Recolors that don't read the layout

- The paint index keeps what each text drew from: its glyph runs' styles, whether each was drawn, and its inline
  spans. A text that's only restyled is recolored from those and the new styles, without reading its paragraph
  or walking its glyphs. A patch that lays a text out again in place keeps them current.
- The Profile workflow takes function names to show the callers of, and lists the hottest lines with their
  functions.

## 0.13.0 — Scroll containers, and a faster frame everywhere

- Scroll containers: a box with `overflow: scroll` or `auto` scrolls by rewriting one GPU transform, however much
  it holds, and hit testing follows it. `Document::scroll_by`, `scroll_to`, `scroll_offset`, `scroll_range` and
  `scroller_at` drive it; `ruin view` scrolls the innermost one under the pointer with the wheel. Content that
  shrinks scrolls back with it at the next layout. The bench scrolls a 10,000-row list in about a microsecond a
  frame.
- Text leaves keep their unwrapped paragraph, ask the engine once per change, and lay out without taffy's general
  leaf algorithm; a text box with no padding, border, sizes or overflow of its own is laid out the same way. Text
  that changes lays out into its last paragraphs instead of the shared cache. Min-content width is read off the
  unwrapped glyphs instead of shaping each word again.
- Glyphux 0.5.4 to 0.5.7: text that fits on a line skips line breaking, ASCII kerning pairs are learned a text at a
  time, and ASCII text whose rules only change beside marks or split ligatures skips the shaper.
- Restyles: an element restyled only for its parent's sake reuses the rules it matched last time. Shared styles are
  kept in sets of four by hash, and an element remembers how its old style differs from the shared one it takes.
- Paint: text that's only recolored keeps its glyph runs and changes their color in place. A patch with many
  changes merges them with a bit per command instead of sorting them. A patched draw command writes its instances
  in place, a full GPU build fills the last build's vectors, and patched text gets more room to grow.
- Lottie: copies of an animation at the same frame and size draw it once, trims reuse shapes they flattened before,
  path keys hash a word at a time, and moving the clock looks only at the lottie elements.
- Against Dear ImGui on the same runner, live numbers take about 40% less time than at 0.12.6, a restyle about 40%
  less, spinners about two thirds less and a first frame about a quarter less.

## 0.12.8 — Every length unit, and calc()

- Lengths take every CSS unit: `vmin`, `vmax`, `lh`, `rlh`, `ex`, `ch`, `cap`, `ic` and their root forms, the
  small, large, dynamic and container forms of the viewport units, and `cm`, `mm`, `Q`, `in` and `pc`.
- `calc()`, `min()`, `max()` and `clamp()` work wherever a length or number does, with percentages, nested, and
  with `var()` inside. One with a percentage resolves at layout against what the percentage is of; a linear one
  costs layout a multiply-add.
- A resize lays out again elements sized in viewport units, which kept their old size when nothing else changed.

## 0.12.7 — Leaves keep their answers once they change

- A text leaf keeps what layout asked it only once its text has changed, so a first frame and a resize don't
  record answers for texts that never change.
- The Profile workflow's totals list functions with what they call, sorted by name.

## 0.12.6 — Fewer allocations at a first frame

- Glyphux 0.5.3: each font keeps the glyph of every ASCII character, so choosing a font for a paragraph no longer
  searches the character map for every character.
- The page's tag and attribute names are borrowed from its source instead of copied, unless they're written in
  capitals. What text leaves answered layout is kept in one list shared by every leaf, not a list each. A first
  frame of the bench's dashboard makes about a quarter fewer allocations.
- A restyle finds the svg each changed element is drawn in by walking down the tree once, not up from each
  element, and paint finds each element's texts from where the last left off.
- The Profile workflow shows who called into libc (copies, mostly).

## 0.12.5 — Text that moves nothing keeps the layout

- When a text changes, its leaf answers again everything layout asked it since it was last measured. If the
  answers are the same (or, in a grid of equal `fr` columns, its width still fits its column), no box moves: the
  boxes holding it keep their layout, and only the text is laid out again, in place, in the last frame's layout.
  A grid of live numbers updates with no layout pass at all.
- The text cache looks a paragraph up with one hash, drops a text's old content as soon as it changes, and keeps
  buffers that a frame still holds for later instead of dropping them. Font choices are remembered per family list.
- Taffy's `content_size` feature, which Ruin never read, is off.
- Live numbers in the bench take about a third less time.

## 0.12.4 — Numbers shaped without the shaper

- Glyphux 0.5.2: printable ASCII that a font only kerns (in Inter, letters but i and j, digits and most
  punctuation) is laid out from the character map, the advances and kerning pairs measured once, instead of going
  through HarfRust each time it changes. A table of a thousand live numbers updates in about half the time.

## 0.12.3 — Text recolored in place

- When a patch changes only a glyph run's color (a theme toggled, a hovered link), the GPU renderer rewrites the
  color of the run's instances instead of building them again: no glyph is snapped or looked up in the atlas.
  Restyling the bench's dashboard takes about a fifth less time.
- The Profile workflow lists the hottest source lines with full paths, inlined code at the line it came from.

## 0.12.2 — Shared styles

- An element that matches the same rules as one styled before it, under the same parent style, with no `style`
  attribute or presentation attributes, takes that element's computed style instead of cascading its own: siblings
  and cousins in lists, grids and tables share one style. Restyling a page (a theme toggled) takes about half the
  time it did, and a first frame less.

## 0.12.1 — Fast hashing

- Ruin's own maps (atoms, the cascade's rule indices and `var()`s, the text cache, glyph and mask atlases) hash
  with a multiply-and-add hasher from the new `ruin-hash` crate instead of the standard library's, which is
  several times the cost per key and guards against inputs chosen to collide that Ruin's keys never are.

## 0.12.0 — Uploads in memory kept

- `prepare`, `patch` and `set_view` stage what they write in memory the renderer keeps from frame to frame, and
  `render` records the copies into its encoder first, instead of each write staging through a new buffer of its
  own. A frame's uploads allocate less and touch no fresh memory.
- `render`, `render_with`, `capture` and `capture_with` take `&mut self`; `set_view` no longer takes the queue.
  `record_uploads` records the staged copies into an encoder for a host that submits them apart from drawing.
- The bench submits each Ruin frame outside its timing, as a host does every frame: before, uploads piled up
  unsubmitted from frame to frame, which made the upload-heavy scenes look slower and the light ones faster than
  they are.
- The Profile workflow annotates the hottest functions by source line.

## 0.11.2 — A box tree of Ruin's own

- Layout keeps its boxes in flat arrays with every node's children in one list, instead of taffy's tree of maps
  and per-node lists, and a rebuild clears and fills the arrays again: building a page allocates less, and a
  rebuild after a change allocates almost nothing for its boxes.
- The bench takes `--library` and `--repeat`, and a Profile workflow samples the bench scenes with perf on a
  runner and reports the hottest functions.

## 0.11.1 — Lighter first frames

- Measuring text keeps one paragraph to lay out into for its sizes, a paragraph wrapped at a new width fills the
  layout it replaces, a text leaf remembers its sizes without a list, and the paint index finds a node's text in
  one sorted list: the first frame of a page allocates about a seventh less.
## 0.11.0 — Svg text

- **Svg text:** `text` and `tspan` draw, at `x`, `y`, `dx` and `dy` (the first of a list), in the page's fonts:
  `font-family`, `font-size` (a bare number is user units), `font-weight` and `font-style`, as properties or
  presentation attributes. `text-anchor` places each chunk; `dominant-baseline` (`auto`, `middle`, `central`,
  `hanging`, `text-top`, `text-bottom`) sets it on its `y`. White space collapses as in SVG.
- Text filled with a color, in a drawing that's only moved and scaled, is glyph runs from the atlas, as crisp as
  the page's text; text in a gradient, stroked, or turned draws its glyphs' outlines. Clip paths, masks, `use` and
  `objectBoundingBox` gradients take its bounds.
- Changing the text in an svg repaints the svg in place, instead of laying out the page again.
- `ruin_paint::build`, `build_indexed`, `rebuild` and `patch` take the text engine as `&mut`, to shape svg text.
- `examples/text.html` shows badges, a chart's labels and a title in svg text.

## 0.10.3 — Hover without allocating

- `set_hovered` walks the old and new hover chains instead of collecting them, and a layout update keeps its
  list of changed text, so moving the hover over a page of buttons allocates about a fifth of what it did.

## 0.10.2 — Restyles that keep their work

- A restyle keeps its lists and its resolved `var()`s for the next, and an element whose custom properties are
  back to a set it had (a theme toggled back) shares that set, so its `var()`s aren't substituted and parsed
  again: toggling a theme on a page allocates almost nothing once it has been both ways.
- `restyle_into` restyles into a list the caller keeps.

## 0.10.1 — Restyles in place

- A restyle writes a changed style into the element's old one when nothing else holds it, and a patch writes
  glyph runs into the display list's runs in place, so a steady restyle allocates about a tenth of what it did.
- `StyleChange` is now `{ node, layout }`: whether layout has to take the change in, worked out during the
  restyle. `Styles::recycle` is gone (there's nothing to hand back), and `affects_layout` lives in
  `ruin_style::computed` (ruin-layout still re-exports it).

## 0.10.0 — Masks

- **Svg masks:** `mask="url(#id)"` (or the `mask` property) on an svg element draws it through a `mask` element:
  by luminance, or alpha with `mask-type`, in its region (`maskUnits`, `x`, `y`, `width`, `height`, by default
  -10% to 120% of the element's bounds), with `maskContentUnits`.
- **Box masks:** `mask` and `mask-image` on a box, with a linear or radial gradient (its alpha masks the border
  box) or `url(#id)` of an svg `mask`, in the border box's pixels. What a mask draws and what it masks repaint in
  place; a mask that changes kind or region rebuilds.
- A group's and a use's bounds are the union of what they draw, so a basic-shape `clip-path`, an
  `objectBoundingBox` clip path and an `objectBoundingBox` mask work on them.
- A `<lottie>` is clipped to its composition's frame, as web players clip it.
- The GPU renderer's mask passes cover their clip, so a patch can move what's inside a Lottie track matte, and
  its atlas grows past 2048 texels when a page fills more than half of it (a page at 2x could overflow it).
- `examples/clips.html` shows box and svg masks.

## 0.9.2 — Lottie track mattes

- **Lottie track mattes** mask the layer they're set on by the layer above it (or the one `tp` names): alpha,
  inverted alpha, luma and inverted luma. The matte layer is drawn only as the mask.
- **Content masks:** `Cmd::PushMask { luminance, inverted }`, `Cmd::MaskContent` and `Cmd::PopMask` draw a mask
  and then what it masks, each into a layer of its own, and composite the second through the first. The CPU
  reference and the GPU renderer agree; `cpu::mask_value` is how much a mask pixel shows.
- `reveal.json` in `examples/clips.html` adds a sweeping shine under an alpha matte and a luma-matte vignette.

## 0.9.1 — Lottie masks

- **Lottie layer masks** clip their layers: add, subtract, intersect, lighten, darken and difference, inverted or
  not, with animated paths and opacity. Expansion and feathering are reported and left out.
- A clip path's parts combine in order: `ClipPart` holds a shape with its `ClipOp` (union, subtract, intersect,
  difference), whether it's inverted, and its opacity.
- The GPU renderer patches a mask clip that changed in place, rebuilding just what's inside it, so an animated
  mask is a paint-only update there too.
- `examples/clips.html` plays a masked animation, `reveal.json`.

## 0.9.0 — Clip paths and use

- **`clip-path`** on boxes and svg elements: `inset()` and `circle()` (on a box, exact rounded-rectangle clips),
  `ellipse()`, `polygon()` and `path()` with their fill rules, and `url(#id)` of an svg `clipPath`
  (`clipPathUnits`, `transform`, `clip-rule`, the union of its shapes and of the shapes its uses draw). A clip
  turns and scales with what it clips; the CPU and GPU sample the same coverage mask (`Cmd::PushClipPath`).
- **`use` and `symbol`:** a use draws the element its `href` names, moved by `x` and `y`, and what that element
  doesn't set itself it inherits from the use, `currentColor` included; a symbol draws in a viewport the use's
  size, fitted by its `viewBox`. Uses nest up to eight deep.
- **Nested `svg` viewports** draw in their own `x`, `y`, `width` and `height`, through their `viewBox`, clipped.
- **Group opacity is a layer** when the group draws more than one shape, so where they overlap isn't darker.
- Fixed: changing something in one svg (a gradient's stops, a symbol, a clip path) didn't repaint other svgs and
  boxes that draw it. The paint index notes those boxes (`PaintIndex::readers`) and a change in any svg repaints
  them.
- `Path::transformed`, `vector::clip_key`, and `cpu::clip_mask` for a clip's coverage.
- A new example, `clips.html`.

## 0.8.1 — Pooled animation frames

- **Animation frames reuse their memory.** Drawing a Lottie frame keeps its working lists, spare paths and
  flattened outlines between frames (`lottie::Scratch`, `Animation::draw_with`), builds static shapes, solid
  layers and fixed gradient stops once at parse, and writes geometry straight into reused paths. A grid of 100
  animated spinners went from 1,681 allocations a frame to 39.
- Patches and updates keep their lists too: `patch`'s edits and changed ranges, `Document::update`'s change queues
  and node lists, and the GPU renderer's patched instances and write ranges.
- `vector::Polylines` holds polylines in one buffer. `flatten`, `dash` and `stroke` read and write it in place of
  a vector per polyline; `PathBuilder::reuse`, `finish_into` and `reserve` refill a path's memory.
- Fixed: a patch that fell back to a rebuild dropped its spare glyph runs and command memory.
- The bench has a Spinners scene.

## 0.8.0 — Lottie

- **`<lottie src="file.json">`** plays a Lottie (Bodymovin) animation, fitted and centered in its box, sized like
  an svg. `loop` repeats it; without it, it holds its last frame. Drawn: shape layers (paths, rectangles,
  ellipses, stars and polygons, groups with transforms), fills (nonzero, even-odd), strokes with caps, joins and
  dashes, linear and radial gradient fills and strokes (highlight focal points, separate alpha stops), trim
  paths (together or one by one), solid and null layers, precomps with time remapping, parenting, anchor,
  position (joined or split), scale, rotation, skew and opacity, with Bézier easing, holds and curved motion
  paths. What isn't drawn is a `lottie-unsupported` warning naming it.
- **A document clock:** `Document::set_time` moves it, `update` repaints the animations whose frame moved as a
  paint-only patch, and `is_animating` says whether to keep drawing. `ruin view` plays animations;
  `ruin render --time S` draws any moment.
- `Document::set_animation` loads an animation from JSON; `Document::open` loads the files `lottie` elements name,
  and `ruin view` reloads when one changes.
- `ruin_dom::json::parse` reads JSON. `ruin_paint::lottie::Animation` parses and draws animations outside a
  page; `build_indexed`, `rebuild` and `patch` take a `Media` (loaded animations and the time).
- `PathGradient::linear` and `PathGradient::radial` build gradients from their geometry, for svg and Lottie alike.
- `examples/loader.html` shows one animation at three sizes.

## 0.7.2 — SVG gradients

- **`linearGradient` and `radialGradient`**, painted with `fill="url(#id)"` or `stroke="url(#id)"` (also from
  CSS), with an optional fallback color. `gradientUnits` (bounding box or user space), `gradientTransform`,
  `spreadMethod` (`pad`, `reflect`, `repeat`), focal points, and `href` chains that pass on stops and attributes.
  `stop` takes `offset`, `stop-color` (`currentColor` too) and `stop-opacity`, as attributes or CSS, so a hover
  rule can recolor a gradient with a paint-only patch.
- `defs` holds them undrawn. A missing gradient paints the fallback, or nothing; one stop paints solid.
- `Cmd::Path` takes a `Brush` (a color or a `PathGradient`) in place of a color. Both renderers evaluate the
  gradient per pixel through the same matrix, so they agree at any transform.

## 0.7.1 — Dashed strokes

- **`stroke-dasharray` and `stroke-dashoffset`**, as CSS properties and presentation attributes: lengths with
  commas or spaces, odd counts repeated, a negative offset counting back. The pattern starts again on each
  subpath, a closed one's last dash joins its first, and a zero-length dash with round or square caps is a dot.
  Up to eight lengths (four written, doubled) are kept.
- `ruin_paint::vector::Dash` and `dash()` cut flattened polylines into dashes; `Stroke` has a `dash`.

## 0.7.0 — Transforms

- **`transform`** with `translate`, `scale`, `rotate`, `skew`, their X and Y forms and `matrix()`, and
  **`transform-origin`** (keywords, lengths and percentages). Everything a box paints, its children included,
  turns with it.
- **Both renderers draw in each item's own coordinates**: backgrounds, gradients, borders and dashes, shadows,
  clips and rounded corners stay exact and antialiased at any angle. A transform that only moves keeps exact
  coverage, and glyph and path masks are filtered through the transform. The CPU and GPU agree to within three
  levels per channel.
- **Changing a transform patches in place:** on the GPU it rewrites one 64-byte record (and those nested in it),
  however much is inside. Gaining or losing a transform rebuilds the list.
- **Hit testing follows transforms**, so a turned button is hit where it's drawn.
- `Cmd::PushTransform` and `Cmd::PopTransform` are new; `ruin_paint::box_transform` gives a box's matrix and
  `ruin_paint::vector` gained `invert`, `is_translation` and `bounds`.

## 0.6.1 — Svg paint is CSS

- **`fill`, `fill-rule`, `fill-opacity`, `stroke`, `stroke-width`, `stroke-linecap`, `stroke-linejoin`,
  `stroke-miterlimit` and `stroke-opacity` are CSS properties**, inherited, as in SVG: a style sheet can paint
  icons (`svg { fill: currentColor }`, `.icon:hover path { stroke: red }`), and a change is a paint-only patch.
  `stroke-width` takes a bare number, in user units.
- **Presentation attributes cascade** as declarations below every author rule, so CSS beats an attribute and an
  attribute beats inheritance. One that doesn't parse is ignored, as in SVG. `opacity` is one of them.
- The svg properties share one block per style until an element sets one, so styles stay the same size for
  pages without svg.

## 0.6.0 — Vector drawing

- **Inline `<svg>`**, with `path`, `rect`, `circle`, `ellipse`, `line`, `polyline`, `polygon` and `g`. All of SVG's
  path data is read (arcs, smooth curves, relative and packed forms); `viewBox` and `preserveAspectRatio` fit the
  drawing to the svg's content box; `fill`, `fill-rule`, `stroke`, `stroke-width`, `stroke-linecap`,
  `stroke-linejoin`, `stroke-miterlimit`, the opacities and `transform` work as in SVG, inherited through
  groups, and `currentColor` is the shape's CSS `color`, so `:hover` recolors an icon.
- **An svg is sized like an image:** by CSS, then its `width` and `height` attributes, with its viewBox's ratio
  for a missing side, and 300 by 150 with nothing to go on. It clips its drawing (`overflow: hidden`), as
  browsers do.
- **A new `Cmd::Path`** draws a path, filled or stroked, through a transform. Strokes are outlined in-house
  (miter, round and bevel joins; butt, round and square caps); the outline fills with the glyph rasterizer, and
  the GPU draws the cached mask from the glyph atlas as one instance. The CPU and GPU agree to within one level
  per channel. `ruin_paint::vector` has the path model, the parsers, flattening and the stroker.
- **Changes inside an svg patch in place:** an attribute or a restyled shape repaints the svg's commands, and its
  `width`, `height` or `viewBox` lays it out again. `Document::set_attr` keeps names lowercase, as markup does,
  so `viewBox` and `viewbox` are one attribute.
- **`aspect-ratio` no longer overrides a given height.** With both `width` and `height` set, CSS ignores the
  ratio; taffy stretched the height to it.
- The dashboard example has a sparkline.

## 0.5.6 — Buttons are one layout node

- **A flex row whose only item would be its text is laid out as that text**, as a block of text already was:
  one taffy node measured inside the box, its text placed where flex layout would put it (`justify-content`
  start, center or end; `align-items` stretch, start, center or end). Buttons, chips and centered captions skip
  the flex algorithm and its allocations. A test lays 700 variants out both ways.
- **Labels too long for a `fit-content` box wrap in the space it has**, as CSS says, where the box used to grow
  to the label's whole width and overflow its container. That includes buttons.
- On the benchmark, a resize allocates 1.6k times a frame instead of 4.6k, and a cold start 111k instead of
  127k.

## 0.5.5 — Restyled elements reuse their old styles

- **`Styles::recycle` takes back a restyle's changes** once they're read, and keeps the old styles nothing else
  holds; the next restyle writes changed styles into them instead of allocating. `Document::update` hands
  them back.
- On the benchmark, a theme switch over 6,000 elements allocates 1.2k times a frame instead of 7.2k.

## 0.5.4 — Glyph runs are filled again

- **Paint keeps the glyph runs it replaces** and fills them for the next ones. `patch` takes the `PaintIndex`
  mutably to keep them, and the new `ruin_paint::rebuild` builds a list again over the old one and its index,
  reusing their memory. `Document::update` uses it when a change can't be patched.
- On the benchmark, 1,000 live numbers allocate 243 times a frame instead of 1.2k, a theme switch 7.2k instead
  of 10.7k, and a resize 4.6k instead of 13.6k. Pixels are the same as before.

## 0.5.3 — Layout reads out into the last pass's memory

- **A box's children are a run of one shared item list**: `BoxLayout::children` is a range, read with
  `LayoutResult::children(box)`, and the top-level items are `LayoutResult::root()`.
- **`Layouter::recycle` takes back a result that's done with**, and the next pass fills its buffers instead of
  allocating. `Document::update` hands back each replaced layout.
- On the benchmark, 1,000 live numbers allocate 1.2k times a frame instead of 2.2k, and a resize 13.6k instead of
  19.6k.

## 0.5.2 — Shaping and inline text reuse their memory

- **Dropped shaping-cache entries and replaced leaf contents are filled again** instead of freed: their text, run
  and glyph buffers, and their paragraphs once the last layout that shared them lets go (by the next pass).
- On the benchmark, 1,000 live numbers allocate 2.2k times a frame instead of 11k.

## 0.5.1 — Aligned text without a copy

- **Centered and right-aligned text is aligned as it's painted**, not by copying its paragraph out of the shaping
  cache: `TextLayout` carries the alignment still to apply and its width (`TextLayout::shift`), and the new
  `TextEngine::layout_unaligned` returns the cached paragraph as it is. Pixels are the same as before.
- On the benchmark, 1,000 right-aligned live numbers allocate 11k times a frame instead of 14k.

## 0.5.0 — Your engine draws between Ruin's UI

- **`<canvas>` is where the host draws.** A canvas paints a new `Cmd::Host` at its content box, in paint order, and
  `Renderer::render_with` calls the host there with the command encoder, the target, the canvas's viewport and a
  scissor (`HostDraw`), then draws the rest of the page over it. A game draws its UI, then its forward-rendered
  scene, then a HUD on top, in one frame, with its own pipelines and depth buffer.
- A rectangular canvas is drawn straight into the target (one render pass break, no copy) and moves with no
  upload. A rounded one, or one in a rounded clip, gets a texture that Ruin composites with antialiased corners,
  and one in an opacity layer is drawn into the layer, so the opacity applies.
- **The CPU reference draws canvases too:** `ruin_paint::cpu::render_with` asks the host for an image of each
  canvas's pixels. The GPU parity test checks a host's drawing in plain, rounded, clipped, faded and moved
  canvases.
- A canvas is a block, 300 by 150 unless styled, and its children are fallback content that isn't rendered.
- Layer textures now use the renderer's target format, so a host sees one format everywhere.
- `Renderer::capture_with` captures with a host; the `engine_canvas` example draws a scene between a menu and a
  HUD.

## 0.4.2 — A box of text is its text

- **A block whose only content is one run of inline text** (a label, a `<span>` in a flex row, a grid cell, a
  button) is laid out as that text's leaf: taffy measures the text directly inside the element's padding and
  border, instead of laying out a block around an anonymous leaf. Layouts are the same as before, with a node
  fewer per such element and no block layout pass for it.
- On the benchmark, 1,000 live numbers allocate 14k times a frame instead of 19k, a resize 20k instead of 23k,
  and a cold start 133k instead of 145k.

## 0.4.1 — Shaping allocates less

- **Glyphux 0.5.1**, whose paragraph layout keeps its working memory between calls, reuses a one-line
  paragraph's measured glyphs instead of shaping it again, and skips the bidi algorithm for text without
  right-to-left characters.
- **The text engine reuses its buffers too**: a paragraph's font lists live on the stack, and its spans and
  Glyphux's layout are kept between paragraphs, so laying out new text allocates only what the result keeps.
- On the benchmark, 1,000 live numbers allocate 19k times a frame instead of 45k, and a cold start 145k times
  instead of 334k.

## 0.4.0 — Geometry changes patch

- **What moves is patched, not rebuilt.** After a relayout, `Document::update` compares the new layout with the
  old one; when the page has the same boxes and texts and fewer than half of them moved, it repaints only the
  restyled and moved ones and returns `Damage::Paint`. A live number that changes width, or a row that grows near
  the bottom of a list, no longer rebuilds the display list or uploads all of it.
- **`ruin_paint::patch` takes the texts whose layout changed** (a new `texts` argument), repaints moved boxes,
  updates the list's page size, and refuses (returning `None`) when a box's clip moved.
- **Glyph runs have room to grow on the GPU.** Each glyph run gets a quarter more instances than it draws, unused
  ones draw nothing, and `Renderer::patch` takes a page that grew or shrank, so a counter that gains a digit is
  still patched in place.
- On the benchmark's 1,000 live numbers, each frame now uploads 0.76 MB instead of 3.8 MB; a theme switch
  allocates 10.7k times instead of 18k.

## 0.3.0 — Incremental updates and the benchmark

- **Live documents update in place.** `Document::update` brings the live frame up to date with what changed since
  the last one and returns the `Damage`: `None`, `Paint` (the display list's command ranges that changed) or
  `Full`. Changes restyle only the subtrees they can reach (a class or state tested from an ancestor restyles
  below it), layout keeps its taffy tree and text leaves and updates only the nodes that changed, and a change
  that moves nothing rewrites just its commands in place.
- **Mutations:** `Document::set_class`, `set_attr`, `set_text`, `set_state`, `set_hovered`, and `hit_test`, which
  finds the innermost box under a point (respecting `pointer-events` and `visibility`). `current`,
  `current_with_engine` and `element_by_id` read the live document.
- **The GPU renderer patches.** `Renderer::patch` rewrites only the instances of the commands a paint-only change
  touched, falling back to `prepare` when their count changes; it matches the CPU reference pixel for pixel.
  `Renderer::capture` reads a frame back and `Renderer::uploaded` reports the bytes the last upload wrote.
- **Hover and active in `ruin view`**: the pointer hovers the element under it and its ancestors, and the left
  button presses them. The dashboard example has hover styles to show it.
- **Text is shaped once.** The text engine keeps every paragraph's layout and reuses it at any width it fits in,
  aligned any way (`TextEngine::measure`, `layout_shared` and `trim`); `Paragraph` no longer has a `width`.
- **Layout persists:** `ruin_layout::Layouter` keeps the tree between passes, and `TextLayout` shares its text and
  styles (`InlineText`) and its paragraph through `Arc`s.
- **The cascade allocates far less**: the initial style is shared, and a `var()` declaration is substituted and
  parsed once per set of custom properties instead of once per element.
- **The benchmark workspace (`bench/`)** runs the same scenes in Ruin, Dear ImGui and egui on CI runners: idle,
  hover, live numbers, restyle, resize and cold start, with CPU time, allocations and bytes per frame. Since
  0.2.0, allocations per frame on its 10,500-node dashboard fell from 694k to 23k for a resize, from 153k to 18k
  for a theme switch, and from 872k to 334k for a cold start; 1,000 live numbers went from 157k to 46k.

## 0.2.0 — The GPU renderer and a live window

- **GPU renderer (`ruin-wgpu`).** Display lists draw on wgpu, native or WebGPU, as one instanced quad per
  fill, border, shadow or glyph, with the CPU reference renderer's analytic coverage in the shader. Gradients,
  per-side and dashed borders, outer and inset shadows, rounded clips and nested opacity layers (rendered into
  textures sized to their content) all match the reference to within rounding, and a test renders every example
  and a page of every item kind both ways to keep it so. Glyphs are rasterized once into an atlas texture. Each
  item is a 96-byte record with room for the transform and animation indices to come.
- **`ruin view`** opens a page in a window, drawn on the GPU, and reloads it when the page or a style sheet it
  links to changes. A version with errors is reported and the window keeps the last one without. It draws only
  when something changed, and scrolling (the mouse wheel) is one uniform write, not a new upload.
- **`ruin render --gpu`** renders with the GPU renderer instead of the CPU reference.
- **For hosts:** `Document::engine_mut` (for rasterizing glyphs) and `Document::linked_files` (what to watch).

## 0.1.0 — Ruin: the headless pipeline (M0)

The first version: an HTML and CSS subset in, a PNG out, and a diagnostic for everything in between.

- **Markup.** A strict HTML-shaped parser: lowercase tags, closed elements, quoted attributes, entities, comments,
  `<style>`, `<link rel="stylesheet">` and `style` attributes. Every problem is a diagnostic with a code and a span,
  and unknown elements and attributes suggest the nearest real one.
- **CSS.** A tokenizer, style sheets, selectors (type, class, id, attribute, compound, descendant, child and nine
  pseudo-classes), and a rule-indexed cascade with inheritance, custom properties and `var()`. 97 properties parse
  to typed computed values, and shorthands expand. Planned properties warn with their milestone, and
  unsupported ones say why.
- **Layout.** Block, flex and grid through taffy, with text measured by shaping: whitespace collapsing, `<br>`,
  `white-space`, `text-align`, `line-height`, and min- and max-content sizes.
- **Text.** Glyphux shaping and line breaking, with Inter 4.1 built in (variable weight, upright and italic; Latin,
  Greek, punctuation, arrows and symbols). Hosts register their own fonts by family name.
- **Paint.** A display list of rounded-rect fills (solid colors, linear and radial gradients), per-side borders
  (solid, dashed), outer and inset box shadows, glyph runs, clips and opacity layers. The root's or body's
  background becomes the canvas. The CPU reference renderer draws the list with analytic coverage.
- **The `ruin` command:** `render` to PNG at any scale, `check` with text or JSON diagnostics, `dump` of the
  laid-out boxes, and `spec`, the supported subset as JSON.
