# Using Ruin

Everything about building with Ruin: its tools, what it supports, its Rust API, embedding it from C, and how
it is checked against the browser and measured. The [README](../README.md) has the overview, and
[design.md](design.md) the plan and what differs from a browser.

## The `ruin` command

It draws, checks and opens a page with no app around it. [Rust](https://rustup.rs) 1.93 or later installs it:

```sh
cargo install ruin --features cli,inspector
```

On Linux it also needs libudev's headers, which reading gamepads takes: `apt install libudev-dev` on Debian and
Ubuntu, `dnf install systemd-devel` on Fedora.

That's the version on crates.io, which gets a new one often. This guide describes main, which has more: add
`--git https://github.com/Azazel-Labs/Ruin` to install that instead.

```
ruin render page.html -o page.svg [--size WxH|Wxauto] [--time S]      export a single scalable frame
ruin render page.html [-o page.png] [--size WxH|Wxauto] [--scale N]   draw the page to a PNG (--gpu: on the GPU,
                                                                       --time S: S seconds into its animations;
                                                                       editor.rs and the other Rust samples too;
                                                                       --overdraw: a heat map of GPU overdraw;
                                                                       --paper bw: as electronic paper shows it)
ruin view   page.html [--size WxH] [--renderer auto|gpu|software]                                    a live window that reloads as you edit
ruin view   im.rs | widgets.rs | both.rs | editor.rs | gallery.rs |  the samples built from Rust, in a window as an
             table.rs | hud.rs | servers.rs | asset-tree.rs | grouped-files.rs | asset-library.rs | commands.rs
                                                                       app runs them (--fps: rate in the title,
                                                                       --gpu-passes: GPU time per pass, printed,
                                                                       --no-vsync: uncapped)
ruin record page.html -o clip.webp [--do "move #play; click"]         play the page as a user would (glide the
                                                                       pointer, click, drag, type, keys, scroll)
                                                                       and write an animated WebP of it
                                                                       (--script FILE: steps a line; --gpu;
                                                                       targets: #id, x y or "Button text";
                                                                       resize W H S lays the page out again
                                                                       at a new size inside the clip;
                                                                       key Ctrl+Shift+W opens the inspector)
ruin capture page.html | hud.rs | frame.ruincap [-o frame.ruincap] what a frame cost and why: the update's stage
                                                                       times, paint path and fallback reasons, the
                                                                       findings (what to change, costliest first),
                                                                       the costliest draws (--draw N, --pixel X Y,
                                                                       --png, --heat, --gpu-time, --frames N,
                                                                       --frame N: of a recording's);
                                                                       --from ADDRESS: an app on another device
ruin inspect ADDRESS[:PORT] [--code CODE]                             a page another program or device draws, beside the
                                                                       inspector
ruin check  page.html [--json]                                        report every problem; exit 1 on errors
                                                                       (--access: what a screen reader or a finger can't
                                                                       use; --deck: small text on a Steam Deck;
                                                                       --browser on render, check and dump, experimental: read a
                                                                       page written for browsers, as the Browser component does)
ruin dump   page.html [--json]                                        the laid-out boxes and text
ruin cook   page.html | folder [-o DIR]                               parse pages now, for a game to open them without
                                                                       doing so (see "Pages cooked for a build")
ruin upgrade [folder] [--from 0.220] [--write]                        move a project to this Ruin: show what has another
                                                                       name now, or change it (see "Moving to a newer Ruin")
ruin playground [--port N] [--no-open]                                edit a page in a browser and see it drawn as you type
                                                                       (--export DIR: as a static site, drawn in the browser)
ruin spec                                                             the supported subset, as JSON
                                                                       (--platform ios and --color-scheme dark, on
                                                                       any command that draws a page, preview the
                                                                       native style as another system has it)
```

`ruin --help` lists every option, and `ruin check --help` those of one command.

`ruin view --renderer software --event-driven page.html` draws and presents CPU pixels without creating a
GPU device. The default `auto` tries the GPU and falls back to software on initialization failure; `gpu`
requires the GPU backend. Both support the inspector and either threading mode. Every `window` has the CPU
renderer as its fallback, also taken where the only adapter is a CPU standing in for a GPU (WARP, lavapipe,
llvmpipe), which spends minutes compiling the paint shader. The WARP in Windows crashes on it.
Rust apps enable `window-software` instead for a window
without wgpu. See
[native renderer selection](input.md#native-renderer-selection) for limitations.

In VS Code, the Ruin folder's tasks (`.vscode/tasks.json`) run these samples in release builds: pick one with
"Ruin: run a sample", capped at the display's refresh or uncapped.

Press **Ctrl+Shift+W** in `ruin view` (markup or Rust samples) to open the widget inspector. Pick an element or
select it in the tree to see its box, attributes, computed properties, original markup location and diagnostics.
Markup locations survive template insertion and cloning. Widgets built in code show the line that built them
and the containers around them: Rust's widgets and `ui!` record it themselves, C passes `RUIN_HERE` (see
[code sites](inspector.md#where-code-built-a-widget)).
Open **Cascade** for selected/overridden longhands, variable resolution, importance, selector specificity,
layers and stylesheet locations. Enter a property to follow inheritance with selectable ancestor links.
Ancestors/defaults are optional in the full list; Refresh inspects pending edits without
updating the page. This explains base styles. Open **Motion** for live animation clocks, resolved keyframes and
source locations, sampled values, interrupted transition endpoints and effect ramps. It follows clock-only
frames without updating the inspected page. While open, it captures up to 32 new transition records with
applied before/after declaration sources; see [inspection](inspector.md) for contracts and limits.
Event history retains the last 128 input outcomes and animation/transition notifications across updates, with Pause, Clear,
a selected-element filter and clickable targets. It leaves application event logging unchanged. Escape or
Close closes the panel. It opens in a window of its own beside the page; **Into page** docks it in the page's
window (`--inspector-in-page` starts it there) and **Window** sends it back out. Docked, drag its title bar (or press
Float) to float it over the page, moved by its bar and sized from any edge; Dock puts it back on the right edge.
The `ruin` command has the inspector when it's installed with the `inspector` feature, as above; `cli` alone leaves
it out.
A page that runs in another program, or on another device, is inspected from a window of its own with
`ruin inspect` ([how](inspector.md#a-page-on-another-device), feature `remote`).
Embedded Rust window apps opt in with `ruin` features `window,inspector`; shipping builds can leave it out.
C hosts build `ruin-capi` with `--features inspector`, enable it per document, and draw its separate overlay
through their usual render core. The Lumina development sample wires this up; see [engine integration](engines.md#development-inspector).
The [Godot sample](../examples/godot/README.md#development-inspector) also supports the shortcut on GPU and CPU;
build it with `--no-default-features --features emoji` to exclude its inspector. The
[Unreal sample](../examples/unreal/README.md#development-inspector) includes it in non-Shipping builds and excludes
it automatically from Shipping.

### Moving to a newer Ruin

Install the new `ruin` command, then run it in your project's folder:

```sh
ruin upgrade            # shows what it would change, and writes nothing
ruin upgrade --write    # changes it
```

It reads your pages, style sheets, and the CSS and markup in your code. Each edit shows the affected lines before
and after the change. [Upgrading a page](binding.md#upgrading-a-page) lists the replacements for double braces
and old binding attributes. These now produce errors (`old-binding` or `braces-in-attribute`).

```text
ui/hud.css:613
  - .row input.switch:checked > ruin-check { transform: translateX(19px) }
  + .row input.switch:checked::checkmark { transform: translateX(19px) }
```

- **It knows where you come from** by the Ruin your `Cargo.toml` asks for, or your engine plugin's version. For a folder with
  neither, `--from 0.220` says it. Without that it looks for every old name there has been.
- **It changes only what it's sure of.** What it isn't sure of is under "Left for you", with the file, the line and what to
  do: a selector that has no new form, a page whose look may depend on something that changed.
- **In C and C++** it renames functions and constants, and turns `ruin_document_set_text(...) == RUIN_OK` into
  `!= RUIN_CHANGE_FAILED` where a function's answer changed and a compiler wouldn't say so.
- **In Rust, C# and the rest of C** the compiler finds what changed. The command moves the version in `Cargo.toml`, and
  leaves the rest of your code to you and the changelog's "Breaking" lines.
- **It leaves Ruin's own files alone,** such as an engine plugin or `ruin.h` in your project, and lists them: take the new
  release's. It can't read Unreal's Blueprints, nor a name that a program puts together as it runs.
- In a folder that git keeps, `git diff` shows what it wrote, and files that git ignores are left out.

`ruin check` warns about an old name in a page (`old-name`), with the new one.

## Playground

`ruin playground` serves a page on `http://127.0.0.1:8642/` and opens it in your browser: markup on one side,
Ruin's drawing of it on the other, redrawn as you type, with every diagnostic under the editor (click one to
select its source). The menu holds the pages in [`examples/`](../examples), with their linked style sheets
inlined so you can edit them too, and the images, fonts and Lottie files they name built into the command. The samples built from Rust
come first, then the game and app screens, each a believable screen that shows off a feature or two: a Lottie title screen
(`title-screen.html`), a hero carousel in one `preserve-3d` scene that you can drag round by hand, with a small Rust app
beside its markup (`carousel-3d.html`), a store built on
cascade layers and container queries (`store.html`), a character sheet (`character.html`), an MMO-style world map whose
Rust app paints the continent into SVG, with zones colored by difficulty, hover cards, click or wheel to zoom into a
zone, fog of war, flight paths and a quest log that lights its quest areas (`map.html`), a vault whose dropped loot
has a name over each item that never covers another and holds still as the camera moves (`loot.html`, with the
placement rules on their own in `loot_labels.rs`), a quest journal (`journal.html`) and a music player (`music.html`), a math notebook that
sets the LaTeX typed in it, works it out and plots it with sliders (`notebook.html`), with the README's
hero page, and the Azazel Labs banner animated by CSS
(`goat-garden.html`). The game screens set `user-select: none`, as a game's UI does, so a drag across them
doesn't select their text; edits are kept in the browser per sample until you press Reset. It draws on
the GPU when there is one (with `ruin playground`, tick CPU for the reference renderer), at the browser's pixel ratio, and shows how
long layout and drawing took. The server reads no files and only answers to this machine. It draws the whole page
for each request, one after another while the page animates. The web playground (below) keeps one page and draws every
frame, as a game's or an app's UI does, and a frame that changes nothing is an update with nothing to do. Hide code gives the drawing the whole width, to try a
sample's UI rather than read it (a link with `?hide-code`, such as `…/Ruin/?hide-code#hud.rs`, opens it so), and
Full screen shows the drawing alone on the whole screen.

On a phone (a screen up to 760 CSS pixels wide) the header is one row, the sample menu and More, which holds the
rest of the controls; the drawing starts alone, until Show code is pressed there once. The samples lay out for
the width they're given, with media and container queries, so they show the same screen rearranged for a phone:
columns that stack, grids with fewer tracks, side panels that move above or below.

In the web playground, the page's mouse, touch and keyboard play as player 1. On a sample made for several players (the split-screen
stash search and the players lobby), **Play as** picks the player they drive instead, and pressing into a player's
own view (their `player` attribute) plays as that player, the menu following along: each player has a focus, a
hover and a keyboard of their own, and only a player's own pointer presses the keys of their on-screen keyboard.
Gamepads play as the players in their order. **Ruin keyboard** types on Ruin's own on-screen keyboard instead of
the browser's, for every player whose keyboard the sample didn't choose itself.

A tab put away lets go of what was held (keys, buttons, fingers and pads), and when it's shown again Ruin draws
its frame again, as a browser may clear a canvas it put away. A phone's browser can also take the GPU device away
from a tab it put away; Ruin finds that as it draws next and loads afresh on a new device, with the page it had.

The editor is [Monaco](https://microsoft.github.io/monaco-editor/), loaded from a CDN (the page keeps a plain
text box without it): HTML and CSS are highlighted, and completions and hovers come from `ruin spec`, so they
offer what Ruin supports: its elements and attributes, its properties in style sheets and `style` attributes,
each property's keywords, and the page's own custom properties. Diagnostics show as squiggles too.

Some samples come with Rust, shown in read-only tabs over the markup: the effects page shows the source of the
effects it names (lightning, and two small ones written for it in [`examples/rust/`](../examples/rust): `orbit` and
`sparkle`), and eight samples are Rust apps, each starting from an empty
`Document::new()`: an immediate-mode party and settings panel ([`im_demo.rs`](../examples/rust/im_demo.rs), with
`ruin::im`), a quest board built once with the `ui!` macro ([`widgets_demo.rs`](../examples/rust/widgets_demo.rs),
with `ruin::widgets`), which hands the page its own style sheet from Rust, and both on one page
([`menu_demo.rs`](../examples/rust/menu_demo.rs)): a game menu in widgets under an immediate-mode debug overlay that
shows what each costs a frame and writes the menu's values. A server browser
([`servers_demo.rs`](../examples/rust/servers_demo.rs)) lists 250,000 servers in a `VirtualList` styled by its
own CSS, searched, filtered and sorted as you type, with live player counts. The others are a game editor
([`editor_demo.rs`](../examples/rust/editor_demo.rs)), a gallery of every tool control
([`gallery_demo.rs`](../examples/rust/gallery_demo.rs)), a table of 100,000 rows
([`table_demo.rs`](../examples/rust/table_demo.rs)) and a game's HUD
([`hud_demo.rs`](../examples/rust/hud_demo.rs)), whose own markup and CSS are in tabs beside it. The web playground runs the apps
every frame, so you can click, type and drag their windows there; the local server draws them as a still. An
address like `#effects.html/orbit.rs` opens a sample at one of its tabs.

Tick **Compare with browser** to see the same markup as your browser draws it in a third pane, scrolled along
with Ruin's. Font names Ruin draws with its built-in Inter (`sans-serif`, `system-ui`, `Segoe UI`, `Arial` and
the like) stand for Inter there too, so the two differ by what each engine does, not by which fonts you have.
With `ruin playground`, tick **System fonts** to have both draw with the fonts installed on your machine instead.

`ruin playground --export DIR` writes the same page as a static site that draws in the browser instead: put
`ruin_web.js` and `ruin_web_bg.wasm` beside its `index.html`, built with
`cargo build --release -p ruin-web --target wasm32-unknown-unknown` and then
`wasm-bindgen --target web --out-dir DIR target/wasm32-unknown-unknown/release/ruin_web.wasm`. For browsers without
WebGPU, put a second build beside it that draws with WebGL 2: the same two commands with `--features webgl` and
`--out-name ruin_webgl`. A visitor downloads one of the two, and without the second those browsers draw on the CPU. Last,
`node scripts/web-pack.mjs DIR` packs them for the download, so that they come sooner and the page can say how much is
left. That's the
[published playground](https://azazel-labs.github.io/Ruin/playground/), which [`pages.yml`](../.github/workflows/pages.yml)
builds and deploys on every push to main (with `ruin_host.js`, which the export writes beside `index.html`).
The files samples name (images, fonts, Lottie files) aren't in the WebAssembly: the export writes them beside
`index.html` too, by their names in `examples/`, and `ruin_host.js` fetches the ones a page names when it's shown,
so nobody downloads the art of a sample they don't open. The page draws at once; an image appears as it arrives, text
in a font still loading is in its next font, and the status line counts the files on their way. One that can't be had
is an error in the problems list. An edit keeps what the page has loaded. The site serves only its own files, so an
address elsewhere is an error too. To add a file for a sample, put it in `examples/` and in `FILES` in
[`sample_files.rs`](../crates/ruin/src/bin/ruin/sample_files.rs).
`node scripts/web-parity.mjs` checks that build against the native one on your machine (it isn't run on CI): it
builds and exports the site, draws every sample with it in headless Chrome, with WebGPU, and compares each with
`ruin render --gpu` of the same page by the GPU parity test's measure, which finds what only the web build gets
wrong, such as a canvas it can't copy or a font it lacks (name samples to check only those).
`node scripts/web-gpu-memory.mjs` goes through a sequence of samples there (the HUD, the radar, the map, the
molecule, then the HUD again) and counts the WebGPU textures and buffers the page made and hasn't destroyed: a
browser frees one that's only dropped when its garbage collector runs, so a sample that holds more the second time
fails (`--labels` lists what's held). `node scripts/web-draws.mjs` opens a few samples there and fails when one's
canvas shows nothing or a file it names doesn't load, with `--webgl` drawing with WebGL 2: CI runs it both ways on every push, and Pages opens one sample before it publishes the playground. The playground
runs Ruin as a game or an app would: one page kept between frames and brought up to date with what changed,
drawn by the GPU renderer with WebGPU where the browser has it, else with WebGL 2, else on the CPU, in a worker that
owns the canvas (see below). In Firefox on Windows and macOS the playground runs WebGPU in the page by default.
This avoids [older frames flashing back](https://bugzilla.mozilla.org/show_bug.cgi?id=2091844) when the browser
repaints around a worker's canvas. Add `?worker` to compare. It takes WebGL 2 only where that's the quicker one: with a graphics card behind it, and not
on Windows, where browsers put it through Direct3D 11, whose compiler takes minutes over Ruin's shaders. Add
`?renderer=webgpu`, `webgl2` or `cpu` to the address to choose one yourself. Until its first frame the pane shows the WebAssembly's download, with its size. The CPU draws
from then on while the browser compiles the shaders in the background, which takes seconds to half a minute the
first time, and the status line says so. The GPU takes over once they're all there, in a canvas of its own, between
presses: the page, its focus and what's being typed stay as they are. The status line ends with the renderer and where it runs, such as `WebGPU · worker`; its fps
is how often frames are presented. Add `?main-thread` to the address to run Ruin in the page instead, to
compare. The status line shows layout and draw, Ruin's time on the CPU (draw records and submits the GPU's
work), and with WebGPU `gpu`, what the GPU itself took for a frame, from the start of its first render pass to
the end of its last, by timestamp queries (Chrome rounds them to 0.1 ms), in the worker as in the page. It's
read back without waiting, so it's a frame or a few behind. Where the browser has no timestamp queries it shows
`gpu latency` instead: from submitting a frame to the GPU saying it's done, which takes in whatever waited ahead
of it. The HUD sample's Performance panel shows the same GPU time. A host that draws with
`ruin::gpu::Renderer` itself can time its frames the same way, with `Renderer::set_gpu_timing` and
`Renderer::gpu_time` (or `Renderer::gpu_frame_time`, which also times each render pass: the frame's target,
each layer target, each backdrop filter pass, and with encoder timestamps the uploads, canvases and copies; it
prints as a table in the order the GPU ran them), on a device made with `ruin::gpu::timing_features(&adapter)`.
`ruin view --gpu-passes` prints that table twice a second.

Every frame's GPU work is in named blocks for GPU debuggers such as RenderDoc, PIX and Nsight: the frame (`ruin
frame N (WxH)`), its uploads, each target and render pass (by kind: layer, mask, filter, blur, canvas, backdrop
copy, with its size and place), each layer composited, image, effect, backdrop and canvas, and every texture,
buffer and pipeline has a label. `Renderer::set_debug_name` names a renderer's frames, as the inspector's do.
In Tracy, the same blocks are GPU zones beside Ruin's CPU stages: `cargo xtask tracy examples/map.html` opens both,
and [profiling.md](profiling.md) says how to do it in an app. A game can show its own frame times, costliest elements
and rebuilds in its window, shipped builds included, with [the perf overlay](perf-overlay.md) (**Perf** in the
playground's toolbar). The playground's **Record to fix** records the page as you use it, then says what was slow and what
to change ([inspector.md](inspector.md)).
On DX12 the blocks are always there; on Vulkan, start with `WGPU_DEBUG=1` so wgpu turns on debug labels. The **Gameplay in JavaScript**
sample (`examples/gameplay.html`, with `gameplay.js` in a tab) is a small game whose logic runs on the page's
thread and changes the page only with edits.

The web playground has Ruin's inspector too, the one `ruin view` and `ruin record` open with Ctrl+Shift+W:
press **Inspector** in the toolbar, or **Alt+Shift+W**, the web's key for it, anywhere on the page. Browsers on
Windows and Linux keep Ctrl+Shift+W to close the window, so the page never sees it there; it works where the browser
passes it on (macOS, and Full screen, where the playground asks for the W key with the Keyboard Lock API). Ruin
draws the panel itself, in a canvas over the drawing, in the worker or in the page and with WebGPU or, without it, the CPU: the
outline, each element's box, attributes and computed style, the cascade, motion, events, frame captures and the
page's problems. It opens picking: point at the page to select what's there, click to keep it, Escape stops
picking and a second Escape closes it. Edit the markup with it open and it stays on the element you picked. A
code site you click in it shows in the playground (a markup location is selected in the editor, a Rust one opens
its tab at the line); a browser can't open your editor, so any other site is named in the status line's tooltip.

A release build of `ruin-web` for your own app, with `--no-default-features`, has neither the playground's samples nor the
inspector and its perf overlay, which would be about 0.3 MB more to download. Add `--features inspector` to have
them. A debug build always does.

`check` is made for the edit loop:

```
card.css:4:3: error[unknown-property]: `colr` isn't a property Ruin knows
  4 |   colr: #333;
    |   ^^^^
  help: did you mean `color`?
card.css:5:3: warning[unsupported-property]: `box-decoration-break` isn't supported and is ignored
  5 |   box-decoration-break: clone;
    |   ^^^^^^^^^^^^^^^^^^^^
  help: an inline element's lines are sliced, each fragment drawing its background in its own box; clone would need
        line layout to give every fragment its own border and padding
card.css:9:3: warning[unknown-animation]: no `@keyframes` is named `pulse`, so nothing animates
  9 |   animation: pulse 2s infinite;
    |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  help: the page has no `@keyframes`
card.html: 1 error, 2 warnings
```

Unknown properties, invalid values and malformed markup are errors. A property or value that browsers have and Ruin
doesn't is a warning, which says what to use instead where there's something.

### Ruin in a worker, with edits from the page

In the web playground Ruin runs in a dedicated worker: style, layout, paint and the GPU's submissions all happen
off the browser's main thread, so gameplay or page script there only forwards input and submits edits. The page
hands the worker its canvas (`transferControlToOffscreen`); the worker gets WebGPU from its own `navigator.gpu`, or
WebGL 2 from the canvas, or draws the CPU renderer's pixels into the canvas's 2D context, and draws every display frame. The playground's
Rust samples (the HUD, the immediate-mode and widgets apps) run inside the worker with their page, as their
gameplay compiled into Ruin. Where a browser can't hand a worker a canvas (no `OffscreenCanvas`, module workers
or `transferControlToOffscreen`), the same code runs in the page.

The page talks to Ruin in messages, `ruin_web::protocol::Message`: the page to load, the pane's size, pointer
(with pressure and tilt), wheel, key, text, input-method and gamepad input, the clipboard's text, settings, and
edits. Each is one string: a tag, then its fields, each after U+001F; text escapes U+001B as U+001B `0` and U+001F
as U+001B `1`. `Message::encode` and `Message::decode` write and read them from Rust. The edits are:

| Message | What it does |
|---|---|
| `edit␟seq␟text␟target␟text` | Replaces the element's text, or gives one with none some |
| `edit␟seq␟class␟target␟name␟1` | Adds a class (`0` removes it, `t` toggles it) |
| `edit␟seq␟style␟target␟property␟value` | Sets one property in the `style` attribute; an empty value removes it |
| `edit␟seq␟insert␟parent␟html` | Puts the markup after the parent's last child (markup making one element is parsed once and copied after that) |
| `edit␟seq␟remove␟target` | Takes the node out |

(␟ stands for U+001F.) The inspector has two more: `inspector␟1` opens it (`0` closes it), and `scroll␟x␟y`
says how far the pane showing the page is scrolled, for the inspector's overlay. A target is `#id` or a handle,
`@` and a number, which an insert answers with. With a `seq` other than 0, Ruin answers
`{"edit":seq,"handle":"@…"}` (the handle is `null` but for an insert); a failed edit answers
`{"edit":seq,"error":"…"}` whatever its `seq`. In the playground, a sample's `.js` tab runs on the page's thread
with `ui` in reach; from `examples/gameplay.js`:

```js
ui.every(700, async () => {
  score += hit;
  ui.setText("#score", String(score));
  ui.setStyle("#health-fill", "width", health + "%");
  ui.setClass("#health", "low", health < 30);
  // The handle names the copy the insert made.
  const entry = await ui.insert("#log", "<li>…</li>");
  ui.setText(entry, `${foe} takes ${hit}`);
});
ui.onActivate("pause", () => ui.toggleClass("#arena", "paused"));
```

Underneath, each call is one message posted to the worker, as `enc("edit", 0, "text", "#score", "12")` writes
it in the playground's page. Answers from the worker come after the browser has acted on an event, so the page
decides some things alone: it cancels the keys a page acts on (Tab, Enter, Escape, arrows, Home, End, Page Up
and Down, Backspace, Delete, and Ctrl or Cmd with A, Z or Y) and leaves the browser's shortcuts to it, shows a
drag's drop effect as the previous answer said, and puts copied text on the clipboard with the async clipboard
API once the answer comes.

### A web page that screen readers read

To a screen reader a canvas is a picture. The playground and the sites exported from it lay unseen elements over the
canvas, one where Ruin draws each thing, with ARIA's roles, names and states: the browser hands them to the screen
reader as it does its own page's. The focus is on the element that Ruin's is on, what the reader clicks is clicked in the
page, a field that's typed into is read by its name, and live regions are announced. A browser doesn't tell a page
whether a screen reader is on, so they're always there; `?no-access` in the address leaves them out.

A web host of your own does the same with `ruin::AccessMirror`, which says what changed, and its script,
`AccessMirror::SCRIPT` (`ruin_access.js` in an exported site), which keeps the elements:

```js
import { AccessMirror } from "./ruin_access.js";
// `layer` is an element over the canvas, as big as the whole page, that scrolls with it.
const mirror = new AccessMirror(layer, (node, action, value) => { /* Document::access_action, and draw */ });
// After a frame, no more than ten times a second or so: AccessMirror::update's JSON, when there is any.
mirror.apply(update);
// While the canvas or one of the elements has the browser's focus, it follows Ruin's.
mirror.focus();
```

The elements take the pointer, as a finger that explores a phone's screen with a reader on finds only what does: listen
for the pointer, the wheel and the keys on the layer as on the canvas. The text box you keep over a field for the browser's
input methods goes to `mirror.typeIn(box, node)` before it gets the focus, and `mirror.typeIn(null)` after.
[`playground.html`](../crates/ruin/src/bin/ruin/playground.html) does all of it.

`node scripts/web-access.mjs --site site` checks an exported site against Chrome's own accessibility tree.

### In a headset

The site has a page for WebXR headsets, `vr.html`: the samples on a panel in the room, drawn by Ruin and used with
controllers, hands or a turn of the head. Open the [published one](https://azazel-labs.github.io/Ruin/playground/vr.html) in the
headset's browser and press Enter VR. Without a headset it shows the room in the window, with the mouse for a laser,
and "No headset? Pretend one" loads Meta's emulator of a Quest 3. (`navigator.xr` needs HTTPS or localhost.)

- **From afar** a controller or a hand points with a laser: a trigger or a pinch presses, dragging scrolls, and so does
  the thumbstick. One laser points at a time, the last to press. **Up close** a fingertip or a controller's tip touches
  the panel and its laser goes. The bar under the panel, or a grip, moves it.
- Hovering is a mouse to Ruin and a press is a touch, so `:hover` styles show, drags scroll lists and a press just beside
  a button takes it ([touch adjustment](input.md)). A field opens Ruin's own on-screen keyboard.
- Quest 3 doesn't follow the eyes. "Point by turning your head" presses what's looked at for 0.9 seconds. Headsets that
  do follow them, such as Vision Pro, tell a page only what was pinched.
- `?page=NAME` picks a sample, `?layers=0` draws the panel in the room rather than as a WebXR layer of its own (which the
  headset samples once, so text is sharper), `?cpu` draws it with the CPU renderer and `?scale=N` sets how many pixels
  a CSS pixel gets.

For a panel in a scene of your own, start `ruin_host.js` in a worker and post it `{ handOver: true }`. It draws a frame
for each `{ type: "tick" }` and posts back `picture`, an `ImageBitmap` from the GPU or pixels from the CPU, when the page
changed; the messages above are its input. [`vr.js`](../crates/ruin/src/bin/ruin/vr.js) is an example.
`node scripts/web-vr.mjs --site DIR` checks an exported site's page in a pretended headset.

## What it supports

- **Markup:** an HTML-shaped document with lowercase tags, closed elements and quoted attributes. It's stricter than
  HTML so that a mistake is reported where it is. End tags HTML lets a page leave out (`li`, `option`, `p`, `dt`,
  `dd`, `tr`, `td`, `th`) are read as HTML reads them, so `<li>a<li>b` is two items, with a warning. Block containers (`div`, `section`, `header`, `nav`, `main`, …),
  text (`p`, `pre`, `h1`–`h6`, `span`, `b`, `i`, `code`, `a`, `br`, `wbr`, …), lists, tables, `button`, `input`, `canvas` (where your engine
  draws, see below), `<style>`, `<link rel="stylesheet">` and `style` attributes. An element of the app's own is
  named as a custom element is, with a hyphen in it (`<my-knob steps="5">`): it's taken, with any attribute,
  without a diagnostic, and styled by its tag. `ruin-` names are Ruin's, so `<ruin-knob>` is unknown.
- **[Bound pages](binding.md)** use `{name}` in text and attributes, `{if ready}…{/if}` for branches and
  `{for item in items}…{/for}` for lists. A [component template](binding.md#component-templates)
  such as `<template name="player-card">` gives a custom tag its children. [Slots and component events](binding.md#slots-and-component-events)
  let a caller fill `<slot>` and `<slot name="title">` and handle `emit('equip', item.id)` with `on:equip="{equip($event)}"`.
  Write `{title ?? 'Adventurer'}` for an [optional input](binding.md#inline-defaults) with an inline default.
  A missing required input or field warns at the call and leaves the other controls working.
  Write `{player.name ?? 'Guest'}` to make the field optional.
  A component with an editable input can [write a field back](binding.md#editing-a-component-input)
  through `bind:value="{settings.volume}"`, and can have
  [values of its own](binding.md#a-components-own-values) with `state="open: false"`.
  Editors and front ends can [inspect these names before mounting](front-ends.md#inspecting-components-before-mounting).
  Load [external component files](binding.md#external-component-files) with `<link rel="components" href="cards.html">`.
- **Selectors:** type, class, id, universal and attribute selectors, compounds, descendant, child and sibling (`+`, `~`) combinators,
  and `:hover`, `:active`, `:focus`, `:focus-visible`, `:focus-within`, `:disabled`, `:enabled`, `:placeholder-shown`, `:first-child`,
  `:last-child`, `:only-child`, `:nth-child(2n+1)`, `:nth-last-child()`, `:nth-of-type()`, `:nth-last-of-type()`,
  `:first-of-type`, `:last-of-type`, `:only-of-type`, `:root`, and inherited `:lang()` language ranges; and for one of up to eight users (players at one screen), `:hover-by(n)`,
  `:active-by(n)`, `:focus-by(n)`, `:focus-visible-by(n)` and `:focus-within-by(n)`; `:nav-blocked` and
  `:nav-blocked(up|right|down|left)` for an arrow that found nowhere to go. `:state(name)` matches an
  element while the app has turned that custom state on (`Document::set_custom_state`), as a custom element's
  `states` set does on the web. `:not()`, `:is()` and
  `:where()` take complex-selector lists, including nested functions and combinators; `:where()` adds no specificity.
  `:nth-child()` and `:nth-last-child()` accept `of S` complex-selector filters, for example
  `:nth-child(even of :not([hidden]))` to stripe only visible rows. `:has()` styles an element by what's inside or
  after it: `.card:has(> img)`, `form:has(input:invalid)`, `li:has(+ li.active)`.
  `:modal`, `:popover-open`, `:open` and `::backdrop` are for [dialogs and popovers](#dialogs-and-popovers).
  Links match `:any-link` and `:link` (`:visited` never does: there's no history), and `:empty`, `:defined`,
  `:scope` (where an `@scope` starts, and the root outside one), `:target` (the host names it with `Document::set_target`) and
  `:dir(ltr)` / `:dir(rtl)` from `dir` attributes work. Form controls match `:required`, `:optional`,
  `:read-only`, `:read-write`, `:default`, `:checked` and `:indeterminate` (`Document::set_indeterminate`), and
  `:valid`, `:invalid`, `:user-valid`, `:user-invalid`, `:in-range` and `:out-of-range` by the constraints Ruin
  checks: `required`, `type="email"` and `"url"`, a number field's `min`, `max` and `step`, and `minlength` once a
  user edits (not `pattern`). `form:invalid` matches while one of its controls is invalid.
  All six attribute value operators accept ASCII-insensitive `i` and exact `s` flags. Unflagged values follow
  HTML defaults (including `dir`, `lang` and `type`); SVG defaults are case-sensitive.
  `::before` and `::after`
  generate boxes from `content` (strings, `attr()`, quotation tokens, counters and images), laid out and styled like a first and last child.
  `content: url(coin.png) " 250"` has the image on the line with the text. An image alone is what the box is, so `width`,
  `height` and `object-fit` size it as they do an `img`. On an element, `content: url(logo.svg) / "Acme"` shows the image
  in the place of what the element holds, and a screen reader says what's after the `/`. An image that isn't loaded
  takes no room.
  `::first-letter` styles the letter a block's text starts with and the punctuation around it: with `float: left` it's
  a drop cap, the lines beside it going around it. It takes `color`, `opacity`, `float`, and the font, text, background,
  margin, padding and border properties; anything else is a warning.
  `::first-line` styles a block's first line of text, wherever it breaks. It takes `color`, the font, text and
  background properties, `letter-spacing`, `word-spacing`, `line-height` and `vertical-align`.
  `::placeholder` styles a text field's placeholder (`input::placeholder { color: #8a8a8a; font-style: italic }`), and
  `::selection` the text a user selected, on the page or in a field. With its `color` or `background-color` set, a
  selection shows only what the page says; with neither, it's in the user's own color. `::highlight(name)` styles text
  the app picks out, such as what a search found or the words of code, with no element round any of it;
  `::spelling-error` and `::grammar-error` what a checker found, and `::target-text` what a link quotes. All of these
  take `color`, `background-color`, `text-decoration`, `text-underline-offset` and `text-shadow`, each from the nearest
  element that sets it, and warn about anything else. See [finding and marking text](input.md#finding-and-marking-text).
  `<q>` supplies quotation marks; inherited `quotes` accepts explicit pairs, `none`, or language-aware `auto`
  from pinned CLDR data. See [quotation marks](quotes.md).
  `counter-reset`, `counter-increment`, `counter-set`, `counter()` and `counters()` support scoped numbering,
  including reversed starts and built-in decimal/alphabetic/Roman styles, all five
  string `symbols()` systems and named `@counter-style` rules with additive systems,
  `extends`, ranges, fallback, signs and marker punctuation, plus all 55 published predefined numbering names
  and 134 additional ready-made styles including Adlam, Urdu and circled numbers.
  [Predefined styles](predefined-counters.md) lists supported languages, ranges and browser differences.
  `pad: 3 "0"` fills a number up to three characters. Speech and some newer draft styles remain missing. See
  [counters](counters.md).
- **Carousels, tabs and menus without code:** a scroll container (`overflow: auto` or `scroll`) gets buttons and
  markers from its style. `::scroll-button(up | right | down | left)`, the logical `block-start`, `block-end`,
  `inline-start` and `inline-end`, or `*` for all four, makes a button where its `content` isn't `none`. It scrolls
  most of a page, matches `:disabled` when there's nothing further that way, and stands after its scroll container. An element's `::scroll-marker` is a link to it, gathered in the
  `::scroll-marker-group` that its scroll container's `scroll-marker-group: before | after` makes, or
  `scroll-marker-group: before tabs` for a tab list, where one marker takes Tab and the arrow keys move between them.
  `:target-current`, `:target-before` and `:target-after` style the marker of what's scrolled to and those around it.
  `scroll-target-group: auto` does the same for a menu of `<a href="#id">` links that the page wrote itself, and
  `scroll-initial-target: nearest` starts a scroll container at an element. They take the mouse, touch, the keyboard
  and a gamepad's d-pad like any button, and a screen reader reads them, by `content: "" / "The words it says"` where
  a marker is only a dot. Buttons and markers are siblings of the scroll container, laid out where a flex, grid or
  `position-anchor` puts them. With `overflow: hidden` they're all
  that scrolls it: a wheel, a drag or a key doesn't. `@container scroll-state()` styles the item that's snapped to, and
  edges there's more past. See `examples/carousels.html`, which has no code at all.
- **Lists:** list-item display types, HTML numbering hints, scoped
  counters, `::marker`, inside/outside placement, `list-style` and its type/position/image longhands.
  URL images fall back to text until loaded, and so does an `image-set()` with none for the screen; gradients use the
  CSS Lists draft's one-em default size.
  Marker text paint transitions/keyframes and nested `::before::marker` / `::after::marker` work. See [status and browser differences](lists.md).
- **Tables:** `<table>` with its captions, columns, row groups, `colspan` and `rowspan`, or `display: table` and the rest
  of its family on any element; `border-collapse`, `border-spacing`, `caption-side`, `empty-cells`,
  `table-layout: auto | fixed` and `visibility: collapse`. Columns are as wide as what's in them needs. A table's
  `overflow` cuts what's in its cells, not its captions, and never scrolls it: put it in a box that does. See
  [tables](tables.md).
- **Layout:** `display: block | flow-root | contents | flex | grid | grid-lanes | inline-block | inline-flex | inline-grid | inline-grid-lanes | ruby | ruby-text | math | none` and `display: -ruin-layout(<name>)`, a layout the app defines (see [Custom layouts](#custom-layouts)) (inline boxes sit on their line's baseline), sizes (with `fit-content`, `fit-content(20em)` and `stretch`) and limits, `box-sizing`, margins, padding, gaps, every
  flex and alignment property (with `safe` and `unsafe`, with `baseline` and `last baseline`, which line a row's boxes up by their first
  or last lines of text, and `flex-wrap: balance` with `flex-line-count`), `order` for laying out, drawing and hit testing flex and grid items
  (Tab still follows the document). The `align-*` properties take `start` and `end`. Only `justify-*` and the second
  value of a `place-*` shorthand also take `left` and `right`.
  On `width`, `height` and `flex-basis`, `fit-content(20em)` sets the available space for the margin box
  to 20em, bounded by the content's minimum and maximum sizes. Percentages and `calc()` also work as the argument.
  On an item in a grid with `place-items: center`, `place-self: auto` keeps it centered and
  `place-self: normal` restores the grid's default behavior, usually stretching the item to fill its cell.
  Ruin supports grid templates with `repeat()`, `minmax()` and `fr`, named lines and areas (`grid-template-areas`, `grid-template`, `grid`,
  `grid-area`), implicit track sizes, line placement and spans, `subgrid` (a grid in a grid that shares its
  tracks: with `display: grid; grid-row: span 3; grid-template-rows: subgrid`, the titles, texts and buttons of cards side by side
  line up), masonry (`display: grid-lanes` stacks cards of any height in
  the columns of `grid-template-columns`, each in the one with the most room, or in rows when only `grid-template-rows` is set;
  `fit-tolerance` says how much longer a column may be and still take the next card in turn), wrappers with no box (`display: contents`
  leaves what's in an element to the grid, row or text around it, so a list or a component can hold several cells), `direction: ltr | rtl` (and the `dir` attribute: rows,
  grid columns and start/end alignment mirror; the containing block sets the paragraph's base direction for Unicode bidi reordering), `unicode-bidi`,
  logical properties (`margin-inline`, `padding-block`, `inset-inline-start`, `border-inline-end`, `inline-size`,
  `border-start-end-radius` and the rest), whose sides follow `writing-mode` and `direction`, `writing-mode`
  (`vertical-rl` and `vertical-lr` columns for Chinese, Japanese and Korean, with `text-orientation` standing
  their characters upright, in the font's own forms for vertical lines, and `text-combine-upright` fitting digits into one cell; `sideways-rl` and
  `sideways-lr` turn every glyph; a vertical box in a horizontal page, or the other way round, is sized as CSS
  sizes orthogonal flows. If the parent has no definite block size, lines fit the viewport subject to the
  parent's maximum and the nearest scroll container's size limits. Inline images in vertical lines with `text-orientation: mixed` or `upright`
  align the center of their margin box with the text's central baseline),
  `position: static | relative | absolute | fixed` (an absolute box against its nearest positioned ancestor, a fixed
  one against the viewport, unless a transform holds it) with `z-index` and stacking contexts. With both horizontal
  insets automatic, an absolutely positioned inline box can start beside a float at the line's text alignment.
  Ruin also supports anchor positioning
  (`anchor-name`, `position-anchor` and `anchor-scope`; `anchor()` and `anchor-size()` in a positioned box's
  insets, sizes and margins, also inside `calc()`; `position-area`, which makes a cell around the anchor its
  containing block; `anchor-center` in `justify-self` and `align-self`; and `position-try-fallbacks`,
  `position-try-order`, `position-try` and `@position-try` rules, which try other places when the box doesn't fit:
  flipped across or down, with its axes swapped, in another cell or with a rule's insets; so a tooltip sits under
  its button however the page moves, and over it near the bottom of the screen; a box follows an anchor that
  scrolls in a container it isn't in, and `position-visibility` hides it when its anchor is missing or scrolled out
  of sight, or when it doesn't fit anywhere; see
  [Anchor positioning](anchor.md)), multi-column layout (`columns`, `column-count` and `column-width` lay a
  block's content out in columns side by side, `column-gap` 1em apart when `normal`; columns are balanced, or with `column-fill: auto` in a box of a set height filled
  one after another, and what doesn't fit a box of a set height goes on in more columns past its side; lines of
  text and the blocks holding them break between columns, as `break-before`, `break-after`, `break-inside`,
  `orphans` and `widows` say. A tall empty block or a grid or flex container of plain blocks can continue into
  another column, with its background, border and gap rules. A rule that continues in the next column keeps
  its place in the list of colors, widths and styles. Items stacked edge to edge in a grid or flex container can
  request or avoid a column break. In a row of grid, grid-lanes or flex items, a forced break on one item
  moves the whole row. A grid or flex box of automatic height fills the remaining column space where it
  breaks. In columns of a set height with `column-fill: auto` and no
  spanners, a plain absolutely positioned block can cross column boundaries without moving its siblings,
  including inside a grid or flex container. Images, scroll containers and size-contained boxes move whole.
  `column-span: all` sets a child across all the columns, between those before and after it), lines in the gaps of
  grids, flex boxes and columns (`column-rule` and `row-rule`, or `rule` for both, as a border's side is written;
  a list gives each gap its own, and `repeat()` fills one in: `row-rule: 2px solid gold, repeat(auto, 1px solid
  #444)`; `rule-break` says whether a line goes on past the gaps it meets and the items over it, `rule-inset` and its
  longhands how far short of its ends it stops, or how far it reaches to join another's (`overlap-join`),
  `rule-visibility-items` whether it's drawn where there's no item beside it, and `rule-overlap` which are on top; a
  line takes no room, and scrolls with what it's between; a page's lines go between up to 262,144 cells, empty ones
  too, and a box past that has none, with a warning), `overflow`
  (`clip` can cut one way alone, as `overflow-x: clip` does; `overflow-inline` and `overflow-block` go by the
  lines' direction), `field-sizing: content` (a text field or a `<textarea>` as big as its text, growing as it's typed
  in, between its `min-*` and `max-*` sizes), `will-change` (a stacking context and a containing block at once where a
  property it names would make one, and nothing else: Ruin needs no hint),
  `float: left | right` and `clear` (blocks and formatting contexts
  go around floats, and text wraps around them: around a float's whole box, or with `shape-outside` its shape, which is
  a circle, a polygon, a path, the box's rounded corners or what's opaque of a gradient, an image or an `image-set()`, `shape-margin`
  away; one in the middle of text goes beside the line it's met in; a `br` with `clear` has what's after it go on under them), `contain: layout | paint | style | size | inline-size | content | strict` (size containment sizes a box as if it were empty in those axes, then lays its content out in that size), and `container-type: size | inline-size`, `container-name` and the `container` shorthand, which make a box a query container for `@container` (with style containment and size containment in the axes it answers),
  and `content-visibility: visible | auto | hidden` with `contain-intrinsic-size` (and `-width`, `-height`, `-inline-size` and `-block-size`), which
  leave what's in a box out of layout and drawing while nobody sees it (see [Long pages](#long-pages)). A change inside an absolutely positioned box with a set width and
  height lays out that box alone, however much else the page holds. A scroll container (`overflow: scroll` or `auto`) scrolls by
  rewriting one GPU transform, however much it holds, and hit testing follows it; only the children near its view
  are drawn. Its scrollbars overlay its content and a mouse drags them (`scrollbar-width: auto | thin | none`,
  `scrollbar-color`); `Document::set_scrollbar_width` keeps room for classic ones beside `overflow: scroll`
  content instead, as a browser on Windows or Linux does, and `scrollbar-gutter: stable` keeps it beside `auto` and
  `hidden` content too, or on both sides with `both-edges`. Scroll snapping (`scroll-snap-type`, `scroll-snap-align`,
  `scroll-snap-stop`, `scroll-padding` and `scroll-margin`, with their longhands and logical forms) makes a scroll
  container come to rest where its items line up: a key, a scrollbar's page, `scroll_by` and `scroll_to` land on
  one at once, a wheel or a touchpad snaps once it's been still a moment, a fling glides to the one it would
  have reached, and a dropped thumb snaps where it's let go. `scroll-padding` and `scroll-margin` also
  say how much room is left around an element that's scrolled into view, by the focus or `scroll_into_view`. With `scroll-behavior: smooth`, keys, a scrollbar's
  page, the focus, `scroll_by` and `scroll_to` glide there instead, one after another adding up. A touch scrolls
  the box under it that scrolls the way it moves, keeps to one axis unless it's slanted, flings on when it's let
  go moving (a second flick adds to the first) and holds what it lands on while that's still going. A scroll the
  innermost container can't take, being at its edge, goes on to the next one out and past the page to the host, unless `overscroll-behavior` (or `-x`, `-y`, `-inline`, `-block`:
  `auto | contain | none`) keeps it there: wheels, touch drags and their flings, scroll keys and the right stick
  all stop at it. When what's above a scroll container's view turns out another size, what's in view stays
  where it is, unless `overflow-anchor: none` says otherwise, as a list needs that builds only the rows in view between
  spacers it sizes itself (immediate mode's `ui.space` sees to it). A `VirtualList` shows a list
  of any length with a screenful of rows, reused as it scrolls (see below).
- **Paint:** colors (hex, named, `rgb()`, `hsl()`, `hwb()`, `lab()`, `lch()`, `oklab()`, `oklch()`, `color()`, `color-mix()`, relative colors such as `oklch(from var(--brand) calc(l + 0.1) c h)`, `alpha(from <color> / <alpha>)`, `contrast-color()` (black or white, whichever stands out) and `light-dark(<light>, <dark>)` by the element's `color-scheme` and the host's preferred scheme, drawn in sRGB: wider colors are gamut mapped into it; `accent-color` tints checkboxes, radio buttons and range sliders, their marks in the color that stands out on it; `appearance: host(<name>)` gives a control a look that the app draws (see [Controls your app draws](#controls-your-app-draws)), and of its other values only `auto` is supported; `-ruin-host-bend` (`auto`, or `y`, `x` or `dome` and an angle, on `:root`, transitions and animates) says how far the panel an app shows the page on goes around its reader and which way, which the app bends (`Document::host_bend`), as Ruin's Unreal plugin does ([world.md](world.md)); `print-color-adjust` and `forced-color-adjust` are computed and inherited, though Ruin neither prints nor forces colors), `linear-gradient()`, `radial-gradient()` (sized by an extent keyword, a circle's radius or an ellipse's two
  radii, such as `ellipse 70% 45% at 50% 30%`) and `conic-gradient()` and their `repeating-` forms, mixed in any color space
  (`linear-gradient(in oklch longer hue, red, blue)`; sRGB when it isn't said and every color is in one of its older
  forms, Oklab otherwise), in as many background layers as you
  like, each tiled by its own `background-size`, `-position` (or `-position-x` and `-position-y`, such as
  `right 10px`) and `-repeat` (including `space` for equal gaps
  between whole copies; images and gradients use one draw per layer), placed in the box `background-origin` names,
  shown in the one `background-clip` names (`text` shows it only through the glyphs of the element's text, with
  `color: transparent` for gradient text), attached by `background-attachment` to the element (`scroll`), the
  viewport (`fixed`) or a scroll container's content (`local`), and mixed with the layers under it by
  `background-blend-mode` (the sixteen modes of `mix-blend-mode`, within the element's background alone), borders per side
  (solid, dashed, dotted, double, groove, ridge, inset, outset), radii per corner, `corner-shape` (`squircle`, `bevel`, `scoop`, `notch`, `square` or any `superellipse()`, for one corner, a side or all
  four; borders, shadows, outlines and clips follow the cut: see [the example](../examples/corner-shapes.html)), outer and inset `box-shadow`, `outline` and `outline-offset`, `opacity`,
  `visibility`. `opacity` multiplies the alpha of what an element draws, with no offscreen pass; `isolation: isolate`
  composites it as one layer instead, as a browser does. `mix-blend-mode` (all sixteen modes, from `multiply` to
  `luminosity`, and `plus-lighter`, the sum of the two) draws an element as a layer and mixes it with what's under it, on the CPU and GPU alike
  (`examples/blend.html` shows every mode). On an inline element (a `span` in a paragraph) it fades
  its text, decorations, line fragments, the inline elements in it and the boxes it holds, still or animated. What
  such an element can't use (a transform, a size, a filter, a clip path or mask, `isolation`)
  `ruin check` reports; make it `display: inline-block` to give it a box. `filter` (blur, drop shadows, and the color functions, run
  together as one matrix) draws into a pass the size of the element, a blur in two more (a big blur, four pixels or more, in four, at
  a fraction of the size, animated or not). `backdrop-filter` runs the
  same functions over all that's under an element (frosted glass): the page, game canvases and the engine's frame.
- **Transforms:** `transform` with `translate`, `scale`, `rotate`, `skew` (and their X and Y forms) and `matrix()`,
  `transform-origin`, and the `translate`, `rotate` and `scale` properties, which apply before `transform` and
  animate on their own. Edges stay antialiased at any angle, hit testing follows them, and changing one moves
  everything inside by rewriting one GPU record. `Document::set_translate` moves a box from the host, before its
  own `transform`, without restyling or laying out anything: what places or animates many boxes every frame
  moves them this way. `transform-box` picks the box `transform-origin` and percentages are of: the border box
  or the content box (`content-box`, `fill-box`) of a box, and of an svg shape its own bounding box (`fill-box`),
  that grown by half its stroke (`stroke-box`) or its viewport (`view-box`, the default).
- **Motion paths:** `offset-path` places a box along a `path()`, a `ray()` (an angle, a size keyword, `contain`,
  `at <position>`), a basic shape (`circle()`, `ellipse()`, `inset()`, `xywh()`, `rect()`, `polygon()`, `shape()`) or a `<coord-box>` of its
  containing block, `offset-distance` along it (closed paths wrap), turned by `offset-rotate` (`auto`, `reverse`,
  an angle, or both), its `offset-anchor` on the path, from `offset-position`; and the `offset` shorthand. The
  path's move goes after `translate`, `rotate` and `scale` and before `transform`, as in CSS. `offset-distance`
  and `offset-rotate` transition and animate: each frame paint places the box again and rewrites its one
  transform, without restyling or laying out anything.
- **3D transforms:** `translateZ`, `translate3d`, `scaleZ`, `scale3d`, `rotateX`, `rotateY`, `rotate3d`,
  `perspective()` and `matrix3d()`, seen through the parent's `perspective` and `perspective-origin`, with
  `backface-visibility`. A box turned off the page is drawn through the projection itself: each pixel is taken
  back to the box, so edges, text, gradients and images stay sharp and perspective-correct at every depth, and
  only what's in front of the eye shows. Hit testing goes back through the same projection, and changing the
  transform (a card flip) rewrites one GPU record. A box holding a `filter`, `backdrop-filter`, `clip-path`,
  canvas or effect is drawn flat into a layer first and the layer lands where the projection puts it. Each box
  is flattened into its parent (`transform-style: flat`) unless the parent has `transform-style: preserve-3d`:
  then its boxes share one 3D space with it, drawn back to front and cut where they cross (a cube, cards passing
  through each other), and hit in that order. The line where two planes cross is antialiased; a plane's pieces
  meet with no seam, see-through ones included. Overflow other than `visible`, opacity below 1, `filter`,
  `clip-path`, `mask` or `isolation: isolate` on it flatten it again. A change in a 3D scene sorts and draws
  that scene again (the rest of the page patches as usual), so a turning cube costs its own planes each frame,
  not a build of the page, in a scrolling list's row too; rows and lines added and taken out beside scenes, or
  holding them, are spliced in as on any page. See `examples/library.html`, a cover flow,
  and `examples/cube-3d.html`.
- **Transitions:** `transition` and its longhands (`-property`, `-duration`, `-delay`, `-timing-function` with
  the named easings, `cubic-bezier()`, `steps()` and `linear()`, `-behavior`) on `color` (text that inherits it follows),
  `-webkit-text-fill-color`, `-webkit-text-stroke-color`, `background-color`, `border-color`, `opacity`, `transform`, `offset-distance`, `offset-rotate`,
  `clip-path`, `background-image`, `background-position`, `background-size`, `mask-image`, `mask-position`, `mask-size`,
  `border-image-source`, `box-shadow`, `border-radius`, `corner-shape`, `filter`, `backdrop-filter` and `text-shadow`. Border-color longhands have independent
  clocks, delays, keyframes and events; corner-radius longhands do too. Shorthands keep one timing-list position.
  Corners are sampled together before overlap reduction, each with its two radii.
  `-webkit-text-stroke-width` and `nav-up/right/down/left` also animate discretely; transitions require
  `allow-discrete`. Width switches repaint text; routes are sampled during input. Incompatible shadow/filter
  pairs also transition with `allow-discrete`. For eligible GPU tracks, a clock-only frame uploads four bytes, plus 64 for each transform
  that moved. Filters retain their passes; color matrices and combined blur functions also update their parameter
  records. The same properties animate with keyframes, including on `::before` and `::after`.
  Animated corners also update clipped images, border seam fills, host canvases and custom effects.
  A `clip-path` morphs into another of the same shape: `inset()`, `circle()`, `ellipse()`, a `polygon()` with as many
  points, or a `path()` or `shape()` with the same commands (and one of these into the other), in the same box. Any other pair switches halfway, in transitions only with
  `allow-discrete`.
  A `background-image` moves from one gradient to another of the same function with as many stops: its angle, center, size,
  stops and colors. Any other two images cross-fade, `none` included. Browsers switch gradients halfway instead, so a
  page made for both shouldn't depend on it. A `mask-image` and a `border-image-source` move alike, but switch
  halfway from and to `none`. Positions and sizes mix layer by layer, lengths with percentages too; `auto`, `cover` and
  `contain` switch halfway. A mask that wipes a box in is `mask-size` or `mask-position` in a keyframe.
  Transforms with the same functions in the same order mix
  function by function (a turn of 720deg turns twice); others mix as matrices, turning the short way. One turned
  back halfway returns from where it is, as quickly as it came (CSS's reversing rules).
  Layout properties transition and animate too: `width`, `height`, `min-`/`max-width`/`height`, `top`/`right`/
  `bottom`/`left` (and `inset`), `margin`, `padding`, `row-gap`/`column-gap` (and `gap`), `flex-basis`,
  `flex-grow` and `flex-shrink`, by their own or logical names (`inline-size`, `padding-inline`, `margin-block`,
  …). Each frame they move, the page lays out again at the sampled values, so parents and siblings follow (`examples/leaderboard.html` slides rows to new places with `top`).
  Lengths and percentages mix as a linear `calc()` (a percentage keeps following its container); `em`, `rem`
  and viewport units resolve when the value changes; `auto` and other keywords switch halfway, in transitions
  only with `allow-discrete`. `font-size` transitions and animates too: each
  frame restyles the element at its size of the time, so its `em` lengths, its text and the sizes its children
  inherit follow, and the page lays out again. `display` and `visibility` transition so that what's hidden can leave
  first: `.panel { transition: opacity 0.2s, display 0.2s allow-discrete }` with `.panel.off { opacity: 0; display: none }`
  fades the panel and has it gone when its `display` transition ends, styled, laid out and hit as it was until then;
  shown again on its way, it turns back. What's shown is shown at once, whatever the delay. Two displays that aren't
  `none` switch halfway. `visibility` needs no `allow-discrete`, and is visible until the end.
  `letter-spacing` doesn't animate; naming it, or any other property
  this guide doesn't say animates, in `transition-property` or a keyframe is a warning.
  `@starting-style` says what an element transitions from when it first shows, added to the page or no longer
  `display: none`: `.toast { transition: opacity 0.3s; @starting-style { opacity: 0 } }` fades each toast in, with no
  keyframes and nothing for the app to do.
  `-ruin-move` is a property of Ruin's own to transition: `.row { transition: -ruin-move 0.25s ease }` draws a box from where it
  was, and as big as it was, to where a change laid it out, whatever the change was: rows sorted, filtered, inserted
  or removed, a row moved to another list (`Document::move_node`), a sibling that grew, a class that turned a row into
  a column, a text that changed. The page is laid out once, at its end, and each frame moves only the boxes on their
  way. Each goes from where it's *seen*, so one turned back on its way goes from there, one in something else on its
  way only makes up its own difference, and scrolling starts nothing. A box on its way to another size draws its
  background, border, shadow and clip at the size it has now, and what it holds as it's laid out at the end: give what
  it holds `-ruin-move` too, or `overflow: hidden`. Input meets boxes where they're drawn. `all` doesn't take it in, and
  frames the clock lays out (a `width` transition beside it) or a new viewport start none. Browsers know no such property,
  so there it does nothing and the rest of the `transition` holds.
  Custom properties registered with `@property` (below) transition and animate by their syntax: lengths,
  percentages, numbers, integers, angles, times, resolutions and colors interpolate (lists item by item), and
  every declaration that reads one with `var()` follows, a gradient's stops and angle included. Each update
  restyles the elements whose values moved (and what inherits from them), so they cost a restyle a frame while
  they run and nothing once they stop. Keywords, and a length against a percentage, switch halfway, in
  transitions only with `allow-discrete`. Keyframes animate unregistered custom properties too, switching
  halfway; unregistered ones transition only as a custom effect's inputs. `transitionrun`/`start`/`end` events
  report registered properties by name. See `examples/property.html`.
- **Scroll-driven animations:** `animation-timeline` plays a keyframe animation along a scroll container's
  scrolling rather than the clock: `scroll()` (`nearest`, `root` or `self`; `block`, `inline`, `x` or `y`),
  `view()` (where the element is in its scroll container's scrollport, with an axis and insets), a timeline an
  element names with `scroll-timeline` or `view-timeline` (and their `-name`, `-axis` and `-inset` longhands), or
  `none`. Names are found on the element, then around it, then anywhere under the nearest element whose
  `timeline-scope` takes them in (the root takes in every name). `animation-range` (and `-start`/`-end`) plays it
  over part of the timeline: a percentage or length into it, or a view timeline's `cover`, `contain`, `entry`,
  `exit`, `entry-crossing` and `exit-crossing` with an offset. `animation-duration: auto` fills the range; times
  are taken as proportions of it. The `animation` shorthand resets the timeline and the range but can't set them.
  Scrolling only moves the tracks' holds, so it costs no restyle and the clock doesn't run for them. The page's
  own scrolling is the host's, so `scroll(root)` follows the root element only when it's a scroll container
  itself (see the Status section of design.md). `animation-composition: add` and `accumulate` combine
  keyframes with the element's own value (colors, opacity, lengths, radii, clip shapes, transforms). See
  `crates/ruin/tests/gpu/smoke/everything.html`'s `scroll-anim` tiles.
- **Animation triggers:** `animation-trigger: --shown play` keeps an animation waiting until its trigger says so.
  An element with `timeline-trigger: --shown view()` is the trigger: it's active while the element is in its scroll
  container's view, or with a `scroll()` or named timeline, while that's within a range
  (`timeline-trigger-activation-range`, and `timeline-trigger-active-range` for where it stops being active, each with
  `-start` and `-end`). A second action is what happens as it stops: `play-forwards play-backwards` turns the
  animation round. The actions are `play`, `play-once`, `play-forwards`, `play-backwards`, `pause`, `reset`, `replay`
  and `none`. Once started, an animation plays by the clock, so it costs what any animation does.
  `trigger-scope` keeps names apart in repeated parts, as `timeline-scope` does. On a page its host scrolls, `view()`
  follows what the host says of that (`Document::set_page_scroll`). See the story and the challenges in
  `examples/carousels.html`.
- **Animations that input starts:** with `event-trigger: --claim click()` on a button, any element's
  `animation-trigger: --claim replay` plays its animation at each click, with no code. A second list of events ends what
  the first starts: `event-trigger: --lift pointerenter() focusin() / pointerleave() focusout()` with
  `play-forwards play-backwards` lifts a card and puts it back from wherever it had got to, and `click() / click()`
  takes turns. The events are `click()`, `dblclick()`, `pointerenter()`, `pointerleave()`, `pointerdown()`,
  `pointerup()`, `keypress()` (any key that types something and Enter, or `keypress("a b")` those two), `focusin()`,
  `focusout()`, `input()` and `change()`. As the draft has it, an event is only the element's it happened to, not
  those around it; a click is also its button's or link's. Several users' input counts alike. No browser has these yet.
  See `examples/triggers.html`.
- **Text entry:** `<input>` (`value`, `placeholder`, `maxlength`, `type="password"`) is a one-line text field
  that up to eight users edit apart, even the same field at once: each has their own caret and selection, in
  their own color, and one user's typing shifts the others' carets rather than moving them. Arrow keys, Home,
  End, Backspace, Delete and select-all edit, taking an emoji or an accented letter whole (Backspace takes a
  letter's accents one by one); a click puts the caret by the point; the field scrolls to keep the
  caret in view; Ctrl or Alt with the arrows moves by word, a double click selects one, and copy, cut and paste
  go through the host's clipboard. Typed text and an input method's composition come from the host
  (`Input::Text`, `Input::Compose`), the composition shown underlined in the field until it's committed;
  `Document::text_input` says where the field and its caret are, and which keyboard it wants, for a system
  keyboard or prompt to open with. Or set a user's keyboard to
  `KeyboardMode::OnScreen` and Enter or a click on a field opens Ruin's on-screen keyboard for that user alone,
  driven by their d-pad, with shift and a symbols page: what a console's own keyboard would pause everyone for.
  `inputmode`, `enterkeyhint`, `autocapitalize` and `autocorrect` choose its keys, its Enter key and its Shift
  ([keyboards a field asks for](#keyboards-a-field-asks-for)).
  Carets, selections and keys are elements (`ruin-caret`, `ruin-selection`, `ruin-key`), so a page restyles
  them with CSS (`::selection` colors selected text itself), and a caret moving repaints only itself. `examples/players.html` is a character select with a
  name field per player. A `<textarea>` is the same over several lines: its text wraps, Enter types a line break,
  Up and Down move a line, Home and End go to the line's ends, it scrolls to keep the caret in view, and a
  selection over lines is drawn on each. Its text in markup is its starting value.
- **Checkboxes, radio buttons and sliders:** `<input type="checkbox">`, `type="radio"` and `type="range"`
  (`checked`, `name`, `min`, `max`, `step`, `value`). A click, Space or a gamepad's press toggles a checkbox and
  checks a radio button, which unchecks the rest of its group (one `name` in one `form`), and the arrow keys move
  the check through a group. Tab stops once in a group, at the checked button. A `<label>` activates the control it names with `for`, or holds. A slider follows
  the pointer pressed or dragged on it (a touch moving along it, not across), its arrow keys move it by its
  `step`, Page Up and Down by a tenth, Home and End to its ends. Each change is `KeyOutcome::Edited`;
  `Document::checked`, `set_checked`, `value`, `set_value` and `range` read and set them, from C too. `:checked`
  matches, and a page restyles the marks with `::checkmark`, `::-ruin-slider-track`, `::-ruin-slider-fill` and
  `::-ruin-slider-thumb`, which is a switch\'s knob too (CSS Form Control Styling\'s names, with a prefix where no
  browser has them yet). A page's rule for `input` reaches these too, with no `padding` on a checkbox or radio button, as in
  browsers, but with its background and border, which browsers leave out: write a text field's look as
  `input:not([type="checkbox"], [type="radio"], [type="range"])`. A switch keeps its knob off its ends with a `margin`
  on its `::-ruin-slider-thumb`. A part has states and boxes of its own: `select::picker-icon::before`,
  `select::picker(select):hover`. A checkbox's mark is two borders, turned, so a picture of your own goes in with those off:
  `::checkmark { content: url(tick.svg); width: 12px; height: 12px; margin: 0; border: none; transform: none }`.
- **Whether a form is filled in:** `Document::is_valid` answers for a control, or for a `<form>` and all its controls,
  as `:valid` and `:invalid` do; `ruin_document_is_valid` from C. A click activates an invalid form's button like any
  other, as Ruin sends no forms, so ask before the app acts on it.
- **Drop-down lists:** `<select>` with `<option>`s (`value`, `label`, `selected`, `disabled`) and `<optgroup>`s.
  A click, Space or Enter opens its list (`:open`) under it, or over it when there's no room below, above
  everything and outside its scroll containers' clips; a click on an option, or Enter, chooses it, and Escape,
  Tab or a press elsewhere closes the list. Closed, the arrow keys, Home and End choose. Options added, removed
  or relabeled are taken in. Typing searches display labels, repeated letters cycle, and rapid text extends
  the prefix; each user has a separate one-second search. Open pickers highlight matches until committed.
  Each choice is `KeyOutcome::Edited`; `value`, `set_value`, `selected_option`,
  `select_option` and `is_open` read and set it, from C too. The chosen option matches `:checked`, and a page
  restyles the arrow with `::picker-icon`, the open list with `::picker(select)`, and the box and what\'s in the list as
  elements (`ruin-shown`, `ruin-option`, `ruin-group`). A `multiple` select, or one with a `size` over 1, is a list box: its options always shown,
  `size` rows of them (4 by default) in a `ruin-list` that scrolls. A click chooses one; in a `multiple` one,
  Ctrl and Shift clicks add, let go and choose a run, Shift and Ctrl with the arrow keys do the same, Space adds
  or lets go and Ctrl+A chooses all. `selected_options`, `option_selected` and `set_option_selected` read and
  set them, from C too. Mouse/pen range drags support Shift, Ctrl/Command and edge autoscroll, with per-user
  anchors and cancellation. [List selection](input.md#selecting-list-box-ranges) describes the input policy.
- **Input:** `Document::input(user, Input)` takes every host's input and answers with what it did and what it
  left (taken or not, what was activated or edited, what scrolled past the page, a pinch). Mouse, touch (taps, adjusted onto
  small targets beside them, drags that scroll and fling, two-finger pans and pinches, `touch-action`), pens (pressure, tilt, twist, the eraser), the
  wheel and touchpad gestures, keys named as the web names them, on any layout, input methods, the clipboard,
  gamepads (d-pad and stick navigation with repeat, the right stick scrolling; `<img src="pad:south">` shows the button on
  the [gamepad, or the key, the player uses](input.md#pictures-of-the-buttons)) and selecting text on the page where
  `user-select` allows, with a finger too (a long press, handles and a Cut, Copy, Paste menu), for up to eight users at
  once.
- **Touch game controls:** `touch-control` makes any element a stick, a d-pad, a gamepad's button, or an area to look around
  or gesture in, each finger on its own control. `ruin:touch` is a look for them, `:active`, `:state(up)` and `--touch-x` are
  for one of your own, `touch-origin`, `touch-dead-zone`, `touch-axis`, `touch-ways`, `touch-toggle`,
  `touch-slide`, `touch-curve` and `touch-lock` say how they behave, and `Document::touch_pad`, `take_look` and
  `take_touch_event` read them, from C too. They go away (`:root:state(touch-away)`) when a gamepad or a keyboard is used.
  [Touch game controls](touch-controls.md) has all of it, and `examples/touch-controls.html` is a small game.
- **Drag and drop:** `draggable="true"` elements dragged onto `dropzone` targets (with `drop-action="move"` the
  target takes them in, where they were let go: boards and lists to reorder, with no code), and the system's drags (files
  from the desktop, text, links) dropped on the same targets, with `:-ruin-drag`, `:-ruin-drop` and `:-ruin-drop(active)` to
  style them. `Document::drag` lets an app inspect what's being dragged, a file's name, type and path, before it
  lands. The window and the playground pass the system's drags in; `examples/drag.html` shows it.
  See [`docs/input.md`](input.md).
- **Vector drawing:** inline `<svg>` with `path` (all of SVG's path data, arcs included), `rect`, `circle`,
  `ellipse`, `line`, `polyline`, `polygon` and `g`; `viewBox` and `preserveAspectRatio`; fills (nonzero and
  even-odd), strokes with every join and cap and dashes, `linearGradient` and `radialGradient` (focal points,
  spread methods, `gradientTransform`, `href` chains) and repeating `pattern` fills through `fill="url(#id)"`.
  A pattern's `width` and `height` are fractions of the shape's bounds by default. Set
  `patternUnits="userSpaceOnUse"` for a fixed tile size. Set `patternContentUnits` or give the tile a
  `viewBox` to size its contents, and move or turn the grid with `patternTransform`. Put the tile drawing
  inside the pattern itself. A zero size disables the fill. Use a solid color or gradient for strokes.
  A circular reference uses the fallback color
  when given, as in `fill="url(#tile) green"`. Shapes support `transform`, opacities and
  `currentColor`; `clipPath`, `symbol` and `use`, nested `svg` viewports, and group opacity; `fill`,
  `stroke` and the rest are CSS properties too, so `.icon:hover path { stroke: red }` works, and so is a shape's
  geometry: `cx`, `cy` and `r` of a circle, `rx` and `ry` of an ellipse or a rect's corners, and `x`, `y`, `width`
  and `height` of a rect or a nested svg (`circle:hover { r: 12px }`). `paint-order: stroke` draws a shape's or svg text's stroke
  under its fill, and HTML text's `-webkit-text-stroke` under its glyphs; `vector-effect: non-scaling-stroke`
  keeps an outline's width on the page however the svg's viewBox scales it. `marker-start`, `marker-mid` and
  `marker-end` (or the `marker` shorthand) put a `marker` element's drawing on a path's, line's or polyline's
  vertices, turned along it with `orient="auto"` and scaled by the stroke's width, which draws arrowheads. CSS animations and transitions
  play on the shapes inside. A CSS `transform` takes the place of the SVG `transform` attribute. Both turn
  about `transform-origin`, initially `0 0`. Set it in CSS or on the shape itself. For example,
  `transform-origin="20 15"` gives the pivot in user units, and `transform-origin="center"` with
  `transform-box: fill-box` uses the shape's center. Animations also move `opacity`, the geometry
  properties, and `stroke-dashoffset`, which with `pathLength="1"` and
  `stroke-dasharray: 1` draws a line on from end to end. `examples/goat-garden.html` grows a garden and walks a
  goat through it that way. Shapes zoomed in
  or in perspective are covered exactly per pixel from their edges, sharp at any zoom, with no atlas memory;
  drawn as they are, moved, turned or shrunk, they come from masks in the atlas, which are as sharp and draw
  faster. A translucent stroke that crosses itself isn't darker there. The CPU and GPU draw the same pixels.
  Shapes are hit where they're drawn: `hit_test`, hover and clicks find the topmost shape whose fill (by its fill
  rule) or stroke (its width, joins, caps and dashes) is under the pointer, through its transforms, clip paths
  and nested viewports, and the `svg` itself where none is. A shape with `pointer-events: none` lets the one
  under it be hit, a shape drawn through a `use` is hit as the `use`, and a shape whose `fill` and `stroke` are
  both `none` isn't hit. The [world map](../examples/map.html) picks its zones this way.
- **Clip paths:** `clip-path` on boxes and svg elements, with `inset()`, `xywh()`, `rect()`, `circle()`, `ellipse()`,
  `polygon()` (its corners rounded by `round 10px` before its points), `path()`, `shape()` (a path whose lengths can be percentages and `calc()`) and `url(#id)` of an svg `clipPath`, rotated with whatever they clip.
  A shape is in the border box, or the box named beside it: `circle(50%) content-box`, or `margin-box`, `padding-box`, `half-border-box`
  (halfway across the border), and for an svg element `fill-box`, `stroke-box` (its own, when it names none) or
  `view-box`. A box alone clips to that box, with its `border-radius`. They're evaluated exactly per
  pixel, sharp at any zoom, with no atlas memory (a clip of more than 8 parts is drawn as a mask, and so is a
  `path()` or svg `clipPath` that isn't zoomed in, which is as sharp). See
  `examples/achievements.html`, whose badges morph between shapes. The older `clip: rect(0, 40px, 20px, 0)` works on
  boxes that are `absolute` or `fixed`, as in a browser, beside a `clip-path` if there is one. It doesn't animate.
- **Masks:** `mask` or `mask-image` on boxes and on an svg's elements shows them only where an image is: a gradient, a picture
  or `url(#id)` of an svg `mask`. A picture of one color is an icon of any color:
  `background: currentColor; mask: url(icon.svg) center / contain no-repeat`. An image is placed and tiled by
  `mask-position`, `mask-size` and `mask-repeat` in its `mask-origin` box,
  cut to its `mask-clip` box (or not, with `no-clip`), and masks by its alpha or, with `mask-mode: luminance`,
  its luminance; `mask-mode` also overrides an svg mask's `mask-type`. Several images, with commas between them as in a
  background, are joined by `mask-composite`: `add`, `subtract`, `intersect` or `exclude`, each with those after it. A border of
  a gradient is two of them: `background: linear-gradient(red, blue); padding: 2px;
  mask: linear-gradient(#000, #000) content-box exclude, linear-gradient(#000, #000)`. A picture that isn't loaded
  hides the box. The `mask` shorthand sets them all. Svg elements also take
  `mask="url(#id)"`: by luminance or alpha (`mask-type`), in a region (`maskUnits`, `x`, `y`,
  `width`, `height`), with `maskContentUnits`. What a mask draws, and what it masks, repaint in place. Where a
  mask or a clip path hides an element, it isn't hit either, as in Chrome.
- **Svg text:** `text` and `tspan` at `x`, `y`, `dx` and `dy`, in the page's fonts (`font-family`, `font-size` in
  user units, `font-weight`, `font-style`), placed by `text-anchor` and `dominant-baseline`, and painted like a
  shape: filled with a color it's glyph runs, as crisp as the page's text; in a gradient, stroked, or turned, it
  draws its glyphs' outlines. Clip paths, masks and `use` work on it, and changing its text repaints in place.
- **Lottie:** `<lottie src="spinner.json" loop>` plays a Lottie (Bodymovin) animation, fitted into its box: shape
  layers (paths, rectangles, ellipses, stars and polygons with rounded points, groups), fills, strokes with dashes,
  linear and radial gradients, trim paths, repeaters, round corners, offset paths, pucker and bloat, zig-zags,
  merge paths (filled; strokes follow each shape's outline), solids, image layers (embedded, or files beside the animation, loaded as the page's images are), precomps with
  time remapping (clipped to their size), parenting, auto-orient, slots, layer masks (every mode, inverted, animated, expanded, feathered, with opacity), track mattes
  (alpha and luma, inverted or not), the blur, drop shadow, fill, tint, tritone and stroke effects, text layers (in the
  glyphs the file carries, or else in the page's fonts by family and style, shaped and kerned; aligned, tracked, wrapped in their box,
  stroked; text animators moving, turning, scaling, fading, recoloring and tracking the glyphs their range selectors pick), every transform property, Bézier easing, holds and motion paths, and the `loopOut`, `loopIn`, `wiggle`
  and `time` expressions. It draws through the same vector paths as svg, between the page's own boxes and text, and
  each clock tick repaints just its commands. Each element plays on its own: `pause_lottie`, `play_lottie`,
  `seek_lottie`, `set_lottie_speed`, `play_lottie_segment` and `play_lottie_marker` (by the file's markers) on the
  `Document`, `ruin_document_lottie_*` from C. Files are read to the
  [Lottie Animation Format 1.0.1](https://lottie.github.io/lottie-spec/1.0.1/) specification, its defaults included
  (round caps and joins, intersecting masks), with After Effects' extensions besides (text, effects, expressions,
  the shape modifiers the spec leaves out). `ruin check` names what a file uses that isn't drawn: a key that's in
  neither, a value the spec doesn't define, a feature not drawn, or a file made for a newer spec version.
- **Box edges:** a box is drawn where layout has it, so one that moves does so smoothly, and an edge that comes to be inside a
  pixel of the screen is soft. `-ruin-box-rendering: crisp-edges`, Ruin's own and inherited, draws the edges of boxes, borders,
  outlines, tables' lines and rules between columns on whole pixels instead, each at the one nearest to it, as browsers do:
  on `:root` for the whole page, or on one element, and `auto` takes an element out of it again. Boxes that touch still do. A
  border or outline is as many whole pixels as fit in its width, at least one, and is laid out so. Text, and what a
  `transform` moves or turns, stays where it is. The pixels are the ones of `Document::set_media_resolution`, which the
  window, the `ruin` command's `--scale` and the web build set.
- **Boxes with a shape:** `aspect-ratio: 16 / 9` on a box with a width, or a height, gives it the other side. Content that
  doesn't fit makes it taller, or wider where the width follows from the height, up to its own maximum. With
  `min-height: 0` (`min-width: 0`), or when it clips with `overflow: hidden` or scrolls, it keeps its shape and the content sticks
  out, is cut or scrolls.
- **Images:** `<img src="logo.png">` draws a PNG, JPEG, GIF, WebP, ICO, QOI, BMP, TGA, DDS or KTX2 file (block-compressed
  ones included: BC1–BC5 and BC7 stay compressed on a GPU that reads them, and BC6H, ETC2, EAC, ASTC and PVRTC are
  decoded on load; KTX2 compressed with Zstandard or zlib too, but not Basis Universal; a camera's EXIF orientation turned upright, as browsers show it, unless
  `image-orientation: none` asks for the pixels as the file stores them), sized by its `width` and `height` attributes, its CSS size or the image's own,
  keeping the image's shape when only one is given, and when `max-width` and the like limit it. CSS wins over the
  attributes. `aspect-ratio: auto 16 / 9` holds the place of an image that isn't loaded yet, which then has its own shape.
  `object-fit` (`fill`, `contain`, `cover`, `none`,
  `scale-down`, and `cover scale-down`, which covers at most at the image's own size), `object-position`
  (including `right 10px bottom 5px` edge offsets) and `border-radius` work. `image-rendering` scales smoothly
  (`auto`), with no blending at any size (`crisp-edges`), or for pixel art (`pixelated`: each pixel a square a
  whole number of pixels wide, blended only where two squares meet, so they stay one size); an image drawn
  smaller draws from a smaller mip level. An SVG file draws as shapes, not pixels, sharp at any size: its `width` and `height` give its own size, one of
  them and its `viewBox` both, and a `viewBox` alone its shape, as wide as there's room for (see
  [the SVG images example](../examples/vector-images.html)).
  An animated GIF, WebP or PNG plays wherever a page shows it, as often as its file says, and stands still while it's out of
  view. A page that has nothing else to draw rests between its frames: `Document::next_frame_at` says when the next
  is due. `background-image: url(tile.png)` draws one as a background layer, with
  `background-size` (`auto` is the image's size), `-position` (one to four values) and `-repeat`.
  `image-set("tile.png" 1x, "tile-2x.png" 2x)` has a picture for each density of screen, for backgrounds, border images,
  `content` and list markers: a screen shows the one of the lowest density that's enough for it, or the highest there is, at the
  same size whichever it is. `type("image/webp")` after one says what it is, and it's passed over when Ruin doesn't read
  that type. A page loads all the others, so that a window can move to another screen. An app that draws at a scale of its
  own says so with `Document::set_media_resolution`. The same
  standard positions place radial/conic gradient centers and circle/ellipse clip centers. See
  [the positions example](../examples/positions.html). `Document::open` loads what a page
  names beside it, and a host gives its own with
  `Document::load_image(src, bytes)` or `set_image(src, image)`; one that fetches them in its own time asks
  `wanted_images` what the page names, and says which it couldn't have with `image_failed` (`wanted_animations` and
  `animation_failed` do the same for Lottie files). One that's named by a value, as in `src="{item.icon}"`, is asked for once a
  model gives it one: `run_game` reads it then, and your own host asks again after binding. A file can be written into the page itself, as in
  `url("data:image/svg+xml,%3Csvg ...%3E")` or `data:image/png;base64,...`: style sheets, animations and fonts too. Ruin reads
  it without asking for a file; a host that goes by `wanted_images` reads it with `ruin::document::data_address`. A `#`
  ends such an address, so a color in it is written `%23f00`. On the GPU, icons
  (64 pixels or less a side) share a texture, and every other image has its own, of the mip level it's drawn at alone, freed when
  the page no longer draws it. A few drawn lately are kept, within a budget (`RenderCore::set_image_budget`, 256 MiB to begin
  with); a page that draws more than that at once has its biggest images at half their size. BC1 to BC5 and BC7 images stay
  compressed there, when the GPU reads them.
  For game art, `src="sheet.png#xywh=32,0,16,16"` (pixels or `percent:`) draws one region of a sprite sheet, which
  is loaded once and shares its texture with every other region of it. `image-tint: <color>` multiplies an
  image, a background image or a border image by a color (`currentColor` works). `border-image` and its longhands
  draw nine-slice frames from URL images or procedural gradients: the source is cut into corners, sides and a middle, and the sides and middle are
  stretched, repeated, rounded or spaced. Spacing keeps at most nine image commands even for large repeat
  counts, with equal gaps before, between and after whole tiles; a region too small for one tile stays empty.
  Engine textures can also be image sources: `Image::external` in Rust or `ruin_document_set_image_texture`
  in C associates an address with a host texture key. Every backend samples it in place, including render
  targets updated each frame, with optional CPU reference pixels. See [the engine contract](engines.md#engine-textures-as-images).
  Lumina batches compatible adjacent engine/atlas images and unmasked layer composites, retaining immutable
  texture-selector tables across draws; unchanged tables upload no selector bytes.
  See [Bindless Advantage](design.md#bindless-advantage).
  An `img`, `svg`, `canvas` or `lottie` sits in its line of text like an inline block, its bottom edge on the
  baseline, as in a browser; `display: block` gives it a line of its own. A `canvas` is as big as its `width` and
  `height` attributes, 300 by 150 without them.
- **Text:** `-webkit-text-fill-color` sets and animates HTML text's foreground independently of `color`,
  without changing borders, decorations, shadows or SVG `fill`. `-webkit-text-stroke` and its `-width` and
  `-color` longhands add centered outlines, inherited by generated text, controls and ellipses, drawn under the
  glyphs with `paint-order: stroke`. Stroke color
  transitions and keyframes run on GPU tracks; widths switch discretely in keyframes and `allow-discrete`
  transitions. The `font` shorthand (including `small-caps`), `font-family`, `font-size`, `font-weight`, `font-style`, `font-width` (or `font-stretch`), `line-height`, `text-align`, `white-space`,
  `overflow-wrap` and `word-break` (a word too wide for its line overflows it unless told to break), `letter-spacing` (in svg text too), `text-transform` (`uppercase`, `lowercase`, `capitalize`, in svg text too), `font-feature-settings` (quoted four-character tags with `on`, `off` or non-negative integer values),
  `font-language-override` (an OpenType language system such as `"TRK"`, or `normal` to follow `lang`),
  `font-kerning`, `font-variant` and its `-ligatures`, `-caps`, `-position`, `-numeric`, `-east-asian` and
  `-alternates` longhands. These inherit and work in HTML and SVG;
  explicit feature settings override the variants and kerning. For `text-transform`, `lang="tr"` and `lang="az"`
  distinguish dotted and dotless I, and `lang="nl"` capitalizes initial IJ together. Fonts must supply the requested OpenType
  features: capitals and sub/superscripts are not synthesized. A font's stylistic sets and other alternates go by names
  the page gives them: `@font-feature-values Fira { @styleset { open-digits: 3 } }`, then
  `font-variant-alternates: styleset(open-digits)`. `font` resets these settings, including numeric variants.
  `font-palette` draws a color font (emoji, say) in another of its palettes, `light` or `dark`, or in one of the page's:
  `@font-palette-values --team { font-family: Bixa; base-palette: 1; override-colors: 0 #0af, 2 navy }`, then
  `font-palette: --team`; `palette-mix()` mixes them.
  `font-variation-settings` sets any axis of a variable font (`"GRAD" 80, "slnt" -8`), and `font-optical-sizing: auto`
  draws one with an `opsz` axis for the size of its text. `font-style: oblique 10deg` leans one with a `slnt` axis. Bold text in a font with no bold has its letters thickened, and
  italic text in one with no italic is slanted, unless `font-synthesis` says not to. `font-size-adjust: 0.5` draws
  every font of a text at the size that makes its `x` half of the font size (or by `cap-height`, `ch-width`, `ic-width`
  or `ic-height`), so that they look as big as each other; `from-font` takes the number from the first of them. A
  character the first family of `font-family` lacks comes from the next one that has it.
  Ruby (`<ruby>` with `<rt>`, or `display: ruby` and `ruby-text`) sets annotations over their bases, or under them with
  `ruby-position: under`. In both `vertical-lr` and `vertical-rl`, over is on the right and under is on the left.
  `ruby-align` places or spreads the text of each column, and `ruby-merge` lays a ruby's
  annotations out side by side over all its bases. A ruby stays on one line. For simple text, the annotation
  fits in the space `line-height` leaves above or below the letters, adding height only when needed.
  `text-box` (with its `text-box-trim` and `text-box-edge` longhands) trims a block's first and last lines to its
  text's edges. Trimming reaches blocks inside a span and stops at an inline block.
  `text-box: trim-both cap alphabetic` makes a button's padding measure from its label's capitals to
  its baseline, so the label sits centered without hand nudging. Every `text-edge` keyword works, with cap and x
  heights read from the font's own glyphs. Ruin's own `text-box: ink` trims to the glyphs actually drawn on each
  line, for labels such as digits, symbols or lowercase that no font metric fits.
  Text also supports `vertical-align` (`sub`, `super`, `middle`,
  `text-top`, `text-bottom`, `top`, `bottom`, lengths and percentages, on text and inline boxes alike; `sub` and
  `sup` elements use it). `baseline-source: first | last` says which of its own lines an inline box of several sits on, instead of
  an inline block's last and any other's first. Line heights can be smaller than the font, with ink extending past the line box.
  In normal text a source newline usually becomes a space. Ruin leaves it out between Chinese or Japanese
  characters, beside CJK punctuation or a zero-width space, even across inline elements. Ordinary spaces
  between those characters still count. Hangul words keep their space across a newline.
  `white-space: pre-line` collapses spaces/tabs while keeping newlines, including across inline elements.
  `pre` counts trailing spaces; `break-spaces` also wraps between spaces and counts them for intrinsic sizing.
  `white-space` is the shorthand of `white-space-collapse` (`collapse`, `discard`, `preserve`,
  `preserve-breaks`, `preserve-spaces`, `break-spaces`) and `text-wrap-mode` (`wrap`, `nowrap`); `text-wrap`
  sets `text-wrap-mode` and `text-wrap-style` (`auto`, `balance`, `pretty`, `stable`). Balanced lines come out
  near the same width; `pretty` keeps a paragraph's last line from being a lone word. A `white-space: nowrap`
  element in a paragraph that wraps keeps its own words on one line. A `<br>`, or a kept newline, at the end of a
  block adds no empty line: write two for one. A preserved tab reaches
  the next stop of `tab-size` (a number of spaces or a length). `text-indent` (a length, or a percentage of
  the block's width, with `each-line`) indents a block's first line, `word-spacing` widens the spaces between words, `text-align: justify` spreads
  lines to fill their width (`text-justify`: `auto`, `none`, `inter-word`, `inter-character`) and
  `text-align-last` aligns the last line and those before a forced break. A line broken at a soft hyphen
  (`&shy;`) ends in `hyphenate-character` (a hyphen unless one is named) unless `hyphens: none`.
  `hyphens: auto` breaks at soft hyphens alone too, as Ruin has no hyphenation dictionaries;
  `line-break: anywhere` breaks between any two characters. Chinese and Japanese text breaks between characters as
  strictly as `line-break` says (`strict`, `normal`, or `loose` for narrow columns; put `lang="ja"` or `lang="zh"` on
  it), and `word-break: keep-all` breaks Korean at its spaces only. Thai, Lao, Khmer and Burmese, written without
  spaces between words, break between words by default. Use `word-break: manual` or `keep-all` to choose those
  breaks yourself with spaces, `<wbr>` or zero-width spaces. These count toward a box's min- and max-content
  widths; see the design for what they leave out.
  Inline elements' padding, borders and margins (room in the line before and after
  their text, sliced where lines break; one with a block in it, as a link around a card, is split around the block, its
  text before and after on lines with the text around it), and `text-decoration`
  (`underline`, `overline`, `line-through`, in any color) with its `-line`, `-color` and `-style` (`solid`, `double`, `dotted`, `dashed`, `wavy`)
  longhands, plus `text-decoration-thickness` (lengths, percentages, `auto`, `from-font` and draft width keywords),
  `text-underline-offset` (`auto`, lengths, percentages of the font size), `text-underline-position` (`auto`,
  `from-font`, `under`, and `left` or `right` for vertical text) and `text-decoration-skip-ink` (`auto`, `none`,
  `all`: underlines and overlines break where glyphs' ink crosses them, found from the outlines once per glyph).
  Originating thickness follows decorated descendants; see [text decoration behavior and limits](text-decorations.md).
  `text-emphasis` and its `-style` (`filled` or `open` `dot`, `circle`, `double-circle`, `triangle`, `sesame`, or a
  string), `-color` and `-position` longhands put a mark half the text's size over or under each character but
  spaces and punctuation, upright beside vertical text. `caret-color` (`auto` or a color) colors a field's caret.
  `text-shadow`, any number, offset and blurred, each
  static blurred glyph cached like any other. Animated shadows reuse unblurred glyph masks and retained blur
  passes; blur, offset and color advance on GPU tracks with only a clock upload. `text-overflow: ellipsis` ends a line that runs out of a clipping
  container in `…`. `line-clamp: 3` keeps a block's first three lines, those of the blocks inside it counted too, and the
  last ends in `…` when more were cut; `line-clamp: auto` keeps what fits in the block's `height` or `max-height`, and
  `line-clamp: 3 " (more)"` ends in words of your own. What's cut isn't there: it takes no room and can't be tabbed to.
  Its longhands are `max-lines`, `block-ellipsis` and `continue`, and `-webkit-line-clamp` works with or without the
  `display: -webkit-box` and `-webkit-box-orient: vertical` that go with it elsewhere. `text-fit` (`grow` or `shrink`, `consistent`, `per-line` or `per-line-all`, with an
  optional limit) scales broken lines to fill their width: a title as large as its box, a translated label just
  small enough for its button. Ruin's own `text-fit: shrink box` wraps a paragraph again at the one size that
  fits both its box's width and height.
  Text of 48 device pixels to the em and up, and text a transform or a transition scales or turns from 20 up, as big as
  it gets, is drawn from each glyph's multi-channel distance field (MSDF), 64 texels to the em: one field per glyph
  serves every size, so text stays sharp as it's zoomed and turned, without a mask per size. Other text, vertical text
  on whole pixels too, is drawn from coverage masks, cached for each size. `Document::set_text_fields`
  (`ruin_document_set_text_fields` in C and C#, `set_text_fields` in Godot, `SetTextFields` in Unreal) changes all three numbers: `from`, `zoomed_from` and `em`.
  `from: 20.0` draws still text from fields as soon, which looks the same: a field takes about 40 times the memory of one
  size's mask and some hundred times as long to make, so a page with much text takes longer to open, by a tenth of a
  second for 250 Chinese characters on four slow cores. `from: 0.0` draws all text from them.
  Inter (variable weight, upright and italic) is built in, so a page renders the same on every machine.
  Turn on system fonts (`Document::set_system_fonts`, `--system-fonts` in the CLI) and Ruin finds families
  among the installed fonts as a browser does: by family name and weight, with italic faces and variable
  weight axes, `serif`, `monospace` and `system-ui` standing for the platform's own, and characters the chosen
  font lacks (CJK, Hangul, Devanagari, Bengali, Tamil, Ethiopic, symbols) drawn from the platform's fallback fonts.
  Say a text's language with `lang`, or a whole page's with `<meta http-equiv="content-language">`: a font can have shapes of its own for one, as Urdu's digits have, and Urdu
  (`lang="ur"`) is drawn in the sloping Nastaliq style where the machine has such a font. Fonts the host adds
  come before installed ones of the same name. A host can add fallback fonts of its own
  (`Document::add_fallback_font`), looked in before the platform's: the CLI and the playground give every page
  Noto Sans Arabic and Noto Sans Hebrew, so right-to-left pages draw the same everywhere, on the web too.
  `@font-face` rules bring a page's own fonts, TrueType, OpenType, WOFF or WOFF2 files by `url()` beside the sheet,
  with `font-weight` (a variable font's range too), `font-style` and `unicode-range`, and `size-adjust`,
  `ascent-override`, `descent-override` and `line-gap-override` to give a font the size and line height of another, so
  that a page keeps its layout when one stands in for the other; `Document::open` reads
  them, and a host that keeps its files elsewhere hands them over with `load_fonts_with`, or `wanted_fonts`
  and `load_font` (`ruin_document_load_font` in C). Text in a face still loading is drawn in the next font of
  its `font-family`.
  Emoji are drawn in color from a color font: one the page or the host brought (`@font-face`, `add_font`,
  `add_fallback_font`), or with system fonts on, the platform's (Segoe UI Emoji, Apple Color Emoji, Noto Color
  Emoji). Skin tones, flags, keycaps and joined emoji (a family, a job) are each one picture where the font has it;
  Windows' font has no flags of countries and draws their letters. Every kind of color
  font works (`COLR`, `SVG `, `sbix`, `CBDT`), the iPhone's own included. The `ruin` crate has no emoji built in: without a color font they're the plain font's or
  blank. In Unreal, Unity, Godot, Bevy, Lumina and macroquad every page has Google's Noto Color Emoji, and the C API has it
  when built with `--features emoji`. An emoji is as see-through as its text's color, and has no `-webkit-text-stroke`; one in a Lottie animation or on
  text in a 3D scene is its plain outline.
- **Math:** `<math>` sets a formula in MathML, the web's own markup for it, inline in a sentence or on a line of its own
  (`display="block"`): rows of `mi`, `mn`, `mo`, `mtext` and `mspace`; `mfrac`, `msqrt` and `mroot`; `msub`, `msup`,
  `msubsup` and `mmultiscripts`; `munder`, `mover` and `munderover`; `mtable` with `mtr` and `mtd`; `mpadded`,
  `mphantom`, `merror`, `mstyle` and `semantics`. Operators space themselves by the dictionary browsers have, and
  brackets, roots, arrows and braces grow to what they're around, drawn by the font's own shapes. Every part is an
  element like any other: it takes colors, backgrounds, padding, hover, transitions and clicks, and changes live.
  `math-style`, `math-depth` and `math-shift` say how large a formula's parts are set. It's drawn in STIX Two
  Math, built in with the default feature `math`; another font with an OpenType `MATH` table takes its place with
  `font-family`. A screen reader reads `alttext`, or the formula's text.
- **Values:** every CSS length unit (`px`, `%`, `em`, `rem`, `ex`, `ch`, `cap`, `ic`, `lh`, `rex`, `rch`, `rcap`, `ric`, `rlh`,
  `vw`, `vh`, `vi`, `vb`, `vmin`, `vmax` and their small, large and dynamic forms, the container units,
  `cm`, `mm`, `in`, `pt`, `pc`, `Q`), `calc()`, `min()`, `max()`
  and `clamp()` of them, percentages included, and custom properties with `var(--name, fallback)`. Math works on
  numbers, lengths, angles (`deg`, `rad`, `grad`, `turn`) and times (`s`, `ms`) wherever a value takes one, with
  CSS's other math functions: `round()` (`nearest`, `up`, `down`, `to-zero`), `mod()`, `rem()`, `abs()`, `sign()`,
  `sin()`, `cos()`, `tan()`, `asin()`, `acos()`, `atan()`, `atan2()`, `pow()`, `sqrt()`, `hypot()`, `log()`,
  `exp()` and `progress()`, and the constants `e`, `pi`, `infinity` and `NaN`; `sibling-index()` and
  `sibling-count()` are where the element is among its parent's element children, so
  `width: calc(sibling-index() * 20px)` steps across a list and follows it as children come and go. A number, angle or time is worked out
  as the sheet is read, so the lengths in it must be absolute (`sign(1em - 10px)` is a length's sign only inside a
  length). `random(10px, 50px)` is a number for each element that stays the same
  from then on; a third argument is its step, and a first one says who shares it (`random(--size, 10px, 50px)` is one
  number for all that name `--size`; also `element-scoped`, `property-scoped` and `fixed 0.5`).
  `random-item(auto, red, green, blue)` picks one of a list in the same way, its first argument saying who shares it.
  `attr(data-size px, 10px)` is the element's attribute as a length, with a fallback; also a string (no type), a `number`,
  any other unit or `%`, and `type(<color>)` or another syntax. What an attribute gives or chooses can't be a URL. `@property`
  registers a custom property with a `syntax` (`'*'`, `<length>`, `<number>`, `<percentage>`,
  `<length-percentage>`, `<color>`, `<angle>`, `<time>`, `<integer>`, `<resolution>`, `<string>`, `<custom-ident>` and
  keywords, joined with `|` and repeated with `+` or `#`), whether it `inherits`, and an `initial-value`: an
  element that doesn't set it has the initial value, and its value is computed (lengths in pixels, colors as
  `rgb()`), so children inherit `2em` as the parent's pixels. A value that doesn't match the syntax is the
  inherited or initial value, with a warning; an invalid rule is dropped with an error. Hosts register them too
  (`Document::register_property`, as `CSS.registerProperty()`). `<image>`, `<url>` and
  `<transform-function>`/`<transform-list>` syntaxes aren't supported yet (an error says so). Every supported
  property accepts `inherit`, `initial`, `unset`, `revert` (origin rollback), `revert-layer` and `revert-rule` (as if this rule didn't set it), including shorthands. The `all` shorthand resets supported properties while preserving direction, `unicode-bidi`
  and custom properties.
  Style rules nest as CSS nesting writes them: `.card { color: red; &:hover { ... } .title { ... } > img { ... } }`,
  with `&` standing for the parent's selectors (as `:is()`, so with its specificity), a selector without `&` relative
  to the parent, and `@media`, `@container`, `@supports`, `@starting-style`, `@-ruin-exit-style` and named `@layer` blocks inside a rule applying to it. Nesting is
  flattened when the sheet is read, so a nested sheet styles as fast as the flat one it stands for.
  `@scope (.card) to (.content) { img { ... } }` limits rules to what's inside each `.card` and not inside a
  `.content` of it; `:scope` is the card. Of two rules as specific as each other, the one whose scope starts nearer
  wins. Without a start, in a `<style>`, it's the element that has the `<style>`.
  `@function --pad(--n <number>: 1) returns <length> { result: calc(var(--n) * 4px); }` names a value to reuse:
  `padding: --pad(3)`. Its body can have custom properties of its own, `@media`, `@supports` and `@container`. `if()` picks a value
  where it's used, `color: if(style(--tone: warm): orange; media(width < 600px): black; else: gray)`, with
  `supports()` too, and `inherit(--depth, 0)` is the parent's value of a custom property, so
  `--depth: calc(inherit(--depth, 0) + 1)` counts how deep an element is. These work wherever `var()` does, except in
  `@position-try`; in `@keyframes`, each element that plays them has its own values. See [functions, conditions and scopes](css-functions-and-scope.md).
  `@-ruin-exit-style` is `@starting-style`'s other half, for what's taken out of the page: `.toast { transition: opacity 0.2s, transform 0.2s;
  @-ruin-exit-style { opacity: 0; transform: translateX(100%) } }` slides a toast away when `Document::remove` removes it, and
  `@-ruin-exit-style { animation: pop 0.3s }` plays keyframes. The element is gone at once: what leaves is a picture of it, where
  it was, that takes no room or input and moves and is clipped with what held it. Its `opacity`, `transform`,
  `filter` and `clip-path` can change. It takes a transition or an animation with an end to leave by, and what's removed
  with something around it goes as that does. An element that turns `display: none` with `display` in its transition
  (above) goes to its `@-ruin-exit-style` too. No browser has it yet: it follows the CSS working group's
  [proposal](https://github.com/w3c/csswg-drafts/issues/9500).
  View transitions show one page becoming another: call `Document::start_view_transition(&[])`, change the page, and update
  as ever, and the page as it was fades into what it is. An element with a `view-transition-name` travels apart from the
  page, from where the element with its name was, and as big, to where the one with it is, the same element or not (a
  card's picture into its screen's). `match-element` names an element by itself. `::view-transition-group(name)`,
  `::view-transition-image-pair()`, `::view-transition-old()` and `::view-transition-new()` style and animate the way, by
  a name, `*` or a `view-transition-class` (`::view-transition-group(.card)`), and
  `html:active-view-transition-type(back)` tells apart the kinds of change the call names (`&["back"]`).
  `html { view-transition-name: none }` leaves the page as it is under what travels. The page is what it has become from
  the first frame: input goes to it, and one transition interrupts another from where everything is seen. What was is kept
  as the commands that drew it, not as a picture of pixels, so it's sharp at any size. `Document::skip_view_transition`
  ends one (`cargo run -p ruin --release --example armory` writes the frames of one, and [view transitions](view-transitions.md)
  has the design).
  `@layer` supports ordering statements, named and anonymous blocks, nested layers and cross-sheet merging.
  Later layers win normally; earlier layers win with `!important`. Inline styles win at either importance.
  Layer rollback also works with variables, generated content and keyframes.
  `@supports` tests declarations and `selector()` support, with nested `not`/`and`/`or` conditions.
  Inactive branches cannot introduce rules, layers or animations.
  `@import "theme.css" layer(theme) supports(display: grid) (width > 600px);` at the top of a sheet reads another one
  in its place, in a layer and under conditions if it gives them. `Document::open` reads imported sheets with the
  page's own, and a host that keeps its files elsewhere is asked for them the same way (`load_links_with`,
  `wanted_stylesheets`, `PageFiles`). One that can't be read, or that imports itself, is an error where it's
  named, and a page has 256 imported sheets at most. What's around them all, their layers and media queries, and the
  sheets that are imported more than once have a limit too, which only a page made to be slow comes near.
  An address in a sheet, of an image, a font or another sheet, is from where that sheet is: `url(dot.png)` in
  `ui/main.css` is `ui/dot.png`. One in a variable is from the sheet with the `var()` that uses it.
  `@container [name] (width > 400px)` styles an element by the size of the nearest container around it that
  can answer (by name, and by the axes its `container-type` sizes it in; an element's own box for its `::before`
  and `::after`): `width`, `height`, `inline-size`, `block-size`, `aspect-ratio` and `orientation`, with min/max,
  ranges and `not`/`and`/`or`, nested in each other and in style rules. Sizes are the containers' content boxes
  from layout: when one changes what a container answers, what's in it is styled and laid out again in the same
  frame. With `container-type: scroll-state`, alone or beside a size, `scroll-state()` asks how a box scrolls:
  `scrollable: bottom` (or another side or axis) is whether there's more that way, for a shadow or a hint at the edge;
  `scrolled: top` which way it was last scrolled, by hand or `scroll_by`, for a header that comes back; and
  `snapped: x` whether an item is the one its scroll container rests on, or is on its way to. `none` is none of a
  feature's values, and a feature by itself any. They style what's in the container, or its `::before` and `::after`,
  not the container. `style()` queries and `scroll-state(stuck)`, which is of `position: sticky`, aren't supported. Container units (`cqw`, `cqh`, `cqi`, `cqb`,
  `cqmin`, `cqmax`) are of the nearest container on their axis (an `inline-size` one gives widths only), and of
  the viewport where there's none; what uses them follows its container as it resizes.
  `@media` adapts to viewport width, height, aspect ratio and orientation, with min/max and range syntax.
  Query changes restyle the page, update layer order and animation lookup, and trigger transitions; resizes
  within the same query results reuse the rule index. `<style media>` and stylesheet `<link media>` use
  the same queries, including runtime attribute changes. Repeated links retain their conditions and order.
  `prefers-color-scheme`, `prefers-reduced-motion` and `prefers-contrast` read explicit host preferences through Rust or
  C. Ruin's own window, and [the engine integrations](engines.md#what-the-player-set-in-their-system), set the last two for every
  page as the user has them in the system: less motion on Windows, macOS and Linux, more contrast on macOS and Linux. It sets light or dark for a page with [the native
  style](#the-native-style) alone. Changes restyle the live page and survive reload. `pointer`, `hover`, `any-pointer` and `any-hover` read
  host capabilities, including mixed touch/mouse setups. `resolution` supports dppx/x, dpi, dpcm and ranges;
  C, window and web hosts supply their output scale automatically. Ruin is an 8-bit sRGB, standard dynamic
  range screen that scrolls: `color`, `color-index`, `color-gamut`, `dynamic-range`, `overflow-block`,
  `overflow-inline` and `scripting` (`enabled`) answer as one does.
  `grid` matches [in a terminal](#in-a-terminal) alone.
  The host sets `prefers-contrast` and `forced-colors` (with the other preferences), and `display-mode`
  (standalone unless set) and the screen's size for `device-width`, `device-height` and `device-aspect-ratio`
  (the viewport's unless set) with `Document::set_media_screen` or `ruin_document_set_media_screen`. The first
  and `ruin_document_set_screen_kind` also say how often the screen updates, for `update` (`fast` unless set), and
  whether it's round, for `shape` (`rect` unless set), as [a watch](#a-watch-app)'s window does by itself. In Rust,
  the first also says how many bits of gray a screen without colors has, for `monochrome`, as
  [electronic paper](#electronic-paper) is.
- **Values from the host:** `env()` reads its `safe-area-inset-*`, `safe-area-max-inset-*`, `keyboard-inset-*`, `preferred-text-scale` and, in a window
  that sets one, `titlebar-area-*` (`Document::set_env_variables`, `ruin_document_set_env_variables`), with
  a fallback as `var()` takes one: `padding-top: env(safe-area-inset-top, 12px)`. All are 0 until the host
  sets them, except `titlebar-area-*`, which take the fallback; changing them restyles what reads them.
  CSS escapes work in selectors, property and animation names, layer names, units, strings and URLs.
  Case-sensitive names keep their case; escaped punctuation stays part of its name.
  `!important` honors author, user and user-agent priority, including inline styles and custom properties.
  Hosts can supply user preferences with `Document::set_stylesheet_with_origin` or
  `ruin_document_set_stylesheet_origin`; important user rules override application styling.

- **Directional focus:** draft CSS UI `nav-up`, `nav-right`, `nav-down` and `nav-left` route arrows/d-pad
  input to an element ID, including ordinary elements outside the Tab order. Self-routes hold focus; invalid
  targets fall back to geometric navigation. Routes stay within one document. See [input](input.md#directional-focus-routes-draft-css-ui)
  for control precedence, live reload, discrete animation and the remaining syntax limits.
- **Accessibility:** every document has an accessibility tree, `Document::access_tree(user)`: each element's
  role (from its tag and `type`, or a `role` attribute naming one of ARIA's), its name (by ARIA's rules:
  `aria-labelledby`, `aria-label`, a `<label>`, `alt`, `title`, then its text), description, value, states
  (focused, checked, pressed, expanded, selected, disabled, required, invalid...), range, bounds and the actions it
  takes, and the language it's in (`lang`), which a reader chooses its voice by. A table's cells say which row and column
  they're in and how many they cover, and a `th` whether it names its row or its column. `role` and 41 `aria-*` attributes are
  read (`aria-label`, `-labelledby`, `-describedby`, `-hidden`, `-checked`, `-expanded`, `-live`, `-owns`,
  `-valuenow`...); the rest are warned as planned, and a role Ruin doesn't know is a warning. What an element `aria-owns` is
  among its children there. `AccessTree::changes` says what differs between two trees and
  `Document::access_action` does what a screen reader asks (click, focus, set a value, step a slider, open a list, move a
  field's caret). A text field has its text by lines and characters, with the caret (`AccessNode::text`), so a reader says
  each letter, word and line that the arrow keys come to.
  With the `access` feature, the window speaks it to the platform's screen reader through AccessKit (Narrator and
  NVDA on Windows, VoiceOver on macOS, Orca on Linux), in both window modes, and `AccessTree::to_accesskit` gives
  the updates to a host of your own. A page on the web is read through elements an `AccessMirror` keeps over the canvas
  ([below](#a-web-page-that-screen-readers-read)), and an engine reads the tree through
  [the C API](engines.md#screen-readers). Live regions (`aria-live`, `role="status"`, `alert` or `log`) are announced as
  they change; where nothing does that from the tree, an `Announcer` says what to announce, by `aria-atomic`,
  `aria-relevant` and `aria-busy`. Where no screen reader can read the page, such as on a console, a `Narrator` gives lines of
  text for [a voice of the game's own](engines.md#a-voice-of-the-games-own) to say. `Document::access_revision` differs once the tree may, so that a host builds it only
  then. `ruin check --access` adds what a screen reader or a finger can't use: a
  control, image or heading with no name (`access-unnamed`), text under WCAG's contrast against what's behind it
  (`access-contrast`), and buttons smaller than 24px a side (`access-target-size`).
- **Names that lead nowhere:** `ruin check` warns about an `animation` with no `@keyframes` of its name
  (`unknown-animation`), a call in `@keyframes` with no `@function` of its name (`undefined-function`), a `grid-area`, `grid-row` or `grid-column` naming what no grid on the page has
  (`unknown-grid-line`), a `label` whose `for` is no element's `id` (`unknown-label-target`), and a `font-family`
  with none of its fonts here, so its text is drawn in Inter (`font-not-found`; `serif` and `monospace` need
  `--system-fonts` or an `@font-face`). An app asks for them with `Document::lints`.
- **What a page asks for and doesn't get:** `ruin check` warns about characters no font here has, which are drawn as
  empty boxes (`no-glyph`), a rule for `body` or `html` on a page without one, as Ruin doesn't add them
  (`rule-without-element`), a class no rule has that's a letter or two from one in a rule (`unknown-class`),
  and JavaScript in a `<script>` or an attribute such as `onclick` (`script-not-run`). On a page made from text, `Document::lints` also names
  each style sheet, image, animation and font it was never given (`file-not-loaded`), and `ruin::bind::unbound` says when
  a page asks for values, as in `{gold}`, and no model was ever bound to it (`not-bound`). In C, `ruin_document_check`
  finds all of these with the page's other problems, and `ruin_document_problem` reads each: its severity, kind, file,
  line and column, and what to do about it.
- **Marks that can't be seen:** `ruin check` warns about a checkbox or radio button that shows nothing when it's checked
  (`unseen-mark`): its mark is too close to the color the page put behind it, or has no room. It judges each as if it were
  checked, and leaves out those that show it another way. An app asks with `Document::mark_lints`.
- **Text on a Steam Deck:** `ruin check --deck` lays the page out on a Deck's screen, 1280 by 800, and warns about text whose
  capital letters are under 9 pixels high there (`small-text`), the least Valve's review of a game for the Deck takes: 12px
  text, in Inter. It counts transforms and zoom, and says which size would do. `--scale 1.5` checks the page as a game that
  draws its UI half as big again there. From Rust, `Document::small_text_lints` does it for any height.
- **Pages that ask for too much:** elements inside each other more than 512 deep, an image file of more than 134
  million pixels, or a hundred blurs in each other are more than Ruin makes room for. It leaves out what's past the
  limit and draws the rest of the page, so an app can show pages it didn't write. `ruin check` warns about elements
  too deep to show, values that nest too far and images too large to open; the limits are listed in [the
  design](design.md#layout-paint-order-and-incremental-updates).
- **Testing a page:** `ruin::test::Page` opens a page and drives it as a user would: `click`, `type_text`,
  `press` a key, `tap`, `advance` time, then finds controls by role and name (`get`), by label
  (`get_by_label`) or by text (`get_by_text`), reads their state, and compares the tree to a snapshot as text
  (`snapshot`). It runs without a window or a GPU, so it fits `cargo test`.
- **Testing a renderer:** `ruin::test::Drawing` compares what a renderer of your own drew with the CPU's drawing of the same
  frame, by the rule Ruin's GPU renderer is held to, says where they differ, and saves pictures of both and of the
  difference. `ruin::test::PAGES` are pages that are hard to draw right, with changes to make to them. See
  [Checking what you draw](engines.md#checking-what-you-draw).
- **Blocked navigation:** the `navscope` attribute walls the arrows, d-pad and stick in, and
  `-ruin-spatial-navigation-contain: contain` has them look inside an element before beyond it. An arrow with nowhere to
  go leaves `:nav-blocked` and `:nav-blocked(up|right|down|left)` on the focused element, restarts its keyframe
  animations on each hit, and logs one `NavBlocked` event and one UI cue per hit (see
  [input](input.md#hitting-a-wall-blocked-navigation-and-ui-cues)).
- **Players' own UI:** the `player` attribute says which player an element and all it holds belong to, as a
  split-screen view does. `Document::set_player_input` chooses what other players' mouse, touch and keyboard may
  do there: anything (`Shared`, the default), act as that player once they press into it (`Follow`, for testing
  every player from one window), or nothing (`Owner`, for a game as shipped). See
  [input](input.md#players-own-ui).

`ruin spec` lists the elements, attributes, selectors, properties and values Ruin supports, and what it leaves out and why.

## From Rust

Ruin is one crate, `ruin`, with what you don't always need behind features:

```sh
cargo add ruin                        # the document and the CPU renderer
cargo add ruin --features wgpu        # and the GPU renderer, on wgpu 31
cargo add ruin --features wgpu-30     # or on wgpu 30, for an engine that still uses it, as Bevy 0.20 does
cargo add ruin --features wgpu,precompiled # and its shaders compiled as you build, for Direct3D 12
cargo add ruin --features window      # and a live-reloading window (on a phone, see An Android app and An iOS app)
cargo add ruin --features im          # and immediate mode
cargo add ruin --features derive      # and a struct of yours as what its page shows and calls
cargo add ruin --features bind        # or just its values, set one by one
cargo add ruin --features components  # and the default components and theme
cargo add ruin --features widgets     # and retained widgets, with the ui! macro
cargo add ruin --features reflector   # and the inspector
```

To build on what's on `main` since the last release, depend on the repository instead:
`ruin = { git = "https://github.com/Azazel-Labs/Ruin" }`.

The `ruin` command is the same crate's, behind the `cli` feature: [its chapter](#the-ruin-command) says how to install
it.

With no features it compiles no GPU or windowing code, for an engine that draws with a renderer of its own: it reads
the display list (a short list of drawing commands, patched in place, with the ranges each change touched), or each
frame's `FrameDelta` on its render thread.

In the [web playground](https://azazel-labs.github.io/Ruin/playground/) choose **Built from Rust**.
The samples run in memory. Switching samples starts a new session.

- [Asset tree](https://azazel-labs.github.io/Ruin/playground/#asset-tree.rs) lets you edit names inside folders.
  Close one folder, rename an asset in another, save all edits and undo the whole batch.
  **Go 10,000 levels deep** puts the same groups under a long chain of folders and scrolls straight to the end.
- [Grouped files](https://azazel-labs.github.io/Ruin/playground/#grouped-files.rs) has 16,384 folders.
  Select a file, jump into a folder with 150,000 entries and use **Find selection** to return.
- [Asset library](https://azazel-labs.github.io/Ruin/playground/#asset-library.rs) combines a paged column,
  draft edits, sorting and undo. The playground delivers chunks on the next frame. The native sample uses a worker.
- [Track commands](https://azazel-labs.github.io/Ruin/playground/#commands.rs) lets you pin the same track
  through its toolbar, context menu, shortcut or command palette.

Try the [asset library](../crates/ruin/examples/widgets/asset_library.rs) with
`cargo run -p ruin --example asset_library --features widgets,window-software`. Edit a name, reverse the order,
then choose **Find selection**. Shift-click a second row and choose **Tag selection**. **Apply edits** commits
all drafts as one undo step. While typing, Ctrl+Z (Command+Z on a Mac) undoes just the text edit. **Undo**
in the toolbar reverses the whole committed batch. The example keeps names in memory for this session and
loads the usage column in chunks on a worker.

For a long list backed by a database, `ruin::pages::Pages::new(row_count, 64)` keeps 64 rows per page.
Pass the visible range and any extra rows to prefetch to `request` each time the window moves. Have a worker
read each returned request's `range()` and return the request with its result. Call `finish` on the UI thread,
then read rows with `get`. A failed page has an `error` and can be fetched again with `retry`. Call `reset`
before changing the query or order, even when the count is unchanged. Late replies are discarded. Keep drafts
and selection by record ID outside the cache so scrolling cannot evict them.

For a file browser, `ruin::pages::Children` fetches each open folder separately. On expansion, call
`request(folder_id, 0..visible_rows)`. Pass the child count and the requested chunk to `finish`, then request
again as the visible range changes. The first successful reply distinguishes an empty folder from one
still loading. Call `collapse` on close and `retain` to release hidden descendants. A late reply is harmless
even after reopening. When a directory changes size, refresh it by closing and opening it again.

If you already have group counts, `Groups::new([(folder_id, file_count), …])` indexes one heading per
group. `window(first..end)` yields each visible slice, including whether to draw its heading and which local
items to draw. Pass the same rows to `Children::request_groups` to fetch only the intersecting chunks.
That cache belongs to one view. Clear it with `retain(|_| false)` before changing the sort or query.
Labels may repeat. Use stable IDs for folders and files.

Its default feature `threads` splits big batches of work in an update (thousands of texts changing at once)
across rayon's global pool. An engine with a job system of its own implements `ruin::Jobs` over it (one method:
run a batch and return when it's done) and gives it to the document with `doc.set_jobs(Pool::new(jobs))`;
`Pool::serial()` keeps an update on its thread. `default-features = false` leaves rayon out.
C hosts select the same scheduling choices with `ruin_jobs_new`, `ruin_jobs_serial` and
`ruin_document_set_jobs`; see [the worker-pool guide](jobs.md) and [the C example](../examples/c/jobs.c).
For a separate render thread, C hosts record owned `RuinFrame` packets and apply them to a render-owned core;
[the frame-handoff guide](frames.md) covers ordered deltas, reusable packets and full-snapshot recovery.

Its default feature `math` lays out `<math>` and has the font it's drawn in, STIX Two Math, built in (400 KB). Leave it
out (`default-features = false`, with the other defaults named, or `--no-default-features --features
api,threads,screen,settings,word-breaks` for the C library) and you ship neither; a page with a formula says so in a
diagnostic.

Its default feature `word-breaks` ends lines of Thai, Lao, Khmer and Burmese between words, which these languages write no
spaces between. What finds the words is about 160 KB; leave it out the same way for an app that never shows them. Text in
these languages then breaks at its spaces, and says so in a diagnostic; put `<wbr>` between words to say where it may. The
playground and `ruin-web` have it, which is about 120 KB of their download.

Two more defaults are for an app that ships every page and picture it shows: `jpeg` reads JPEG images, and `lottie` plays
Lottie animations. Leave out the one your pages don't use and what you ship is smaller. An image or an animation that needs
one that isn't there says so in a diagnostic.

The feature `settings` lets a program with a window of its own, such as a game engine, keep its pages to what the user set in
their system: `doc.follow_user_settings()`, each frame ([more](engines.md#what-the-player-set-in-their-system)). Ruin's
window has it already.

Another default, `system-clipboard`, has the window (`window`) copy and paste through the system's clipboard with
arboard, or on phones with JNI (Android) and clipboard-rs (iOS). Without it the window keeps a clipboard of its own. Either way
`window::Options::clipboard` takes yours: any `Clipboard`, wrapped in a `window::SharedClipboard`.

```rust
use ruin::{Document, Viewport};

let mut doc = Document::open("examples/dashboard.html")?;
for d in doc.diagnostics() {
    eprintln!("{}: {}", d.code, d.message);
}
let frame = doc.frame(Viewport { width: 1000.0, height: 800.0, auto_height: true });
let image = doc.render(&frame, 2.0); // RGBA8, 2 device pixels per CSS pixel
let svg = doc.render_svg(&frame)?; // A standalone SVG at the frame's size

// Live update: replace a style sheet, then take a new frame.
doc.set_stylesheet("theme.css", "body { background: #fff }");
```

**Exporting SVG.** `ruin render page.html -o page.svg` writes the current layout as a still image. Use
`--size 960xauto` to fit its height to the content or `--time 0.5` to capture an animation half a second in.
`--scale` scales the drawing. The SVG keeps the page's transparency. The PNG options `--gpu`, `--overdraw`
and `--paper` are incompatible with SVG output.

In Rust, `Document::render_svg` returns a `Result<String, ruin::svg::Error>`. The SVG contains shapes,
paths and reusable glyph outlines, so the viewer needs no fonts and the text cannot be selected. Bitmap
images are embedded as PNGs. A drawing the exporter cannot represent, such as a host canvas, a conic
gradient, a color emoji, a backdrop filter or a perspective transform, returns the command number and
the reason. See [the exporter](../crates/ruin/src/svg/mod.rs) for the limits. SVG viewers can differ in
how they smooth edges, sample images and apply filters.

A game that keeps its files in an archive, or reads them through its engine, opens a page with `PageFiles` instead: it
asks for each file the page links to by its path, beside the page. While you make the game, it says when one of them
changed, and `keep_state_from` carries what the player did to the page made again:

```rust
use ruin::PageFiles;

let read = |path: &str| my_archive.read(path).map_err(|e| e.to_string()); // the file's bytes, or why there are none
let (mut doc, mut files) = PageFiles::open("ui/hud.html", read)?;
if files.changed(read) { // now and then, in a debug build
    let (mut again, its_files) = PageFiles::open("ui/hud.html", read)?;
    again.keep_state_from(&doc);
    (doc, files) = (again, its_files);
}
```

A host that builds a replacement document can call `doc.replace_page(again)` to carry over control
state, display settings and the host clipboard. Use the new page's bindings and node handles afterward.
The [Rune example](../examples/rune/README.md#html-components-in-rune) does this for shared HTML templates.

A host that reads files in its own time asks `files.wanted(&mut doc)` which the page waits for, and gives each with
`files.give(&mut doc, path, bytes)`, in any order; the page shows meanwhile. The Bevy, macroquad, Godot and Unreal
integrations and the playground all load pages this way. C has [the same in functions](#embedding-from-c).

A live document keeps its frame and updates it in place. Change it (`set_class`, `set_style`, `set_attr`,
`set_text`, `set_hovered`, `set_state`), then call `update`, which redoes only what the changes reach and says what changed
in the display list:

```rust
let mut card = doc.element("card"); // the element with that `id`
card.set_class("selected", true);
card.set_style("opacity", Some("0.5")).result()?; // one CSS property of its own; the rest of its `style` stays
let damage = doc.update(viewport); // Damage::None, Damage::Paint(command ranges), Damage::Splice or Damage::Full
let frame = doc.current().unwrap(); // the live frame

if let Some(n) = doc.scroller_at(x, y, (0.0, wheel_dy)) { doc.scroll_by(n, (0.0, wheel_dy)); } // or scroll_to
let damage = doc.update(viewport); // Damage::Paint: the scroll container's one transform
```

`set_style` is for what a game moves each frame: a bar's `width`, a marker's `translate`, a custom property that the
page's CSS reads. The same value again does nothing, `None` takes it away, and a property or a value that Ruin doesn't
take is an error that says why. It's `ruin_document_set_style` in C, `SetStyle` in C#, `set_element_style` in Godot,
`SetElementStyle` in Unreal and `ui.setStyle` in a page's JavaScript.

<a id="an-element-by-its-name"></a>
**An element by its name.** `doc.element("card")` has what a program does to an element on it: `text` and `set_text`, `attr`,
`value`, `checked`, `rect`, `focus`, `show_modal`, `append_html`, `remove`. When there's no such element, there's nothing to read, and what's
set fails (`Change::Failed(SetError::Gone)`): it never panics. It holds the document while it's used, so there's one at a time. The same methods
are on the document with a `NodeId`, for code that works with many elements at once: `doc.element_by_id("card")` gives one, and
`doc.element(node)` takes one.

To keep an element, keep its name. A `NodeId` is one element of one page: load the page again, and it names nothing. An
`ElementRef` finds its element again, and remembers it, so that it's only searched for when it isn't there any more:

```rust
let play = ElementRef::id("play");
let potion = ElementRef::row("shop", "potion"); // in the list #shop, the row whose `data-key` is `potion`

play.of(&mut doc).set_text("Resume");           // the page may have been loaded again since
if potion.of(&mut doc).exists() { … }
```

It's `ElementRef.Id("play").In(doc)` in C#, `ruin::ElementRef::id("play").in(doc)` in C++, `RuinElementRef(id: "play").in(doc)` in Swift and
`page:element(ruin.ref "play")` in Lua. Python, Godot and Unreal have one type for both, which is looked up by its name each time:
`page.element("play")`, `$Hud.get_element("play")` and `View->Element(TEXT("play"))`. In C, keep the number that `ruin_document_find` gives, and hand it back the next time.
[Lists and records](binding.md#lists-and-records) has the key of a row.

For repeated class changes, `doc.class("selected")` registers a document-scoped `ClassId`;
`set_class_id` and `has_class_id` use it directly. The C API exposes the same operations through `RuinClass`.
See [registered classes](classes.md) for lifetime rules and examples.

Elements are added, moved and removed between updates too. Each edit checks its nodes and says why it was
refused (`EditError`); a removed element lets go of the hover, press and focus it held:

```rust
let list = doc.element_by_id("list").unwrap();
let rows = doc.insert_html(list, None, r#"<div class="row"><span>New</span></div>"#)?; // None: at the end
let copy = doc.insert_clone(list, doc.tree().node(list).first_child(), rows[0])?;   // a copy, at the start
doc.move_node(rows[0], list, Some(copy))?;
doc.remove(copy)?;
let damage = doc.update(viewport);
```

A box that holds several children (a card, a row) is drawn in its own coordinates, through a translation, so a
resize that moves cards, or a row that pushes the rows under it down, rewrites one transform per box that moved
and leaves what's inside. `DisplayList::flattened` gives the list in page coordinates, for reading where things
are.

A list too long to keep a row for every item is a `VirtualList`. Write one row in a scroll container, as the
template; the list makes as many rows as fit in view, and one more, and moves a row from one end to the other as
it scrolls, binding it to the item that came into view. Rows are as tall as the template. Items inserted or
removed (`VirtualList::insert`, `VirtualList::remove`) keep the rows that show them, moved: a feed that takes a
new item at the top binds one row.

```rust
// <div id="log" style="height: 400px; overflow-y: scroll"><div class="row"><b>time</b> <span>message</span></div></div>
let log = doc.element_by_id("log").unwrap();
let mut list = ruin::VirtualList::new(&mut doc, log, entries.len())?; // after a first update
// Each frame, before update: bind the rows that show a different item.
list.sync(&mut doc, |doc, row, i| {
    doc.set_text(row.texts[0], &entries[i].time);
    doc.set_text(row.texts[1], &entries[i].message);
});
let damage = doc.update(viewport);
let clicked = doc.hit_test(x, y).and_then(|n| list.item_at(&doc, n));
```

[`servers_demo.rs`](../examples/rust/servers_demo.rs) is a whole one: a server browser of 250,000 rows, filtered
and sorted from a search field, region buttons and headings, with bars placed by `set_translate`.

For paged data, `list.window(&doc)` gives the range to request before `sync`, including the extra row.
After an accepted reply call `refresh_item` on the affected rows. The
[grouped file browser](../crates/ruin/examples/document/grouped_files.rs) uses `Groups::header` for
direct jumps and `Children::request_groups` to fetch only the chunks intersecting that range.
Run `cargo run -p ruin --example grouped_files` to check scroll jumps and out-of-order replies, or
add `--features window` to scroll the directory yourself.

#### Long pages

A long page whose sections aren't alike (a chat, a document, a feed of posts) can keep all its elements and still lay
out only those near the view:

```css
.post { content-visibility: auto; contain-intrinsic-size: 200px; }
```

A post away from the view is a box of its own size and nothing more: what's in it isn't laid out or drawn, and changes
to it wait until it's near. It's shown half a view before it scrolls into sight, and left out again once it's
a whole view away and others come near.
One that has been laid out stays as tall as it was, and `contain-intrinsic-size` is a guess for one that hasn't. Give
one, or every post is taken to be empty, so they're all in view at first (the diagnostic `no-size-guess`). The guess needn't be good: as posts above the view turn out taller or shorter, the page scrolls with them, and
what's being read stays where it is.

What's left out is still on the page. Tab, `focus` and `scroll_into_view` reach it, a screen reader reads it, and what
has the focus or is selected stays laid out wherever it is. `Document::element_rect` of something in it is `None`, as it
has no place yet, and `Document::hit_test` doesn't find it. `content-visibility: hidden` leaves a box's content out
until the style changes (its box is as tall as it was with `contain-intrinsic-size: auto 200px`), for a tab or a panel
that's shown again as it was left: unlike `display: none`, its scroll
offsets are kept, and nothing in it can be focused.

A host that scrolls its own view of the page (one that updates with `auto_height`) says how far with
`Document::set_page_scroll`, or the whole page is taken to be in view. After each update it scrolls by
`Document::take_page_shift` too, which holds the page still as a scroll container is.

Styles are still computed for what's left out. A page of 500 such sections, scrolled by its window, lays out 48 texts of
its 1,500 and draws 96 things rather than 3,000.

Markup inserted again and again (a row, a card, a widget) is parsed once as a `Template` and copied in after:

```rust
let row = doc.template(r#"<div class="row"><b>_</b> <span>_</span></div>"#)?; // one element, kept out of the page
let copy = doc.insert_template(list, None, &row)?;                             // as cheap as insert_clone
```

Rust applications can [register an application command](commands.md) once for menus, toolbars,
keyboard, gamepad and a searchable command palette. Bound buttons share the label, key hint,
enabled state and checkmark. `Document::take_commands` gives the host each request and the
scope that handles it, from the focused element up through the application.

`Document::input` answers each input with what it did; a caller that reads input once a frame instead reads
the frame's events: presses, drags and releases with the element under them, and the buttons activated, fields
edited and submitted, focus moved, context menus asked for, and the wheel turned where nothing under the
pointer scrolled by it (what a map zooms by), for every user. Nothing takes them, so the immediate-mode layer,
the widgets and the app's own code on one page each read them all; each update starts the next frame's.
(`Document::set_event_log(false)` keeps none, on a page nobody reads them on.) A reader that runs more than
once a frame keeps an `EventCursor` and reads each event once.

```rust
// ... doc.input(user, input) as input comes in ...
for e in doc.events() {} // Event { user, node, kind: EventKind::Activated | Press { x, y } | Drag { .. } | .., .. }
let mut cursor = EventCursor::default();
let new = cursor.read(&doc); // what's come in since this cursor last read
doc.update(viewport);
```

Two fingers on a touch screen or a touchpad are an `EventKind::Gesture`: how far they panned, spread and turned since
the last one, and where they are, for a map to zoom and turn by. Set `touch-action: none` on the element to get all of
the pan, or the page scrolls by it first. The first one moves nothing. It comes before the `Release` that ends the first
finger's press, so a page that takes a release for a tap knows this one wasn't.

An app's own control raises events of its own on the page with `Document::emit`: a name with a hyphen in it,
so it's never one of Ruin's, and a detail string. They go in the same log, as `EventKind::Custom`, and `ui!`
takes them by name (`on:knob-change`). Its look follows custom states that `:state()` matches:

```rust
doc.emit(user, knob, "knob-change", "0.75");      // EventKind::Custom { name, detail }, false with the log off
doc.set_custom_state(knob, "dragging", true);     // my-knob:state(dragging) { .. } matches from the next update
```

An app defines an element once, and every one in the page, there now or inserted later, is filled in from it:
its template (a `<slot>` in it is where the element's own children go, in its place), its default attributes and the style
sheet it brings, which page rules win over. `:defined` matches it from then on, so
`my-knob:not(:defined) { display: none }` hides one until it's ready. Its `Behavior` takes the presses, drags,
keys and wheel turns that land on it or inside it before Ruin's own handling does; a method that returns
`Handled::No` leaves them to it. Focused, it has the gamepad first too: `pad` gets each button going down and
coming up, and `stick` where each stick is (from -1 to 1, with no dead zone), so a radial menu aims by the
stick's angle and plays on a button's release, rather than seeing four arrow keys. Taken, the left stick doesn't
move the focus and the right one doesn't scroll.

```rust
struct Knob;
impl Behavior for Knob {
    fn press(&self, doc: &mut Document, at: &Pointed) -> Handled {
        doc.set_custom_state(at.node, "dragging", true);
        self.drag(doc, at)
    }
    fn drag(&self, doc: &mut Document, at: &Pointed) -> Handled {
        let v = format!("{:.2}", at.across);            // 0 to 1 across the element
        doc.set_attr(at.node, "value", Some(&v));
        doc.emit(at.user, at.node, "knob-change", &v);
        Handled::Edited                                    // logged as an edit of the knob
    }
    fn release(&self, doc: &mut Document, _: User, node: NodeId) {
        doc.set_custom_state(node, "dragging", false);
    }
}
doc.define_element("my-knob", ElementDef::new()
    .template("<i class=face></i><slot></slot>")
    .css("my-knob { display: inline-block; width: 48px; height: 48px }")
    .attr("role", "slider")
    .focusable()
    .behavior(Knob))?;
```

The same log reports the page's keyframe animations as each update reaches them: their start, iterations, end and
cancel, as `animationstart`, `animationiteration`, `animationend` and `animationcancel` do.

```rust
doc.animation_events(); // the last update's: AnimationEvent { node, pseudo, name, kind: Start | Iteration | End | Cancel, elapsed }
doc.transition_events(); // TransitionEvent { node, pseudo, property, kind: Run | Start | End | Cancel, elapsed }
```

Transition notifications include delays, cancellation and interrupted reversals, and also appear in the
optional inspector history. Rust and C readers share the same state; see [contracts and differences](transition-events.md).

### Dialogs and popovers

A `<dialog>` or an element with `popover` is hidden until it's opened. Open, it's drawn over the whole page, whatever
clips, moves or fades the element it's in, and `z-index` can't put anything over it. Most need no code:

```html
<button popovertarget="more">More</button>
<div id="more" popover>...</div>

<button commandfor="sure" command="show-modal">Delete</button>
<dialog id="sure" closedby="any">
  <form method="dialog">
    <p>Delete the save?</p>
    <button value="no" autofocus>Keep it</button>
    <button value="yes">Delete</button>
  </form>
</dialog>
```

From code, `Document::show_modal`, `show_dialog`, `close_dialog`, `show_popover`, `hide_popover` and `toggle_popover` take
the user it's for, and the same functions are in the C API (`ruin_document_show_modal`). The first five say as a `Change`
whether they did anything, and why not. `Document::dialog_return_value` has the `value` of the button that closed a dialog.
With the event log on, `EventKind::Toggle`, `Cancel` and `Close` say what happened.

- **Focus.** What's opened takes the user's focus (to `autofocus`, or in a dialog the first thing that can have it) and
  gives it back when it closes. A modal dialog takes every user's, as none can reach the page under it, and gives each
  their own back.
- **Closing.** Escape closes the last one opened: a popover unless it's `popover="manual"`, and a dialog unless it's
  `closedby="none"`. A press outside closes popovers, and a dialog with `closedby="any"`.
- **Forms.** A submit button in a `form method="dialog"` closes the dialog, unless the form isn't filled in: then its
  first invalid control takes the focus.
- **Looks.** `::backdrop` is the box between a dialog or popover and the page:
  `dialog::backdrop { background: rgb(0 0 0 / 40%) }`. `:modal`, `:popover-open` and `:open` match while they're open.
  Place a popover by what opened it with [anchors](anchor.md).

What differs from browsers is under Status in [design.md](design.md#status).

### Pages cooked for a build

A page's HTML and CSS can be parsed when a game or an app is built, so that opening the page there doesn't. That's `cook`ing
it, as engines call it. What's cooked goes along with the page and its style sheets, never in place of them: it's read only for
the very text it was made from, by the very build of Ruin that made it, and anything else is parsed. So the page looks the
same either way, a page can change while it's made, and a fix to Ruin's parser leaves nothing old in use. Ruin never cooks by
itself while a program runs.

| In | |
|---|---|
| [Unreal](../examples/unreal/README.md), [Unity](../examples/unity/README.md), [Godot](../examples/godot/README.md) | The plugin does it whenever you package the game, and says what's wrong with a page in the build's log. There's nothing to turn on. |
| A Rust program with its pages in it | `let mut doc = ruin::page!("menu.html");` (feature `components`), a path from the source file as for `include_str!`. It takes the style sheets along, and an error in the page is a compile error. Images and fonts are given to it as to any page. |
| Pages beside a program, and [Bevy](../examples/bevy/README.md) | `ruin cook assets/ui` when you make a release, or `ruin::cook::folder` in a build script. It puts `menu.html.cooked` beside each `menu.html`, where `Document::open` and Bevy's loader find it. Ship both, and keep `*.cooked` out of your repository. |
| Files kept some other way | `doc.cook()` on a page with its files loaded gives the bytes, and `PageFiles::open_cooked` or `Document::from_cooked` takes them (`ruin::cook::Cooked::read`). |
| C, C# | `ruin_document_cook` and `ruin_document_from_cooked`; `Document.Cook` and `Document.FromCooked`. |

A cache of cooked pages has to know Ruin's build besides the page's files: `ruin::cook::BUILD`, or `ruin_cook_build` in C.

### The native style

An app that should look at home on the system it runs on links one style sheet, `ruin:native`:

```html
<link rel="stylesheet" href="ruin:native">
```

The page is the same everywhere; the sheet under it is the system's: iOS on iPhones and iPads, Material on Android,
Windows 11 on Windows, macOS 26 on a Mac, and on Linux KDE's Breeze in Plasma and GNOME's look everywhere else. The web
can't tell which it's on, so it has a plain look unless the host says (`Document::set_platform`). A page made without a
link, or from Rust, calls `doc.use_native_style()`. Ruin's window keeps such a page light or dark as the system is;
another host says so with `Document::set_media_preferences`. On a desktop this page, like any other, also follows
the accent color and the animation setting the user picked, and on Windows and GNOME the text size, while the app is
open; another host calls `Document::follow_user_settings` (the feature `settings`) for them, or says so itself with
`Document::set_user_settings`. Its
scrollbars are the system's too: they show while something scrolls, and on Windows and GNOME while the mouse is about,
wider once it's on them. Breeze's always show.

On a desktop, what's in `<main>` is as wide as the system's own windows let it grow: 1000px on Windows, 720 on a Mac,
and 600 on GNOME and 540 on KDE, in the middle. A page with a layout of its own, such as a board that fills the window,
says `main { max-width: none }`.

The page says what its parts are, and the style decides where they go: a tab bar floats at the bottom on iOS and is a
sidebar on a desktop. Plain buttons, fields, checkboxes, sliders and headings need nothing. For the rest:

| Class | On |
| --- | --- |
| `native-bar` | a `<header>`: an optional `native-back` button, the page's `<h1>`, an optional `native-actions` |
| `native-group` | rows that belong together, with an `<h2>` before it and a `native-hint` after it if it needs them |
| `native-row` | a `<label>`, `<a>`, `<button>` or `<div>`: an optional icon, a `native-label`, a value or a control |
| `native-label`, `native-value` | a row's words (a `<small>` in them is a second line), and what it's set to |
| `native-choice` | `<label>`s each holding a radio button, joined into one control |
| `native-primary` | the page's main `<button>` |
| `native-tabs` | a `<nav>` of `<a>`s, each an `<svg>` and a name; `aria-current="page"` marks the one shown |

A switch is `<input type="checkbox" role="switch">`. The style is in a cascade layer (`ruin-native`), so any rule of
the page's own wins, and its colors are custom properties: `:root { --native-accent: #c2410c }` is a brand's accent on
every system. Its sizes are in `rem`, so the root's font size is the user's text size.

A right click in a text field opens the system's Cut, Copy and Paste menu. [Turning it off or showing your
own](input.md) is a line of CSS or one call.

The accent the user picked is the CSS color `AccentColor`, and what's drawn over it `AccentColorText`, in any page:
`background: AccentColor; color: AccentColorText`. They have the shade that shows on the element's color scheme.

An app never picks a look. To see another system's while making one, `ruin view page.html --platform ios` (or
`android`, `windows`, `macos`, `linux`, `kde`), with `--color-scheme dark` for the dark one; `render`, `check` and the
others take both, and `Options::platform` and `Document::set_platform` are the same from Rust. All but `view` also take
`--pad xbox` (or `playstation`, `switch`, `steam-deck`, `generic`), which shows the page's
[button pictures](input.md#pictures-of-the-buttons) as a player on that gamepad sees them.
[`native.html`](../examples/native.html) is a settings page to try it on.

### A window an app owns

`ruin::window::run_app` opens a window and runs an app in it, as an engine's UI owns its window and platform
layer: the page is the app's UI, and the app's own view (a game's world, a viewport, a preview) is a `canvas` or an
image of a texture the app draws. Each frame the app gets the page and an `AppFrame`: the input the window had,
each marked with whether the page took it, the keys held that it didn't, the mouse's own motion, the window to
command, and on the GPU the device and queue to draw its view with.

```rust
use ruin::window::{AppFrame, AppInput, CursorGrab, FrameFn, Options, run_app};

let options = Options {
    title: Some("My game".into()),      // `None`: the name run_app is given
    icon: Some(icon),                   // ruin::window::Icon { rgba, width, height }
    min_size: Some((640.0, 360.0)),
    confirm_close: true,                // the close button asks the app first
    ..Options::default()                // Escape and the close button are the app's; nothing's printed
};
run_app("game", doc, options, Box::new(|doc, frame| -> FrameFn {
    // The first frame: make the view's texture on the window's device and give it to the page.
    let gpu = frame.gpu().expect("drawn on the GPU");
    let texture = gpu.device.create_texture(&view_descriptor); // RGBA8 unorm, TEXTURE_BINDING
    doc.set_image("game://view", Arc::new(Image::external(width, height, KEY)?)); // <img src="game://view">
    frame.set_texture(KEY, Some(texture.clone())).result()?;
    Box::new(move |doc, frame| {
        for input in frame.input() {
            match input {
                AppInput::Button { down: true, taken: false, .. } => _ = frame.grab_cursor(CursorGrab::Locked),
                AppInput::MouseMotion { dx, dy } => camera.turn(*dx, *dy),
                AppInput::CloseRequested => doc.set_class(ask, "open", true), // frame.close() when they say so
                _ => {}
            }
        }
        if frame.is_down("KeyW") { player.forward(); } // held, and not typed into a field
        // Draw the world into `texture` and submit on gpu.queue; Ruin samples it after.
    })
}))?;
```

The page takes a key it acts on (focus moves, a field types it, a button activates, the page scrolls) and the
pointer over its elements, except the page's `html` and `body` and the app's own views, a `canvas` or an `img`
showing an `Image::external` texture (`Document::is_app_view`). An element with `pointer-events: none`, a HUD's
container say, lets the pointer through to the game, as in a browser. A press's release, and moves while it's held,
belong to whoever took the press. `AppInput::MouseMotion` keeps coming with the cursor locked or at the screen's
edge. `frame.grab_cursor` locks or confines the cursor where the system can (Windows and X11 confine it
when asked to lock it), `set_cursor_visible`, `set_fullscreen`, `set_title`, `set_decorations`, `set_maximized`,
`set_minimized` and `close` command the window, and `frame.window()` is winit's window for the rest
(`ruin::window::winit` is the version Ruin uses).

A page can draw the title bar itself. Open the window with `decorations: false`, and say in CSS what it's dragged by:

```css
.title-bar        { window-drag: move }
.title-bar button { window-drag: none }
```

The mouse drags the window by the bar as by the system's own, a double click maximizes it or puts it back, and on
Windows and Wayland a right click opens the system's menu. The page and the app don't hear those presses, and everything
in the bar inherits this, so give its buttons `none` or they can't be clicked. Minimize, maximize and close are buttons
like any other: the app calls `set_minimized`, `set_maximized` and `close` when they're activated, and `is_maximized`
says which icon to show. [`title_bar.rs`](../crates/ruin/examples/window/title_bar.rs) is a whole one:
`cargo run -p ruin --features window --example window_title_bar`. `app-region: drag` and `no-drag`, the older names in
Chrome and Electron, work too. A host with a window of its own asks `Document::window_drag_at`, or
`ruin_document_window_drag_at` in C, before it gives the page a press.

To resize a view, give the page an image of the new size and its texture in the same frame; a texture whose size
doesn't match its image isn't bound. A renderer of the app's own on the thread that draws can instead implement
`Canvases::frame`, called once each GPU frame before Ruin draws, with the encoder Ruin's passes are submitted on.

When the GPU is lost, because its driver crashed or was updated, the window opens it again, and draws the page on the CPU
until it can. The app's textures were lost with it: `frame.gpu()` is `None` while the CPU draws, and then gives another
device. Keep the device your textures were made on, and make them again when it isn't that one any more, as `game.rs`
does. For canvases, implement `Canvases::gpu_lost`: let go of what was made on the GPU there, and return true. Without
it the page stays on the CPU.

The window's other options: `fullscreen`, `decorations`, `resizable`, `min_size` and `max_size`, `maximized`,
`transparent` (the desktop shows through where the page is see-through, on the GPU), `always_on_top`, and for a
viewer `escape_closes` and `log_events`, which `ruin view` turns on. [`game.rs`](../crates/ruin/examples/window/game.rs)
is a whole one: `cargo run -p ruin --features window --example window_game`.

### Gamepads in the window

The window reads the gamepads plugged in (with [gilrs](https://gitlab.com/gilrs-project/gilrs)) and gives them to the
page, so a menu works from the couch with nothing to write. They move the focus, activate and scroll, a text field
opens Ruin's on-screen keyboard for the player who chose it with one, and the page shows
[that gamepad's buttons](input.md#pictures-of-the-buttons). `Options::gamepads` says whose they are:

- `Gamepads::Players` (the default): the first is player 1's, along with the keyboard and mouse, the next player 2's,
  and so on. One plugged in again gets its place back.
- `Gamepads::OnePlayer`: all are player 1's.
- `Gamepads::Off`: the window reads none, for an app that reads them itself.

An app gets what the page didn't take, as with keys: `AppInput::PadButton`, `PadAxis` and `PadChanged` as they happen, and
`frame.is_pad_down(user, PadButton::South)`, `frame.pad_axis(user, PadAxis::LeftX)` and `frame.pad(user)` for what's held.
Gamepads don't play a window that isn't the active one.

On a Steam Deck and through Steam's own controller settings, a game sees the gamepad Steam makes for it. Ruin asks Steam which
one is really in the player's hands, and shows that one's buttons.

It works on Windows, macOS and Linux with glibc: not yet on Android and iOS, which gilrs doesn't read. Building on Linux takes
libudev's headers (`libudev-dev` on Debian and Ubuntu, `systemd-devel` on Fedora). Feature `gamepads` is the reading alone:
`window` has it, and `window-software` takes it if you add it. In an engine, Ruin never reads gamepads: the engine does, and
gives them to the page.

### A winit window of your own

With the feature `winit`, `ruin::winit` gives a page what your window hears, and your window the cursor and the input
method the page wants:

```rust
use ruin::winit::WindowInput;

let mut input = WindowInput::new(window.scale_factor()); // once for each page

// In your ApplicationHandler's `window_event`:
let heard = input.input(&mut doc, &event);
if !heard.taken {
    // The page had no use for it: it's the game's.
}

// Each frame, after the page's update:
input.show(&doc, &window);
```

It follows the window's scale factor. For a page that isn't at the window's top left corner, or that you scroll, set
`input.origin` to where its corner is, in the window's pixels. `heard.unscrolled` is how much of a wheel's turn nothing on
the page took. Give the page a clipboard with `Document::set_clipboard`, or copying and pasting are yours to do
(`heard.outcome` says when). Winit tells of dragged files without their place, so those aren't passed on.
`ruin::winit::winit` is the winit in use.

### A window something else made

An audio plugin's window belongs to the music app, and a toolkit such as SDL, GLFW or baseview makes its own. With the
`surface` feature, `ruin::surface::Surface` shows a page in any window that has
[`raw-window-handle`](https://docs.rs/raw-window-handle)'s handles:

```rust
use ruin::surface::Surface;

let mut surface = Surface::new(window)?;
// Each time the window should show what's new, `size` being its device pixels:
doc.set_time(seconds);
let damage = doc.update(Viewport { width: size.0 as f32 / scale, height: size.1 as f32 / scale, auto_height: false });
surface.draw(&mut doc, damage, scale, size)?;
```

It draws on the CPU and puts only the parts that changed in the window; a page that's still costs nothing. It has no
event loop, starts no window of its own and never waits for the display: when to draw, the clock and the input
([input.md](input.md)) are yours. Call `expose` when the system says the window lost what it showed, and `forget` when
you show another document. Several in one process share nothing.

A library that may be unloaded while the app runs, as a plugin is, can't leave threads behind. Turn Ruin's default
features off there, as `threads` keeps a pool for the life of the process, and split big drawings across threads that
end with each one: `surface.set_jobs(Pool::new(Scoped(4)))`, both from `ruin::jobs`. On Windows `softbuffer`, which hands
the pixels over, keeps one small thread of its own from the first window on, so keep the library loaded there, as
[the plugin does](../examples/audio-plugin/nice-plug-ruin/src/loaded.rs).

[examples/audio-plugin](../examples/audio-plugin/README.md) is a whole VST3 and CLAP plugin made this way.

### An Android app

`ruin::window` runs an Android app too. The app is a library with an `android_main`, which gives the window the
`AndroidApp` it's given, and picks the activity it runs in with one of two features: `android-native-activity`, the
system's own, with no Java in the app, or `android-game-activity`, AndroidX's, which the app's Gradle build brings.

```rust
use ruin::window::winit::platform::android::activity::AndroidApp;

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let options = Options { android_app: Some(app), system_fonts: true, event_driven: true, ..Options::default() };
    if let Err(e) = run_app("My app", doc, options, make) {
        eprintln!("{e}"); // to logcat
    }
}
```

`cargo xtask android --run` builds [the sample](../examples/android/README.md), a page with [the native
style](#the-native-style), and opens it on the phone or emulator that's connected.

- Android takes the window's surface back when the app is hidden and gives another when it's shown again. The page
  stops drawing in between and carries on where it was.
- The page fills the window, under the system's bars. `env(safe-area-inset-*)` is how far they and the keyboard
  reach in; the native style keeps clear of them by itself. An app that targets Android 16 (SDK 36), as Google Play
  asks, sets `android:enableOnBackInvokedCallback="false"`, as the sample does, or it never hears the back gesture.
- `env(preferred-text-scale)` is the text size set on the phone over its usual size, which the native style's text
  follows, and in a page with that style the icons on the phone's bars are dark on a light page and light on a dark
  one. All of this keeps up while the app is open.
- With the `system-clipboard` feature, copying and pasting go through the phone's clipboard, on Android 10 and later.
- With `system_fonts`, `sans-serif` and `system-ui` are the phone's Roboto, and other scripts come from its fonts.
- `android:windowLayoutInDisplayCutoutMode` set to `shortEdges`, as in the sample's theme, lets the page's background
  reach beside a camera cutout, which the safe area then covers.
- When the keyboard would cover the field being typed in, the page scrolls to keep it in sight. A page with fixed bars
  of its own says how much they cover with `scroll-padding` on `html`, as the native style does for its tabs.
- `cargo xtask android` puts the library in the APK uncompressed, and with `android:extractNativeLibs="false"` in the
  manifest, as in the sample's, Android runs it from there. Without that line the phone keeps a second copy, 17 MB for
  the sample.
- A phone without Vulkan needs an OpenGL ES driver with storage buffers in vertex shaders, which Arm's Mali drivers don't
  have. There, and where there's no driver at all, the CPU draws the page.
- The back button and gesture are the key `BrowserBack`: go back a page, or `frame.close()` on the first. winit runs
  one event loop in a process, so end the process when `run_app` returns, as the sample does, or the app won't open
  again.
- `android:configChanges` in the manifest names every change, as the sample's does. Android restarts the activity for
  one that's missing, and the window can't follow it to another: the app stops answering, and Android closes it.
  `assetsPaths` is easy to miss: it's the system taking other colors, as from a new wallpaper, and needs the SDK of
  Android 16 to build. `android:launchMode="singleTask"` keeps a link or another app from opening a second one.

Not there yet: typing with a keyboard that composes words, as the window hears only plain key presses
(`Options::on_screen_keyboard` is Ruin's own keyboard). Screen readers (`access`) need `android-game-activity`.

### An iOS app

An iOS app is a program with a `main`, as on a desktop, in a bundle with an `Info.plist`. `run_app` doesn't return there,
as iOS ends its apps itself; an app that can't start prints why and stops.

`cargo xtask ios --run`, on a Mac with Xcode, builds [the sample](../examples/ios/README.md), a page with [the native
style](#the-native-style), and opens it in the simulator that's running. An app for a phone or the App Store wants a
developer's signature, which Xcode gives it.

- The page fills the screen, under the system's bars. `env(safe-area-inset-*)` is how far they reach in, and the
  keyboard from iOS 15; the native style keeps clear of them by itself.
- `env(preferred-text-scale)` is the text size set on the phone over its usual size, which the native style's text
  follows, and a page with that style is light or dark as the phone is. Both keep up while the app is open.
- With the `system-clipboard` feature, copying and pasting go through the phone's clipboard. iOS asks the user before
  it lets an app paste what another one copied.
- With `system_fonts`, `sans-serif`, `system-ui` and the rest are the phone's own fonts.
- The page stops drawing while the app is hidden and carries on when it's shown again.
- `UILaunchScreen` in the `Info.plist`, even an empty one, is what lets the app fill the screen.
- On an iPad, and on an Apple Vision Pro, the page's controls light up under the pointer or the user's eyes, as below.
- Build with Xcode 26. iOS 27 doesn't open an app built with Xcode 27 unless it has UIKit's scene life cycle, which the
  winit Ruin uses doesn't.

Not there yet: the keyboard a field asks for: it's always the plain one, without corrections. The phone's own emoji are
blank, so bring a color font for them. So are the Chinese characters that Japanese doesn't share: the phone's Chinese
font keeps its outlines in a table of Apple's own.

**On an Apple Vision Pro** an app for the iPad opens in a window of its own, unchanged: a pinch is a tap where the user
looks, and a pinch that moves is a drag. It has run in Apple's simulator, but not on a real Vision Pro yet.

- visionOS never tells an app where the user looks, so `:hover` doesn't match while they do. The system draws its own
  highlight over the control instead, as round as the control's corners. Ruin's window tells it where the controls are:
  whatever takes a tap, such as a button, a link, a field, or anything with a `tabindex`.
- Apple asks for 60 points from the middle of one control to the middle of the next, as eyes are less exact than a finger.
- An app that isn't an iPad's, with visionOS's glass behind it, waits for winit's next version.
- In a UIKit app that shows a page in a view of its own, `Document::tap_areas` is where the controls are: give each a
  clear `UIView` with a `hoverStyle`.

### A Linux phone app

On a phone that runs Linux itself, such as one with Phosh or Plasma Mobile, an app is the program you'd open on a Linux
PC. Its window has the whole screen, at the phone's scale, and turns with it. [The sample](../examples/linux-phone) is a
whole one.

```rust
use ruin::window::{Options, run_app};

let options = Options {
    app_id: Some("org.example.Plot14".into()), // the name of its .desktop file
    event_driven: true,                        // a page that lies still doesn't use the battery
    ..Options::default()
};
run_app("Plot 14", doc, options, make)?;
```

- **Its icon.** The phone lists an app that has a `.desktop` file in `/usr/share/applications`, named after the app's id.
  Without `app_id` the window's id is the program's file name. Say in the file that the app fits a phone
  (`X-Purism-FormFactor=Workstation;Mobile;`), or Phosh hides it.
- **Its look.** `ruin:native` is GNOME's on Phosh and KDE's on Plasma Mobile.
- **The keyboard.** Once a finger has pressed the page, its fields bring up the keyboard on the screen, a password's too,
  and the page scrolls so that the keyboard doesn't cover the field. `inputmode="none"` keeps it away. A mouse's click
  makes it a desktop's window again.
- **The mouse that isn't there.** These phones have a pointer even with no mouse plugged in. Ruin lights nothing up for it
  until it moves.
- **Building.** Nura (postmarketOS before) uses musl: build with `RUSTFLAGS="-C target-feature=-crt-static"`, or the
  program can't open the system's libraries. The feature `gamepads` isn't needed there.

It's tried every night on virtual phones, one with Phosh and one with Plasma Mobile, where the CPU draws. No real phone has
run it yet.

### A HarmonyOS app

Since HarmonyOS 5, Huawei's phones and tablets don't run Android's apps. Here an app is a Rust library that a few lines of ArkTS load,
as [the sample](../examples/harmony/README.md) does. `ruin::window` doesn't open its window: winit has HarmonyOS only in
the beta of its next version, so the app brings winit's beta itself, and gives the page what it hears. Take the sample's
[`src/app.rs`](../examples/harmony/src/app.rs) and [`src/screen`](../examples/harmony/src/screen) as they are, and put a
page of your own in place of its list.

```sh
cargo xtask sdks install harmony        # OpenHarmony's SDK, with no account
cargo xtask harmony --run               # the sample; a folder's name after it builds an app of your own
```

- With `Document::set_system_fonts(true)`, `sans-serif` and `system-ui` are the phone's HarmonyOS Sans, other
  scripts come from its fonts, and emoji are its own.
- The page fills the window, under the system's bars, and `env(safe-area-inset-*)` is how far they and the keyboard reach
  in. Without `setKeyboardAvoidMode` in the ArkTS the system shrinks the window instead, and stretches the page meanwhile.
- `env(preferred-text-scale)` is the text size set on the phone, and `prefers-color-scheme` its dark mode. The page
  has to say it's both, with `color-scheme: light dark`.
- The system stops an app whose main thread is busy for 6 seconds, and each word with its keyboard is a wait. Tell it
  where the caret is only when that changed.
- The ArkTS side names all six of the plugins that winit asks the system through, or the window never opens.
- Where there's no GPU, as in the emulator, the sample draws on the CPU straight into the window's own buffer.

Not there yet: the phone's clipboard, and screen readers.

**It has run in an emulator of OpenHarmony**, the open-source system under HarmonyOS, which takes an app that isn't
signed. It hasn't run on a real phone or in Huawei's emulator, which both need a Huawei developer's account, and drawing with
a phone's GPU is built but untried.

### On Linux without a desktop

An installer, a kiosk or a machine's own panel often runs where there's no X11 or Wayland. With the feature
`linux-console-kms`, `run` and `run_app` need neither: the page goes straight on the screen, through the kernel's
display interface (KMS), and Ruin reads the keyboard, mouse, touchpad and touch screen itself. The same program still
opens a window where there is a desktop, so you can work on it there.

```toml
ruin = { version = "…", features = ["linux-console-kms"] }
```

```rust
use ruin::window::{KeyboardNames, Kms, Options, run_app};

let options = Options {
    event_driven: true, // no CPU while nothing happens
    kms: Kms { keyboard: KeyboardNames::layout("de"), ..Kms::default() },
    ..Options::default()
};
run_app("My app", doc, options, make)?;
```

[The sample installer](../examples/installer) is a whole one: a page that's an ordinary user's program, a second program
that does the work as root, and the systemd services that start them.

- **What it needs.** To build: the headers of libinput, libudev, libseat and libxkbcommon (on Debian and Ubuntu
  `libinput-dev libudev-dev libseat-dev libxkbcommon-dev`; Fedora's end in `-devel`). To run: the libraries themselves
  and the keyboard layouts (`libinput10 libseat1 libxkbcommon0 xkb-data`, and `libx11-data` for accents typed with
  two keys). No GPU: the CPU draws the page, and any graphics driver of the kernel's that shows a console will do.
- **Who may use the screen.** Whoever is signed in on the console, through systemd's logind, without being root. A
  program that starts with the machine gets that from its service, with `PAMName=login` and a console of its own
  (`TTYPath=`), as the sample's does. Without systemd, `seatd` does the same. Over SSH there's no console, and it says
  so. As root with neither, it takes the screen itself (`LIBSEAT_BACKEND=builtin`): killed with `kill -9` then, it
  leaves the console without its keyboard until the machine restarts, which logind and `seatd` clean up after.
- **Which screen.** The first that's plugged in, at the resolution it prefers, and scaled to its density. `Kms::card`,
  `output`, `mode` and `scale` pick others. A screen that's unplugged and plugged in again gets the page back.
- **The keyboard.** `KeyboardNames` has XKB's names: a layout, and a variant and options if you want. What it leaves
  out comes from `XKB_DEFAULT_LAYOUT` and the like, and else it's a US keyboard: Ruin doesn't read the system's own
  setting, such as `/etc/default/keyboard`. `AppFrame::set_keyboard_names` changes it while the app runs, or says
  that there's no such layout. Accents typed with two keys work as the locale (`LANG`) has them.
- **Other consoles.** Ctrl+Alt+F1 to F12 show them, and the page stops until its own is shown again. A kiosk turns that
  off with `Kms::no_console_switch`.
- **The mouse** has an arrow, drawn into the page, whatever `cursor` says but `none`. It's hidden until there's a mouse
  that moves.

Not there yet: turning the page for a screen on its side, more than one screen, a different screen plugged in while it
runs, turning the screen off after a while, gamepads, drawing on the GPU, and screen readers. Drawing tablets are
ignored. What only a window has does nothing: a title, full screen, a locked mouse, the inspector's own window (it opens
in the page). It has run on a simulated screen and in a virtual machine, which CI and the nightly use, and not yet on
a real computer's screen.

Many Linux handhelds for old games have a kernel too old for that, and only its framebuffer to draw on, `/dev/fb0`.
[The sample launcher](../examples/handheld) does it with Ruin's CPU renderer and ordinary file writes, one file of code
([`fb.rs`](../examples/handheld/src/fb.rs)) to take into a program of your own, and reads the handheld's buttons.

### In a terminal

With the feature `terminal`, a page runs in a terminal: the same HTML and CSS, laid out on the terminal's grid and
drawn in its characters. It works over SSH, needs no window system and no GPU, and builds for Windows, macOS, Linux and
the BSDs.

```toml
ruin = { version = "…", default-features = false, features = ["terminal"] }
```

```rust
use ruin::terminal::{Options, run_app};

run_app(page, &Options::default(), |doc, frame| {
    if doc.events().iter().any(|e| Some(e.node) == done && e.kind == EventKind::Activated) {
        frame.close();
    }
})?;
```

The function is called before each frame: when there was input, while something on the page moves, and when it asked to
be (`Frame::again_in`, or a `Waker` from another thread). Between those the program sleeps. `ruin::terminal::run` shows a
file, and again whenever it changes. [The sample](../examples/terminal) is a noodle counter that takes orders.

- **The grid.** `@media (grid)` matches, as CSS has it for terminals. A cell is `1ch` by `1lh`, or 8 by 16 CSS pixels,
  so a page for a window keeps its proportions, and lengths come to whole cells. `@media (grid: 0)` is for everywhere
  else.
- **Text** is the terminal's own, in one size: bold, italic, underlined and struck through as the page has it. Text of
  64px or more is drawn large, out of block characters.
- **Borders** are box-drawing characters, joined where they meet: light, heavy from 3px, double, dashed or dotted, with
  round corners where there's a `border-radius`. Each takes a cell. A box a pixel high or wide is a rule.
- **Everything else** (images, `<svg>`, gradients, charts) is block characters in two colors a cell. Box shadows and blurs
  are drawn too, but seldom worth it.
- **Input** is what a window's is: the mouse with hover, drags and the wheel, Tab, the arrows, typing and pasting.
  Copying goes to the clipboard of the machine the terminal is on, where the terminal allows it. Few terminals say when
  a key is let go, so elsewhere each press is a whole one: `Frame::keys` has the ones the page didn't take. Ctrl+C
  closes the page (`Options::ctrl_c_closes`).
- **Colors** are the page's own where the terminal has them all, and else the nearest of 256 or 16. Where the page draws
  nothing, the terminal's own background shows. `prefers-color-scheme` follows whether that's dark.
- **Real pixels:** with `Drawing::Pixels`, a terminal that shows images gets the page as a window would show it, in its
  own fonts and off the grid: by Kitty's graphics protocol or by Sixel, which has 256 colors for each part of the
  screen and leaves its last row free. `Frame::can_draw_pixels` says whether it does, and `Frame::set_drawing` switches
  while it runs. Others get characters, and so does tmux unless it was built with Sixel.
- **Slow lines.** Only what changed is sent, and a new frame waits until the terminal has shown those before it, so
  input isn't stuck behind old pictures.
- **Leaving.** The terminal is put back when the page closes, when the program panics (its message is printed after,
  where it can be read), and on Unix when it's told to end. `std::process::exit` skips that, as it skips everything: use
  `Frame::close`, and exit once `run_app` returns. Nothing can put it back after `kill -9`; `reset` does.

### A watch app

[The watch sample](../examples/wear) is a world clock for Wear OS: an Android app, as above, with a page for a small
round screen. `cargo xtask android --run examples/wear` opens it on the watch or emulator that's connected.

- `@media (shape: round)` is a round screen. A page there is a square whose corners can't be seen, so keep text to the
  middle: the sample's list has room above and below, so its first and last rows can come to the middle too, and
  `animation-timeline: view()` makes rows narrower toward the edges.
- The crown, or a bezel that turns, scrolls the list in the middle of the screen, or else the page, and the app hears
  of it as `AppInput::Wheel`. `taken` is false when nothing could scroll, so a page with nothing to scroll can use it.
- `@media (update: slow)` is the dimmed screen a watch shows while nobody uses it. Google asks for a page that's nearly
  all black there, with thin outlines for fills, nothing that moves, and everything where it was. An app that targets
  Android 16 (SDK 36) stays on the dimmed screen from Wear OS 6 on. Before that, the system shows a blurred picture of
  it, with the time over it.
- `event_driven` draws only what changed, when it changed, which spares the battery. The sample also asks to be woken
  as each minute starts (`Options::repaint`), and draws nothing in between.
- A swipe to the right goes back, as the back button does: it's the key `BrowserBack`.

It has run in Google's emulator, but not on a real watch yet.

**On Apple Watch**, [the same page](../examples/apple-watch) runs in a small SwiftUI app. Apple Watch gives apps no
Metal, so Ruin's CPU renderer draws the page into an image, only when it changed. The sample's `RuinPage.swift`, which
calls the C API, is the part to copy. It's for 64-bit watches (Series 9, Ultra 2 and later), as Rust has no ready-made
library for the older ones, and it has run in Apple's simulator only.

### A car's screen

Android Automotive OS is Android as the car's own system (not Android Auto, which shows a phone's apps on the car's
screen), and an Android app of Ruin's runs on it. [Rest Stop](../examples/car) is one, a game of pairs:
`cargo xtask android --run examples/car` opens it on the car emulator that's running, which Android Studio makes from
its Automotive images. It has been played in that emulator only, not in a real car yet.

- **Cars take an app with a page of its own only while they're parked.** Google Play has games, video and browsers as
  such apps. While driving, the car covers them, and they carry on when it parks. Navigation, charging, weather
  and music apps go through Google's own templates instead, which the car draws. An app that a carmaker puts in its cars
  itself is between you and them.
- The manifest says `<uses-feature android:name="android.hardware.type.automotive" android:required="false"/>`;
  without it the car shows the app small, as a phone's. It must not mark its activity `distractionOptimized`.
- **Sizes**, which Google checks: text of 24px and more, and 64px to touch, 24px apart and from the screen's edges.
  The sample's tests measure its page against them on the screens of Android Studio's car emulators.
- **The control knob** some cars have goes through the page as a keyboard does: turned, to the next control or the one
  before, as Tab; pushed to a side, to the one there, as an arrow key; pressed, Enter. The app hears it as those keys,
  and `:focus-visible` shows where it is. After a finger, the car keeps the knob's first move to itself, and the
  first press after that takes hold of the page. The Back button lets go of the page first, so the knob can reach the
  car's own bars, and closes the app the next time. The knob goes to what Tab does: a `button`, a link, `tabindex="0"`.
- A page with [the native style](#the-native-style) turns dark at night with the car.

### A TV

Android TV and Google TV run an Android app of Ruin's too. [Lamplight](../examples/tv) is one, with rows of shows and a
player: `cargo xtask android --run examples/tv` opens it on the TV or TV emulator that's connected. It has run in Google's
emulator only, not on a real TV yet.

- **A remote is a keyboard** with arrows, Enter and Back. The arrows move the focus to what's in that direction, with no
  code, among what Tab reaches: a `button`, a link, `tabindex="0"`. A list with `navkeys="app"` leaves them to the app,
  as the sample's rows do to remember where each was left.
- **`:focus-visible` has to be seen from the couch.** There's no pointer and no hover: the sample's show grows and gets a
  bright edge.
- **Sizes:** a page is 960 by 540 pixels on every TV, whatever its resolution. Keep 48px from the sides and 27px from the
  top and bottom, which some TVs cut off, and letters at 14px or more. The sample's tests measure its page.
- **Back** goes to where the user came from, and from the first screen out of the app. Google Play checks that.
- The manifest's activity has the `LEANBACK_LAUNCHER` category and the app a banner, or the home screen doesn't list it.
  `android.hardware.touchscreen` must be marked as not required.
- The TV sleeps in the middle of a film unless the app asks it not to: the sample does while a show plays, and stops
  asking when it's paused.

**On Apple TV** the same sample opens its own window, as winit has none there yet: `cargo xtask ios --run examples/tv`,
on a Mac, opens it in the Apple TV simulator that's running. Its `src/apple.rs` is the part to copy. It hasn't run on a
real Apple TV yet.

- **The remote has a touch surface.** [`Input::Swipe`](input.md#remotes) takes the finger on it: a swipe goes along the
  rows and on when it's flicked, and a slider follows it.
- **Its Back button** comes to the app first, which passes it on to the system when there's nowhere to go back to.
- **An app has no files that stay.** The sample keeps where each show was left in the system's settings for the app.

### Electronic paper

An e-paper panel shows black and white, or a few grays or inks, and keeps its picture without power. A new picture takes
seconds and flashes, unless the panel can refresh a part of itself: that's quick, but leaves faint ghosts of what was
there. `ruin::epaper` turns a page's picture into the panel's inks and says how to refresh it. Sending it to the panel is
up to your driver.

```rust
use ruin::epaper::{Inks, Panel, Planner, Refresh, Sheet};

doc.set_media_screen(MediaScreen { update: UpdateRate::Slow, monochrome: 1, ..MediaScreen::default() });
// From the panel's datasheet: a full refresh after 8 quick ones and at least once a day, and 3 minutes between any two.
let mut planner = Planner::new(Panel { partials: 8, rest: 180, longest: 24 * 60 * 60 });
let mut shown = Sheet::new(800, 480, Inks::BLACK_AND_WHITE);

// Whenever something may have changed, with `now` in seconds:
let frame = doc.frame(view);
let image = doc.render(&frame, 1.0);
let mut wanted = shown.clone();
wanted.draw(&image.pixels, Inks::BLACK_AND_WHITE, wanted.area());
match planner.next(now, &shown, &wanted) {
    Refresh::None => {}
    Refresh::Later(seconds) => { /* The panel needs a rest: look again then. */ }
    Refresh::Part(area) => { driver.quick(area, shown.rows(area), wanted.rows(area)); shown = wanted }
    Refresh::Full => { driver.full(wanted.bytes()); shown = wanted }
}
```

- `ruin render page.html --paper bw` shows a page as the panel would, so you can design it with no panel. It takes
  `grays`, `red`, `yellow`, `red-yellow` and `six` (Spectra 6) too, and so do `ruin check` and `ruin dump`.
- Flat colors become patterns of dots as light as the color, and letters, edges and thin lines the nearest ink, so text
  stays sharp. Text looks best in pure black, white or an ink, at 16px or more and medium weight.
- `@media (update: slow)` is a slow screen, and `(monochrome)` one with no colors. A page there needs no animations, as
  the panel can't show anything move. If a page made for other screens has transitions, jump past them so that only their
  ends are drawn: `doc.update(view)`, then `doc.set_time(doc.time() + 60.0)`, before you draw it.
- `Planner` counts the quick refreshes each part of the panel has had, and asks for a full one when a part has had its
  share, when most of the panel changes, or once a day. `to_bytes` keeps what it knows through a deep sleep.

On a computer that runs Linux, such as a Raspberry Pi with an e-paper HAT, that's all of Ruin with its CPU renderer. For
a chip that sleeps on a battery, [the e-paper sample](../examples/epaper/README.md) compiles the page ahead of time, as
[small devices](../examples/small/README.md) do. It has run in simulators, but not on a real panel yet.

A panel with no controller of its own can move, if your program drives each dot of it. [The PaperS3
sample](../examples/papers3/README.md) scrolls a list that way, on a simulated panel so far.

An e-reader is a Linux computer with a quick panel and a touch screen over it. [The reading
app](../examples/ereader/README.md) runs on the reMarkable and Kobo's newer ones: a book is a row of columns
(`columns: 1` in a box of a set height), so turning a page is a scroll across by one. It sends only the dots that changed,
answers a press in black and white before the grays come, and flashes only when enough has changed to leave ghosts. It has
run on an emulated reMarkable, and not on a real e-reader yet.

### Keyboards a field asks for

A text field says which keyboard it wants with the attributes browsers read, and `doc.input_hints(user)` (the
field a user is typing into) or `doc.input_hints_of(field)` gives them as a `TextInputHints`:

| Field | `TextInputHints` |
|---|---|
| `inputmode`: `none`, `text`, `decimal`, `numeric`, `tel`, `search`, `email`, `url`; without it, `type` (`email`, `url`, `tel`, `search`, `number`) | `mode: InputMode` (`type="number"` is `InputMode::Number`: digits with a sign and a decimal point) |
| `enterkeyhint`: `enter`, `done`, `go`, `next`, `previous`, `search`, `send` | `enter: EnterKey` (`Default` when it's left out) |
| `autocapitalize`: `none` (or `off`), `sentences` (or `on`), `words`, `characters`; the field's, else its form's (not for an email, url or password input) | `capitalize: Capitalize` (`Default` when neither says) |
| `autocorrect` (`on`/`off`; the field's, else its form's), else `spellcheck` (`true`/`false`) on the field or around it | `autocorrect: bool`: on for text and search fields, off for passwords and the rest |
| `<textarea>` | `multiline: true` |
| `type="password"` | `secret: true` |

A value Ruin doesn't know is a warning in the page's problems, from markup or from `set_attr` (`inputmode="number"`
says to use `type="number"`), and so is a hint on an element nothing reads it from; the field then takes its
keyboard from its `type`. Without markup, `doc.set_input_hints(field, hints)` writes the attributes;
`Ui::input_hints(hints)` before a `text_field` or `search` does it in `ruin::im` and `ruin::widgets`, and C has
`ruin_document_input_hints`, `ruin_document_input_hints_of`, `ruin_document_set_input_hints` and
`ruin_ui_input_hints`.

**Ruin's on-screen keyboard** lays itself out for the mode, and its `ruin-keyboard` carries `data-mode` (the
mode's name) for CSS:

| Mode | Keys |
|---|---|
| `text`, `search` | letters, Shift, the symbols page, `,` Space `.` Enter |
| `email` | letters, with `@` and `.` beside a narrower Space |
| `url` | letters, with `/`, `.com` and `.` in place of Space |
| `numeric` | a 0–9 pad, Enter and Backspace |
| `decimal` | the pad with a decimal point (always `.`) |
| `number` | the decimal pad with `-` |
| `tel` | a phone pad: digits, `*`, `#`, `+` |
| `none` | no keyboard opens; Enter on the field acts as on a real keyboard |

Keys are `ruin-key` elements with `data-key` (`a`, `1`, `shift`, `symbols`, `space`, `backspace`, `enter`,
`.com`...); Shift is `.on` once and `.locked` for `characters`. The Enter key's `data-enter` and label follow
`enterkeyhint`: Done by default (Search in a search field), Enter, Go, Next, Prev, Search or Send. Next and
Previous move the focus as Tab and Shift+Tab do, and the keyboard opens again by the next field; Go, Search, Send
and Enter submit (Enter types a line break in a textarea); Done closes the keyboard. Next and Previous move the
focus on a real keyboard's Enter too. `autocapitalize` turns Shift on by itself at a word's start (`words`), a
sentence's (`sentences`) or always (`characters`); without it Shift is the user's alone. Moving to a field that
wants another mode, or changing a hint while the keyboard is open, rebuilds only the rows that differ; the gamepad's
focus moves to the new first key when its key went.

`Document::set_keyboard_layout(user, KeyboardLayout::Azerty)` picks how a player's letters are laid out, and
`ruin-keyboard` carries the layout's name as `data-layout`: `qwerty` (the default), `azerty`, `qwertz`,
`spanish`, `nordic`, `danish`, `norwegian`, `dvorak`, `colemak`, `russian` and `greek` follow the region's
keyboard, and two grids are made for a pad, which presses one key at a time: `abc`, a to z then 0 to 9 in rows
of six as TV apps lay them out, and `dpad`, which puts the letters that follow one another in English beside one
another and starts on `e`. Over English text the `dpad` grid takes about 3.2 presses a character, `abc` 4.3 and
QWERTY 4.9. The digit pads don't change with the layout. Each player keeps their own, so split-screen players can
type on different ones at once (`examples/splitscreen.html`).

The keyboard Ruin draws by default is opaque, its keys in every state too, and sits above everything else on the
page (`z-index: 2147483647`), so nothing shows through it. It's styled like any element: a page's rules for
`ruin-keyboard` and `ruin-key` (`.on`, `.locked`, `:focus`) replace the defaults, and can make it see-through. Where the
page is narrower than its keys, as on a phone held upright, they shrink to share its width.

**Which keyboard opens.** On a phone or a tablet, a field opens the system's own keyboard: in Ruin's window, in the web
playground, and in the Bevy, Godot and Unity integrations. Ruin's own is for games played with a gamepad on a PlayStation,
an Xbox or a handheld, and any app can choose it for a user with `KeyboardMode::OnScreen` (from C,
`ruin_document_set_keyboard_mode`). Unity's component chooses it by itself on a console.

**System keyboards.** Hosts pass the hints on to the platform's own keyboard. The bundled window gives winit's
`ImePurpose` (`Password` for a secret field, `Terminal` without autocorrect, else `Normal`; only Wayland reads it
today); the web playground sets them on its hidden text box. On other platforms:

| `InputMode` | iOS `UIKeyboardType` | Android `inputType` | Xbox `InputScope` | Steam `EGamepadTextInputLineMode` / `EFloatingGamepadTextInputMode` |
|---|---|---|---|---|
| `Text` | `.default` | `TYPE_CLASS_TEXT` | `Default` | `SingleLine` (`MultipleLines` when multiline) / `SingleLine` |
| `Search` | `.webSearch` | `TYPE_CLASS_TEXT` + `IME_ACTION_SEARCH` | `Search` | `SingleLine` / `SingleLine` |
| `Email` | `.emailAddress` | `TYPE_TEXT_VARIATION_EMAIL_ADDRESS` | `EmailSmtpAddress` | `SingleLine` / `Email` |
| `Url` | `.URL` | `TYPE_TEXT_VARIATION_URI` | `Url` | `SingleLine` / `SingleLine` |
| `Numeric` | `.numberPad` | `TYPE_CLASS_NUMBER` | `Digits` | `SingleLine` / `Numeric` |
| `Decimal` | `.decimalPad` | `TYPE_CLASS_NUMBER` + `TYPE_NUMBER_FLAG_DECIMAL` | `Number` | `SingleLine` / `Numeric` |
| `Number` | `.numbersAndPunctuation` | `TYPE_CLASS_NUMBER` + `FLAG_DECIMAL` + `FLAG_SIGNED` | `Number` | `SingleLine` / `Numeric` |
| `Tel` | `.phonePad` | `TYPE_CLASS_PHONE` | `TelephoneNumber` | `SingleLine` / `Numeric` |
| `None` | no keyboard (an empty `inputView`) | don't show the soft input | no keyboard | no keyboard |

`secret` is iOS's `isSecureTextEntry`, Android's `TYPE_TEXT_VARIATION_PASSWORD` (`TYPE_NUMBER_VARIATION_PASSWORD`
on a pad), Xbox's `Password` scope and Steam's `k_EGamepadTextInputModePassword`. `enter` is iOS's
`UIReturnKeyType` (`.done`, `.go`, `.next`, `.search`, `.send`, `.default` for Enter), Android's `IME_ACTION_*`
(`DONE`, `GO`, `NEXT`, `PREVIOUS`, `SEARCH`, `SEND`, `NONE` for Enter); Xbox and Steam keyboards don't label it.
`capitalize` is iOS's `autocapitalizationType` and Android's `TYPE_TEXT_FLAG_CAP_*`; `autocorrect` is iOS's
`autocorrectionType` and Android's `TYPE_TEXT_FLAG_AUTO_CORRECT` (or `TYPE_TEXT_FLAG_NO_SUGGESTIONS` when off).
`examples/input.html`'s Keyboards card has a field of each.

### Showing web pages (experimental)

**Experimental:** the browser is behind the `browser` feature (`web` turns it on too), and what it shows and its
API may change in any release; from C, build ruin-capi with `--features browser` and define
`RUIN_FEATURE_BROWSER` before including ruin.h.

`ruin::components::browser::Browser` shows pages written for browsers: it reads a page and the style sheets and
images it links to through a `Fetch` the host gives it (`Files` reads this machine's files; `Web`, with feature
`web`, reads `http:` and `https:` pages too, following redirects), follows the links that are clicked, and keeps a history to go back and forward
through. What Ruin can't show it leaves out and goes on drawing, and `Browser::diagnostics` lists every such
thing for the developer. It runs no scripts: a page shows what its markup and style sheets say, as a browser
with scripts turned off shows it, and a host with an engine of its own plugs it in with `Browser::set_scripting`.
Its pages can style their scrollbars with `::-webkit-scrollbar`, and write a property by the name it had before it was
standard (`-webkit-transform`), as many websites do. A page of your own can't: use `scrollbar-width` and
`scrollbar-color` there, and today's names.

```rust
use ruin::components::browser::{Browser, Navigation};

let mut browser = Browser::files();
browser.navigate("file:///D:/site/index.html")?;
// Each frame: give browser.document_mut() its input, then
if let Some(Navigation::External(url)) = browser.poll() { /* a mailto: link, say: the host's to open */ }
browser.document_mut().update(viewport);
```

A host with an HTTP stack of its own (an engine's, an async runtime's) makes the browser with `Browser::queued()`
instead: it hands out each page, style sheet, image and script it needs as a `Request`, and the host answers
whenever it has the bytes, from any thread, through a `Responder`. A new page is shown once its style sheets are
in; images appear as they arrive, and answers for a page that was left are dropped.

```rust
let mut browser = Browser::queued();
browser.navigate("https://example.com/")?; // Navigation::Requested until it's in
while let Some(request) = browser.next_request() {
    let answers = browser.responder(); // a handle: send it to callbacks or other threads
    my_http.get(&request.url, move |result| answers.respond(request.id, result.map(Response::new)));
}
// Each frame, poll() takes the answers that came in and shows what they make.
```

From C, C++ or an engine's plugin it works the same way: `ruin_browser_new`, `ruin_browser_next_request`, then
`ruin_browser_respond` (or `ruin_responder_respond` from any thread), and `ruin_browser_poll` each frame.
`ruin_browser_document` is the page, a `RuinDocument` that updates and draws as any does and keeps its pointer
whichever page is shown. Fonts given with `ruin_browser_add_font` (`Browser::add_font`) are every page's, and the
host's media and job settings carry from page to page.

The page is a `Document` of its own, so its style sheets can't restyle the host's UI. Draw it in a `canvas` of
the host's page (`browser::BROWSER`) with `Renderer::render_with`. Frames and video get
stand-ins of about the right size, as gray boxes.

### 3D views

An element's content box can be a 3D view: a camera of its own, and lines, rings, discs and arrows a game or tool
draws in it each frame, for a radar, a minimap, a gizmo or a level editor's overlay. CSS sizes, clips, rounds,
transforms and fades the box as any other; the shapes are drawn through the camera with depth, on the GPU as a
GPU draws a scene (turning the camera changes a few numbers, not the geometry) and on the CPU by a triangle
rasterizer that matches it closely. `examples/radar.html` with `examples/rust/radar_demo.rs` is one (the playground's Radar).

```rust
use ruin::view3d::{Camera, Color, Px, Stroke, World};

let radar = doc.element_by_id("radar").unwrap();
// Looking at the origin from 30° round and 40° up, 80 units away, y up.
doc.set_camera3d(radar, Camera::orbit([0.0; 3], 30.0, 40.0, 80.0).fov_deg(38.0));
doc.draw3d(radar, |d| {
    d.stroke(Stroke::px(1.0).color(Color::from_hex(0x4fe0cf)).dash(Px(6.0), Px(5.0)));
    for km in [10.0, 20.0, 30.0] {
        d.ring([0.0; 3], World(km));
    }
    d.no_stroke().fill(Color::from_hex(0x4fe0cf).with_alpha(0.2)).sector([0.0; 3], World(30.0), 20.0, 40.0);
    d.pick(7).fill(Color::WHITE).disc([4.0, 3.0, -8.0], Px(6.0)).facing_camera();
});
// Which shape a click hit, the last drawn of those with a pick id.
let hit: Option<u64> = doc.pick3d(radar, x, y);
```

`draw3d` records what the view draws: what its closure adds replaces the last frame's, and a frame that draws the
same repaints nothing. The recorder keeps a fill, a stroke and a pick id that each shape after takes, as a 2D
canvas does. Its shapes are segments, polylines and polygons, rings and arcs, discs and sectors, grids and
arrows; round ones lie on the ground (y up, angles counterclockwise from +x seen from above) unless `.normal(n)`
turns them, or `.facing_camera()` keeps them square to it, as a dot is. Each length says what it's measured in:
`Px` stays the same on the screen at any depth (line widths, dots, dashes, arrowheads), `World` is in the
scene's units and shrinks with distance, and `View` is a fraction of the view's height. Lengths are taken at the
shape's middle's depth, so a dashed line's dashes shorten where it runs away from the eye, as the line does. What's
behind the camera's near plane is cut away, so a floor under the camera still covers what's in front of it. A
dashed loop's dashes are fitted to come out whole. Shapes are drawn in the order they were recorded, each over
those before it, except where a solid (below) is nearer.

`.orthographic(height)` makes a camera draw what's far as big as what's near, `height` scene units from the view's top to
its bottom, for the straight-on views of an editor or a plan. `Camera::orbit([0.0; 3], 0.0, 90.0, 100.0).orthographic(20.0)`
looks straight down; with a pitch of 0 it looks from the front, and with a yaw of 90 as well, from the right. Shapes, picking, gizmos and fitting
work alike through either kind; what a wheel changes is the height, not the distance.

A camera can keep something in view, so its distance needn't be worked out by hand. `set_camera3d` then says only
which way to look, and any distance will do:

```rust
use ruin::view3d::{Camera, Fit, Px};

doc.set_camera3d(stage, Camera::orbit([0.0; 3], yaw, pitch, 1.0));
doc.fit_camera3d(stage, Fit::scene());                                   // all that's drawn in it
doc.fit_camera3d(stage, Fit::sphere([0.0, 1.0, 0.0], 3.0));              // a ball
doc.fit_camera3d(stage, Fit::block([0.0; 3], [8.0, 2.0, 8.0]));          // a box
doc.fit_camera3d(stage, Fit::node(ship).margin(Px(24.0)).steady());      // a node of its scene and what it holds
```

`Fit::points`, `Fit::shape` and `Fit::shapes` take points and any of the scene shapes below, which needn't be drawn. What's
kept fills the box, whole and in the middle, inside a margin (a twentieth of the view's height unless `.margin`
says otherwise), and the camera is placed again when the box is resized, what's kept moves or grows, or the view
turns. Lines are fitted by their width, dots and labels by their size on screen. Seen from its side a thing can
take less room than from its front, so a view that turns should be `.steady()`: it fits a ball round what's kept,
and the camera stays the same distance off. An orthographic camera is given the height that shows it all. `.zoom(2.0)` comes twice as near as fits, for a wheel to drive. The
near plane moves in step and never cuts what's kept. `view3d(node)` has the camera as it was placed, and
`unfit_camera3d` leaves it there. A floor far wider than the rest makes `Fit::scene()` back off to show all of it, so
name what matters instead.

`pick3d` takes a page point, as `Event`s give them, through whatever transforms the view is drawn under, and
tests solids by a ray from the eye, fills by their inside and strokes within a few pixels of their line. `view3d(node)` has the view's camera
and shapes, and `project3d(node, point)` says where a scene point falls in the box. To keep a label on a point, pin it:
`doc.pin3d(label, view, point, (0.5, 1.0))` moves element `label` (an absolutely positioned child of the view)
at each update so the middle of its bottom edge is where the point is seen, whichever way the camera turns,
with nothing restyled or laid out. It's markup, styled and hit as any other: the radar's callsigns are pinned
this way. A point behind the camera puts its label just off the view's top left corner, which `overflow: clip`
hides; `unpin3d` puts it back. `remove_view3d` makes
the box plain again.

Labels can make room for each other, as the names on a map do. `doc.rank_pin3d(label, Some(3), 4.0)` gives a pinned
label a rank and 4 pixels of room on every side: while it's over one with a higher rank it's `:state(crowded)`, and
the page's CSS says what that does.

```css
.name { transition: opacity 200ms }
.name:state(crowded) { opacity: 0; pointer-events: none }
```

Hide it with `opacity`, `visibility` or `scale`, not `display: none`: with no box, it would seem to have room again.

Spheres and capsules are solid: `d.sphere(center, World(1.5))` and `d.capsule(a, b, World(0.3))` are shaded as
lit by one far light, from the direction
`d.light(toward)` gives (from them toward the light; it starts above, a little left of and in front of a camera
looking toward -z), with a highlight where they face both the light and the eye. A sphere's stroke is its outline;
a capsule has none. One that reaches behind the near plane isn't drawn. Opaque ones are drawn with depth, each
pixel showing the nearest, so where two cross they meet along the right line whatever order they came in.
Translucent ones show their front, drawn in the order they come, so sort those back to front.
`examples/molecule.html` with `examples/rust/molecule_demo.rs` draws caffeine (the playground's Molecule), its
light riding with the camera.

Blocks are solid too: `d.block(center, [w, h, d])` is a box that size, its width along x, its height along y and
its depth along z, each face lit flat by the same light. `.along(across, up)` turns it, its width along `across`
and its height toward `up`. `.taper(share)` narrows its top across its width, by that share of it: 1 draws a
ridge, so a block with taper 1 on top of another is a gable roof. A block's stroke is its outline, drawn over the
solids; a translucent block is its faces toward the eye, drawn in order.

Terrain, and anything else with a shape of its own, is a mesh: points and triangles, a color a point if it likes
(`.colors`), lit if it's given `.normals`. `d.mesh(&mesh)` draws it, tinted by the fill, so white leaves its colors as
they are. `.matte()` leaves out the highlight, as earth and cloth have none. Ground that can be dug has [a shape of its
own](#voxel-terrain).

**A model is a drawing that's kept.** `draw3d` records everything it draws each time, which is a lot of work for a
world. Record what doesn't change once, and draw it for the cost of a line: the GPU keeps its shapes, and any number of
views share them.

```rust
use ruin::view3d::{Color, Mesh, Model3d};

let hills = Arc::new(Mesh::new(points, triangles).colors(colors));
let tile = Model3d::record(|d| {
    d.no_stroke().fill(Color::WHITE).mesh(&hills);
    d.stroke(Stroke::world(0.9).at_least(1.2)).no_fill().polyline(&road);
});
// Each frame:
doc.draw3d(map, |d| {
    d.model(&tile).at([64.0, 0.0, 0.0]).stretch([1.0, 0.3, 1.0]).fade(0.5);
    for c in &cars {
        d.pick(c.id).model(&car).at(c.at).turn([0.0, 1.0, 0.0], c.heading);
    }
});
```

`.at` moves it, `.turn` turns it round an axis, `.stretch` sizes it along its own x, y and z (0.02 up and down lays a
city flat as a map), and `.fade` draws it see-through, for a level of detail to come in by. The light stays where it is
as a model turns. What shows a big world records it in squares, coarse and fine, draws
the ones in sight and lets go of the rest: a model is freed once nobody holds it and no view draws it.

A model drawn with a pick id is picked whole, as the cars are here. Drawn without one, its shapes are picked by the ids
they were recorded with, such as the rooms of a building. Where solids are behind each other, the nearest is picked.

`examples/city.html` with `examples/rust/city_demo.rs` (the playground's City) is a whole island drawn this way, as a
game's map screen shows one: from its coast and highways down to its streets, where the map tilts and the buildings
rise. Its names and icons are markup pinned to it, and its sat nav, legend and small map are a page over it.

`Stroke::world(0.9).at_least(1.2)` is a line 0.9 scene units wide that never gets thinner than 1.2 pixels, as a map's
roads are.

<a id="voxel-terrain"></a>
**Voxel terrain** is ground that can be dug into and built on, with caves and overhangs, which a height map can't have.
A `Voxels` is a box of cells. At each of their corners it keeps how deep inside the ground that point is (over 0 inside,
under 0 in the air) and what color it is there, and Ruin finds the surface between them by marching cubes, smooth
however coarse the cells are.

```rust
use ruin::view3d::{Color, Voxel, Voxels};

// 96 cells across, 32 high and 96 deep, each a unit wide.
let mut ground = Voxels::new([96, 32, 96], 1.0).at([-48.0, -16.0, -48.0]).walls(true);
ground.fill(|[x, y, z]| {
    let depth = hills(x, z) - y;
    Voxel::new(depth, if depth < 1.5 { grass } else { rock })
});
// Each frame:
doc.draw3d(stage, |d| {
    d.voxels(&ground);
});
// A click digs a hole where it lands:
if let Some([eye, way]) = doc.ray3d(stage, x, y)
    && let Some(hit) = ground.hit(eye, way)
{
    ground.dig(hit.at, 4.0);
}
```

`dig` takes a ball away, `build` adds one of a color, and `smooth` wears bumps down. `edit` gives your own function each
corner in a box, for any other brush, and to read them out to save. The depth needn't be exact: only where it passes 0
counts, and that it changes evenly there. Color the layers as they'd be underground, and digging shows them.

`walls(true)` closes the ground where its box cuts through it, as a block of earth on a table is. Leave it off for boxes
set side by side to make a bigger world: where they hold the same at the side they share, they meet with no gap. `hit`
is also how high the ground is under something (a ray straight down) and what a shot hits, and `voxel(p)` says how deep a
point is, for what mustn't walk into a wall.

The ground is kept in chunks of 32 cells, and an edit makes and sends only the chunks it touched, so it can be dug as
the pointer moves. Drawing it again unchanged costs what a model does; so does placing it (`.at`, `.turn`, `.stretch`,
`.fade`), and `ground.model()` is that model, for a scene. Each corner takes 8 bytes, so 128 by 64 by 128 cells take 9 MB.
Keep the light still: a new one makes every chunk again.

`examples/voxels.html` with `examples/rust/voxels_demo.rs` (the playground's Voxels) is an island to dig up, with caves,
gold, and trees that fall when there's nothing under them.

Text is a shape too: `d.text(at, "2 km", Px(13.0))` sets it in the view element's font, each line centered on
`at` with the first's baseline through it, filled with the fill and outlined with the stroke. It faces the camera,
so in `Px` it's a label the same size at any distance and in `World` a sign that shrinks with it;
`.along([1.0, 0.0, 0.0], [0.0, 0.0, -1.0])` lays it on the ground (its lines along the first direction, its
letters standing toward the second), as the radar's range labels are. A click anywhere in its box picks it. For
a label that's markup (styled, focusable, with a background), pin an element instead.

Opaque filled spheres, capsules and blocks hide what's behind them, whatever order it was recorded in. Where a
line, ring or arc passes behind one, that part is drawn dashed and with 0.3 of its stroke's alpha, so a planet's far
side and the orbits going round behind it still show, faintly. Where it's inside the solid, as a wireframe in a
ball is, it's as faint but unbroken, so the two can be told apart. `Stroke::px(1.0).hidden(0.0)` leaves those parts
out and `.hidden(1.0)` draws them as if in sight. A grid's are left out unless told otherwise
(`d.grid(…).hidden(0.3)`), as a floor isn't seen through what stands on it. Fills, text and the outlines of spheres, capsules and blocks
behind a solid are hidden, not faded. `examples/orbits.html` with `examples/rust/orbits_demo.rs` (the
playground's Orbits) has buttons for the three.

Telling behind from inside costs graphics time: a view with such faded lines draws its solids twice, and keeps a second
depth texture (4 bytes a pixel). A usual editor scene won't notice. On a slow graphics card, with a scene of many or
detailed solids, turn it off with `.hidden(0.0)` on the strokes (`hidden-line-opacity: 0` in a scene written in markup, share 0 in
C's `ruin_view3d_hidden_lines`). The second drawing is left out only when every line of the view has share 0,
so one stroke with another share brings it back.

A shape recorded after `on_top()` is drawn over the scene, whatever in it is nearer, and a click takes it first, until
`in_scene()`. Shapes on top still hide each other by depth.

#### Gizmos and handles

`ruin::view3d::gizmo` has the handles a level editor puts in its viewport. They're drawn each frame like everything else in
`draw3d`: the app keeps its own values and one `Gizmos` for each view, and the call that draws a handle also changes the
value while it's dragged.

```rust
use ruin::history::History;
use ruin::view3d::gizmo::{Gizmos, Tool, TransformGizmo};

let mut history = History::new(100);   // kept with the level

let gizmo = TransformGizmo { tool: Tool::Rotate, ..Default::default() };   // kept: the toolbar sets it

// Each frame. `gizmo_input` has the view's camera, the pointer over it, and Ctrl and Shift.
let input = doc.gizmo_input(stage, User::FIRST).unwrap();
doc.draw3d(stage, |d| {
    draw_level(d);
    let mut g = gizmos.frame(d, &input);
    let edit = g.transform(1, &mut crate_at, &gizmo);
    if let Some(before) = edit.finished(crate_at) {
        history.record("Rotate crate", (before, crate_at)); // one step for a whole drag
    }
});
```

Call `history.undo(|&(before, _)| crate_at = before)` to take a step back or
`history.redo(|&(_, after)| crate_at = after)` to repeat it. `undo_label()` and `redo_label()` give an Edit menu
the operation's name, or `None` when unavailable. Call `mark_saved()` after saving and check `is_saved()` for
unsaved changes. A new edit after undo replaces the redo steps.

For a level with many objects, record each object's stable ID along with its old and new values. Use
`history.begin("Move selection")` before recording the moves and `history.commit()` after them. Undo then
reverses the whole group, last move first. To cancel while recording, `history.rollback(revert)` takes a
callback just like `undo` and preserves any steps available for redo. Transactions can nest.

`Tool` is `Move`, `Rotate`, `Scale` or `All` of them at once. Moving has an arrow for each axis, a square for each plane and
a ring for across the screen; the amount dragged is written beside the pointer. `space` is the world's axes or the item's
own, and handles keep their size on the screen at any distance. The steps in `steps` apply while Ctrl is held, or with
`StepsWhen::NotHeld` unless it is: a distance, an angle and a scale to go by, or `Step::Grid` to land on multiples. Shift
drags a tenth as far. `transforms` takes a slice, to drag several at once about their middle, the last one or each its own
(`pivot`), and `gizmos.before()` has what they were.

`edit.phase` says how the drag stands, from `Began` to `Ended` or `Cancelled`. `gizmos.cancel()` calls a drag off and puts the
value back, for Escape. While `gizmos.busy()` the pointer is a handle's, so it shouldn't also turn the camera or pick; a press
that no handle took is the app's.

These make gizmos of your own, each with an id, the value it changes and a `HandleStyle` (its shape, size and colors, the steps it moves and
turns by, and how high the amount dragged is written beside it):

| Call | Changes |
|---|---|
| `axis(id, &mut point, along, &style)` | A point, along a line |
| `plane(id, &mut point, normal, &style)` | A point, on a plane |
| `point(id, &mut point, &style)` | A point, across the screen, as a spline's is |
| `ring(id, center, axis, radius, &mut degrees, &style)` | An angle, by a knob on a ring |
| `radius(id, center, &mut radius, &style)` | A ball's radius, as a light's or a sound's |
| `bounds(id, &place, &mut [lo, hi], &style)` | A box's sides, in the axes of `place` |
| `bounds_by(id, &place, &mut [lo, hi], handles, &style)` | The same by its corners, two sides at once, or by both (`BoxHandles`) |
| `cylinder(id, &mut rod, &style)`, `capsule`, `cut_cone` | Where its ends are and how far round it is, at each end of a cone |
| `prism(id, &place, &mut prism, &gizmo)` | A perimeter volume: an outline on the floor, and how high it stands ([below](#perimeter-volumes)) |

While Alt is held, a box or a cylinder grows from its middle: the side across goes as far the other way.

A shape drawn without its handle's call has no handles, which is how to turn them off. `locked`, in a `HandleStyle` and a
`TransformGizmo`, limits them instead: `Locked::Y` keeps a thing at its height, `Locked::all_but(Locked::X)` leaves one axis,
and `Locked::Y_LOW` holds one side alone, such as the floor of a box. What's locked has no handle to grab. The axes are those
the handle moves along: the world's for a `point`, `place`'s for a box.

The rarer things an editor changes have handles too, each beside the picture of what it changes ([below](#showing-what-cant-be-seen)):

| Call | Changes |
|---|---|
| `light_cone(id, &mut cone, &style)` | A spot light's reach and its two angles |
| `frustum(id, &mut frustum, &style)` | A camera's field of view, how far it sees and what it's focused on |
| `spline(id, &mut spline, on, &style)` | A curve's knots and their tangents, on a plane or across the screen |
| `dial(id, &mut dial, &style)` | How far something is turned, past a whole turn too |
| `joint(id, &mut limits, pose, &style)` | How far a joint may swing and twist |
| `slice(id, &mut slice, &style)` | Where a cut through a volume is |

`marquee(id, color)` is a rectangle dragged over the view where no handle is. It returns a `Marquee` while there is one, whose
`touches(model.bounds(), &place)` says whether something is in it. `g.draw()` is the recorder, for lines and shapes of your own
between handles. A viewport that isn't a Ruin page's makes the input itself: `GizmoInput::new(camera, size).at(pointer).down(held)`.

Over a game's own viewport, give the view the game's camera and, on the GPU, its depth, so that walls hide what's behind them:

```rust
let scene = SceneDepth::reversed([0.0, 0.0, width, height], near);         // where the view is in it, in its pixels
// `SceneDepth::orthographic` for a camera that is.
let depth = ViewDepth { depth: depth_view, scene, hidden: 0.25 };          // a quarter still shows of what's behind
renderer.set_view3d_depth(&queue, doc.view3d_key(stage), Some(depth));
```

The gizmos are on top, so they always show. [render3d.md](render3d.md#over-a-games-own-scene) has more, and what it takes in
each engine.

From C they're `ruin_gizmos_*` ([below](#gizmos-from-c)), and C# has `Gizmos3D` ([csharp.md](csharp.md#3d-views)).

`examples/level-editor.html` with `examples/rust/level_editor_demo.rs` (the playground's Level editor) uses all of it: tools and
snapping, undo and redo, picking by click and by box, a lamp's light, a trigger's box and a camp's perimeter volume.

#### Perimeter volumes

A `Prism` is an outline on the floor and a height: a trigger, a room, the part of a level where something counts.

```rust
use ruin::view3d::gizmo::{Prism, PrismGizmo};

let mut camp = Prism::new([[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 0.0, 3.0], [0.0, 0.0, 3.0]], 2.0);
let gizmo = PrismGizmo::default();

// Each frame:
let edit = g.prism(9, &place, &mut camp, &gizmo);
// When Delete is pressed:
if let Some(corner) = gizmos.picked_corner(9) {
    camp.remove(corner);                                                   // fails when only three are left
}
```

Its corners go along the floor and its walls in and out, and its top and bottom go up and down. A drag from anywhere on an
edge of the floor puts a new corner there, and a corner dragged onto the one beside it is taken out. A press on a corner
picks it. `PrismGizmo` turns each of these off: `corners`, `walls`, `adds`, `removes`, `top` and `bottom`.

An outline that crosses itself has no inside to speak of, so it's drawn red. Each frame of a drag starts from how the outline
was when it began, so an editor that won't have one keeps its last that didn't cross: `if camp.crosses() { camp = last.clone() }`.

#### An orbit camera

`Orbit` is the camera of an editor or a model viewer: it turns round what it looks at. `Document::orbit3d` moves it by the
page's input, and sets the view's camera:

```rust
use ruin::view3d::Orbit;

let mut orbit = Orbit::new([0.0, 1.0, 0.0], 30.0, 25.0, 12.0);             // kept: what it looks at, the way, and how far
// Each frame, after the input:
if gizmos.busy() {
    let _ = doc.leave_orbit3d(stage, User::FIRST);                          // the drag is a handle's
} else if let Some((x, y)) = doc.orbit3d(stage, User::FIRST, &mut orbit).click {
    picked = doc.pick3d(stage, x, y);                                       // pressed and let go, without a drag
}
```

A drag turns it, with Shift it moves across, and the wheel goes toward what's under the pointer. Two fingers do all three,
and while the view has the focus so do the arrow keys, Page Up and Page Down. `orbit.pitches(5.0, 85.0)` and
`.distances(2.0, 50.0)` hold it, and `.flat` takes the perspective away. The fields can be changed at any time; `turn`,
`pan`, `zoom` and `look_from` are what the input calls, for an app with input of its own.

#### Showing what can't be seen

A light's reach, a joint's limits, a wind, the heat in a wall: `ruin::view3d::show` draws them, with calls on the same `Draw3d`,
in the fill and stroke set before them. `examples/visualizers.html` with `examples/rust/visualizers_demo.rs` (the playground's
Visualizers) has them all, moving, with their handles.

| To show | Call |
|---|---|
| What a light or a camera reaches | `light_cone(&LightCone)`, `frustum(&Frustum)` |
| A trigger, a collider | `wire_block`, `wire_sphere`, `wire_capsule`, `wire_cylinder`, `wire_cone`, `wire_bounds`, and with ends of different sizes `wire_cut_cone`, `wire_cut_pyramid` |
| A solid cone, pyramid or cylinder, whole or with its top cut off | `cut_cone(a, b, radii)`, `cut_pyramid(a, b, sizes, across)` |
| What a guard sees, a turret's reach | `wedge(&Wedge)`, `wire_wedge`: a slice of a ball or a cylinder, and `Wedge::holds(point)` says what's in it |
| A room, a trigger with corners of its own | `prism(&floor, up)`, `wire_prism` |
| A collider made of triangles | `wire_mesh(&mesh, &place, least_deg)` |
| A donut, part of one, an egg, a dome, an arrow | `torus(&Torus)`, `ellipsoid(&place)`, `half_sphere(center, way, radius)`, `solid_arrow(from, to, radius)`, and `wire_` with each |
| A road, a rail, a camera's path | `spline(&Spline)`, and `ribs(&spline, width, every)` for how wide it is and how it bends |
| A curve that isn't Bezier knots yet | `Spline::fit(&points, fit, ends)`, where `SplineFit` is `Through`, `Centripetal`, `BSpline` or `Tcb`; `Spline::hermite`, `Spline::quadratic` |
| A throw, a spring | `Spline::thrown(from, speed, gravity, seconds)`, `Spline::helix(line, across, radius, turns)` |
| How far something turns, or may | `dial(&Dial)`, `joint(&JointLimits, pose)` |
| A rig, and the way a thing faces | `skeleton(&joints, &parents)`, `bone(a, b)`, `axes(&place, size)` |
| A wind, a current, a gradient | `field(samples, &scale, longest)`, where `lattice(bounds, count)` has the places |
| Physics | `force`, `contact`, `cast(from, to, hit)`, `sweep(from, to, radius, stopped)` |
| Where something has been | `trail(&Trail, width, &scale)`, and `trail.at(time)` to draw it there again, faint |
| Sizes and angles | `measure(a, b, off, text)`, `measure_angle(a, corner, b, radius)` |
| Heat on a surface | a mesh colored by `mesh.by_value(&values, &scale)`, `contours(&mesh, &values, &levels)`, `probe(at, normal, high, text)` |
| Heat in a volume | `slice(&Slice, &scale, \|at\| amount)` |
| A value over time, by what it's of | `plot(at, &Plot, &camera)`, `label(at, text, px)` |
| The ground, and which way is north | `ground(&Ground)`, `view_cube(side)` |
| Where most of many points are | `shells(&Shells, &scale)`: one round the densest half of them, one round 9 in 10 |
| How far points scatter, and which way | `spread(&Spread, 0.95)`: the ball that holds 95 in 100 |
| The way a flow takes what's in it | a mesh, `Stream::follow(flow, from, within).tube(radius, &scale)` |
| Three amounts for each of many things | `rulers(&Rulers, &camera)`, and `shadows(&rulers, points, radius, &camera)` on its walls |
| Land | a model, `Terrain::new(area, points, height).model()`: lit, with its shadows, height lines and water |
| How much there is on each square of the ground | `towers(&Towers, &scale)`, and `towers.hit(ray)` for the one under the pointer |

They're lines, blocks and meshes like any other: they're picked by the id set before them, go into models, and hide behind
walls. A skeleton is inside its body, so draw that after `on_top()`.

**Amounts become colors by one scale**, the colors of metal as it gets hotter: black, red, orange, yellow, white. More is
always brighter, so it reads the same to those who don't see every color, and printed in gray.

```rust
use ruin::view3d::show::{ColorScale, Ramp};

let heat = ColorScale::new([20.0, 90.0]);                                   // 20 is black, 90 white
let hill = hill.by_value(&celsius, &heat);                                  // a mesh in those colors, with the light on it
let wind = ColorScale::lines([0.0, 12.0]);                                  // starts at a dull red: black lines don't show
let fog = ColorScale::over(&values).ramp(Ramp::BLACKBODY.clearing(0.0));    // from the least to the most, the least clear
let mine = heat.clone().ramp(Ramp::new(&MY_COLORS));                        // your own, at even steps
for value in heat.ticks(5) { key_label(value, heat.color(value)); }         // 20, 40, 60, 80
```

For a key beside the view, `heat.ramp.css("to right")` is the scale as a CSS gradient, `heat.share(value)` how far along it a
value is, and `heat.color(value).to_hex()` one color of it.

**Land is worked out once.** The sun's shadows and the dim in its hollows are in the model's colors, so it's drawn at the cost of
its triangles:

```rust
use ruin::view3d::show::{Cover, Terrain};

let mut land = Terrain::new([[-32.0, -24.0], [32.0, 24.0]], [257, 193], |x, z| height_at(x, z));
land.water = Some(1.5);
land.lines = 1.0;                                                           // a line each meter, each fourth stronger
land.cover = Cover::Land { sand: 2.0, snow: 14.0 };                         // or a color of yours for each height
let hills = land.model();                                                   // tens of milliseconds: on a job, if it's big
// Each frame:
d.model(&hills);
let there = land.height(x, z);                                              // to stand things on it
```

The view cube is a view of its own, in a corner of the scene's:

```rust
let cube = ViewCube::new(&orbit.camera());
let side = pointer.and_then(|at| cube.side(rect, at));                      // the face, edge or corner under it
doc.set_camera3d(corner, cube.camera());
doc.draw3d(corner, |d| { d.view_cube(side); });
if clicked { going = side; }
if let Some(to) = going && !orbit.look_from(to, dt).changed() { going = None; }
```

From C they're `ruin_view3d_*` too, with `RuinColorScale` for the scale, and C#'s `Drawing3D` has a method for each.

#### Scenes

`draw3d` draws a view again each frame. A scene keeps what a view shows instead: a tree of nodes the app builds
once and changes where something changed, drawn into the view at each update it changed. Each node is a group or
one of the shapes above (`Shape::sphere`, `Shape::ring(..).normal(n)` and the rest, taking what `draw3d`'s do),
placed by its own `Transform` (a move, a turn and a scale) inside its group's, with a name and classes to find it
by. How it looks is its properties, named and written as CSS writes them:

```rust
use ruin::view3d::scene::{Shape, Style, Transform};
use ruin::view3d::{Px, World};

let scene = doc.scene3d_mut(stage).unwrap();
let planet = scene.add(Shape::sphere([0.0; 3], World(2.5)));
scene.set_property(planet, "fill", "var(--planet)").result()?;
let moon = scene.add(Shape::group());
let ball = scene.add_to(moon, Shape::sphere([0.0; 3], World(0.5))).unwrap();
scene.set_name(ball, Some("Lumen"));
scene.set_material("orbit", Style::new().stroke(blue).dash(Px(5.0), Px(4.0)));
// Each frame, only what moves:
scene.set_transform(moon, Transform::translate(at));
```

`scene!` writes the same calls as a tree, as `ui!` writes a page: a shape by its name, with classes after a dot,
its arguments, then its properties, and what it holds in braces. A value written as text is read as
`set_property` reads it and checked as the app compiles; `fill`, `stroke`, `stroke-width`, `opacity` and
`hidden-line-opacity` also take a Rust value, and `transform`, `name`, `material`, `style`, `class:name = on` and
the shape's own `normal`, `along`, `taper`, `from` and `facing-camera` are set the same way. `name @` keeps a
node's handle; `for`, `if` and `let` go between nodes, and `scene! { scene, parent; .. }` adds to a node already
there. `hover:fill = ..` and `active:fill = ..` (any property) set what a node looks like while a pointer is on it or
on a node in it, and while it's pressed:

```rust
use ruin::widgets::scene;

scene! { doc.scene3d_mut(stage).unwrap();
    planet @ sphere([0.0; 3], World(2.5), fill = "var(--planet)")
    for m in &moons {
        group(transform = Transform::translate(m.at), hover:stroke = "white", hover:stroke-width = "1.5px") {
            sphere.moon([0.0; 3], World(m.size), name = m.name, fill = m.color)
            text.name([0.0, m.size + 0.35, 0.0], m.name, Px(13.0))
        }
    }
    ring([0.0; 3], World(4.0), normal = axis, material = "orbit")
}
```

The properties are `fill`, `stroke`, `stroke-width`, `stroke-dasharray`, `stroke-linecap`, `stroke-linejoin`,
`hidden-line-opacity`, `opacity`, `visibility` and `pointer-events`; lengths are `px`, the scene's units (`w`, or a
bare number) or `vh` of the view's height, and colors any CSS color or `var(--name)` with a fallback. A `var()`
reads the custom property of the view's element, so a page's theme colors its scene, and a change to it redraws
the scene in the same update. Each property comes from the first of these that sets it: the node's overrides
(`set_override`, for a selection), its values while pressed, then while hovered (`set_state_style`,
`set_state_property`, with `NodeState::Active` and `NodeState::Hover`; a group is hovered while a node in it is), its
own values (`set_style`, `set_property`), its material
(`use_material`: named values many nodes share), then its group, down to `draw3d`'s defaults (no fill, a 1px
white stroke). `opacity` multiplies down the tree. Layers for style rules and animation come later; see
[scene3d.md](scene3d.md).

A view with a scene sends its pointer events to the node under the pointer, as `EventKind::Scene { node, event }`
events whose element is the view, after the page's own: `SceneEvent::Press`, `Drag` and `Release` (a drag and the
release go to the node the press was on), `Click` (a press let go without moving more than 4 pixels), `ContextMenu`
and `Wheel`. A node `pointer-events: none` leaves out isn't hit. From C they're `RUIN_EVENT_SCENE`, with
`scene_node` and `scene_event` (`RUIN_SCENE_PRESS` and the rest); `ruin_scene_set_property` takes the layer
(`RUIN_SCENE_HOVER`, `RUIN_SCENE_ACTIVE`) and `ruin_scene_states` says what a node is in.

With `Ui`, handlers go on nodes as they go on elements, and an event goes up the node's groups to them before it
goes up the page from the view: `ui.on_scene_click(view, node, ..)`, `on_scene_event(view, node, On::Press, ..)`,
`on_scene_hover` and `on_scene`. `scene! { ui, doc, view; .. }` writes them as `ui!` does: `on:press = |doc, e|
..` (and `release`, `drag`, `contextmenu`, `wheel`), `on:hover = |doc, over| ..`, and `=> handler` after a node for
its click. A handler on a group hears what happens to the nodes in it:

```rust
scene! { ui, doc, stage;
    for m in MOONS {
        group(hover:stroke = "white") {
            sphere([0.0; 3], World(m.size), name = m.name)
            text([0.0, m.size + 0.35, 0.0], m.name, Px(13.0))
        } => move |doc| pick(doc, m.name)
    }
}
```

`pick_scene3d(view, x, y)` gives the node at any point, and `pin3d_to(label, view, node, point, anchor)` pins a label
to a point in a node's own space, so it follows the node as it and its groups move. What `draw3d` draws in a view
with a scene goes over it. `examples/orbits.html` builds its planet this way, with `scene!`: the app moves each moon's group along
its orbit and turns the meridians' group, and draws nothing itself; its moons are outlined by `hover:` values and
picked by their `SceneEvent::Click`.

A scene can be a file, written as elements and read into a view with `load_scene3d(view, name, markup)`: a shape by its
name, its arguments and properties as attributes, and what it holds inside it. `translate`, `rotate` and `scale` place a
node, `<material>` names a look, `<camera>` moves the view's camera (a view needs one, from here or from `set_camera3d`, to
draw anything: a `no-camera` warning says when it has none; with a `height` it's orthographic), and `hover:` and `active:` go before a property as
they do in `scene!`. The app then finds the nodes it changes by name. What Ruin can't use is among the page's diagnostics, with
its line:

```xml
<scene light="1 1 0.5">
  <camera eye="0 6 12" target="0 0 0" fov="40deg" />
  <material name="orbit" stroke="var(--line, gray)" stroke-width="1px" />
  <sphere name="planet" center="0 0 0" radius="2.5" fill="var(--planet, steelblue)" />
  <ring center="0 0 0" radius="4" material="orbit" />
  <group name="moon" translate="4 0 0">
    <sphere name="Lumen" center="0 0 0" radius="0.5" fill="white" hover:fill="gold" />
    <text at="0 0.85 0" size="13px" fill="white">Lumen</text>
  </group>
</scene>
```

### Immediate mode

<img alt="Two windows drawn by `ruin::im`: Performance, with a frame-time plot, a progress bar and an inventory list in a collapsing section, and Settings, with a text field, a checkbox, a slider, radio buttons in a grid and two buttons" src="readme/im.png" width="100%">

With the `im` feature, `ruin::im` builds a page from Rust code every frame, as Dear ImGui does: no widget tree
to keep in step, and the widgets are styled elements. A frame that builds the same UI changes nothing (the update
is `Damage::None`), a label that changes is a text edit, a slider moving or a window dragged is repainted without
layout, and widgets that come and go are spliced in from templates.

No markup is needed: `Context::new` makes the UI the whole page, in an empty document (`Context::mount` puts it
in an element of a page of your own instead).

```rust
let mut doc = ruin::Document::new();
let mut im = ruin::im::Context::new(&mut doc);
// Each frame, after passing input to doc.input:
im.frame(&mut doc, |ui| {
    ui.window("Settings", |ui| {
        ui.text(format_args!("{fps} fps")); // no allocation
        if ui.button("Reset").clicked() { volume = 0.5; }
        ui.checkbox("Vsync", &mut vsync);
        ui.slider("Volume", &mut volume, 0.0..=1.0);
        for item in &inventory {
            ui.scope(item.id, |ui| ui.row(|ui| { ui.text(&item.name); ui.button("Drop"); }));
        }
        ui.collapsing("Advanced", |ui| ui.input_text("Name", &mut name));
    });
});
let damage = doc.update(viewport);
```

Widgets are matched to last frame's by id, from their label (`"Save##2"` shows "Save"), or by count for text and
the others without one; `ui.scope(key, ..)` keys a list's rows by item. Two widgets with one id are reported, with
the line that built the second (`im.problems()`). Every widget is one of Ruin's components (`ruin::components`,
feature `components`), a plain element with an `ru-` class, and their default theme is plain CSS: restyle it from
the page (`#ui .ru-button { .. }`, `--ru-accent`), or put classes of your own on the next widget with
`ui.class("danger")`, or declarations with `ui.style("width: 40%")`. `ui.element("ul", |ui| ..)` builds any element
of the page's own, with what's in it. Markup written by hand with the same classes (`<button class="ru-button">`) looks the same,
and `components::Kit` puts copies of any component into a page and finds its parts.

Sliders and pickers work by keyboard and by gamepad, and tell a screen reader what they're at, whichever way they're
written. On a slider the arrow keys go a hundredth of its range, Page Up and Down a tenth, and Home and End to its
ends. A picker (`combo`) opens with Down, Up, Enter or by typing: the arrow keys and typing then go to an option, Enter
chooses it, and Escape closes the picker with nothing changed.

For editors and tools, `ruin::im` also has drag fields (`drag`, `drag_int`, and `vec2`/`vec3`/`vec4` with colored
axes; drag to scrub, click to type), [numeric spin boxes](spin.md) (`spin`, shared with retained widgets
and C's `ruin_ui_spin`), toggles, searchable pickers (`combo`, `combo_enum`), modal windows (`modal`: over a page that waits, the focus kept
in it, closed by its button or Escape), a menu bar with menus,
submenus and check items, context menus, tabs, splitters (`split_h`, `split_v` with `pane`), docking (`dock`:
panels in stacks of tabs, a tab dragged onto another stack's middle to join it, an edge to split it, or between
tabs to go there, or let go over its own panel to float it in a window moved by its bar and sized by any edge or corner; the layout a `DockLayout` the app keeps and saves as a line of text, and C's `ruin_ui_dock` keeps that line in a `RuinString`), panels, a toolbar with icon buttons, a status bar, tooltips, toasts (`toasts`: short messages in the corner that go by themselves, from a `Toasts` the app adds to with `show`, their time stopped while the pointer is on them), tree views that follow the arrow keys, logs that build only the lines in view,
[property grids](properties.md) (`props`: one divider for every row, groups, lists, defaults, a search, and
`#[derive(Inspect)]` to build one from a struct), color pickers
(`color`, `color3`: a square of saturation and value, hue and opacity strips, the channels and the hex code), list
boxes with one or many chosen (`list_box`, `list_box_multi`), and tables whose headings sort and size their columns
and which build only the rows in view (`table`). The retained widgets (`ruin::widgets`) have the same controls (`dock` takes the layout as a `Var<DockLayout>`, builds each panel's content once and moves it with its panel), their
`table` on `VirtualList` with text in its cells, and `table_with` with any widgets. Multiline text uses `ui.input_text_multiline("Notes", &mut notes)` in immediate mode
or `ui.textarea(doc, parent, "Notes", &notes)` with a retained `Var<String>` (also `textarea("Notes", notes)` in
`ui!`). C has `ruin_ui_input_text_multiline`; markup uses `<textarea>`. These share the core's editing,
selection and IME behavior, with Enter inserting a line break. Size them with `.ru-textarea` CSS.

### Editing code (experimental)

With the feature `code-editor`, Ruin has an editor for code, all native: line numbers, several cursors, VS Code's keys for
Windows, Linux and the Mac, its undo, and its colors. It reads VS Code's own files, so the languages and themes are those
of any VS Code extension you give it: each is a folder with a `package.json`, and Ruin asks for the files that it names.

```rust
use ruin::code::Extensions;
use ruin::components::CodeOptions;

let folder = std::path::Path::new("extensions/rust");
let mut extensions = Extensions::new();
let package = std::fs::read_to_string(folder.join("package.json"))?;
// An error names the files it couldn't read. The rest is there.
extensions.add(&package, |path| std::fs::read_to_string(folder.join(path)).ok());
doc.set_code_extensions(extensions);

// Immediate mode: `source` is a String.
ui.code_editor("Source", &mut source, CodeOptions::new("rust").theme("Default Dark Modern"));
```

`ruin::widgets` and `ui!` have `code_editor` too, on a `Var<String>`, and markup has an element:
`<code-editor language="rust">fn main() {}</code-editor>`, with `readonly` for one that's only
read, and `value="{source}"` to bind it. Without a `theme` its colors go with the page, and without a `language` it's plain
text. The widgets' editor is 20 lines tall until CSS on `.ru-code` says otherwise. Text that your app sets is a newly opened
file: its undo starts over.

Commands that VS Code has no key for, such as sorting lines, are for your app to put on a menu or a key: get the editor with
`doc.code_editor_mut(node)` and give it a command by VS Code's own name.

```rust
use ruin::code::Command;

if let Some(editor) = doc.code_editor_mut(node)
    && let Some(command) = Command::named("editor.action.sortLinesAscending")
{
    editor.run(command);
}
```

From C, build ruin-capi with `--features code-editor` and define `RUIN_FEATURE_CODE_EDITOR` before including ruin.h:
`ruin_code_extensions_add` reads an extension through your callback, `ruin_document_set_code_extensions` gives them to a
document, and `ruin_ui_code_editor` is the editor in immediate mode.

A screen reader reads the editor by letter, word and line, moves its cursor and writes in it. Of a file with more than
3,000 lines it has the 2,000 to 3,000 around the cursor (`AccessNode::first_line` says where they start). What the editor does and its API may change in any release.

Lines fold into the one above them by how they're indented, and between the marks that a language has for it, such as `#region`.
An arrow beside the line's number folds them, with Shift what's inside and with Alt all the others, and the `⋯` after a
folded line opens it. Ctrl+Shift+[ and Ctrl+Shift+] (Cmd+Alt on a Mac) do it where the cursor is, and VS Code's other keys for
it are there too: Ctrl+K Ctrl+0 folds everything, and Ctrl+K Ctrl+J opens it all. A cursor is never left in lines that are out of sight, and
finding something there opens them. `Editor::folds` lists what can be folded and `Editor::toggle_fold` does it.

The lines that hold what's on screen stay at the top, such as the first lines of its class and its function, up to 5 of them.
Clicking one goes there. Beside the text is VS Code's minimap, which has all of it in tiny letters, with what's selected and
found: click in it to go there, or drag the part that's on screen. Each has an option and an attribute:
`CodeOptions::new("rust").minimap(Minimap::Hidden).sticky_lines(3)` is
`<code-editor language="rust" minimap="off" sticky-scroll="3">`, and `sticky-scroll="off"` or 0 keeps none at the top. C has
`no_minimap`, `no_sticky_scroll` and `sticky_lines` in `RuinCodeOptions`.

Ctrl+F (Cmd+F on a Mac) opens VS Code's find box over the text and Ctrl+H (Cmd+Alt+F) has a field for the replacement too, with
the same keys and buttons: upper and lower case, whole words, regular expressions as JavaScript has them, only the lines that
are selected, and a replacement that keeps the case of what it replaces. Replacing every match is one step to undo. Your app can look
for things itself with `Editor::set_find`, and run any of these by its name in VS Code:

```rust
use ruin::code::{Command, Find};

let editor = doc.code_editor_mut(node).unwrap();
editor.set_find(Find { text: r"\bTODO\b".into(), regex: true, ..Find::default() });
println!("{} left", editor.matches().len());
editor.run(Command::named("editor.action.nextMatchFindAction").unwrap());
doc.reveal_code(node);
```

The brackets that the cursor is at are marked, by the pairs that the language's file lists and not those in its strings and
comments. Ctrl+Shift+\ jumps between the two, and Ctrl+Alt+Backspace takes them away and leaves what's between them.

Words are suggested as someone types, and sorted as VS Code sorts them: those in the text, the snippets that the
language's extensions have, and whatever your app knows. Ctrl+Space asks for them, Enter and Tab take the chosen one, and
Ctrl+Space again shows what's known about it. Tab goes through a snippet's places. To suggest your own, such as a language
server's, say so in the editor's settings, and answer what it asks at once or some frames later:

```rust
use ruin::code::{Suggested, Suggesting, Suggestion, SuggestionKind};

// Typing a `.` asks at once. `words: false` and `snippets: false` leave the editor's own out.
let suggesting = Suggesting { app: true, characters: ".".into(), ..Suggesting::default() };
ui.code_editor("Source", &mut source, CodeOptions::new("rust").suggesting(&suggesting));

// In each frame, for all of the page's editors, whichever way they were made:
while let Some((node, wanted)) = doc.take_suggestions_wanted() {
    let editor = doc.code_editor_mut(node).unwrap();
    // `editor.text()` and `wanted.place` say what fits there.
    let push = Suggestion {
        detail: "fn push(&mut self, value: T)".into(),
        text: Some("push(${1:value})$0".into()),
        is_snippet: true,
        ..Suggestion::new("push", SuggestionKind::Method)
    };
    // `Suggested::Part` is for when there are more: it asks again as more is typed.
    editor.suggest(wanted.id, [push], Suggested::All);
}
```

A long list can come at once, and what you know of each when someone looks at it. Give each suggestion an `id`, and say
`Answers { suggestion_details: true, .. }` in the editor's `answers`, which are below. `Ask::Suggestion(id)` then asks for the
rest of the one that's chosen, and `Editor::answer_suggestion` takes the same suggestion with its `documentation`, which can be
Markdown (`documentation_is_markdown`), and its `edits`, such as the line that imports it. Those are made even when someone has
taken it by then.

`Editor::set_suggesting` does the same for an editor in markup. C has it all too: `RuinCodeOptions::suggesting` or
`ruin_document_set_code_suggesting`, then `ruin_document_take_suggestions_wanted` and `ruin_document_suggest`, with
`ruin_document_answer_code_suggestion` for what comes later. `ruin_document_run_code_command` runs a command by its name.

What's wrong with the text, such as a compiler's errors, is your app's to say. Each problem is underlined, and marked in the
minimap and beside the scrollbar. Resting the mouse on one says what it is, and F8 goes from one to the next. They stay with
their text as it's edited, until you set others:

```rust
use ruin::code::{Place, Problem, Severity};

let word = Place::new(3, 8)..Place::new(3, 13); // the line, from 0, and the byte in it
let unknown = Problem::new(word, Severity::Error, "cannot find value `count`").from("rustc", "E0425");
doc.code_editor_mut(node).unwrap().set_problems([unknown]);
```

An app that knows more about the text, as a language server does, says what it answers, and is asked for it when someone
wants it: what there's to say about what's under the mouse, where something is defined (F12, or a click with Ctrl, which is Cmd
on a Mac), and what changes when it has another name (F2). Answer at once or some frames later. What's no longer asked by then,
as someone has moved on, does nothing:

```rust
use ruin::code::{Answers, Ask, Edit, Hover, HoverPart, Target};

let answers = Answers { hovers: true, definitions: true, renames: true, ..Answers::default() };
ui.code_editor("Source", &mut source, CodeOptions::new("rust").answers(answers));

while let Some((node, question)) = doc.take_code_question() {
    let editor = doc.code_editor_mut(node).unwrap();
    // `editor.text()` and `question.place` say what it's about.
    match question.ask {
        Ask::Hover => {
            let code = HoverPart::Code { language: "rust".into(), text: "let count: i32".into() };
            editor.answer_hover(question.id, Hover::new([code, HoverPart::Text("How many there are.".into())]));
        }
        Ask::Definition => {
            // `Target::in_file("src/count.rs", range)` is in another file, which `Ask::Open` then asks you to show.
            let name = Place::new(0, 4)..Place::new(0, 9);
            editor.answer_definition(question.id, [Target::here(name)]);
        }
        Ask::Rename { to } => {
            let edits = [Place::new(0, 4)..Place::new(0, 9), Place::new(3, 8)..Place::new(3, 13)];
            editor.answer_rename(question.id, Ok(edits.map(|range| Edit::new(range, to.as_str())).into()));
        }
        _ => {}
    }
}
```

`HoverPart::Markdown` is what a language server says, as it says it: its code has the colors of its language, and its links are
your page's.

`node` can be the editor's element or the control around it, such as an immediate-mode `Response`'s `node()`.
`Editor::set_answers` is for an editor in markup. In C, `ruin_document_set_code_problems` sets the problems,
`RuinCodeOptions::answers` or `ruin_document_set_code_answers` says what you answer, `ruin_document_take_code_question` has
what's asked, and each answer has a function, such as `ruin_document_answer_code_hover`.

For large editable collections, give `ruin::widgets::Grid` a `ruin::collections::Axis` of
`(key, height)` pairs for rows and another of `(key, width)` for columns. Give `.ru-grid` a height in CSS.
`Grid::mount` calls your builder with a row key and column key for each visible cell. It keeps focused
cells alive while they scroll away. Ctrl or Command toggles a row, Shift extends from the anchor in display
order, and `.ru-grid-cell.on` styles selected cells. Update `grid.rows` or `grid.columns` to sort, filter or
resize. The current ranges in `grid.window` can drive an asynchronous loader.

Keep a `Var<Edits<K, String>>` in the app. Use `widgets::draft_field` with a stable key and a binding that
returns the current value or `None` if missing. A first edit captures the original text, and a recycled
field comes back showing the draft. Style `.draft` and `.conflict` to show pending and stale edits.
Validate before saving. `Edits::commit` checks the latest value for one key, `commit_all` checks a whole
batch before returning any changes. Apply the returned edits to that same model snapshot. On a conflict,
keep the draft for review, `cancel` it, or `rebase` it explicitly on the newer value.

For a tree, `collections::Tree` remembers which keys are expanded. Pass the roots and a function returning
children to `Tree::rows`. Closed branches cost no child lookups. `Tree::window(roots, start..end, children)`
walks only through the requested end, even with a lazy sibling iterator. It checks preceding keys for
duplicates, so for repeated jumps build a `Tree::index` when the branches change and borrow
`index.window(start..end)` as you scroll. Represent loading or retry rows with distinct keys.
The [asset browser](../crates/ruin/examples/widgets/asset_tree.rs) saves drafts even in closed folders.
Run `cargo run -p ruin --features widgets,window --example asset_tree` to try it, or omit `window` for a headless check.

Menus in both Rust front ends and the C immediate API support arrows, Home/End, Enter, nested Escape and
Tab exit and per-user Unicode label type-ahead. Context Menu and Shift+F10 open context menus from focus. [Menu input](menus.md) describes the controls and remaining gaps.
Menus, pickers and tooltips stay in view at the screen's edges: one with no room on its side of what it opens from
(under its header, right of a submenu's item) opens on the other side, and one that would run past the view along
its header lines up with the header's far edge instead, so a context menu at the right edge opens leftward from
the pointer. Where both sides have room, it opens away from the other popups open, so a submenu doesn't cover its
menu. `components::place_popup(doc, popup, anchor, side, gap, avoid)` places a popup of your own the same way.
`components::set_flavor` restyles every control at once: `Editor` (dark and dense),
`EditorLight`, `App` (light and roomy), `AppDark`, `Hud` (for game overlays) and `Base`. `ruin view editor.rs` opens
an editor built this way, `ruin view gallery.rs` shows every control, and `ruin view table.rs` a table of
100,000 rows.

#### Docking options

Every dock behavior is the app's to allow, per panel, with `PanelOptions` on the `DockLayout`
(`set_defaults` for every panel, `set_options` or `with_options` for one). The defaults keep a dock as it always
was: tabs move to other stacks (`movable`), reorder along their own (`reorderable`) and float (`floatable`), and
nothing closes or hides.

- `closable`: the tab has a close button and Close in its menu.
- `auto_hide`: a stack whose panels all allow it has a pin; unpinned, it collapses to tabs along the dock's nearest
  side (rotated on the left and right). A tab's click (or Enter, Space) slides its flyout out to stay; the pointer
  resting on a tab slides it out until the pointer leaves for a moment. A press outside or Escape slides it back.
  The flyout's bar drags the panel out, its inner edge sizes it, and its pin docks the stack back where it was,
  at the size it had. Several hidden stacks share a side's strip. It's off by default, so a dock only grows pins
  where the app asks for them.
- `groups`: the groups of stacks the panel may go in. A stack's group is part of the layout
  (`Dock::stack_in("tools", ...)`, `#tools[Hierarchy]` in its text); stacks split off one stay in its group, and a
  float keeps its stack's. A drop the options refuse is no target at all: no hint shows and letting go there
  changes nothing.

`set_locked(true)` freezes the arrangement: nothing drags, floats, closes or hides, while tabs still show their
panels and splitters and floating windows still size. The same rules hold for code: `dock`, `dock_at`, `float`,
`dock_back`, `unpin`, `pin` and the closes return false (or close nothing) when the options or lock refuse.

A tab's right click, or Context Menu or Shift+F10 on a focused tab, opens its menu, built on the usual context
menus: Close, Close all but this, Close all to the left, Close all to the right, Close all, Float (Dock when
floating) and Auto-hide (Pin when hidden). Items the panel's options rule out aren't there; items with nothing to
do are disabled. The closes act on the tab's stack and skip panels that can't close, which keep their tabs.
`set_tab_action_hidden` leaves a built-in item out, `set_tab_menu(false)` turns the menus off, and the app adds items of
its own: `DockApp::tab_menu` in immediate mode (`ui.dock_with`), `DockHooks::tab_menu` in retained widgets
(`ui.dock_with`), and C's `RuinDockOptions::tab_menu`. The same hooks' `may_close` vetoes a close the user asks
for (to confirm unsaved work, say). From code, `close`, `close_others`, `close_left`, `close_right` and
`close_all` return the panels they closed, and `close_with` takes a veto.

```rust
use ruin::im::{DockLayout, PanelOptions};

let mut layout: DockLayout = "h0.2(#tools[Hierarchy],#docs[main.rs|lib.rs])".parse()?;
layout.set_defaults(PanelOptions::new().group("tools").auto_hide(true));
for doc in ["main.rs", "lib.rs"] {
    layout.set_options(doc, PanelOptions::new().group("docs").closable(true));
}
```

C sets the same with `ruin_ui_dock_with` and a `RuinDockOptions`: RUIN_DOCK_* flags for the defaults and each
panel, groups separated by `|`, `locked`, `no_tab_menu`, RUIN_DOCK_ACTION_* bits in `hidden_actions`, and the
`tab_menu` and `may_close` callbacks.

Data binding (feature `bind`) keeps any page's text, classes and attributes in step with values in Rust, markup
written by hand included. A binding runs again only when a value it read changes, and a frame where nothing was
written runs nothing:

```rust
use ruin::bind::{Bindings, bind};

let mut binds = Bindings::new();
let score = binds.var(0u32);
let health = binds.var(100u8);
binds.text(&mut doc, score_el, bind!(score => score.get()));
binds.class(&mut doc, health_el, "low", bind!(health => health.get() < 20));

score.set(250);       // whenever the game likes
binds.flush(&mut doc); // once a frame, before update: only the score's text changes
```

Script blocks (feature `script`) run `<script type="...">` in any language the host registers a runtime for;
Ruin runs none itself, so a game keeps the language it has. `ruin::script::Scripts` finds a page's blocks, reads
their code (inline or from `src`), gives the frame's events to the listeners they add (an app's own events too, by their names, such as
`on(knob, "knob-change", |e| ..)` with the detail in `e.detail`), and reloads a block live
when its file changes, keeping its state. A runtime is one trait, `ruin::script::Runtime`: load a block, run its
handlers and ticks, and save and restore its state across a reload.

```rust
use ruin::script::Scripts;

let mut scripts = Scripts::new();
scripts.register(&["text/x-mylang"], MyLang::new()); // the game's own runtime
scripts.start(&mut doc, page_dir);
// Each frame, after input and before update:
scripts.dispatch(&mut doc);
scripts.tick(&mut doc, dt);
scripts.poll_files(&mut doc); // hot reload
```

The window host does all of that for a page when `Options::scripts` names the runtimes. `examples/rhai` is a
sample runtime for Rhai, with a page that uses it, to copy or learn from.

State lives only in memory: Ruin never writes it. A game keeps it across restarts with `scripts.save_all()` and
`scripts.restore_all(&mut doc, saved)`, through its own save system. A block the runtime can't load, or a handler
that fails, is a problem from `scripts.take_problems()`, with its line; the old code keeps running.

A script's values can be what the page's markup shows, `{count}`, its functions what the markup calls, and its handlers
what a button names: [Values in markup](binding.md#a-script).

`binds.attr` and `binds.value` bind attributes and fields, `binds.input` binds a text field both ways, and
`binds.effect` runs any code of yours when what it read changes.

Markup can say what it binds itself: a `Model` names values, lists, functions, handlers and a translator, and
`Model::bind` reads `{expr}` in text and attributes, `{if …}…{/if}` and `{for …}…{/for}` around siblings,
and [component templates](binding.md#component-templates) anywhere on the page. [Values in markup](binding.md) has the whole of it,
with the same page in Rust, C and a script:

```html
<p>{name}: {score} points</p>
{for task, i in tasks}<li class:done="{task.done}">{i + 1}. {task.title}</li>{/for}
<input value="{name}">                       <!-- both ways -->
<p>{money(gold)}</p>                        <!-- a function of the app's -->
<button on:activated="{buy(5)}">Buy</button> <!-- a handler of the app's -->
<h1>{t('title')}</h1>                        <!-- translated -->
<p>{t('greeting', name: name)}</p>           <!-- host formats named arguments -->
```

```rust
use ruin::bind::{Bindings, Model};

let model = Model::new(&binds);
model.value("name", &name).value("score", &score).value("gold", &gold).list("tasks", &tasks);
model.function("money", |n: u32| format!("{n} g")).handler("buy", move |n: u32| gold.update(|g| *g -= n));
model.translate(move |request| format_message(request)); // host returns Some(text), or None for a missing message
let root = doc.tree().root();
let bound = model.bind(&mut binds, &mut doc, root); // bound.errors: what didn't parse or isn't named
model.locale_changed(); // when the language changes: translated text runs again
```

Translations receive typed named arguments and optional message attributes (`t_attr`). Empty results remain empty,
and formatted text is never interpolated again. C hosts use `RuinModel` and `RuinTranslate` for the same reactive
markup. For Fluent integration and the remaining internationalization gaps, see
[localization](localization.md).

Retained widgets (feature `widgets`) build the tree once and keep it in step with values: text, state and
structure follow `Var`s through data binding, events bubble up the tree until a handler handles them, and the
`ui!` macro writes it as markup-like Rust, with mistakes (an unknown widget, the wrong arguments, children for an
`<input>`) caught at compile time:

```rust
use ruin::widgets::{Ui, ui};

let mut doc = ruin::Document::new();
let mut ui = Ui::new(&mut doc); // the whole page; or Ui::mount on an element of your own
let app = ui.root();
let (volume, muted, players) = (ui.var(0.5), ui.var(false), ui.var(vec![]));
ui! { &mut ui, &mut doc, app; [volume, muted, players]
    window("Settings") {
        slider("Volume", volume, 0.0..=1.0)
        checkbox("Muted", muted)
        if !muted.get() { p.hint { "Sound is on" } }
        for p in players by p.id {           // keyed: reordered rows move, keeping their state
            text("{} ({} pts)", p.get().name, p.get().score)
        }
        button("Reset") => volume.set(0.5)
    }
}
ui.update(&mut doc); // once a frame, before update: handles input, then changes only what follows a write
```

What holds more than one place says which is which, and what's built by name is a `match`. Classes of the page's
own, an icon or a phone keyboard's hints are named after a widget's arguments:

```rust
ui! { &mut ui, &mut doc, app; [open, sun, saving]
    split_h(share) {
        pane(class = "side") {
            tree_view(chosen) {
                tree_item(world.name, world.id, open, icon = "◉") { // `open`, a Var<bool>, opens it
                    tree_item(sun.name, sun.id)          // chosen, `chosen` holds its id
                }
            }
        }
        pane() {
            dock(layout) {
                "Scene" => { p { "The scene" } }
                "Log" => { log(lines, |line, out| { out.push_str(line); Level::Info }) }
                name => { label(name) }                      // any other name the saved layout has
            }
        }
    }
    save @ button("Save", class:busy = saving.get()) => saving.set(true)
    tooltip(save, "Writes the file")
}
```

A part of the UI that's used in more than one place is a component of the app's own: a function given the `Ui`,
the page, the parent and its arguments, that builds into the parent and returns the element its children go
into. `ui!` calls it by its path (`parts::card("Quests", gold)`), or by its bare name once it's listed after the
values (`[gold] use [card]`), which goes before a widget of that name. It takes children and a `=> handler` as an
element does. Plain elements take handlers for more than activation, and declarations of their style, checked as
they compile as `css!` checks a sheet:

```rust
use ruin::widgets::{Ui, percent, ui};

fn card(ui: &mut Ui, doc: &mut Document, parent: NodeId, title: &str) -> NodeId {
    let title = title.to_owned();
    ui! { ui, doc, parent; [title]
        card @ div.card { h2 { text("{}", title) } }
    }
    card
}

ui! { &mut ui, &mut doc, app; [hp, over] use [card]
    card("Party") {
        div.bar(
            style:width = percent(hp.get() as f32),      // follows hp; `style:width = "wide"` is a compile error
            on:press = |doc, e| aim(doc, e),             // or on:key, on:wheel, on:drop and the rest
            on:hover = |_, on| over.set(on),             // the pointer coming and going
            on:knob-change = |doc, e| turn(doc, e),      // an event of the app's own, from Document::emit
        )
    }
}
```

An app's own styles can live in Rust too: `ruin::css!` (with `im`, `widgets` or `components`) is a sheet
written as CSS, with Rust comments, checked as it compiles. A property Ruin doesn't know, a value it can't read
or a selector it refuses is a compile error on the token it starts at, with the fix when Ruin knows one:

```rust
doc.set_stylesheet("app.css", ruin::css! {
    // The theme's widgets take their accent from this.
    body.ru-root { --ru-accent: #ff8a3d }
    .quest { display: flex; gap: 10px; padding: 0.5 em }  // `0.5 em`: Rust can't read `0.5em`
    .quest:hover { background: rgba(255, 255, 255, 0.08); transition: background-color 0.3s }
});
```

The inspector (feature `reflector`) reads a page: `outline` its elements, `details` one element's original markup
location, box with its margin, border and padding, attributes and computed style, `problems` its diagnostics. `Reflector`
shows them in a panel built with the widgets in a separate document; they never enter the inspected page's tree:

```rust
let mut reflector = ruin::reflector::Reflector::mount(&mut panel, panel_root)?;
reflector.observe_events(&mut page);    // optional bounded history, independent of the application log
reflector.update(&mut panel);           // the panel's input
reflector.inspect(&page);               // after the page's update: its outline, the picked element, its problems
if reflector.picking() && moved { reflector.hover(&page, x, y); } // the pick follows the pointer
if reflector.picking() && clicked { reflector.pick(&page, x, y); } // a click keeps it
if let Some(rect) = reflector.highlight(&page) { /* outline it over the page */ }
```

Effects (`ruin::fx`) are vector shapes drawn by the thousand: lines, polylines with round joins and widths
that taper, discs, rings, arcs, pies and rounded rectangles, each one GPU instance whose shader works out its
coverage, with dashes, gradients, glow, additive light and lines thinner than a pixel that fade instead of
breaking up. An app registers an effect under a name, and a page names it in CSS: `effect: <name>` draws it
around the element every frame, at the document's time, on the CPU and the GPU alike. Its inputs are custom
properties, `--<name>-<input>`, so they cascade, a class, `:hover` or an inline style changes them live, and
they transition, typed by the effect's params (numbers and lengths ease, colors mix):

```rust
doc.register_effect("lightning", ruin::fx::lightning::Lightning::default()); // or your own `impl Effect`
```

```css
.card { effect: lightning; --lightning-color: #7fb4ff; --lightning-reach: 14px }
.card:hover { --lightning-strikes: 4; --lightning-reach: 22px }
.card { transition: --lightning-reach 0.6s ease-out } /* or `all` */
```

`examples/effects.html` (in the playground, with each effect's Rust in a tab) shows several, among them
[`orbit.rs`](../examples/rust/orbit.rs) and [`sparkle.rs`](../examples/rust/sparkle.rs), each under a hundred lines.
An effect is a stateless function of the element's box,
the time, a seed of its own and its inputs, so every renderer draws the same frame. Or build shapes yourself each
frame, as a game builds its particles, and draw them into a `canvas` of the page (or anywhere in your own pass):

```rust
let mut fx = ruin::fx::Fx::new();
fx.polyline(&points, false, &Stroke::new(3.0, color).glow(8.0, 0.8).add());
ruin::fx::lightning::crackle(&mut fx, &button_shape, time, seed, &Crackle::default());
effects.prepare(&device, &queue, &fx, draw.target_size, Placement { offset: [-draw.origin.0, -draw.origin.1], scale: 1.0 });
effects.draw_into(encoder, draw.target, Some(draw.scissor)); // in the canvas's capture_with / render_with callback
```

`ruin::fx::cpu::render` draws the same shapes on the CPU, the reference the GPU's are tested against; `cargo run
-p ruin --features wgpu --example fx_lightning` writes a few frames of lightning around a button.

### A way of your own to write pages

`ruin::reconcile` matches what's built now with what was built before, for a language or a builder of your own beside these.
[A way of your own to write Ruin](front-ends.md) has a small one in Rust, and Lua with HTML and CSS in it.
With `bind`, [share HTML components](front-ends.md#sharing-html-components) by giving
`ruin::bind::ComponentLibrary` the host node, evaluated inputs and children for its slots.

### Custom layouts

An app can lay an element's children out itself: it defines a layout under a name, and a page names it in CSS,
`display: -ruin-layout(<name>)`. The layout reads custom properties as effects do, `--<name>-<input>` on the element
and `--<name>-<input>` on each child for its item inputs, so they cascade and a class, `:hover` or an inline
style changes them; they change at once rather than transition. It's handed the items (the children, but for
those positioned out of flow or not drawn) and the room the box has, measures them, places each relative to the
content box, and answers the content's size where the box's own `width` or `height` don't set it. Ruin lays the
items out where they're placed, and the element's padding, border, limits and positioned children work as
they do for a flow root. Ruin's own `Radial` sets items evenly around a circle:

```rust
doc.define_layout("radial", ruin::layout::custom::Radial); // or your own `impl CustomLayout`
```

```css
.wheel { display: -ruin-layout(radial); --radial-radius: 120px; width: 320px; height: 320px }
.wheel > .picked { --radial-turn: -6 }
```

A page that names a layout the app hasn't defined gets an `undefined-layout` warning, and the element is laid
out as `flow-root` until it is. `examples/radial.html` (in the playground, with the layout's Rust in a tab) shows
an ability wheel, a fan and a clock face. From C, `ruin_document_define_layout` takes a callback (see
[engines.md](engines.md#custom-layouts)).

### A page's shapes

`Document::shapes` says what the page drew in its last frame as shapes, not pixels: each letter, box, border and vector path, with
its element, its place and its color at that moment of a transition, and the curves around it. So an app can make something else
of a page than a picture: solid letters, particles that each have a place on a word, a spline to string beads on. The page
stays an ordinary one, and what you made of it follows its hover, focus and animations. In
[Fireflies](../examples/unreal/README.md#fireflies), a swarm in Unreal draws a menu so.

```rust
use ruin::shapes::ShapeKind;

doc.update(viewport);
for shape in doc.shapes() {
    if shape.kind == ShapeKind::Letter {
        // Shapes with the same key have the same outline: make a letter's mesh once, and move it each frame.
        let mesh = meshes.entry(shape.key).or_insert_with(|| upload(&shape.outline().solid(0.02)));
        draw(mesh, shape.to_page, shape.color);
    }
}
```

- An outline is lines of cubic curves, in the shape's own units: a letter's are ems, with y up, and a box's CSS pixels.
  `shape.to_page` turns them into the page's, and `shape.on_page(point)` does it for one point. Its `stroke` is the width of the
  line drawn along them, or 0 when they're filled.
- `outline.solid(bevel)` gives it thickness: the triangles of a front, a back and the sides between them, with the front's edge
  sloped by `bevel` so that it catches the light. Its z goes from 0 to 1, to scale to any thickness. It needs no document, and
  takes up to a few milliseconds for a hundred curves and longer for more, so make them on a thread that no frame waits for. An
  outline with far more in it than a letter or an icon, such as a line that crosses itself thousands of times, gives an
  empty one.
- `shape.clip` is where a shape shows when a list that scrolls, say, cuts it off. One that's cut off whole isn't listed.
- One with a gradient has the average of its colors. Shadows, blurred text, pictures and emoji, effects and what's drawn in
  perspective aren't listed, and a `filter` or a `mask` doesn't change what is.
- Read a custom property of its element for what else a style can say: `doc.custom_number(shape.element, "--lift")`.

Elsewhere it's `ruin_document_shapes` and `ruin_shape_outline_solid` in [C](engines.md#a-pages-shapes), `Shapes()` in [C#](csharp.md#a-pages-shapes) and Unity,
`page:shapes()` and `ruin.solid` in [Lua](lua.md), `get_shapes()` in [Godot](../examples/godot/README.md#a-pages-letters-and-lines) and
`GetShapes` and `MakeSolid` in [Unreal](../examples/unreal/README.md#a-pages-letters-and-lines), for C++ and Blueprints.

### Controls your app draws

A lever on a cockpit's dash or a health gauge down a suit's spine is a mesh in your world, drawn by your renderer. It
can still be a control of the page. Give an ordinary control a look by name:

```html
<style>
  @property --lit { syntax: "<number>"; inherits: false; initial-value: 0 }
  #throttle { appearance: host(brass-lever); transition: --lit 120ms }
  #throttle:hover, #throttle:focus-visible { --lit: 1 }
</style>
<input id="throttle" type="range" aria-label="Throttle">
```

An app that claims `brass-lever` draws it. Ruin lays the element out and paints nothing of it, nor of what's in it, and
keeps the rest: its value, hover, press and focus, the keys and the gamepad, its events and bindings, and what a screen
reader says. Where no app claims the look (in `ruin view`, say), Ruin draws the slider as any other and warns, naming the
look, so a page can be made and tried before its meshes are.

```rust
use ruin::document::{Button, LookChange, Pointing, User};

doc.claim_look("brass-lever");
// Each frame, after doc.update(..): only what changed, so nothing while the page is still.
for change in doc.take_look_changes() {
    match change {
        LookChange::Drawn(c) => {
            // c.look, c.value from 0 to 1, c.state (hovered, pressed, focused), c.shown when any of it is in view
            let lit = doc.custom_number(c.node, "--lit").unwrap_or(0.0); // part way through its transition
        }
        LookChange::Gone(node) => {} // take its mesh away
        _ => {}
    }
}
// Your own ray cast found the lever's mesh, 70% along its swing.
doc.point_on(User::FIRST, Some(lever), (0.7, 0.5), Pointing::Press(Button::Primary));
```

Any element can have a look: a button, a checkbox, a gauge that only shows something (an element with
`role="meter"` and an `aria-valuenow`), or an element with a `Behavior` of its own, which gets both fractions. The value stays the page's: draw what the
page says rather than where the pointer is, and a disabled lever, a key press and a value your game sets all look right.

- **What the pointer is on is yours to find.** `point_on` hovers, presses, focuses, drags and clicks the element it
  names as the mouse would, with the same events and `Response`. A press holds the control until its release: while it's
  held, keep sending moves for the control that's held, wherever the ray goes. A hidden control takes nothing, nor does one
  behind an open dialog (`aria-modal="true"`).
- **`ControlTrack` turns a ray into a fraction.** `Line` is a fader, `Arc` a lever or dial about its hinge, and `Pad` a
  flat face with two. Give it the path of the handle in your own units and axes and the ray, and `at` says how far along
  the path is nearest the ray; `point` is where the handle is at a fraction. If your hit already says (a UV coordinate,
  a bone's angle), pass that instead.
- **Say where it's seen** with `place_control`, in page pixels, whenever the camera or the control moves. The arrow keys
  and the gamepad then go to it by where the player sees it, a box anchored to it (`position-anchor`) sits beside it, and a
  screen reader's outline is around it.
- The control still has a box in the page's layout, even one nobody sees. `shown` is `None` when it's scrolled out or
  hidden; one that's partly scrolled out is yours to clip or hide.

From C, see [engines.md](engines.md#controls-the-engine-draws).

On the GPU, with your own wgpu device and a non-sRGB target. The device is wgpu 31's with the feature `wgpu`, or wgpu
30's with `wgpu-30` in its place (with both on, by any crate in the build, it's 31's); `ruin::gpu::wgpu` is the one in use:

```rust
use ruin::gpu::{Renderer, wgpu};
use ruin::{Document, Viewport};

let mut renderer = Renderer::new(&device, wgpu::TextureFormat::Bgra8Unorm); // once: it compiles the shaders

// Each frame, for a page 1280 by 720 CSS pixels at 2 device pixels each:
let viewport = Viewport { width: 1280.0, height: 720.0, auto_height: false };
doc.set_time(seconds); // animations and transitions go by it
if renderer.update(&device, &queue, &mut doc, viewport, 2.0) {
    let mut encoder = device.create_command_encoder(&Default::default());
    renderer.render(&mut encoder, &target_view); // the target is 2560 by 1440
    queue.submit([encoder.finish()]);
}
```

`Renderer::update` updates the page (don't call `Document::update` too) and uploads only what changed. It returns whether
the page looks different, so a frame where nothing moved needs no drawing, unless the target is new or something else drew
over it. For a target that isn't the page's size, or a page scrolled as a whole, say what it shows with
`renderer.set_view((width, height), (0.0, scroll_y))`: one small write.

To take the steps apart, as when several renderers show one page, keep a `ScaledList`. It follows the page's `Damage` and
says what each renderer is to do:

```rust
use ruin::ListChange;

let mut list = ruin::ScaledList::new(); // kept from frame to frame

let damage = doc.update(viewport);
let (frame, engine) = doc.current_with_engine().unwrap(); // there's a frame after an update
match list.update(&frame.display_list, &damage, 2.0) {
    ListChange::Time(seconds) => renderer.set_time(seconds), // nothing changed but the clock
    ListChange::Patch(list, ranges) => { renderer.patch(&device, &queue, list, ranges, engine); }
    ListChange::Splice(list, edit) => { renderer.splice(&device, &queue, list, edit, engine); }
    ListChange::Full(list) => renderer.prepare(&device, &queue, list, engine),
}
doc.give_back_damage(damage); // its memory is used again
```

Colors blend in sRGB, as in a browser. To blend in linear light instead, as most engines blend a scene, make the
renderer with `Renderer::with_blend(&device, format, Blend::Linear)`, for an sRGB format or a float one that holds
linear light. It can then draw straight into a scene's texture. What's see-through and light text come out lighter than
in a browser; solid colors, gradients, blend modes and the filters that change colors are the same. A backdrop color
you clear to and what you draw into a canvas are linear light too. `Renderer::with_blend_in_background` compiles its
shaders on another thread, as `Renderer::new_in_background` does. On the CPU, `ruin::paint::cpu::render_blended`
draws the same.

When you make the wgpu device yourself, ask for the features `ruin::gpu::wanted_features(&adapter)` gives and the limits
`ruin::gpu::wanted_limits(&adapter)` gives, or at least as much. Ruin then binds many pictures at once where the GPU can,
so a page with thousands of them takes a few draws. Without them each picture is a draw of its own, which looks the same.

A Windows PC without a graphics driver still has an adapter: WARP, the CPU standing in for a GPU. The shader compiler of the
one in Windows crashes on most of Ruin's pages, which ends the program, so ask before you make a renderer, and draw on the
CPU there. Ruin's own window does this by itself, and `ruin::gpu::headless_device` returns `None`:

```rust
if ruin::gpu::is_cpu_adapter(&adapter.get_info()) {
    // Draw with `ruin::paint::cpu::Renderer` instead.
}
```

Microsoft ships a newer WARP apart from Windows, which draws every page. Ruin's CPU renderer is the simpler way: it needs
no file, starts sooner, and draws most pages faster. A program that has to draw with the GPU renderer on such a PC, for a
scene of its own around the page, say, can bring that WARP along. Turn on `precompiled` too (below), as it takes much longer
to start when the shaders are compiled there:

1. Get the NuGet package [`Microsoft.Direct3D.WARP`](https://www.nuget.org/packages/Microsoft.Direct3D.WARP), 1.0.23 or
   newer. Its license says what you may do with it and what your own license has to say: read it before you ship the file.
2. Put `d3d10warp.dll` from its `build/native/bin/x64` (or `arm64`, as your program is) in a folder `WARP` beside your
   program's `.exe`, not in the `.exe`'s own folder.

`ruin::gpu::headless_device` and Ruin's own window load it from there, and the environment variable `RUIN_WARP` can name
another by its full path. The window still draws with the CPU renderer unless you ask for `Renderer::Gpu`. A program that
makes the wgpu instance itself loads the file first, by its full path, with Windows' `LoadLibraryExW`: Direct3D takes the
one that's loaded over its own. `adapter.get_info().driver` says which it is: `1.0.23.0` is Microsoft's package, and
`10.0` and up is Windows' own.

WARP 1.0.21 to 1.0.23 drops the device at a fragment shader that returns inside an `if` where depth is tested, if FXC,
wgpu's default, compiled it. Ruin's shaders don't; give your scene's one `return` at its end, or compile them with DXC.

On Direct3D 12, Ruin's shaders can be compiled as your program builds instead of as it starts:

```sh
cargo add ruin --features wgpu,precompiled         # those that blend in sRGB
cargo add ruin --features wgpu,precompiled-linear  # and those for Blend::Linear
```

A first launch then waits only for the graphics driver. The shaders of 3D views aren't among them yet. Make the device with
the features `ruin::gpu::wanted_features(&adapter)` gives, as Ruin's window does. The build needs Microsoft's DXC, which
comes with the Windows SDK (`RUIN_DXC` names another); without it, a warning says so and the shaders are compiled as
the program starts. The features change nothing on Vulkan, which wgpu takes first on Windows where there is one, nor on Metal
and the web.

A `<canvas>` is where your engine draws: a game view, a forward-rendered model, video. Ruin draws what's under
it, calls you to record your own passes (your pipelines, your depth buffer) into its box, then draws what's over
it, such as a HUD:

```rust
renderer.render_with(&mut encoder, &target_view, |draw, encoder| {
    // draw.node is the canvas; draw.target, draw.rect (viewport) and draw.scissor say where to draw.
    let mut pass = encoder.begin_render_pass(/* draw.target, LoadOp::Load */);
    pass.set_viewport(draw.rect[0], draw.rect[1], draw.rect[2], draw.rect[3], 0.0, 1.0);
    pass.set_scissor_rect(draw.scissor[0], draw.scissor[1], draw.scissor[2], draw.scissor[3]);
    // ... your scene
});
```

A rectangular canvas is drawn straight into the target; a rounded one, or one inside a rounded clip or an
element's `opacity`, is drawn into a texture that Ruin composites with antialiased corners. See
[`engine_canvas.rs`](../crates/ruin/examples/gpu/engine_canvas.rs), and the game HUD sample, whose world (sky,
stars, floor, the boss, embers) is one full-screen pass of the game's own shader in a canvas under the HUD
([`hud_world.rs`](../examples/rust/hud_world.rs), with the same pixels drawn on the CPU where there's no GPU). A
`ruin::window` draws the canvases given in `Options::canvases`.

The host chooses which thread owns the `Document` (parsing, input, style, layout and paint). It can share the game
thread, use a dedicated UI thread, or run as an exclusively scheduled task. Rendering can share its thread or
run separately. A dedicated UI owner keeps layout off the game thread; keeping the document on the game thread
includes layout in the game's frame budget. See the [threading models and SVG diagrams](design.md#threads),
including worker pools and the C API's current handoff restrictions. With a separate renderer, after each update the
document's thread records a `FrameDelta`: the commands that changed and the fonts the text engine gained, copied out.
The renderer's thread applies it to its `Mirror` (its own copy of the list and of the glyph outlines) and uploads
what changed, while the document goes on to the next frame. Both sides cost what changed, not the page's size, and
two deltas passed back and forth reuse their buffers:

```rust
// The document's thread:
let damage = doc.update(viewport);
let mut delta = spare.recv()?; // a delta the renderer is done with
doc.record_delta(&damage, scale, &mut delta);
frames.send(delta)?;

// The renderer's thread:
let delta = frames.recv()?;
mirror.apply(&delta);
if delta.is_full() || !renderer.patch(&device, &queue, &mirror.list, delta.ranges(), &mut mirror.glyphs) {
    renderer.prepare(&device, &queue, &mirror.list, &mut mirror.glyphs);
}
renderer.set_time(delta.time());
spare.send(delta)?;
```

`Document`, `DisplayList`, `Renderer` and the CPU renderer are all `Send`, and a renderer takes its glyph outlines
from anything that is a `GlyphSource`: the document's `TextEngine` on one thread, a `Glyphs` of its own on another.
`ruin::window` (behind `ruin view`) is this pipeline, working: the window's thread passes input to the page's
thread, which sends a delta each frame, empty when nothing changed. Deltas come back
only after a present, so the page records frames as fast as the display shows them and no faster.

An engine with a renderer of its own (a console's, Unreal's, a custom one on Vulkan or D3D12) draws Ruin with
`ruin::render`, the core under the wgpu renderer, with no GPU API attached. A `RenderCore` turns display lists
into draw data and patches it as they change; a backend owns nine buffers, an atlas texture array, an atlas texture of small
images, a texture for each bigger one and a texture per layer, and after each call copies what the core lists, then replays its passes with one pipeline:

```rust
let mut core = ruin::render::RenderCore::new(max_texture_size);
core.set_atlas_budget(32 << 20); // glyph masks (and busy paths'): 64 MiB at most by default, 16 unless a frame needs more
core.prepare(&list, &mut glyphs); // or core.patch(&list, ranges, &mut glyphs)
for b in ruin::render::Buffer::ALL {
    my_gpu.ensure_buffer(b, core.capacity(b)); // a buffer that grows is written whole after
}
my_gpu.ensure_atlas(core.atlas_size(), core.atlas_layers()); // R8, an array of square layers; more layers keep the old
for w in core.atlas_writes() { my_gpu.copy_to_atlas(w.layer, w.x, w.y, w.width, w.height, w.pixels); }
if core.image_writes().next().is_some() { my_gpu.ensure_image_atlas(core.image_atlas_size()); } // RGBA8
for w in core.image_writes() { my_gpu.copy_to_image_atlas(w.x, w.y, w.width, w.height, w.pixels); }
for id in core.texture_drops() { my_gpu.free_picture(*id); } // once the GPU is done with it
for w in core.texture_writes() { my_gpu.make_picture(w.id, w.width, w.height, w.format, &w.bytes()); } // or your own, by w.key
for w in core.writes() { my_gpu.copy_to_buffer(w.buffer, w.offset, w.data); }
core.clear_writes();
for (i, pass) in core.passes().iter().enumerate().rev() {
    // Pass 0 is your target; each other pass draws into a texture of pass.size(), then is composited.
    my_gpu.replay(i, pass);
}
```

The shader is `ruin::render::SHADER`, in WGSL (naga or Tint translate it for other APIs), and the crate docs list
its bindings.

To see what a frame asks of the GPU without a GPU profiler, count it: `core.frame_stats()` (or
`renderer.core().frame_stats()` on wgpu) gives the render passes, draw calls and instances of what was prepared,
and the fragments each kind of instance shades, its quad as the vertex stage places it, clipped to its pass. It
also sums the fragment shader's loops (clip records tested, gradient stops read, blur taps) over the fragments
that run them, and prints as a table. `core.overdraw()` counts the fragments each pixel of the frame shades, in all
passes, and `heat_map()` colors them. `ruin render page.html --overdraw` writes that heat map instead of the page
and prints the counts:

```
ruin render hud.rs --size 1585x854 --overdraw -o hud-overdraw.png
```

To see why a frame costs what it does, capture it: `ruin::render::capture::FrameCapture::next_frame(&mut doc,
viewport, scale)` keeps the frame by value (its list, the elements it draws for, what the update did and why, every
draw in order with its clips and cost), draws it again on the CPU up to any draw, lists what shaded a pixel, and
finds what to change (`capture.findings()`). `capture.steps()` lists the frame in the order it paints, a step for each
thing drawn, with its element, bounds and cost, and `capture.replay_step(&step)` draws the page as it stood after one.
`ruin capture` prints a frame's costs and findings for a page or a saved capture, and the inspector's **Frame** section
shows them; see [inspection](inspector.md#why-a-frame-cost-what-it-did).

```
ruin capture hud.rs --size 1585x854 -o hud.ruincap
ruin capture hud.ruincap --pixel 400 300 --draw 12 --png draw12.png
ruin capture recording.ruincap --frame 212 --png frame212.png
```

The wgpu renderer (`crates/ruin/src/gpu`) is a backend over the same core: the model for one of your own.

Depend on `ruin` alone, with a module for each stage. Five crates are published beside it, which it brings in:
`ruin-css`, the markup and CSS readers, `ruin-layout`, layout, text and effects, and `ruin-paint`, display lists, the CPU renderer and images, apart so that Ruin compiles faster, `ruin-macros`, the `ui!`, `scene!` and
`css!` macros, which check what they're given with those readers as your code compiles, and `ruin-precompiled`, with the
feature `precompiled` alone.

| Module | Feature | |
|---|---|---|
| `ruin::dom` | | The node arena, the markup parser, diagnostics |
| `ruin::style` | | CSS tokens, values, selectors, sheets and the cascade |
| `ruin::jobs` | (`threads` for rayon) | Work split across threads: rayon by default, or your engine's job system |
| `ruin::text` | | Fonts, shaping and paragraph layout through Glyphux |
| `ruin::flow` | | Box layout: CSS block, flexbox and grid, grown from taffy (MIT) |
| `ruin::layout` | | Styles and text into boxes, laid out by `ruin::flow` |
| `ruin::image` | | Images: PNG, JPEG, GIF, WebP, ICO, QOI, BMP, TGA, DDS and KTX2 decoded, block-compressed textures included, with lazy mip levels |
| `ruin::paint` | | The display list and the CPU reference renderer |
| `ruin::render` | | The GPU renderer's core: draw data and one shader, for any GPU API |
| `ruin::document` | | `Document` and `Frame`: the whole pipeline, also at the crate's root |
| `ruin::gpu` | `wgpu`, or `wgpu-30` | The GPU renderer on wgpu (native and WebGPU): a thin backend over `ruin::render` |
| `ruin::im` | `im` | Immediate mode: the page built from Rust code every frame |
| `ruin::bind` | `bind` | Data binding: text, classes and attributes that follow values in Rust |
| `ruin::script` | `script` | Script blocks in any language, run by runtimes the host registers, reloaded live |
| `ruin::components` | `components` | The markup and default theme of buttons, sliders, windows and the rest |
| `ruin::widgets` | `widgets` | Retained widgets that follow values in Rust, with bubbling events and the `ui!` macro |
| `ruin::reflector` | `reflector` | The inspector: a page's outline, element details and problems, as data and as a panel |
| `ruin::fx` | | Vector effects: lines, arcs, discs and rectangles as GPU instances, with glow and light, lightning, and the effects pages name in CSS |
| `ruin::winit` | `winit` | A page in a [winit window of your own](#a-winit-window-of-your-own): its input, cursor and input method |
| `ruin::window` | `window`, or `window-software` without the GPU; `linux-console-kms` for Linux [without a desktop](#on-linux-without-a-desktop) | A window for a page: GPU or native CPU rendering, reloaded live |
| `ruin::surface` | `surface` | A page drawn on the CPU into a [window something else made](#a-window-something-else-made), by its raw handle |
| `ruin::terminal` | `terminal` | A page [in a terminal](#in-a-terminal): characters, or pixels where it shows images |
| `ruin::cast` | `cast` | A live page [shown somewhere else](cast.md): in OBS, a browser, or another Ruin over a network |
| `ruin::screen` | `screen` | How dense a screen is, from its own report of its size (a monitor's EDID, the display's size): for `ruin::window` and the C API |
| `ruin::epaper` | | A page's picture in the inks of an [electronic paper](#electronic-paper) panel, and how to refresh it |
| `ruin::remote` | `remote` | The inspector for a page that runs [somewhere else](inspector.md#a-page-on-another-device): a phone, a headset, another program |
| `ruin::test` | | A page tested as its users use it: controls found by role and name, clicked and typed into, with no window or GPU |

Not published, in the same repository:
`ruin-web`, the playground's renderer for the browser, `ruin-capi`, Ruin's C API (documents, input and the
render core behind a C ABI, with the generated `include/ruin.h`), `ruin-app`, a small API for apps in
[Python](python.md) and other languages, and `ruin-emoji`, the color emoji font the engine integrations have built in.

## Embedding from C

A C or C++ program uses Ruin the way it would use Dear ImGui: link one library, call it every frame, and draw
what it hands back with your own GPU code. Build the static library with `cargo build -p ruin-capi --release`,
then link `target/release/libruin_capi.a` (`ruin_capi.lib` on Windows) and include
[`crates/ruin-capi/include/ruin.h`](../crates/ruin-capi/include/ruin.h). For a program that loads a shared library,
`cargo library` makes one: `target/release/ruin_capi.dll`, `libruin_capi.so` or `libruin_capi.dylib`. It's faster than the
one that `cargo build --release` makes, and on Linux 7% smaller. With `--no-default-features --features api` the library starts no threads, asks the
system nothing about its screens and has no formulas: add back what you want of `threads`, `screen` and `math`. The header is
the same either way. [Ruin on a console](consoles.md) says what such a library needs of the platform under it. To leave out functions too, such as immediate mode, and get a header and wrappers with only
what's left, use [`cargo xtask wrappers`](wrappers.md).

```c
#include "ruin.h"

RuinDocument *doc = ruin_document_from_html(ruin_str(html));
RuinCore *core = ruin_core_new(8192); // your GPU's largest texture

for (;;) {
    ruin_document_pointer_move(doc, mouse_x, mouse_y); // and down, up, wheel, key, text
    ruin_document_update(doc, width, height, scale);   // returns what changed
    ruin_core_update(core, doc);                       // only the work that change needs
    my_backend_draw(core);
}
```

Text goes in and comes out as a `RuinStr`, a pointer to UTF-8 and its length in bytes, so part of a longer string will do
and it needs no NUL byte at its end. In C, `RUIN_STR("score")` makes one of a literal and `ruin_str(text)` one of a C
string. In C++, a function that takes text also takes a literal, a `std::string` or a `std::string_view` as it is:

```cpp
std::string html = read_page();
RuinDocument *doc = ruin_document_from_html(html);
RuinNode title = ruin_document_element(doc, "title");
```

Ruin copies what it keeps. The function that returns text says how long it's valid. Go by its `len`: an empty one may have a
null `ptr`.

### Elements in C++

From C++17, [`ruin_element.hpp`](../crates/ruin-capi/include/ruin_element.hpp) makes an element of a page a value with
everything on it. It's one header over `ruin.h`, and needs neither exceptions nor RTTI:

```cpp
#include "ruin_element.hpp"

ruin::Element shop = ruin::element(doc, "shop");
for (ruin::Element row : shop.children()) log(row.text());
ruin::Element potion = shop.add_element("li", {{"class", "row"}});
potion.set_text("Potion");
if (potion.set_class("new", true)) play_sound();   // it wasn't new before
ruin::Element pressed(doc, event.node);            // of an event's number
```

- **A setter returns whether it changed anything.**
- **What fails says why,** to `ruin::on_failure`, and gives an empty value: ``no element has the id `sohp` ``. It prints until you set
  it to your own log: `ruin::on_failure = [](const std::string &why) { my_log(why); };`.
- **For an element that may not be there,** `ruin::find(doc, "tip")` says nothing: `if (ruin::Element tip = ruin::find(doc, "tip"))`.
  `exists()` is `false` for one that was removed, too.
- **It's a `RuinNode` wherever one is needed,** so every C function takes it. It's a page and a number: copy it freely.
- **To keep one, keep its name:** `static const ruin::ElementRef play = ruin::ElementRef::id("play")`, then
  `play.in(doc).set_text("Resume")`. It finds the element again after the page was loaded again, where an `Element` is gone.
  [An element by its name](#an-element-by-its-name)
- **Text comes back as a `std::string`** of your own, and as a `std::optional` where there may be none, such as `attribute("title")`.

[`examples/c/element.cpp`](../examples/c/element.cpp) is a whole program.

### Files and drawing

A page made of a string opens no files. Supply component files (`RUIN_FILE_COMPONENTS`) before binding.
Ask for the templates, style sheets, animations, images and fonts the page names, and hand over
each from wherever your game keeps them, or say that it hasn't got it, which becomes one of the page's diagnostics:

```c
RuinStr name;
for (uint32_t kind; (kind = ruin_document_wanted_file(doc, &name)) != RUIN_FILE_NONE;) {
    Bytes b = my_archive_read(name.ptr, name.len);
    if (b.data) ruin_document_load_file(doc, kind, name, b.data, b.len);
    else ruin_document_file_failed(doc, kind, name, RUIN_STR("not in the archive"));
}
```

[`examples/c/first.c`](../examples/c/first.c) is the smallest whole program: a page and its files from memory, drawn on
the CPU and checked. Run it first on a platform that's new to you.

`my_backend_draw` is yours, and it's short:

1. Grow nine buffers to `ruin_core_capacity` and an R8 atlas texture array to `ruin_core_atlas_layers` layers of
   `ruin_core_atlas_size`, copying the layers it had, and, once a page draws an icon, an RGBA8 image atlas to
   `ruin_core_image_atlas_size`. Free the bigger pictures' textures in `ruin_core_texture_drops`, and make those in
   `ruin_core_texture_writes`.
2. Copy `ruin_core_atlas_writes`, `ruin_core_image_writes` and `ruin_core_writes`, then call
   `ruin_core_clear_writes`.
3. Make a texture for each of `ruin_core_targets`.
4. Draw each target's passes (`ruin_core_pass`, `ruin_core_pass_items`) with one pipeline running
   `ruin_shader_wgsl`. Translate the shader with naga or Tint if your API doesn't take WGSL. With
   `ruin_core_pass_items_trimmed` instead, an instance mostly under opaque panels drawn after it comes as
   `RUIN_ITEM_TRIMMED` items, drawn scissored to the rectangles of it that show (`ruin_core_pass_trims`): a
   page's background between its panels is drawn there only. One pipeline is the least code; one for each of the
   shader's smaller fragment functions draws and compiles faster, with `ruin_core_runs` saying which instances each
   draws.

The header spells out every record, binding and step, and asserts each record's size on both sides.
[`examples/c/backend.h`](../examples/c/backend.h) is a complete backend in plain C. It draws on the CPU, with each step
commented with what a GPU backend does there, and CI checks every frame it draws against Ruin's CPU renderer.

A 3D view ([3D views](#3d-views)) is drawn from C a frame at a time: `ruin_view3d_set_camera` (a `height` above 0 makes it orthographic), then
`ruin_view3d_begin`, shapes (`ruin_view3d_segment`, `_polyline`, `_round` for rings, arcs, discs and sectors,
`_grid`, `_arrow`, `_sphere`, `_capsule`, `_block`, `_text`) each in the last `ruin_view3d_style`, `ruin_view3d_light` and
`ruin_view3d_hidden_lines`, and `ruin_view3d_end`. `ruin_view3d_fit` has the camera keep a ball, a box, a scene
node or all that's drawn in view (`ruin_view3d_fit_points` a list of points), and `ruin_view3d_camera` reads back
where that put it. `ruin_view3d_pick` says what a
click hit, and `ruin_view3d_pin` keeps a label on a scene point. A scene is built with `ruin_scene_add` (a
`RuinShape3d`, in a parent or at the top), changed with `ruin_scene_set_transform`, `_set_property` (as CSS
writes it, or as an override), `_set_material`, `_use_material`, `_set_name`, `_set_class`, `_move` and
`_remove`, and asked with `ruin_scene_find`, `ruin_scene_pick` and `ruin_scene_pin`. `ruin_scene_load` reads one from
markup.

<a id="gizmos-from-c"></a>[Gizmos and handles](#gizmos-and-handles) are drawn in a frame of their own: `ruin_gizmos_begin` and `ruin_gizmos_end` take the
place of `ruin_view3d_begin` and `ruin_view3d_end`, and the other `ruin_view3d_*` shapes go between them as before.

```c
RuinGizmos *gizmos = ruin_gizmos_new();                       // one for each view, kept
RuinTransformGizmo tool = {0};                                // all zeros moves, in the world's axes
tool.tool = RUIN_GIZMO_TOOL_ROTATE;

// Each frame, once the page is laid out:
RuinGizmoInput input;
ruin_document_gizmo_input(doc, stage, 1, &input);             // or fill it in, over a viewport of your own
ruin_gizmos_begin(gizmos, doc, stage, &input);
draw_level(doc);
RuinEdit edit = ruin_gizmos_transforms(gizmos, 1, &crate, 1, &tool);
if (edit.phase == RUIN_EDIT_ENDED) {                          // once a drag, not each frame
    size_t count;
    push_undo(ruin_gizmos_before(gizmos, &count)[0], crate);
}
ruin_gizmos_end(gizmos);
```

The value is changed in place while it's dragged. `edit.change` is `RUIN_CHANGED` when this frame changed it, and
`RUIN_CHANGE_FAILED`, with the reason in `ruin_last_error`, when an argument was bad. `ruin_gizmos_axis`, `_plane`, `_point`, `_ring`,
`_radius` and `_bounds` are the handles for gizmos of your own; their style may be null, and so may the last argument, which gets
the value from before the drag. `ruin_gizmos_bounds_by` has a box's corners, `ruin_gizmos_cylinder`, `_capsule` and `_cut_cone` shape a
`RuinRod3d`, and a style's `locked` is `RUIN_LOCKED_` values or'ed together. `ruin_gizmos_marquee` drags a rectangle, and `ruin_gizmos_marquee_holds` and `_touches` say what's in it.
`ruin_gizmos_busy`, `_hovered` and `_cancel` are for the rest of the editor. Transforms are in Ruin's axes, right-handed with y up:
an engine with others converts its own on the way in and back.

`ruin_gizmos_prism` shapes [a perimeter volume](#perimeter-volumes) in an array of the host's, which has room for the corners that are added:

```c
RuinVec3 points[64] = {{0, 0, 0}, {4, 0, 0}, {4, 0, 3}, {0, 0, 3}};
size_t count = 4;
float height = 2;
RuinPrismGizmo shape = {.off = RUIN_PRISM_NO_BOTTOM};         // zeros have every handle

edit = ruin_gizmos_prism(gizmos, 9, place, points, &count, 64, up, &height, &shape);
if (edit.phase == RUIN_EDIT_ENDED) {
    size_t had;
    float stood;
    const RuinVec3 *before = ruin_gizmos_prism_before(gizmos, &had, &stood);
}
```

`ruin_gizmos_picked_corner` is the corner for a Delete key, and `ruin_outline_crosses` says whether an outline crosses itself.

The orbit camera and [the visualizers](#showing-what-cant-be-seen) are there as well. `ruin_document_orbit3d` moves a `RuinOrbit3d` of the host's
by the input, and each picture is a `ruin_view3d_*` call, with the struct its handles in `ruin_gizmos_*` change:

```c
RuinLightCone3d lamp = {.at = {0, 4, 0}, .way = {0, -1, 0}, .range = 6, .angle_deg = 50, .inner_deg = 20};
RuinColorScale heat = {.from = 20, .to = 90};                 // the rest zeros: the colors of hot metal

ruin_view3d_light_cone(doc, lamp);
ruin_gizmos_light_cone(gizmos, 7, &lamp, NULL, &before);
ruin_view3d_slice(doc, cut, &heat, temperature_at, world);    // asks `temperature_at` for each point of the cut
ruin_color_scale_colors(&heat, celsius, count, colors);       // a mesh's colors, for `ruin_mesh3d_new`
```

What takes a while to work out is made once: `ruin_shells3d_model` and `ruin_terrain3d_model` make a model, and
`ruin_mesh3d_shell`, `ruin_mesh3d_tube` and `ruin_stream3d_mesh` a mesh.

```c
float shares[] = {0.5f, 0.9f};
RuinModel3d *where = ruin_shells3d_model(hits, hit_count, shares, 2, 0, NULL);
RuinTerrain3d land = {.min_x = -32, .min_z = -24, .max_x = 32, .max_z = 24, .heights = heights, .points_x = 257, .points_z = 193,
                      .water = 1.5f, .wet = true, .lines = 1};
RuinModel3d *hills = ruin_terrain3d_model(&land);
```

What doesn't change is kept, as in Rust. `ruin_mesh3d_new` takes triangles, `ruin_model3d_begin` and
`ruin_model3d_end` record shapes as a model, and `ruin_voxels_new`, `_write`, `_dig`, `_build` and `_smooth` keep ground
that can be dug, where `ruin_voxels_hit` says a ray from `ruin_view3d_ray` lands. A frame draws them with
`ruin_view3d_mesh`, `_model` and `_voxels`, placed by a `RuinTransform3d`, and a scene with `ruin_scene_add_mesh` and
`_add_model`. Each is a handle of its own, freed by its own function; what draws one keeps it.
[`examples/c/world.c`](../examples/c/world.c) is a village made this way, with ground to dig.

A backend is given a 3D view as a picture, drawn on the CPU, unless it asks to draw views itself with
`ruin_core_set_draws_3d`. Then `ruin_core_passes3d` lists the views to draw, with the buffers to write and the draws to make, and
a camera that moves sends its uniforms alone. The header has the steps under "3D views on the backend's GPU", and
[`examples/backend3d`](../examples/backend3d/README.md) follows them.

A host's own controls work from C as they do from Rust: `ruin_document_emit` raises an event of its own
(`RUIN_EVENT_CUSTOM`, its `name` and its detail in `text`), `ruin_document_set_custom_state` turns on what
`:state()` matches, `ruin_document_register_property` registers a custom property as `@property` does, and
`ruin_document_custom_property` reads an element's computed one back after an update, which is how a host's
own drawing takes its colors and sizes from the page's CSS. `ruin_document_define_element` defines an element from a
template and a style sheet; with `RUIN_DEFINE_CAPTURE` a press on it is its own, so the host works it from
`RUIN_EVENT_PRESS`, `_DRAG` and `_RELEASE` with `ruin_document_fraction_in`, and `RUIN_DEFINE_FOCUSABLE` puts it in
the Tab order. The host reads the gamepad itself, so while such a control has the focus and aims by a stick, it
keeps that stick's axes (and the buttons it uses) to itself rather than passing them on.

No call unwinds into C: a panic returns `RUIN_ERROR_PANIC`, and `ruin_last_error` says why. Check
`ruin_abi_version()` against `RUIN_ABI_VERSION` at startup.

The header is generated from the crate's Rust sources by `cargo run -p ruin-capi-gen`, and CI fails when the
committed copy is stale. The same run writes its bindings for C# ([csharp.md](csharp.md)), Lua
([lua.md](lua.md)) and Swift ([swift.md](swift.md)), and a description of it in JSON to make a wrapper for any other language from
([other-languages.md](other-languages.md)).

## Conformance

**The standards' own tests.** What's right comes from the web's standards, and browser makers share one set of tests for
them, [web-platform-tests](https://github.com/web-platform-tests/wpt). Most of its CSS tests are
two pages that the specification says must look the same (or must not), the second written with simpler features. Those
that need no JavaScript, about 21,000, run in Ruin:

```sh
git clone --filter=blob:none --no-checkout https://github.com/web-platform-tests/wpt ../wpt
git -C ../wpt sparse-checkout set css fonts images common support
git -C ../wpt checkout "$(cat conform/wpt/revision.txt)"
cargo run -p ruin-conform --release -- --wpt ../wpt                            # how many pass, by directory
cargo run -p ruin-conform --release -- --wpt ../wpt --filter css-flexbox --images   # some, with their pictures
```

It draws both pages with the CPU and compares every pixel, as far as the test itself allows a difference. `near` counts
those off by no more than 5 of 255 in any channel. `target/wpt/wpt.json` has each test's outcome and the warnings Ruin
gave, which tell a feature it says it hasn't got from a mistake. To see whether browsers pass a test, look it up on
[wpt.fyi](https://wpt.fyi). [`wpt/passing.txt`](../conform/wpt/passing.txt) lists those that pass: the nightly run fails
when one stops, and `--bless` lists the ones that pass now. A few pass for the wrong reason, as when neither page shows
what Ruin lacks: when a change to something else makes such a one fail, `--bless` is right.

Pages runs them again each time `main` changes, for the README's badge and the
[results by part of CSS](https://azazel-labs.github.io/Ruin/conform/#standards) on the site. For a page like that of your
own, give the layout pages' report the counts of a whole run:

```sh
cargo run -p ruin-conform --release -- --standard target/wpt/standard.json
```

**Layout pages.** [`conform/`](../conform) also holds 1,717 test pages from Taffy's fixtures and 10 of Ruin's own: block, flexbox, grid,
floats and more, each in four variants (border-box or content-box, left-to-right or right-to-left), 6,900 cases in
all. They come with the boxes a browser (Chrome) measured, and Ruin compares the border box of every element with those,
to the pixel; Ruin's own, listed in `conform/taffy/own.txt`, `python scripts/measure-fixtures.py` measures in Chrome. They
take seconds, so every push runs them, and the pages in `conform/lines/`, about lines of text, with `cargo test`:

```sh
cargo run -p ruin-conform --release              # tables by group and variant, and what blocks the most cases
cargo run -p ruin-conform --release -- --fails   # every case that doesn't match
```

It writes `target/conform/index.html`, a page to browse the results in: pass rates by group and variant, the
warnings on the most failing cases, a searchable [CSS compatibility inventory](../conform/compatibility/README.md),
and each case with the expected boxes drawn over Ruin's. The inventory includes missing and excluded properties,
accepted value subsets, selectors, at-rules, functions, descriptors and grammar definitions from a pinned W3C
Webref snapshot, plus separate Ruin additions and behavior differences. The fixture pass rate measures layout
boxes only, not overall CSS compatibility. CI runs it with the tables in the run's summary and the page as an artifact.
The formulas in [`conform/math/`](../conform/math) are Ruin's own pages, one for each thing MathML lays out, which
`node scripts/measure-math.mjs` has Chrome lay out in the font Ruin sets formulas in. Some never pass, as Chrome
differs there from MathML Core (see Math in design.md's Status), and boxes may be 0.7px out, as Chrome rounds
letters' ink to whole pixels of the screen.
[`conform/passing.txt`](../conform/passing.txt) lists the cases that pass, and `cargo test` fails when one stops
passing; `--bless` lists the ones that pass now.

**Code.** The code editor colors code with VS Code's own grammars and themes, so VS Code's own tests check it: samples of
its languages, and the scopes and colors each character should have in ten themes. None of them is in this repository. With
a checkout of VS Code at [`conform/code/revision.txt`](../conform/code/revision.txt), this compares them, and the nightly
fails when one differs:

```sh
cargo run -p ruin-conform --release -- --code ../vscode           # how many are the same
cargo run -p ruin-conform --release -- --code ../vscode --fails   # the first difference in each that isn't
```

What the editor's commands do is compared with the editor in VS Code itself, Monaco. `record.mjs` opens it in Chrome,
presses keys at random (typing, moving, deleting, pasting, comments, sorting lines, several cursors, undo) and writes down
the text and the cursors after each. [`conform/code/monaco/keys.json`](../conform/code/monaco/keys.json) is 120 such recordings, which a test
of `ruin`'s presses in Ruin's editor; this makes more, from the `monaco-editor` package on npm, unpacked. The test says
where Ruin differs on purpose: mostly where VS Code leaves one cursor behind as another changes the text above it. In a few of a thousand new
recordings the list of suggestions is open in one of the two and not in the other.

```sh
node conform/code/monaco/record.mjs ../monaco-editor target/keys.json --seed 7 --cases 400
RUIN_MONACO=$PWD/target/keys.json cargo test -p ruin --features code-editor --test code_monaco
```

With `--what view` it scrolls Monaco at random instead, and writes down the lines that stay at the top and what the minimap
has, which two tests in `ruin` compare ([`view.json`](../conform/code/monaco/view.json), or the file that `RUIN_MONACO_VIEW`
names).

**Lottie.** [`conform/lottie/`](../conform/lottie) holds small Lottie files written for the suite, each about one
feature ([`cases.txt`](../conform/lottie/cases.txt) lists them with the frames compared and what they cover).
[ThorVG 1.1.4](https://github.com/thorvg/thorvg/releases/tag/v1.1.4) drew each at those frames, at twice its size,
into `reference/`; Ruin's CPU renderer draws them the same way and compares every pixel. A pixel counts as
different only when it's off by more than a little and outside the range of the reference's pixels around it, so
edges antialiased differently don't count; each case allows a share of differing pixels, usually half a percent:

```sh
cargo run -p ruin-conform --release -- --lottie                        # the table: each case, how much differs
cargo run -p ruin-conform --release -- --lottie --report target/lottie # and the reference, Ruin and the
                                                                        # differences of each, one above the other
```

The reference renderer is [`conform/lottie/thorvg`](../conform/lottie/thorvg/main.cpp), a Meson project building
the same pinned ThorVG release as the benchmark's. CI builds it, draws every case again, checks its drawings still
match `reference/` (`--references <dir>`) and runs the comparison, with the table in the run's summary and the
report as an artifact. To add a case, put its file in `cases/` and a line in `cases.txt`, draw it with ThorVG
(`ruin-thorvg-lottie conform/lottie <dir> --font Inter=crates/ruin/fonts/InterVariable.ttf`) and import the
drawings with `--bless-references <dir>`. [`lottie/passing.txt`](../conform/lottie/passing.txt) lists the cases
Ruin draws like ThorVG, and `cargo test` fails when one stops; `--lottie --bless` lists the ones that pass now.
Known differences, where Ruin draws differently on purpose, have `known` for their tolerance: they're drawn and
reported, but neither pass nor fail. They are an inverted mask whose opacity fades (Ruin fades what's outside the
hole, as the spec's Mask section has it; ThorVG fades the hole) and a turning image layer (ThorVG blurs its edges; Ruin keeps them
sharp). What ThorVG leaves out (twist, merge paths, mask feathering) has no case here; Ruin's own tests cover it.

The specification's [JSON schema](../conform/lottie/spec/lottie-1.0.1.schema.json) is in `conform/lottie/spec/`
(Community Specification License 1.0; see its [NOTICE](../conform/lottie/spec/NOTICE)). A test walks it and checks
every object type, property and enumeration value against what the reader knows, and prints the coverage per
section: `cargo test -p ruin-paint --lib coverage -- --nocapture`.

## Benchmarks

[`bench/`](../bench/README.md) builds the same scenes in Ruin, Dear ImGui and egui (an idle dashboard, hover, live
numbers, a theme switch, a resize, long lists scrolled, a start and a grid of animated spinners) and measures each frame's CPU time, with its upload to the GPU
done the same way for every library, its allocations and the bytes it hands the GPU. A start from nothing is held to a
33 ms budget for its first frame rather than raced: an app starts once, and every frame after counts. The numbers come from CI runners, losses included: the README has the latest, and the
[performance history](https://azazel-labs.github.io/Ruin/history/) every release on every runner.
