# A map of the code

Where to look, and what the words mean. [design.md](design.md) says why it's made this way; the top of each file says
what's in it.

## A frame, from a change to pixels

A page is kept between frames, and so is everything made from it. Each stage changes what it kept, or makes it again when it
can't.

| Stage | What it does | Where | What it keeps |
|---|---|---|---|
| Read | Markup and CSS become a tree and style sheets | [`ruin-css`](../crates/ruin-css/src): `dom`, `style/sheet.rs`, `style/selector.rs`, `style/props` | `Tree`, `StyleSheet` |
| Style | Which declarations each element gets, and what they come to | `ruin-css`: `style/cascade` | `Styles`, of a `ComputedStyle` each |
| Animate | Animations and transitions start, stop and follow the clock | [`ruin`](../crates/ruin/src): `document/animate.rs`, `document/transition.rs` | `Track`s |
| Lay out | Where every box and line of text goes | [`ruin-layout`](../crates/ruin-layout/src): `layout` turns the page into boxes, `flow` does CSS's sums, `text` shapes text | `LayoutResult` |
| Paint | The boxes and text become a list of drawing commands | [`ruin-paint`](../crates/ruin-paint/src): `paint` | `DisplayList` of `Cmd`s, and its `PaintIndex` |
| Prepare | The commands become the records a shader reads | `ruin`: `render` | `RenderCore` |
| Draw | The records are uploaded and drawn | `ruin`: `gpu` for wgpu, or an engine's own code; `paint/cpu.rs` draws the list without a GPU | textures and buffers |

For SVG export, [`ruin::svg`](../crates/ruin/src/svg/mod.rs) reads the display list after paint.
`Document::render_svg` supplies the fonts for the glyph outlines. Its `pictures.rs` draws what SVG can't say on the
CPU, and embeds it.

`Document::update` runs the first five, in [`document/update.rs`](../crates/ruin/src/document/update.rs): its
`update_with` reads as the list of steps, and `document/update/` has a file for each. That's the place to start.

## Which crate, which folder

- **`ruin`** is the crate people add. `document` is the page and all it does with input, focus, scrolling, text fields and
  the rest: about a hundred files side by side, so search their first lines. `render` is the draw data and `gpu` is wgpu's. The
  ways to write UI are `im`, `widgets`, `components`, `bind` and `rnx`. `window`, `terminal`, `surface` and `cast` are places to
  show a page. `reflector` is the inspector, `remote` is the inspector from another machine, and `src/bin/ruin` is the
  command.
- **`ruin/src/history.rs`** keeps an application’s undo and redo steps. Each step holds one edit or a committed group.
- **`ruin/src/pages.rs`** keeps requested chunks until they leave the view. `pages/children.rs` keeps a cache per
  open branch and indexes group headings by their file counts.
- In **`ruin/src/collections`**, an `Axis` maps stable keys to display positions and pixel offsets.
  `Tree` walks open branches, `Selection` keeps the range anchor and `Edits` keeps drafts by key.
  `widgets/grid.rs` mounts only the cells in view and any focused editors. A draft outlives its cell.
- **`ruin/src/document/commands`** holds the optional registry behind `ruin::commands`. A command is a host
  operation with a stable name. `shortcut.rs` matches keyboard and gamepad input and `buttons.rs` connects
  existing controls at `Document::act_on`. An invocation records the target, source and handling scope for the host.
- In **`ruin/src/bind/model`**, `markup.rs` reads brace expressions in text and attributes. `blocks.rs` groups siblings
  into branches, loops and component instances. `blocks/props.rs` resolves inputs, two-way bindings and loop names.
  `Model::writer` applies edits and records their paths for front ends and `PageOf`.
  `blocks/instance.rs` connects slots and events to their callers. `blocks/live.rs` keeps the
  active nodes and keyed rows up to date, and `blocks/seen.rs` passes over the rows and components that read nothing that
  changed (`Watch` is what one reads, `Seen` what it last saw). `blocks/library.rs` indexes named templates for other front ends
  and shares a compiled `Plan` between hosts with the same template, input names and filled slots.
  `Expr::Fallback` evaluates `??` lazily. `Model::check` records guarded and required reads for tools and `PageOf`.
  `ComponentLibrary::describe` uses the same compiler to infer `ComponentInfo` without mounting a host.
  Each host owns its model and live nodes. `Part::Slot` keeps the same position across changes to the caller's inputs
  and slots. Each live slot supplied by a front end has a `Reconciler` in `blocks/live.rs`.
- **`ruin/src/rnx`** is the front end for `.rnx` files, on the same public `ruin::reconcile` and `ruin::bind` that any front
  end has. `markup` turns the markup in a file into calls that Rune compiles, and keeps a `Site` for each tag: what it is and
  where. `node.rs` is what those calls make, `tree.rs` runs the components and keeps each one's hooks, and `tell.rs` tells
  the reconciler what came out. `ui.rs` is the frame that ties them together. `src/bin/ruin/rnx.rs` opens one for the command.
  `format/` is `ruin fmt`: it reads a file into a `Doc`, what its lines are made of before it's known where they end, and
  prints that. `editor/` is what an editor asks about these files, as `editor::Editor`: `scan.rs` reads one that's cut off
  where someone is typing, `outline.rs` has what each file declares, `meaning.rs` what a name is, and `infer.rs` what a value
  could be. `src/bin/ruin/lsp.rs` is that as a language server, and `plugins/vscode` the extension that starts it.
- `ruin-css/src/dom/markup/components.rs` finds component links and checks the linked files.
  `ruin/src/document/component_files.rs` loads the definitions beside their links before binding.
- `ruin-css/src/dom/markup/bindings.rs` identifies retired bindings for the parser and model.
  `ruin/src/bin/ruin/upgrade/bindings.rs` rewrites them in pages and embedded markup.
- **`ruin-css`, `ruin-layout` and `ruin-paint`** are its stages, apart so that a change compiles less. Each only knows those
  before it. `ruin` has them at the same paths, so `ruin::paint` is `ruin-paint`'s `paint`.
- **`ruin-capi`** is the C library that engines and other languages use. **`ruin-web`** is the playground's page and
  renderer in a browser. **`ruin-app`** is a small way to make apps from Python, Swift, Kotlin and Ruby. **`ruin-macros`** has `ui!` and the derives. **`ruin-emoji`** and
  **`ruin-precompiled`** hold a font and shaders.
- **`conform`** compares with the web's standards and a browser's measurements, **`bench`** times, and **`xtask`** has the
  chores (`cargo xtask`).

## Words for changing what's kept

These sound alike and aren't. The first five are ways to bring the display list up to date (`ruin-paint`'s `paint`), least
work first. An update tries the cheapest that fits.

| Word | The change | Where |
|---|---|---|
| **recolor** | Only colors changed: they're written over the old, and nothing is drawn again. | `recolor.rs` |
| **scroll** | A scroll container moved: one transform is written. | `repaint.rs` |
| **patch** (or repaint) | What changed draws as many commands as it did: they're written over the old. | `repaint.rs` |
| **slide** | A container scrolled so far that other children are in view: those come in and the rest go. | `splice.rs` |
| **splice** | Boxes or texts came or went: their commands are put in or cut, and the rest are renumbered. | `splice.rs` |

Two happen inside a patch, for one box in it that can't keep its commands:

| Word | The change | Where |
|---|---|---|
| **resize** | Its background or border takes more or fewer commands. It isn't about the box's size. | `resize.rs` |
| **redraw** | It opens something else, or is drawn now and wasn't: it's drawn again whole, with what's in it. | `redraw.rs` |

When none of them fits, the list is **rebuilt** from the layout. A **fallback** is the reason one didn't (`Fallback` in
paint, `RenderFallback` in the render core); the inspector and `PaintPath` show which way each update went.

Some of the words come back in other stages, for the same idea about something else:

- `Damage` is what an update tells a renderer: nothing, some commands (`Paint`), a `Splice`, or everything (`Full`).
- The render core has its own **patch** and **splice** ([`render/patch.rs`](../crates/ruin/src/render/patch.rs)), which do to
  the shader's records what those did to the list. **Prepare** makes the records anew.
- The layout has a **splice** too (`Layouter::splice`): elements added or taken out of the kept boxes. The document's
  `Splices` are the elements that waits for.
- **Restyle** is the cascade for some elements. **Relayout** is a layout again of some or all boxes.
- A **reshape** is an update whose layout has other boxes than the last, taken in by a paint splice.

## Words for what's drawn

- **Command** (`Cmd`): one thing to draw, or the start or end of a group. A box's or a text's are a run of the list, and the
  **paint index** says which.
- **Decor**: a box's shadows, background and border, drawn before what it holds. Its **outline** comes after.
- **Group**: a box whose contents are drawn from its own corner, so that moving it writes one transform.
- **Layer**: a texture that something is drawn into first (`opacity`, a blend, a filter, a mask). A **pass** is the GPU's work
  to fill one, and the page itself is the root pass.
- **Instance**: what the shader reads for one rectangle or letter: a **hot** record, read for every one, and sometimes a
  **cold** one with what few need.
- **Track**: a property that moves with the clock. The shader works out many of them, so those frames change nothing in the
  list.
- **Window**: in paint, the children of a scroll container that are drawn, those in view and a few around them. (In
  `ruin::window` it's a window on the desktop.)
- **Host**: the program that shows the page, such as a game. A **canvas** or **host slot** is a box that the host draws.

## The frames

"Frame" is in many names. These are the ones you'll meet:

| Name | What it is |
|---|---|
| `document::Frame` | A page's styles, layout and display list, as of one update. A document keeps the **live** one; `Document::frame` makes a **fresh** one, from nothing, to compare with. |
| `FrameDelta` | What an update changed, sent to a renderer on another thread. |
| `FrameReport`, `FrameStats`, `FrameCosts` | What drawing one cost, for the perf overlay and the inspector. |
| `FrameCapture`, `RecordedFrame` | One kept by value, to look into later. |
| `FrameRecord` | A line of the history: which way an update went, and why. |
| `AppFrame`, `CanvasFrame` | What your code is given each time a window draws. |
| `fx::effect::Frame` | What an effect is given to draw with. |
| `layout::frame::Frame` | No picture at all: which way a box's text and lines run (a frame of reference). |

## Making a change

- **A CSS property**: `style/props` in `ruin-css`. The compiler, and the tests of `props`, name most of the places it goes.
- **How something is drawn**: `ruin-paint` for the commands, `cpu.rs` and `render/paint.wgsl` for the pixels. Those two
  change together.
- **A way to do less work**: it has to come to what a fresh frame does. The `random_changes` tests of `ruin::document`
  make thousands of changes and compare; `RUIN_SEEDS=0..5000 cargo test -p ruin --lib random_changes` tries more.
- **Something slow**: [profiling](profiling.md), and the [performance rules](design.md#performance-rules).
