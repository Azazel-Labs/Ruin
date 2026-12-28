# Changelog

## 0.220.1

- The API docs are on [docs.rs](https://docs.rs/ruin) again. Those of 0.219.0 and 0.220.0 couldn't be built there.

## 0.220.0

**Show a live page in OBS, a browser or another program.** `ruin view page.html --cast` prints an address to add to OBS as
a browser source: the page is there as it runs, sharp at any size and transparent where it is. In an app it's
`ruin::cast::Host`, a line a frame (feature `cast`). Only the page's changes go over, and `data-cast="none"` keeps an
element to the player. The same stream feeds a Twitch extension or another Ruin over your own network, with clicks and
typing coming back if you let them ([guide](docs/cast.md)).

**CSS tables.** `<table>` and `display: table` lay rows out in columns as wide as what's in them needs, with captions,
`colspan` and `rowspan`, `table-layout: fixed`, `border-collapse`, `border-spacing`, `caption-side`, `empty-cells`,
`visibility: collapse` and the rest, as CSS says: 280 of web-platform-tests' 396 for tables pass. See
[tables](https://github.com/Azazel-Labs/Ruin/blob/main/docs/tables.md).

**Tables for screen readers.** A table in `Document::access_tree` says how many rows and columns it has, and each cell
which it's in and how many it covers, from the page or from `aria-rowindex`, `aria-colindex`, `aria-rowspan`,
`aria-colspan`, `aria-rowcount` and `aria-colcount`. A `th` beside data, or with `scope="row"`, is a row's header.

**Pages in the world, with depth.** Unreal's panels are drawn straight into the frame now, with no texture between. Their
text is as sharp as the screen from any distance and side, what a page lifts with `translateZ` stands off the panel, and
`Ghost` lets text show faintly through what hides it. `bDirect` or the console variable `ruin.DirectPanels` brings the
texture back.

**Pages in the world of Unity, Godot, Bevy and Lumina too.** `RuinPanel` in Unity (all three of its render pipelines) and
Bevy, `RuinPanel3D` in Godot and `FRuinWorldPanel` in Lumina stand a page in the scene, flat or curved, and the mouse,
fingers or a ray use it there. Lumina has [a sample](examples/lumina/README.md#a-page-in-a-world) of it, a brass orrery with
an almanac bent around it. With wgpu, `Renderer::render_in_world` draws any page into your scene the same way, other
renderers get the shader for it, and `WorldPanel`, or `ruin_world_trace` in C, finds the point of a page that a ray meets
([docs/world.md](docs/world.md)).

- Breaking: in Rust, `ruin::text::Line` gains `rtl`, whether its paragraph runs right to left: give it `false` where
  you build a `Line` yourself for left-to-right text.
- Breaking: `window::Options` gains `cast` when the feature `cast` is on. Code that writes out every field needs it,
  or `..Options::default()`.
- Breaking: an `img`, `svg`, `canvas` or `lottie` sits in its line of text by default, as in browsers, its bottom edge on the line's baseline, where it used to take a line of its own. So a picture alone in a block now leaves the room below the baseline under it, and pictures side by side share a line. A page that wants the old layout gives them `display: block`: `img, svg, canvas, lottie { display: block }`.
- Breaking: a `canvas` is as big as its `width` and `height` attributes say, 300 by 150 without them, and a size CSS gives one side keeps their proportions, as in browsers. It used to be 300 by 150 unless CSS sized it. A page that wants that back styles it `width: 300px; height: 150px`.
- Breaking: the C library built with `--no-default-features` (`ruin-capi`) leaves out more than `math`: `threads`,
  Ruin's own thread pool, and `screen`, with which `ruin_screen_density_for_window` measures a window's screen, are
  features now. Add `--features threads,screen` for the library that you had. A build with the default features is as
  it was.
- Breaking: `word-break: break-all` keeps punctuation with its letter, as CSS says: `(c)` and `d.` don't part, where any two characters did. For that, use `line-break: anywhere`.
- Breaking: in Rust, `TextSpacing` gains `chinese_or_japanese`, which comes from `lang`, and `Spacing` gains `ChineseOrJapanese`, which a `match` on every one of them needs an arm for. `RunSpacing` gains `breaking`: give it `Default::default()` where you build one yourself. `BreakWords::Letters` is gone: `breaking` with `WordBreaking::BreakAll` does it. `WordBreak` gains `KeepAll`, which a `match` on every one of them needs an arm for. `widest_word` takes the text's runs, and gives none for text partly from right to left; `WORD_BREAKS` is gone, as words break in more places than at spaces.
- Breaking: `PaintIndex::svg_shape_at` and `PaintIndex::box_shows` take the frame's `LayoutResult` after the display list, so they hit an svg's shapes and a box's `clip-path` and `mask` where they are drawn in a box that holds others too. Pass the `LayoutResult` the display list was painted from; `Document`'s own hit testing needs nothing.
- Breaking: `AccessNode` has a `table`: a table's size, or the row and column a cell is in. Code that builds an
  `AccessNode` itself needs `table: None`.
- Breaking: `Display`, `BorderStyle` and `Visibility` have a table's values (`Display::Table`, `BorderStyle::Hidden`,
  `Visibility::Collapse` and the rest), and `ComputedStyle` a `table_style`. A `match` on one of the three needs arms
  for them, or a `_`: a renderer never sees a `Hidden` border, and can take `Collapse` as `Hidden`. `Decl` has the
  table properties and `text-align` as a heading's (`Decl::BorderCollapse`, `Decl::TextAlignHeading` and the rest), so
  a `match` on it needs arms for those or a `_` too.
- Breaking: `Media` and `DisplayList` gain `in_world`, for a page drawn straight into a 3D scene, `ComputedStyle` and
  `AnimatedValues` gain `bend`, and `Persp` gains `depth`. Code that names every field of one needs it: `false`,
  `None` and `1.0`.
- Breaking: `Scene::drawn`, `placement_of`, `holder_eye` and `projection_layers` take `in_world` last. Pass the page's
  own `Media::in_world`, or `false`. `Decl`, `AnimatedValue` and `Animatable` gain `Bend`, for `-ruin-bend`, so a
  `match` on every one of them needs an arm for it. `Shading` gains `PlainGradients`, which only a page in a 3D scene
  draws with: draw it as `Gradients` elsewhere.
- [The film about Ruin](https://azazel-labs.github.io/Ruin/film/) has thirteen more scenes. Nine are on the finer
  points: which rule wins when two disagree, how text finds its letters, what see-through color does, how a finished
  picture waits for the screen, what the GPU keeps of a page and what a change sends it, how Arabic letters join,
  where an emoji comes from, how a page stands inside a game's world, and how it fades a button on four bytes a frame.
  Four visit the same button in parallel universes, drawn by Impeller, by Vello, and by a program that paints
  everything in every frame, and say why Ruin does it its way. It's twenty-four minutes now, with Ruin's name in the
  corner, and near the end the narrator finds out what the film is.
- Emoji work in Unreal, Unity, Godot, Bevy, Lumina and macroquad with nothing to set up: every page there has Google's
  Noto Color Emoji, with the emoji of Unicode 18. It adds 5 MB to a game, and each integration's README says how to
  leave it out. The font is under the SIL Open Font License, whose text goes with your game. The C library has it when
  built with `--features emoji`.
- Emoji on a page in the world are as sharp as the screen up close, up to 256 pixels tall, and don't shimmer far away
  or from the side. They used to be drawn at the size of the page's own text, however near the camera was.
- The C library builds without a thread pool or questions about the system's screens: `cargo build -p ruin-capi
  --release --no-default-features`. Ruin then starts no threads, a document given the engine's own workers
  (`ruin_jobs_new`) still uses them, and the header is the same.
- `word-break: keep-all` keeps Korean words whole, breaking lines at spaces only, and `line-break: strict`, `normal`
  and `loose` say how strictly Chinese and Japanese lines break around punctuation and small kana (`lang="ja"` or
  `lang="zh"` on the text lets more start a line). Both can change within a paragraph, as can `word-break: break-all`.
- `:root { -ruin-bend: y 40deg }` has a page bend the panel it's on, and it transitions and animates.
- Pages restyle faster: a rule whose selector has only an attribute, such as `[lang]` or `[hidden]`, is tested on
  elements that have that attribute, not on all of them.
- Text beside a box with a height of its own in a line of text (an inline block with `height` or `min-height`) stays lined up with it on a live page: when new text in the box wrapped onto another line, the text beside it stayed where it was.
- An absolutely positioned box in a line of text no longer ends the line: it goes where it is in the text unless its insets place it, under the line if it was a block, and an inline element with `position: relative` around it is its containing block, as in browsers.
- `position: relative` moves inline blocks, buttons and checkboxes in a line of text. It used to leave them where the line put them.
- A line too long for its box starts at its start edge whatever `text-align` says, as CSS says, so a centered or right-aligned line that overflows is no longer cut off at its start.
- A positioned inline block, button or checkbox in a line of text is drawn among the positioned boxes around it in tree order, as in browsers: over an absolutely positioned box before it, where it used to be drawn under it.
- A shape in an svg is hit where it is drawn when the svg shares its box with other boxes or text, and so is a box with a `clip-path` or `mask` there: the pointer used to find them as far off as that box was from the top-left of the page. `Document::drawn_rect` of a shape there is right too.
- A box that shrinks to fit (absolutely positioned, floated, an inline block, a flex item) is never narrower than its longest word, which may overflow the room it has, as CSS says: it used to be squeezed to the room, as narrow as nothing, its text spilling out of it. An absolutely positioned box in its text no longer squeezes it either.
- A line breaks between two pictures or inline blocks side by side when a box is measured at its narrowest, as it does when laid out, so a row of pictures in a flex item or a box that shrinks to fit wraps instead of overflowing.
- What waits for its `animation-delay` stays hidden when something else on the page changes size. Drawn on the GPU, a
  page whose animations had been running for a while could show, for one frame, everything still to come in it.
- When several inline elements in one text animate their background or border color, each one plays its own animation,
  on every line it's on. Before, those of one color all played on the first of them, and one that wrapped changed only
  on its first line.
- Text beside an inline block sits on the block's last line of text when the block has another inline block in its text, too. It sat on the last of those instead.
- Text beside an inline block that ends in a block with `overflow: hidden`, `auto` or `scroll` sits on that block's bottom edge, as the standard says, not on a line of text in it or on the inline block's own bottom edge.
- Text beside an `inline-flex` or `inline-grid` box with `overflow: hidden`, `auto` or `scroll` is lined up with the text in it, as the standard says. It sat on the bottom edge of the box, which is for an `inline-block` alone.
- Lines break by Unicode 18's rules, from 15's, and a box as narrow as its text goes (`min-content`, a flex item that
  shrinks) breaks wherever a line may: after a hyphen and between Chinese or Japanese characters, not only at spaces.
- Text beside a floated box moves with it on a live page: when what's in the float got longer or shorter, a line in a block of its own beside it stayed where it was.
- A Linux window reads the desktop's settings with a small D-Bus client of Ruin's own in place of `zbus`: 43 crates
  fewer to build, and about 1.7 MB less in a program. With the feature `access`, screen readers still bring `zbus` in.
- A live page draws what a freshly opened one does in more places where a box is sized by what's in it: table cells, inline tables, floats and flexible boxes in text, a box with `overflow` turned on or off, and boxes with a percent width or inset after the window changes width. Text or boxes there could stay at their old size or place until something else changed.
- Inline blocks and tables deep in each other's lines open in little time, whatever they're in: a flex or grid box, a table, a float. Each level could take twice as long as the one in it.
- A box with a height of its own that's as wide as its content, such as a float with `overflow: hidden`, is as wide as a canvas or picture in it whose height is a percentage of that height. It could be no width at all, and hide it.
- Text that changes to a number with a point, comma, colon or percent sign is measured without looking for places its
  line may break, as other plain words are.
- A picture or emoji inside something that animates from a small size, such as a card that pops in from `scale(0)`, is
  drawn sharp on the GPU. It could stay a flat square of its average color until the page was next built.
- The feature `threads` brings in rayon's pool alone (`rayon-core`), not all of rayon: two crates fewer to build. It's
  the same global pool as before, shared with an app that uses rayon.
- In a box with `transform-style: preserve-3d`, when one box loses its background or border as another gets one (the pointer going from row to row), the old one is gone at once and the rest stays in place. The old one could stay, and boxes after it could be drawn elsewhere until the page was next built.
- A screen reader no longer hears an element that is itself `hidden` or `display: none`.
- A table with `role="none"` takes its rows and cells out of the accessibility tree, and leaves what's in them.
- Tables in each other's cells take less work to lay out.
- An inline element that becomes `position: absolute` while the page is open is drawn, rather than gone until something
  else changes the page.
- `writing-mode`, `text-orientation` and `text-combine-upright` take effect when they change on an open page.
- A vertical box whose `text-orientation` is `upright` goes left to right whatever its `direction`, as the standard has it.
- A box with `transform-style: preserve-3d` and no `transform` of its own shows what it holds in the `perspective` around
  it. `translateZ` on a cube's faces did nothing until the cube itself was turned.
- A window opens in a debug build on Windows, where `ruin view` ended with "thread 'main' has overflowed its stack" on
  any page. An app that opens one with `ruin::window` leaves far more of the main thread's stack free too.

## 0.219.0

**Ruin works from Lua, and from any language you make a wrapper for.** [Lua](docs/lua.md) shows a plain table on a page
and calls your functions from it, in LuaJIT and LÖVE. For any other language, `ruin.abi.json` describes the whole C API
for a program to read: what each pointer holds, how long it lasts, who frees it and what a failure returns.
[A guide](docs/other-languages.md) says how to make a wrapper from it.

**Ruin runs on Apple Watch.** The new sample `examples/apple-watch` is a world clock in a small SwiftUI app, for Series
9, Ultra 2 and later. Apple Watch gives apps no Metal, so Ruin's CPU renderer draws the page, only when it changed. It
has run in Apple's simulator, but not on a real watch yet.

**Ruin in audio plugins.** A page can be the window of a VST3 or CLAP plugin, inside the music app that opens it: knobs
tied to the plugin's parameters, which follow the song's automation, values you can type, and the keyboard left to the
music app. [The example](https://github.com/Azazel-Labs/Ruin/blob/main/examples/audio-plugin/README.md) is a synthesizer
that plays, with a scope and a meter, and an editor for nice-plug to take for a plugin of yours.

**HTML and CSS on a car's own screen.** A Ruin app runs on Android Automotive OS, the Android that's built into cars.
[Rest Stop](examples/car) is one, a game of pairs for a parked car, and the guide's new section, [A car's
screen](docs/guide.md#a-cars-screen), says what Google asks of such an app. It has been
played in Google's emulator, but not in a real car yet.

**`clip-path` animates.** Keyframes and transitions morph one shape into another: `inset()` for a wipe, `circle()` for an
iris, a `polygon()` with as many points or a `path()` with the same commands for anything else, on boxes and svg
elements, as in a browser. A frame changes the clip alone: no layout, and nothing inside is painted again.

**Every kind of color font is drawn.** Fonts with only `SVG ` glyphs work, on the CPU and the GPU: gradients, masks, strokes, style sheets and the text's own color. So do the iPhone's own emoji, which are in a format of Apple's, and the Mac's emoji that face the other way.

**Ruin on Apple Vision Pro.** An iPad app made with Ruin opens there as it is, and the control the user looks at lights
up, though visionOS never tells an app which that is: the window tells the system where the page's controls are. An
iPad's pointer lights them up the same way. It has run in Apple's simulator, but not on a real Vision Pro yet.

**Your engine can draw a page's controls in its own world.** Style a control `appearance: host(brass-lever)`, and an app
that claims `brass-lever` draws it as a mesh of its own, with its own renderer. The page keeps the rest: the control's
value, hover, press and focus, keys and gamepad, events, bindings and accessibility.

**A page that scrolls on electronic paper.** The new sample `examples/papers3` is a shopping list for the M5Stack
PaperS3, whose panel has no controller of its own. The list follows a finger, glides on and ticks things off, as each dot
of ink is driven by itself, 83 frames a second. It's tested on a simulated panel, and hasn't run on a real one yet.

**Ruin draws on electronic paper.** `ruin::epaper` turns a page's picture into a panel's few inks (black and white, grays,
or with red and yellow, or Spectra 6's six), with text that stays sharp, and says how to refresh the panel: only the part
that changed, or all of it once its ghosts need clearing. The new sample `examples/epaper` is a home dashboard for a 7.5
inch panel on a battery-powered ESP32-C3. It has run in simulators, but not on a real panel yet. The guide's "Electronic
paper" says how.

**Ruin over games you know.** Each engine's example now puts a page over one of the engine's own demos, and its README
shows it playing: a fighting game's HUD over [Unreal's Third Person template](examples/unreal/README.md), a race's over
[Unity's Boat Attack](examples/unity/README.md), a shooter's over
[Godot's Third Person Shooter](examples/godot/README.md), and a score, a minimap and a cake that's going stale over
[Bevy's Alien Cake Addict](examples/bevy/README.md).

**3D views on an engine's own GPU.** A game engine that draws Ruin through its C API got each 3D view as pixels the CPU drew, all of them again whenever the camera moved. With `ruin_core_set_draws_3d` it gets what Ruin's own renderer draws from: buffers that change only where a shape did, a short list of draws and a shader, in WGSL and HLSL. A camera that moves sends a kilobyte or two. `examples/backend3d` is an engine's side of it, in 300 lines.

**Pictures of the buttons in the player's hands.** `<img src="pad:south">` is A on an Xbox controller or a Steam Deck,
Cross on a PlayStation's, B on a Switch's and Enter on a keyboard, and changes as the player picks up another. It works
the same in Bevy, Godot, Unity, Unreal, the web and C
([docs/input.md](https://github.com/Azazel-Labs/Ruin/blob/main/docs/input.md#pictures-of-the-buttons)).

**The inspector works in every engine.** Ctrl+Shift+W opens it over a game's page in Unity, Bevy and macroquad too, and in
Godot and Unreal it now records what frames cost and captures what one draws, as it does in Ruin's own window. A game
can open it from a debug menu: `RuinPage::show_inspector` in Bevy and macroquad, `RuinOverlay.InspectorShown` in Unity,
`RuinView.show_inspector` in Godot, `ruin_document_open_inspector` in C.
[How to turn it on in each](docs/inspector.md#in-a-game-engine).

**The City sample is a whole island.** One map goes from the coast and the highways down to the streets, where it tilts and the buildings rise, with no loading in between. Round the city are a red desert, snowy mountains with a fjord, farmland, pine woods, a salt marsh, a beach resort and a chain of keys, joined by a suspension bridge, a cable-stayed one, a stone arch and a causeway. It has a sat nav that finds another way after a wrong turn, waypoints, a legend that filters the icons, and a small map, by mouse, touch or gamepad.

**Pages run on Linux without a desktop.** With the new feature `linux-console-kms`, `ruin::window::run` and `run_app` need no X11 or Wayland: the page goes straight on the screen, drawn by the CPU, and Ruin reads the keyboard, mouse, touchpad and touch screen itself, with every keyboard layout and its accents. It's for installers, kiosks and control panels. An ordinary user can run it, Ctrl+Alt+F2 still shows another console, and the same program opens a window where there's a desktop. `examples/installer` is a whole one, and the guide's "On Linux without a desktop" says how.

**Models, meshes and voxel terrain from C.** A game engine can fill a 3D view as Rust does: `ruin_model3d_begin` records shapes once to draw anywhere from then on (`ruin_view3d_model`, `ruin_scene_add_model`), `ruin_mesh3d_new` takes triangles, and `ruin_voxels_new` makes ground to dig, build on and smooth. `examples/c/world.c` is a village with all three.

**A 3D view can show a whole world.** `Model3d::record` keeps a drawing on the GPU, and `Draw3d::model` draws it again for almost nothing, moved (`.at`), turned (`.turn`), stretched (`.stretch`) or faded (`.fade`), in as many views as show it. A click picks a model whole, or the shapes in it by their own ids. `Draw3d::mesh` draws triangles with a color a point, for terrain.

**Any texture of your game's is a picture on a page.** A camera's render target, a video or an icon from the game's content shows wherever the page names it, in an `<img>` or a `url()`: `SetImageTexture` in Unreal and Unity, `set_image_texture` in Godot, `RuinPage::set_image` in Bevy, `Renderer::set_texture` in Rust and `ruin_document_set_image_texture_as` from C. It's drawn from in place, never copied, so it moves as the game draws into it without the page being laid out again, with the page's corners, fits, masks and filters. sRGB, float and BC formats are read as they are, from the mip level that fits.

**A property grid worth building an inspector on**: every row parts at one divider you drag, however deep it is, and the
stripes follow the rows shown, through groups and nested rows. Rows can span the grid, open to show rows of their own, go
back to their default with an arrow, be turned on by a checkbox, and edit several objects at once. Lists are added to,
reordered and trimmed, a search finds a property by name, and a filter leaves only what's changed.
[Property grids](docs/properties.md) has all of it.

**Ruin works from Python.** [A page](docs/python.md) shows ordinary values (lists, dicts, dataclasses, objects of your own)
and follows them when they change, calls the functions you mark with `@page.function` and `@page.handler`, and opens in a
window with `page.run()` or draws to an image. The package is built from the repository for now. The crate under it,
`ruin-app`, is a small API for apps that Swift, Kotlin and Ruby can be given too.

**A page on another device can be inspected from your computer.** With the feature `remote`, `ruin view --remote` and an
app of your own (`window::Options::remote`, or a `ruin::remote::Device` beside pages you draw yourself) answer
`ruin inspect ADDRESS`, a window with the inspector in it: any frame captured, to point at and take apart; the elements
and what there is to say of the one picked, as they change, with styles and classes to try on it there;
what happens in the page; and what each frame took and cost, recorded as it runs.
`ruin capture --from ADDRESS` prints or saves one frame. It goes over TCP, or a link of your own such as a serial port.
It's off by default, is heard on the device alone unless you say otherwise, and then takes a code the device shows. A page compiled ahead for a small device has a
[module of its own](examples/small/README.md#looking-into-it).

**Pages run in a terminal,** over SSH too. With the new feature `terminal`, `ruin::terminal::run` and `run_app` lay a page out on the terminal's grid and draw it in text, box-drawing borders and block characters, with the mouse, the keyboard, animations and scrolling as in a window. Terminals that show images, such as Kitty and Windows Terminal, can have it in real pixels instead. The terminal is put back as it was when the page closes, and when the program crashes. `examples/terminal` is a noodle counter that takes orders, and the guide's "In a terminal" says how it works.

**Touch controls for games.** `touch-control` makes any element a stick, a button, a d-pad, or an area to look around or
make gestures in, for a game on a phone or a tablet. You place, size and style it as any element, and `ruin:touch` is a
look to start from. A game reads them as it does a gamepad (the Godot and Bevy samples pass them on
as one), they hide when a gamepad or a keyboard is used, a phone ticks as they're pressed, and players can move and resize them
([docs/touch-controls.md](https://github.com/Azazel-Labs/Ruin/blob/main/docs/touch-controls.md)).

**Pages in an Unreal level**: `URuinPanelComponent` is a page on a panel in the world, flat or curved, drawn as a hologram
that glows, has scan lines and is hidden by what's in front of it. `URuinPointerComponent` points at it with the mouse, the
middle of the screen or any ray, and it takes a gamepad.

**A page's markup calls your program by name.** `{{money(gold)}}` shows what a function of yours answers, and
`<button data-on-activated="buy(item.id)">` calls a handler of yours, in Rust, C, C#, Godot or a script. A function is
asked again only when an argument, or a value it read, is different. In Rust they're `Model::function` and
`Model::handler`. One that's missing, given the wrong number of arguments, or fails is a problem with its place in the
page, never a crash.

**Lists and records from every language.** `data-for="item in shop"` and `{{hero.name}}` read lists and records given
from C (`ruin_model_set_list`, `ruin_model_set_record`), C# (`Model` in `Model.cs`, and in Unity the overlay's `Model`)
and Godot (`set_data`), as they do from Rust. In C a function is `ruin_model_function`, and a handler's calls are read
with `ruin_model_next_call`.

**A script's values show in the page.** A runtime in a script block gives markup values, lists, functions and handlers
with `Cx::set`, `Cx::function` and `Cx::handler`. The Rhai sample does: `state.count += 1` changes `{{count}}`, and it has
a new shopping list page.

**Voxel terrain that can be dug.** A 3D view can draw ground made of voxels (`Voxels`, drawn with `d.voxels`), its surface found by marching cubes: hills, caves and overhangs, smooth and lit. `dig`, `build` and `smooth` change it, and only the part that changed is made again and sent to the GPU, so it can be dug as the pointer moves. `Voxels::hit` finds where a ray meets it. The new [Voxels sample](https://azazel-labs.github.io/Ruin/#voxels.html) is an island to dig up.

**Ruin runs on watches.** The new sample `examples/wear` is a world clock for Wear OS: made for a round screen, scrolled
by the crown, dimmed while nobody looks, and drawn once a minute with nothing in between. The guide's "A watch app" says
how to make one. It has run in Google's emulator, but not on a real watch yet.

**Ruin draws with wgpu 31.** Its window no longer crashes as it opens on phones with a PowerVR GPU, NXP's i.MX 8 chips
and Google's newest Android emulators, the car's among them: wgpu 31 has the fixes. It was seen to work in the car
emulator only.

**Ruin's own window reads gamepads.** Plug one in and the d-pad and sticks move through the page, on Windows, macOS and
Linux, for up to eight players. An app hears what the page didn't take, with `AppInput::PadButton`, `frame.is_pad_down`
and `frame.pad_axis`. `Options::gamepads` makes them all one player's, or turns them off. In an engine nothing changes:
the engine reads them.

**The GPU draws what moves in a layer wherever it goes.** An element that an animation moves inside an isolated, faded
one was cut off where it was when the frame was built. And a blended element (`mix-blend-mode`) whose opacity animates
fades on the GPU as it does on the CPU: it kept the opacity it began with.

- Breaking: the C ABI is 22. The mask atlas is a texture array: `RuinAtlasWrite` has a `layer`,
  `ruin_core_atlas_layers` says how many there are, and `RuinAtlasStats` has `layers` and `max_layers`. When only the
  number of layers grew, a host makes a bigger array and copies the old layers over (docs/engines.md).
- Breaking: in Rust, `AtlasWrite` has a `layer`, and `AtlasStats` has `layers` and `max_layers`. A renderer of your own
  writes each `AtlasWrite` to its layer. `ATLAS_BUDGET` is 64 MiB, and was 16.
- Breaking: a renderer of your own that uses `ruin::render::SHADER`, or `ruin_shader_wgsl` in C, binds a linear, clamping sampler at binding 1 of group 2, beside the picture. The C ABI is 25, for `RUIN_BINDING_PICTURE_SAMPLER`.
- Breaking: WGSL bindings of your own for `ruin::render::SHADER_CORE` (`ruin_shader_wgsl_core` in C) define one function more, `ruin_picture(p, source)`: the picture's texture at `p`, in texels, blended between the four around. [Godot's](https://github.com/Azazel-Labs/Ruin/blob/main/examples/godot/src/paint_godot.wgsl) makes it of `ruin_image`. HLSL bindings need no change, and may define `RUIN_PICTURE` and a `ruin_picture` that samples once, which is faster.
- Breaking: a `<button>` has black text unless the page gives it a color, as in browsers. It took the page's text
  color, so white text on a dark page made it unreadable on its own light gray. This can change how a page looks:
  where you gave buttons a dark background but no color, add `button { color: inherit }`.
- Breaking: `padding` on a checkbox or radio button does nothing, as in browsers. It squeezed their mark, so a page's
  `input { padding: 10px }`, meant for its text fields, left its checkboxes stretched and looking unchecked. A switch
  that used it to keep its knob off its ends gives its `ruin-check` a `margin` instead: `margin: 0 3px`.
- Breaking: `Animatable` and `AnimatedValue` gain `ClipPath`, and `AnimatedValues` gains `clip_path`. A `match` on
  every one needs an arm for it: a renderer that reads tracks can ignore it, as the display list's clip already has
  its value.
- Breaking: in ruin-css, `ComputedStyle` gains `host_look` and `Decl` gains `Appearance`. Code that builds a
  `ComputedStyle` field by field names it too (`None`), and a `match` on every `Decl` needs another arm.
- Breaking: `MediaScreen`, which is `Screen` in ruin-css, gains `monochrome`. Code that writes out every field adds
  `..MediaScreen::default()`.
- Breaking: a percentage in `border-radius` is of the box's width across and of its height down, as in browsers, where it was of the width both ways. `border-radius: 50%` on a box that isn't square is now an ellipse: for a pill's ends write a length longer than the box, such as `999px`.
- Breaking: the inner edge of a rounded border whose sides differ in width curves as CSS says, with two radii, and a corner longer than half its box isn't cut short when its neighbors leave it room.
- Breaking: `RRect::radii` and the C API's `RuinCold` and `RuinClip` `radii` can hold a negative number, an ellipse's two radii, which `ruin::style::corner::radii` and `ruin.h` say how to read. A renderer of your own that reads them needs it to draw such corners, and tells a clip path by a `radii[3]` of exactly -1 or -2, not by one below 0. `RUIN_ABI_VERSION` is 23. The renderers Ruin comes with, and its HLSL, are done.
- Breaking: `ComputedStyle::border_radius` is the radii across; `ComputedStyle::border_radius_down` has the ones down where they differ. `BasicShape::Inset` has two lengths a corner in `radii`, and `Decl::BorderRadius` two.
- Breaking: `Length` has `Ex`, `Ch`, `Cap`, `Ic` and their root forms, `Rex`, `Rch`, `Rcap` and `Ric`. `LengthCtx`
  gains `units` and `root_units`, `Root` gains `units`, and `ComputedStyle` gains `measured`: give them
  `FontUnits::DEFAULT`, or `None`, where you build one yourself. `CascadeInput` gains `fonts`, which measures a
  style's font: pass `None` to keep these units at a fixed part of an `em`. A page that sized something in `ch` or
  `ex` to look right at half an `em` needs `0.5em` instead.
- Breaking: `MediaScreen` has another field, `grid`, which says the screen is a grid of characters, as a terminal is,
  for `@media (grid)`. Code that writes out every field of `MediaScreen` adds `grid: false`, or ends in
  `..MediaScreen::default()`.
- Breaking: `RunStyle::line_height` in `ruin-layout` is an `Option<f32>`, `None` for `line-height: normal`. Code that
  reads it takes the font's own line height for `None`.
- Breaking: with the new feature `linux-console-kms` on, `ruin::window::Options` has another field, `kms`. Code that
  turns the feature on and writes out every field of `Options` adds `kms: Kms::default()`, or ends in
  `..Options::default()`, as the guide's examples do. Without the feature nothing changes.
- Breaking: what a renderer of your own reads of 3D views has more in it. `Geometry` gains `Mesh` and `Model`, and
  `Piece` the same, so a `match` on either needs arms for them (draw nothing if you have none). `Stroke` gains
  `least_px`: build one with `Stroke::px` or `Stroke::world`. `Frame3d` gains `place`, `Frame3dJob` gains `models`,
  `Scene3d` gains `meshes`, `mesh_draws`, `models` and `model_keys`, `FlatArena` is now an `Arena3d`, and `LODS` has
  five levels where it had fewer.
- Breaking: a renderer of your own makes a texture for each picture bigger than an icon. Free those in `RenderCore::texture_drops`, make those in `RenderCore::texture_writes`, and bind one for the draws of `PassItem::Textured`, which `RenderCore::draw_items` and `whole_draw_items` give in place of `PassItem::Image`. Binding 0 of the shader's new group 2 is that picture, beside the image atlas. [The engine guide](https://github.com/Azazel-Labs/Ruin/blob/main/docs/engines.md) has the steps.
- Breaking: the C ABI is 24. `ruin_core_texture_writes` and `ruin_core_texture_drops` are the same for C, `RuinPassItem.texture`, `RuinImageSource.texture` and `RuinTextureSource.texture` are the id of a picture's texture, a `uint32_t`, where they were the engine's 64-bit key, and `ruin_image` reads the draw's picture when its `source` isn't 0.
- Breaking: `set_image_atlas_budget` is `set_image_budget`, `Options::image_atlas_budget` is `image_budget`, `IMAGE_ATLAS_BUDGET` is `IMAGE_BUDGET`, and in C `ruin_core_set_image_atlas_budget` is `ruin_core_set_image_budget` and `RUIN_IMAGE_ATLAS_BUDGET` is `RUIN_IMAGE_BUDGET`. It holds all the memory pictures take, not one shared texture's, so it's 256 MiB unless you say otherwise. `RenderFallback::ExternalImage` is gone, as an engine's texture no longer makes the page build its draws again.
- Breaking: `MediaScreen`, which is `Screen` in ruin-css, gains `update` and `round`. Code that writes out every field
  adds `..MediaScreen::default()`.
- Breaking: in Rust, `RunSpacing` gains `nowrap` and `ends_at_break`: give both `false` where you build one yourself. `SpaceHandling` has `HangAtWraps` and `BreakWords` has `Letters`, for `white-space: pre-wrap` and `word-break: break-all`: a `match` on every one of them needs an arm for each.
- Breaking: a `<br>`, or a newline kept by `white-space: pre` and the like, at the end of a block adds no empty line below it, as CSS says. A page that made room with one writes two, or a margin.
- Breaking: values that the CSS standard refuses are errors now, as browsers refuse them, where Ruin took or guessed at them: a negative `width`, `height`, `flex-basis`, `border-width`, `outline-width` or shadow blur, a percentage as a border's width, `rgb(100%, 0, 0)` and the like that mix numbers with percentages between commas, and `border: 1px 2px solid`. The message names the value: write one the property takes, or take the declaration out.
- Breaking: `overflow-x: hidden` alone makes `overflow-y` compute to `auto`, as CSS says, so a box that's too short for what's in it scrolls down instead of cutting it. Write `overflow: hidden` to cut both ways, or `overflow-x: clip` to cut across alone.
- Breaking: a border image that is a gradient with `border-image-width: auto` is as wide as its slices, as in browsers, where it was as wide as the border. Leave `border-image-width` out, or set it to 1, for the border's width.
- Breaking: in Rust, `Gradient` has `mixing` (`None` for sRGB), `GradientKind::Linear` has `to_corner` (`false` for an angle), and `Overflow` has `Clip`. Code that builds a gradient names the new fields, and a `match` on every `Overflow` needs an arm for it: `ComputedStyle::clip_axes` says which ways a box cuts.
- Breaking: `ruin::script::Cx` is no longer `Send`, as it has the page's values. It's only ever lent to a runtime
  while a block runs, so this matters only to code that hands it to another thread.
- Breaking: `ruin::gpu` takes wgpu 31's devices. An app whose engine still makes them with wgpu 30, as Bevy 0.20 does,
  turns on `wgpu-30` in place of `wgpu`. The features `precompiled` and `precompiled-linear` no longer turn on `wgpu`:
  name it, or `window` or `wgpu-30`, beside them.
- Breaking: `Options` gains `gamepads`. Code that writes out every field needs it, or `..Options::default()`. An app
  that reads gamepads itself in Ruin's window sets it to `Gamepads::Off`, or the page hears each press twice.
- Breaking: building the `window` feature on Linux takes libudev's headers: `apt install libudev-dev` on Debian and
  Ubuntu, `dnf install systemd-devel` on Fedora. `window-software` alone doesn't.
- Breaking: `Environment` in ruin-css gains `accent`, and `Media` in ruin-paint gains `bars`, `bars_shown` and
  `page_bar`. A renderer or host in Rust that builds either one field by field has to name them too.
- Breaking: a box with `z-index: 0` is drawn among the positioned boxes around it in the order they're in the markup,
  as in browsers, where it was drawn over all of them. Boxes with the same `z-index` are in that order too, also when
  one of them is absolute and another isn't, and an absolute box that nothing positioned is around no longer goes over
  boxes with a higher `z-index`. A page that counted on the old order can give the box that goes on top a higher
  `z-index`.
- `cargo xtask android --abi armeabi-v7a` builds an app for 32-bit ARM, which many watches are.
- `ruin::surface`, with the feature `surface`, draws a page into a window something else made, from its
  `raw-window-handle`: an audio plugin's, or one of SDL's, GLFW's or your own.
- [Values in markup](docs/binding.md) is a guide to all of it: every operator, what counts as true, when things run
  again, what it can't do, and one shop page run by whole programs in Rust and C and by a Rhai script.
- Many pictures are one draw on Vulkan, Direct3D 12 and Metal, where the GPU's shaders can choose among bound textures (bindless): a page of 3,000 pictures takes 24 draws, not 3,000, and up to 41% less time a frame on a software GPU. Browsers and OpenGL draw each picture by itself, as before. If you make the wgpu device yourself, ask for the limits `ruin::gpu::wanted_limits` gives as well as the features `wanted_features` gives.
- Pictures are read once a pixel and blended by the GPU, where the shader read four texels and blended them itself. A photo that fills the page draws in about a third less time on a software GPU.
- [The film about Ruin](https://azazel-labs.github.io/Ruin/film/) has seven more scenes about layout: the box and its
  margins, how widths go down and heights come back up, lines of words, flex rows, grids, what's pinned or tied to
  something else, and how a small change asks only the boxes it reaches. The boxes in them are laid out live as you
  watch. It's fifteen and a half minutes now.
- [The film about Ruin](https://azazel-labs.github.io/Ruin/film/) has nine more scenes: what crosses between the
  page's thread and the one that draws, which thread a page lives on, what a big change does to a game, and then the
  way back in: input, focus, events, data binding, and a game and a page on threads of their own.
- Ruin has a film about itself: "The secret life of a button" follows one button through every step from HTML to
  pixels, told by a narrator. Ruin draws each scene as you watch, on [a page you can
  play](https://azazel-labs.github.io/Ruin/film/), and the whole of it, with the narrator, the sounds and the player,
  packs into one HTML file (`examples/film`).
- C and C# programs say whether the screen is round and how often it's redrawn, for `@media (shape)` and `(update)`,
  with `ruin_document_set_screen_kind`.
- A car's control knob works in Ruin's window on Android Automotive OS. Turned, it goes from one control of the page
  to the next, and pushed to a side, to the one there. Pressed, it presses it. The car's Back button lets go of the
  page first, so the knob can reach the car's own bars, and then closes the app.
- `Document::tap_areas` is where the page's controls are and how round their corners are, for an app that shows a page
  in a view of its own.
- `Document::claim_look` and `take_look_changes` say what to draw: each control's value from 0 to 1, its states and where
  it is, only when something changed. `custom_number` and `custom_color` read its custom properties part way through their
  transitions, for a material's glow.
- `Document::point_on` takes what your own ray hit, as a control and how far along it. `ControlTrack` turns a ray into that
  for a fader, a lever or dial, and a flat pad. `place_control` says where the control is seen, for the arrow keys, anchored
  boxes and screen readers.
- From C and C#: `ruin_document_claim_look`, `ruin_document_take_look_change`, `ruin_document_point_on` and the rest;
  `examples/c/looks.c` shows them.
- A look that no app claims is drawn as any other control, with a warning that names it.
- `ruin:native` looks like macOS 26 on a Mac, GNOME on Linux, and KDE's Breeze in Plasma, light and dark.
- On a desktop, `ruin:native` keeps `<main>` from growing wider than the system's own windows let their content: 1000px on Windows, 720 on a Mac, and 600 on GNOME and 540 on KDE, in the middle. A page that lays itself out has all of its space back with `main { max-width: none }`.
- Ruin's window follows the accent color, Reduce Motion and Increase Contrast on a Mac, and the accent color, light or dark, text size, contrast and animation setting on Linux. That takes `zbus` there: about 50 more crates to build, and 1 MB more in a program without the feature `access`, which has it already.
- `Platform::here()` tells which system and Linux desktop a page is on, `Platform::Kde` is new, and `--platform kde` tries it anywhere.
- With `ruin:native` on Windows and the Mac, a drop-down's menu opens with the chosen option where the field shows it.
- With `ruin:native`, a right click in a text field opens the system's Cut, Copy, Paste and Select all menu, and so does the Context Menu key. A password never offers Cut or Copy.
- A page turns that menu off with `ruin-edit-menu.context { display: none }`, and a host with `Document::set_edit_menu` (`ruin_document_set_edit_menu` in C). An app that opens a menu of its own calls `Document::close_edit_menu` (`ruin_document_close_edit_menu`). `ruin::im`'s and `ruin::widgets`' context menus already do.
- A page says the menu's words in its own language, on touch screens too, with `--ruin-edit-cut`, `--ruin-edit-copy`, `--ruin-edit-paste` and `--ruin-edit-select-all` on `html`, and the Ctrl key's name with `--ruin-edit-ctrl`.
- `ruin render page.html --paper bw` shows a page as an e-paper panel would, and a page can style itself for one with
  `@media (monochrome)`, which a program that draws Ruin itself sets with `MediaScreen`.
- Corners can have two radii, one across and one down, as in CSS: `border-radius: 40px / 10px`, `border-radius: 50% /
  60% 60% 40% 40%` for an egg, `border-top-left-radius: 60px 20px`, and the same in `clip-path: inset(... round ...)`.
  They animate, clip what's inside, and take borders, outlines and shadows.
- In Unreal, `URuinView` changes a page by its elements' ids: `SetElementText`, `SetElementClass` and
  `SetElementAttribute`.
- In C#, `Document` has `SetClass` and `SetAttribute`.
- From Rust, `ruin::render::Passes3d` lists the same for a renderer of your own.
- The Godot extension draws them this way too, and a page in Godot can now show a 3D scene: `set_element_scene` puts one in an element, `set_element_camera`, `set_scene_property` and `set_scene_transform` move and change it, and `scene_clicked` says what was clicked, from GDScript and C#. `scene3d.tscn` in `examples/godot` shows it.
- The Unity and Unreal plugins still get each view as a picture.
- `Document::is_valid` says whether a form, or one of its controls, is filled in as it asks, for an app to check
  before it sends what the form says; from C, `ruin_document_is_valid`, and so from C# and Lua.
- Blank buttons to fill in: `pad:blank/button?label=P1`, in seven shapes, and `pad:mouse/4` for a mouse's extra buttons.
- `doc.set_image("pad:playstation/south", image)` shows a picture of your own in place of Ruin's, such as a console
  maker's.
- `ruin render`, `check` and the others take `--pad xbox` (or `playstation`, `switch`, `steam-deck`, `generic`), to see a
  page as that player does.
- The C API has `ruin_pad_identify`, `ruin_document_set_pad`, `ruin_document_playing_with` and
  `ruin_document_set_playing_with`.
- A page hears two fingers: `EventKind::Gesture` has how far they panned, spread and turned, on a touch screen or a
  touchpad, for a map to zoom and turn by.
- Gradients mix in the color space you ask for: `linear-gradient(in oklch, red, blue)`, `conic-gradient(in hsl longer hue, red, red)` and so on, for all three kinds. Colors written in newer forms, such as `oklch()` or `color()`, mix in Oklab when nothing is asked for, as in browsers. One color alone, `linear-gradient(red)`, is a gradient too.
- `overflow: clip` can cut one way alone: `overflow-x: clip` hides what sticks out at the sides and shows what sticks out above and below.
- `border-width`, `outline-width` and `column-rule-width` take `thin`, `medium` and `thick`, also in `border`, `outline` and `column-rule`.
- An engine of your own connects it with one type, `ruin::reflector::PageInspector`.
- A keyframe's `animation-timing-function` can be a variable (`var(--ease)`) or a keyword such as `inherit`, worked
  out for each element. It was ignored before, without a word. Browsers ignore a variable there, so set it on the
  element too if the page also runs in one.
- `Stroke::at_least(px)` keeps a line of a 3D view from getting thinner than that many pixels, so a map's roads still
  show from far off.
- Coding agents that build with Ruin have an index to start from,
  [llms.txt](https://azazel-labs.github.io/Ruin/llms.txt): how to check a page, and links to the guide, the samples
  and each engine's integration. The `ruin` crate has a copy whose links are to its own version. What `ruin spec`
  prints is also [on the web](https://azazel-labs.github.io/Ruin/spec.json).
- `ruin_view3d_ray` gives the ray under the pointer, `ruin_view3d_least_width` keeps far roads visible, `ruin_view3d_set_samples` smooths a view's edges and `ruin_view3d_rank_pin` has pinned labels make room for each other, as their Rust counterparts do.
- `Added::placed` places a model by a `Transform`, with the quaternion an engine has.
- The C# bindings have classes for them, in `View3D.cs`: `View3D`, `Mesh3D`, `Model3D` and `Voxels`.
- DDS and KTX2 pictures in BC1 to BC5 and BC7 stay compressed on GPUs that read those formats, an eighth or a quarter of the memory.
- Labels pinned in a 3D view can make room for each other: `Document::rank_pin` gives one a rank, and one that's over
  a higher one is `:state(crowded)`, for the page's CSS to fade out.
- `#[derive(Inspect)]` builds the rows from a struct's fields and a picker from an enum's variants, with ranges, sliders,
  colors, groups and tooltips from attributes and doc comments.
- The retained widgets have `props_with`, `props_bar`, `prop_or`, `prop_when`, `prop_wide` and `prop_node`, and C has
  `ruin_ui_props_view`, `ruin_ui_props_bar`, `ruin_ui_prop_row`, `ruin_ui_prop_node`, `ruin_ui_prop_wide` and
  `ruin_ui_prop_group_closed`.
- A page can style itself for a round screen with `@media (shape: round)`, and for the dimmed screen a watch shows
  while nobody uses it with `@media (update: slow)`. A program that draws Ruin itself says which with `MediaScreen`.
- **A 3D scene can be read from a file of markup.** `Document::load_scene3d(view, name, markup)` (`ruin_scene_load` in C) reads a scene written as elements: `<sphere name="planet" center="0 0 0" radius="1" fill="#7aa2ff"/>`, groups with `translate`, `rotate` and `scale`, materials, a camera and a light. What it can't use is a diagnostic with its line, as a page's is. `SceneFile` reads one without a page.
- `cargo xtask sdks`, in a checkout of Ruin, says which SDKs and tools the platform samples and engine integrations
  need, and which of them are on your machine. `cargo xtask sdks install` gets what's missing from the vendors, into a
  folder you choose, for everything or for one platform.
- `ruin check --deck` lays a page out on a Steam Deck's screen and warns about text under the 9 pixels high that
  Valve's review asks for, saying which size would do. From Rust it's `Document::small_text_lints`.
- [Cold Berth](examples/unreal/README.md#cold-berth), an Unreal sample with no HUD on the screen: health is on the
  suit's back, rounds over the rifle, and the store is a hologram with a real lever and button on its counter, all of
  them Ruin pages. In the plugin, `UseGamepad()` tells a page which gamepad the player holds when the game keeps some
  of its buttons, so that pictures such as `pad:left-bumper` are that gamepad's.
- In Unreal, a page's slider can be a lever in the world, its button one a hand presses, and its gauge a needle or a
  row of lights: `URuinControlComponent` ([Controls the game
  draws](examples/unreal/README.md#controls-the-game-draws)). The page keeps the value, the focus, the gamepad and the
  handlers, and meshes, bones, materials and Level Sequences follow it, at the speed the CSS says.
- In Unreal, [a gamepad works a panel in the world](examples/unreal/README.md#controls-the-game-draws) without a
  cursor. The d-pad goes from the page to the levers and buttons the game draws and back, the bottom button presses,
  and the left stick pulls a lever by how far it's pushed. The mouse's pointer steps aside until the mouse moves.
- In Unreal, a game gives a page its values by name and hears what's pressed, as in [values in
  markup](docs/binding.md): `SetNumber`, `SetText`, `SetList` for an array of any `USTRUCT`, and `SetHandler`.
- An Unreal view takes a gamepad: the d-pad and left stick move the focus, the right stick scrolls, and the bottom
  button presses. `FocusElement` moves the focus from the game, and `GetElementRect` says where an element is. An
  image named by a value or a change of the game's loads too, not only those the file names.
- `ruin check` warns when checking a checkbox or radio button would show nothing (`unseen-mark`), as when a page's
  rule for `input` gives it a background its mark is lost on. An app asks with `Document::mark_lints`.
- `Model::data` names a value whose shape is only known as the program runs, `Data`: a list, a record or a plain value.
- `Model::bind` turns the document's event log on when the page has two-way fields or handlers.
- `ruin::document::EVENTS` has the names of events, for markup and scripts alike.
- A `BindError`'s message starts with the line and column of the markup it's about.
- The feature `script` brings `bind` with it.
- `Document::ray3d` gives the ray under a point of a 3D view: what a click is on where there's no shape to pick.
- `Mesh::matte` lights a mesh with no highlight, for earth, cloth and plaster.
- On Android, a watch's crown, or the bezel that turns, scrolls the list in the middle of the screen, or else the
  page. An app hears of it as `AppInput::Wheel`.
- `ruin:native` looks like Windows 11 on Windows, light and dark, with its hover, focus and menus.
- `AccentColor` and `AccentColorText` are the accent color the user picked. Ruin's window follows it, the text size and the animation setting on Windows, while the app is open. Other hosts set it with `Document::set_system_accent`, or `ruin_document_set_system_accent` in C.
- Scrollbars on a page with the native style come and go as the system's do, on Windows, iOS and Android.
- A window whose page scrolls now has a scrollbar. Hosts that scroll their own view ask for one with `Document::set_page_scrollbar`.
- The Android, watch and car samples go on when the system changes its colors, as for a new wallpaper or watch face.
  They stopped answering, and Android closed them. An app of your own that took its manifest from a sample needs the
  same line: add `assetsPaths` and `grammaticalGender` to `android:configChanges`.
- One `@keyframes` name listed twice in `animation` (`press .4s 1s, press .4s 3s`) is two animations, as in CSS. Only
  the first played, and with the event log on each frame reported a start.
- An animation that ended without a fill plays again when the clock is set back to before its end (`set_time`), as a
  seek bar does. It was left out until its element's style changed.
- A page keeps its text, icons and shapes however many it has: the GPU renderer's atlas grows a layer at a time, up to
  64 MB, without moving what's drawn, and shrinks again after a big page. An ordinary page's atlas still takes 4 MB on
  Direct3D 12 and Vulkan, and takes 8 MB on Macs, iPhones, in browsers and on OpenGL.
- Bevy's `RuinPage::set_text` puts text in an element that was empty, where it said it had and changed nothing.
- On Linux with X11, a window that Ruin draws on the CPU and that sleeps while nothing happens
  (`Options::event_driven`, `ruin view --event-driven`) shows its page at once. It stayed black until the page
  changed.
- A page that starts at `<body>`, with no `<html>` tag, has the body's background color fill the page, as in browsers.
  It stopped where the body's content did.
- The CPU renderer no longer panics (`range end index out of range`) when something slides sideways past the page's
  edge by whole pixels, such as an animated panel leaving the screen.
- An absolute or fixed box fades with a faded box it's in that clips or scrolls (`overflow: hidden`, say), or is in
  columns, and disappears with one at `opacity: 0`, as the CSS standard says. It was drawn at full strength when it
  was placed against a box further out.
- A faded model in a 3D view shows what's behind it through its blocks, not the blocks' own far sides, on the GPU as
  on the CPU.
- An absolute or fixed box fades with a faded box it's in that isn't positioned, and disappears with one at `opacity:
  0`, as in browsers, where it was drawn at full strength. The same goes for a `clip-path`, a mask and
  `mix-blend-mode`.
- The first click into a text field no longer lays the whole page out and draws all of it again: it adds the caret and
  changes the rest in place.
- The CPU renderer can draw only what changed when things come and go on a page (`Renderer::render_spliced`), instead of
  the whole page.
- A dash along a curve keeps its flat ends in an SVG that is zoomed or turned in 3D, where they came out round. So does a line whose last piece is shorter than half its width.
- `width: stretch` with auto side margins fills a column of flex items up to its `max-width`, in the middle, as it does in a grid. It shrank to its content.
- A float after some text goes beside the line it's met in, as in browsers, in an inline element such as a `<b>` or a
  link too. It used to end the line, with the text after it on a new one, and in an inline element it wasn't floated
  at all. A box as wide as its content has room for the text and the floats beside it.
- `ex`, `ch`, `cap` and `ic` are measured from the element's font, as in browsers: `width: 20ch` holds twenty digits
  in any font. They were half, half, 0.7 and one `em` whatever the font. `vertical-align: middle` uses the font's own
  x-height too.
- A page with buttons or fields between its blocks resizes about as fast as before they sat in text (0.217.0 had made
  it nearly twice as slow): resizing allocates nothing again, and a grid of cards with a button in each lays each card
  out once and widens it in place.
- A percentage in the corners of `clip-path: inset(... round 10%)` is of the box it clips, as in browsers, not of what
  the insets leave of it.
- The inspector's Close button and its links to source lines work in Godot and Unreal, where they did nothing.
- On iPhones and iPads, emoji sit in a line of text where iOS puts them.
- An app on an iPhone or iPad fades with the system as it goes from light to dark or back. Most times the new look
  flashed up for a moment before the fade. An app that draws canvases of its own on the GPU (`Options::canvases`) can
  still flash.
- An app opens in Apple's simulators with wgpu 31, where it closed as it started. Ruin draws on the CPU there until
  wgpu's own fix is released, so `Renderer::Gpu` finds no GPU in a simulator. iPhones and iPads draw on their GPUs as
  before.
- A keyframe that sets `scale` and leaves out `translate` no longer moves the element back to where it would be
  without one: `translate`, `rotate`, `scale` and `transform` each go by the keyframes that set them, with their own
  easing. With `animation-composition: add` or `accumulate`, each is added to the element's own value of that property
  alone.
- A line with a set `line-height` keeps it when it has emoji or other characters from a fallback font, as in browsers;
  it used to grow a pixel or more. With `line-height: normal`, a line is as tall as each font it uses needs, so text
  in a taller font such as Noto Sans Arabic gets more room than before.
- An animation with more than 16 keyframes of one property plays all of them. The later ones were dropped before,
  without a word. A renderer that evaluates `RuinTrack` with a shader of its own finds the count past 255 in `head[1]
  >> 13`.
- A chart's line that changes every frame, as a slider moves it, is drawn in place. Its texture was made again each time, as big as the chart and nearly all empty, and it soon filled the glyph atlas, so the whole page was built again for almost every frame. Big thin strokes are drawn from their edges now, on the GPU and the CPU, with no texture.
- The playground draws only the part of a page that's on the screen, and only when something changed. It drew the whole height of a page, every frame, which made long samples slow on phones: the notebook is five screens tall. Pages many screens tall are no longer cut off at the bottom, either.
- A finger drawn across a plot in the notebook, or across the molecule, the orbits or the radar, moves it, where it did nothing before. A finger drawn up or down still scrolls the page.
- Laying out text that changes every frame, such as a page of live numbers, no longer takes up to 1.6 times as long by chance of how the program was compiled.
- Switching a theme on a page of many cards is about 2.4 times as fast as in 0.218, and resizing it about 1.5 times.
  0.185.0 had made both about 2.5 times slower. A frame that only changes colors now keeps what opaque boxes hide as
  it was, and working that out again passes over whatever no box drawn later comes near.
- A window on a machine with only OpenGL no longer crashes when its shaders take a second or more to compile. They
  compile one after another there, on the thread that draws.
- A later animation of a property no longer hides an earlier one while it waits out its delay, or once it is over: of
  several animations of one property, the last with an effect at the time is drawn, as in browsers.
- A page that links to `ruin:native` alone has the native style in the web playground, and in any other host that
  reads a page's files itself. It was drawn plain, as such a host was never asked for a file.
- Pictures take only the GPU memory they need, and give it back. Every picture was packed into one shared texture that
  only ever grew: a page-wide photo made it 16 MiB, or 64 MiB on a high-density screen, and it stayed after the photo
  was gone. Now each picture bigger than an icon has a texture of its own, just the size it's drawn at, freed when no
  page draws it, and only icons of 64 pixels or less share one. The photo takes 4.4 MiB, or 17.6 MiB, and nothing once
  it's gone.
- Where one solid of a 3D view is in front of another, `View3d::pick` and `Document::pick3d` give the one in front.
  They gave the one recorded last, even when it was hidden.
- Pictures take less work a pixel on the GPU when they don't repeat, as nearly none do: a page of photos draws in 16
  to 19% less time on a software GPU.
- A page with more pictures than the image atlas has room for (64 MB) shows them all, the biggest softer, where the
  last ones were left out before.
- `ruin playground` opens at once, and draws on the CPU until the GPU is ready. Without a graphics card on Windows it could take over a minute to answer.
- Tab stops once in a group of radio buttons, at the checked one, as in browsers: with none checked, at the first, or
  at the last going back. It stopped at each of them.
- In Unity and Unreal, a page's animations keep the game's pace in a recording that takes its frames slower than it
  plays them: with Unity's `Time.captureFramerate` or Recorder, or Unreal's fixed time step.
- In a browser, Save in the inspector and in the performance overlay downloads the recording or the frame. It said the
  operation wasn't supported.
- Text on the Game Boy Advance, the ESP32, the Pebble, the Playdate and electronic paper is kerned and evenly spaced:
  the page compiler for small devices places small letters by quarters of a pixel where the screen has soft edges, and
  elsewhere picks the best whole number of pixels between each two.
- White space follows the CSS standard more closely: a `white-space: nowrap` element in a paragraph that wraps stays
  on one line, `pre-wrap` counts the spaces before a line break toward the width, a no-break space at the end of a
  line is kept, `word-break: break-all` no longer starts a line with a space, text that doesn't wrap sits beside a
  float instead of over it, and a tab passes over a stop less than half a `ch` away.
- `linear-gradient(to top right, ...)` and the other corners are aimed so that the middle color runs through the other two corners, as CSS says. On a box that isn't square it was drawn at 45 degrees.
- A `background-image` set after `background: no-repeat`, or after any `background` with a position, size or repeat and no image, keeps them.
- A property that inherits `currentColor` gets each element's own `color`, not its parent's: `border-color: inherit` in a red element is red.
- `var(--n)px` with `--n: 20` is no longer read as `20px`. Browsers don't join them either: write `calc(var(--n) * 1px)`.
- `overflow: clip` doesn't make a box a scroll container for layout: an inline block with it keeps its text's baseline.
- A box with `contain: size` and `overflow: scroll` keeps room for its scrollbars when they take any.
- `:state(name)` in a big style sheet works in every document that uses the sheet: from the second on, it could test
  for another name's state.
- Style sheets take less memory: a selector keeps only what's written in it, where it had room for four parts whatever
  it said.
- The inspector outlines a shape picked in an SVG, and says how big it is and where. It said `not drawn`.
  `Document::drawn_rect` finds such a shape, or a group of them, too.
- In the playground on a phone, a quick swipe that starts on a text field only scrolls: it could open the keyboard
  when Ruin answered a moment late.
- A text field with uneven padding sat a pixel off its line until the next layout.
- Text beside a value that changes stays in its place when their box is kept at the right (by `justify-content`, say).
  It was drawn as far off as the box's left side moved, until something else had it drawn again.
- In text fields, the caret, clicks, Delete and double-click selection take an emoji, a flag or an accented letter as one character rather than stopping inside it. Backspace takes an emoji whole and a letter's accents one by one, and a password shows one dot for each character.
- In a window, the inspector's Cost tab says why a frame was built again and for which element, as it did in the
  browser, and a captured frame says what the renderer did. An engine that draws on another thread can do the same
  with `Document::note_render_of` and `InspectorPanel::note_render`.
- A window comes back when its GPU is lost, as when the driver crashes or is updated, instead of freezing. It opens
  the GPU again at once, or draws the page on the CPU until the GPU is back. An app with textures of its own makes
  them again on the device `AppFrame::gpu` then gives. One with canvases does so when `Canvases::gpu_lost` is called,
  and returns true; without that, the page stays on the CPU.

## 0.218.1

- The Bevy example runs again in an app without Bevy's input plugin, such as a test or a server.
- `ruin check`, and a page opened with `ruin view`, no longer crash on a tag that isn't closed before text with a
  dash, an accent or a letter of another script in it (`<p — like this`). They tell of it like any other mistake.

## 0.218.0

**Pages run on small devices.** Ruin compiles a page ahead of time, and its own flexbox layout with a small painter
shows it, on devices with no room for the whole of Ruin ([`examples/small`](examples/small/README.md)):

- [`examples/playdate`](examples/playdate/README.md): a game's menu on Panic's Playdate that the crank scrolls, in
  62 KB. It's played in Panic's simulator every night, and hasn't run on a Playdate yet.
- [`examples/gba`](examples/gba/README.md): a game's menu on the Game Boy Advance, at 60 frames a second in a 100 KB
  cartridge. An emulator plays it every night. It hasn't run on a real console yet.
- [`examples/esp32`](examples/esp32/README.md): a touchscreen thermostat on the ESP32-C3, a chip with 400 KB of memory
  and no operating system, in about 114 KB. The nightly runs it in the Wokwi simulator, touches it, and compares its
  display with the pictures drawn on a computer. It hasn't run on a real board yet.
- [`examples/pebble`](examples/pebble/README.md): a watch's app on the Pebble Time 2 with steps, heart rate, water and
  a tea timer, used by touch or buttons, in 53 KB. The nightly uses it in Pebble's emulator and compares its screens,
  pixel for pixel, with the ones its tests draw. It hasn't run on a watch yet.

Small devices can start from a layout worked out as the program is built, and turning a switch on lays out only the
switch.

**Ruin runs in an iOS app.** It keeps clear of the phone's bars and keyboard, follows dark mode and the user's text
size, uses the phone's fonts and clipboard, and stops drawing while it's hidden. `cargo xtask ios --run` opens the
sample in the simulator.

**Shaders compiled as you build, for Direct3D 12.** New features `precompiled` and `precompiled-linear` compile Ruin's
shaders for Direct3D 12 as your program builds, with DXC from the Windows SDK, in a new crate, `ruin-precompiled`. On
one PC with an Intel Arc GPU, a first launch of Ruin's window on Direct3D 12 handed over to the GPU 1.5 to 2.6 seconds
after it opened, instead of 46 with the compiler that comes with Windows. They change nothing on Vulkan, Metal or the
web. The Bevy crate has a `precompiled` feature that turns them on.

- The web playground works again after a phone put its tab away.
- An installed font that has optical sizes is drawn for text, not for headings.
- The server list, HUD, city map, widget demos and editor samples fit a phone.

## 0.217.0

**Emoji are drawn in color.** They come from a color font the page or the host brought, or with system fonts on, from
the system's own (Segoe UI Emoji, Apple Color Emoji, Noto Color Emoji). Skin tones, flags, keycaps and joined emoji (a
family, a job) are each one picture where the font has it, in text, shadows, SVG and saved captures, on the CPU and the
GPU. Fonts with `COLR`, `sbix` or `CBDT` glyphs work, not ones with only `SVG ` glyphs; Ruin has no emoji font built in.

**A window shows its page at once.** The CPU draws it while the GPU's shaders compile in the background, and three
small shaders let the GPU take over in 5 to 6 seconds on a first run, where the window stayed blank for 11 to 15. A
page with a canvas no app draws starts on the CPU too, rather than stay blank. In Godot, a game shows its page at once
on a graphics card that hasn't seen Ruin's shaders, where it froze for 15 to 30 seconds, and an exported game has the
shaders compiled in it, so on Direct3D 12 it no longer spends seconds on them each time it starts (export from an
editor that runs on Direct3D 12, without `--headless`; the export warns when a game goes without).

**Buttons and fields sit side by side in text, as in browsers.** Buttons, text fields, textareas, selects and sliders
in a plain block share a line with the text and controls beside them, on its baseline, where each took a line of its
own.

**Pages work in VR.** The playground's site has a new page, `vr.html`, that hangs a Ruin page on a panel in a
headset's browser. Point with a controller or a pinch, touch it with a fingertip, scroll with the thumbstick, press by
turning your head, and type on Ruin's keyboard. With no headset, it pretends one. It has only been tried in an emulated
Quest 3 so far.

**Phones type with their own keyboard.** Text fields in the Unity, Godot and Bevy integrations open the system's
keyboard on a phone or tablet. Unity chooses Ruin's keyboard by itself on a console; Godot has the property
`on_screen_keyboard`, and C hosts have `ruin_document_set_keyboard_mode` and `ruin_document_keyboard_mode`.

- Breaking: a page that counted on a line for each button or field has them side by side now. Put them in a column
  flex container, or give them `display: block` (`flex` for a button, a select or a slider). Controls in flex and grid
  containers stay where they were.
- Breaking: `Shading` gains `Boxes`, `Gradients` and `Pictures`. A renderer in Rust that matches on every `Shading`
  needs arms for them; they only come after `RenderCore::set_page_parts(true)`.
- New: `Renderer::new_in_background`, `Renderer::ready`, `Renderer::ready_for` and `RenderCore::set_page_parts`.
- On Android 10 and later, copying and pasting go through the phone's clipboard, text is the size the user set, the
  bars' icons follow dark mode while the app is open, and pages keep clear of the bars in apps that target Android 15
  and later. The Android sample closes through the signal-hook crate instead of `unsafe` code of its own.
- In Ruin's own window on a phone, a field with `inputmode="none"` opens no keyboard.
- An empty text field or textarea keeps the height and baseline of a line of its text, so deleting its text no longer
  resizes the field or moves what's beside it.
- Text and icons no longer go missing on pages with many big shapes on high-resolution screens: the GPU renderer's
  shapes give up room in the atlas they share with text. `RenderCore::left_out` and `Renderer::left_out` say when
  something still didn't fit.
- In Godot, a page is drawn only in a frame where what it shows changed, so a still HUD costs the graphics card
  nothing. A page over a `scene` still draws every frame.
- In Godot's C#, `page["id"].Text = ...` and the like make one call into Ruin instead of two. A wrong `id` now throws
  when the element is used, not when it's looked up.
- Godot: each part of a page draws with its own smaller shader, as in Ruin's own window.
- A new Godot project with Ruin no longer crashes Godot at the end of its first `godot --headless --import`:
  `install.py` lists the extension first, and the Godot README has the one line a build server needs.
- An animation that holds its end, or is paused, no longer counts as animating: `is_animating` is false, and a window
  stops drawing the page.
- A box positioned inside an `inline-block`, `inline-flex` or `inline-grid` box, against a box further out, is drawn:
  it was left out of the page.
- A label centered in an `inline-flex` box taller than it is drawn in the middle, not at the top.
- `ruin check` warns when none of a `font-family`'s fonts is here and the text is drawn in Inter instead, and says how
  to load one. A list ending in `sans-serif` is fine as it is.
- `ruin check` warns when an animation names no `@keyframes`, a grid item an area or line no grid has, or a label an
  `id` no element has, with the nearest name there is. `Document::lints` gives an app the same.
- `Document::hovered_control` says what a press would act on where a pointer hovers, for hosts that draw their own
  cursor.
- What a scroll container positioned on the page holds no longer makes a page of automatic height taller.
- Frame captures keep their emoji; captures saved by an earlier version need taking again.
- The C API adds `RUIN_IMAGE_GLYPH` for engines with a shader of their own.
- The world map sample fits a phone: the continent across the screen with the quest log under it, or beside it with
  the phone on its side.
- ruin's page on crates.io shows the README, with its pictures, and its description is the poster's tagline. Each of
  ruin's other crates has a short readme that points to ruin, and they link to the playground as their homepage.
- The ruin crate on crates.io is 2.5 MB, not 7.7: it leaves out its tests and the visual novel's pictures, which the
  `ruin` command installed from crates.io says where to find. A build from the repository keeps them.
- Ruin has a contributing guide, a bug report form, and a security policy that says how to report a problem privately.
- CI checks every dependency for known security holes and for its license, and fails a release that breaks Rust code
  without its changelog saying so.
- The Nightly runs a job again when GitHub had no Mac for it or its runner hung, so a release no longer waits for
  someone to restart it.
- The changelog holds the versions since 0.200; older ones are in `docs/changelog-0.1-0.199.md`.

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

## Older versions

[0.1.0 to 0.199.0](docs/changelog-0.1-0.199.md).
