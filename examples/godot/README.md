# Ruin in Godot

Ruin pages in Godot 4, through [godot-rust](https://github.com/godot-rust/gdext). It's a GDExtension
(a `cdylib`) with one node, `RuinView`, a `Control` that owns a Ruin `Document`, and a C# node for it,
[`RuinPage`](#c). The node loads an HTML file and its CSS, forwards Godot's input to it and shows the page. Godot's
own `RenderingDevice` draws it with Ruin's paint and effect shaders into a `Texture2DRD`. No wgpu.

The example project draws a page over a 3D scene: a sky, a light and a spinning cube, rendered in a
SubViewport the page is drawn over, so the page's glass (`backdrop-filter`) blurs the scene too. The page's
buttons are wired to GDScript through the `activated` signal. The same scene in C# is `csharp.tscn`, and `scene3d.tscn` is
a page with [a 3D scene of its own](#3d-scenes-in-a-page). In `panel.tscn` a page
[stands in the world](#pages-in-the-world).

## Building and running

You need Rust 1.93 or newer and Godot 4.4 or newer (tested with 4.7.2, which
[`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) gets with `install godot`).

```sh
cd examples/godot
cargo build                    # or --release; ruin.gdextension knows both
godot --headless --path project --import  # once: Godot registers the extension and the scripts
godot --path project
```

Importing works headless, but drawing needs a real GPU driver, so run the scene itself in a window. Vulkan is
the default (`--rendering-driver d3d12` works too on Windows).

This crate is outside Ruin's workspace, like `bench/`: it has its own `Cargo.lock`, and `cargo build` at the
repository root doesn't build it.

## A HUD for Godot's Third Person Shooter

<img src="shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera">

A page over Godot's [Third Person Shooter demo](https://github.com/godotengine/tps-demo): a tag with each robot's health
over its head, a warning when one takes aim, a radar, hit markers, and what the gun has done. Clone the demo, then:

```sh
python examples/godot/shooter/install.py path/to/tps-demo
```

It adds Ruin's extension, the page and [`hud.gd`](shooter/hud.gd), which reads the demo's nodes, and lists the script as an
autoload; the demo's own files stay as they are. `--film` adds the script that played for the clip.

The demo is by Juan Linietsky, Fernando Miguel Calabró and the Godot community: its code is MIT, its models and
textures [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/), with materials from GameTextures.com.

## Adding it to your project

Download `ruin-godot-X.Y.Z.zip` from [the newest release](https://github.com/Azazel-Labs/Ruin/releases/latest), unpack it, close Godot, and
run its `setup.bat` (`setup.sh` on a Mac or Linux) with your project's folder. It installs Rust if you say so, builds the
extension for your computer with [Ruin from crates.io](https://crates.io/crates/ruin), and puts it in the project's
`addons/ruin`, with the C# node. A newer release's does the update. For the other systems you ship on, run it there too:
each adds its library to `addons/ruin/bin`. There's no NuGet package to add: Godot compiles the C# in `addons/ruin` with
your own.

From a checkout of Ruin, `python examples/godot/install.py path/to/your/project` does the same with the Ruin that's in it.

Emoji are drawn in Google's Noto Color Emoji, which is built in, unless a font of the page's has them. It
adds 5 MB, and `install.py --no-emoji` leaves it out. The font is under the SIL Open Font License: ship [its text](../../crates/ruin-emoji/OFL.txt) with your game
(`install.py` puts it in `addons/ruin`).

On a build server, or wherever `.godot` starts out empty, name the extension before a first `godot --headless --import`:

```sh
mkdir -p .godot && echo "res://addons/ruin/ruin.gdextension" > .godot/extension_list.cfg
```

Without that, Godot up to 4.8 does the import and then crashes as it quits, with any extension that adds a class
([godotengine/godot#111048](https://github.com/godotengine/godot/issues/111048)). The setup does it for you on
your own computer.

While you make the game, a page opens again when you save it, its style sheet or a picture of it, with what the player
typed and scrolled and the values from `set_data`. `page_loaded` comes again then, so set your texts and classes there. A
release export never looks.

## Exporting your game

Export as you do any Godot game. Three things to know:

- **Pages.** Godot leaves files it doesn't know out of a game, so add `*.html, *.css` (and what else your pages load
  that Godot doesn't import) to the preset's "Filters to export non-resource files".
- **Pages are read ahead.** The extension parses each page while the game is exported and puts what it found in the game, as
  `menu.html.cooked` beside the page, so the game doesn't parse it. There's nothing to turn on, and the export's log says
  what's wrong with a page, with its file and line. A page that changed since is parsed, as while you make the game.
- **Shaders.** The extension puts Ruin's shaders in the game already compiled, as Godot's Shader Baker does for the
  engine's own; there's nothing to turn on. On Direct3D 12, which new projects use on Windows, a game without them spends
  seconds compiling them the first time it starts. Godot compiles for the driver the editor runs on, and can't with
  `--headless`: the export warns when a Direct3D 12 game goes without. A project that ran on Direct3D 12 before has them
  in `.godot/ruin`, which a `--headless` export takes them from.

The rest of the work, compiling them for the player's own graphics card, only the player's driver can do. It does it the
first time the game shows a page, which can take it many seconds, and keeps the result. The game doesn't wait: Ruin's CPU
renderer draws the page meanwhile, and the GPU takes over when it can. Until then, `backdrop-filter` doesn't blur a
`scene`. A game that's quit in that time waits for the driver to finish what it's compiling.

## Your first page

The setup puts one in a new project: open `first_page/first_page.tscn` (`FirstPage.tscn` in a C# project, after building it once)
and press F6. By hand it's two files:

<!-- plugins/first-page/godot/first_page.gd -->
```gdscript
extends RuinView
## Your first page: first_page.html, beside this script. It shows these variables and calls these functions, by their names.

var gold := 40
var bag: Array[String] = []


func buy() -> void:
	gold -= 12
	bag.append("Lamp")
```

```html
<h1>{{gold}} gold</h1>
<button accesskey="b pad:north" on:activated="{{buy()}}" disabled="{{gold &lt; 12}}">Buy a lamp for 12</button>
<ul>{{for item in bag}}<li>{{item}}</li>{{/for}}</ul>
```

1. Write `hud.html`, and beside it a script `hud.gd` that extends `RuinView`. The script's name is how it finds the page.
2. Add a `RuinView` to your scene, in a `CanvasLayer` when the game has a camera that moves, and give it the script. Nobody has to
   size it: it fills the screen, wherever in the scene it is, or the control or container it's in.
3. Run the game, and change the HTML while it runs: it shows as you save it.
4. Press **Ctrl+Shift+W** for [Ruin's inspector](../../docs/inspector.md), which says of every element where its
   styles come from.

Clicks go to the page where it shows something, and to the game and the controls behind it everywhere else. When the page
should have them all, or none, [say so](#input).

## Using the node

Add a `RuinView` to a scene and set its properties:

| Property | Meaning |
|---|---|
| `page` | The HTML file. Without one, it's the file beside the node's script that has its name. `res://` and `user://` paths work, and the page's stylesheets, images and animations load from beside it. |
| `takes_input` | What the page keeps from the game and the controls behind it: the mouse where it shows something (`TAKES_SHOWN`, the default), the mouse everywhere (`TAKES_EVERYWHERE`), or nothing (`TAKES_NOTHING`). See [Input](#input). |
| `gpu` | Draw on the `RenderingDevice` (the default). Off, or when the device can't be had (the Compatibility renderer), the page is drawn by Ruin's CPU renderer into an `ImageTexture`. |
| `zoom` | CSS pixels to device pixels. The page is laid out at the node's size divided by it. |
| `follow_user_settings` | Tell the page [what the player set in their system](../../docs/engines.md#what-the-player-set-in-their-system) (the default): less motion, more contrast, the text size and the accent color. Off, for a game with settings of its own for them. |
| `on_screen_keyboard` | Type on Ruin's on-screen keyboard, which opens on the page and a gamepad can type on: turn it on for a console or a TV. Off (the default), a text field opens the system's own keyboard on a phone or a tablet. |
| `touch_device` | The gamepad that the page's [touch controls](#touch-controls) play as, by Godot's number for it: 0 unless you say, and -1 for none. |
| `touch_haptics` | Tick a phone's motor as a finger presses a touch control (the default). An Android export needs the VIBRATE permission for it. |
| `scene` | Optional: a SubViewport the page is drawn over. The node keeps it the node's size. On the GPU its picture is copied into the page's texture first (opaque), so `backdrop-filter` sees it. It's a frame behind, because the node draws before the viewport renders. |

Its signals say what the user did, each with the element's `id`:

| Signal | When |
|---|---|
| `activated(id)` | A button or link was clicked, or activated by a key or a gamepad. |
| `value_changed(id, value)` | A field, slider, checkbox, radio button or select changed. |
| `submitted(id, value)` | Enter in a text field. |
| `element_focused(id)` | The page's focus moved. |
| `tapped(id, at, count)`, `long_pressed(id, at)`, `swiped(id, speed)`, `pinched(id, pan, scale, degrees)` | What fingers did on a touch control that takes `gestures`. |
| `scene_clicked(id, node)` | A node of the 3D scene in an element was clicked: its name, or that of the nearest group around it that has one. |
| `page_loaded()` | The page opened, or opened again: write the game's state into it here. |

`get_element` gives an element to keep in a variable, and `get_row` a row of a list by its `data-key`:

```gdscript
@onready var hud: RuinView = $Hud
@onready var play := hud.get_element("play")
@onready var potion := hud.get_row("shop", "potion") # <ul id="shop">{{for item in shop key item.name}}<li>

func pause() -> void:
	play.text = "Resume"
	play.set_class("paused")
	if potion.exists():
		potion.scroll_into_view()
```

It's a name that's looked up each time it's used: it's still good when the page was opened again, and a row is found wherever its item is
by now. `text`, `value` and `rect` are properties, and what else the methods below do to an element is a method of it, such as `set_style`,
`append_html`, `focus` and `activate`. Using one that the page doesn't have is an error in Godot's output that names it.

Its methods read and change the page's elements, by `id`. A row has a name there too, its list's `id`, a space and its key:
`set_element_class("shop potion", "sold", true)`.

- Text and markup: `set_element_text`, `get_element_text`, `set_element_html`, `append_element_html`,
  `remove_element`, `has_element`.
- Looks: `set_element_class`, `has_element_class`, `set_element_style`, `set_stylesheet`, and `set_text_fields`,
  which says from what sizes text is drawn from distance fields.
- Attributes: `set_element_attribute`, `get_element_attribute`, `has_element_attribute`, `remove_element_attribute`.
- Forms: `set_element_value` and `get_element_value`: text, a number, or a bool, by the control.
- Focus and place: `focus_element`, `get_focused_element`, `activate_element`, `scroll_to_element`,
  `get_element_rect`, `get_element_at`.
- What the page drew, as curves: `get_shapes` and `get_shape_outline` ([below](#a-pages-letters-and-lines)).
- What the page's markup reads and calls: `set_data`, `get_data`, `set_function` and `set_handler` ([below](#a-page-that-shows-the-games-values)).
- The game's textures as pictures on the page: `set_image_texture` ([below](#the-games-textures-on-a-page)).
- 3D scenes in elements: `set_element_scene`, `set_element_camera`, `set_scene_property`, `set_scene_transform` and
  `get_scene_node_at` ([below](#3d-scenes-in-a-page)).
- The page: `load_html` shows markup from a string, `reload` opens the page again, `is_page_loaded` and
  `get_diagnostics` say how it went.

Those that change an element return whether the page has it. Godot's help (F1) has them all. See
[demo.gd](project/demo.gd) for a game's side.

### A page's letters and lines

`get_shapes` says what the page drew in its last frame as shapes, not pixels: each letter, box, border and vector path, with its
element's `id`, its place and its color at that moment of a transition. `get_shape_outline` has the curves around one, as
`Curve2D`s. So nodes, particles and paths can be made of a page, and follow it:

```gdscript
var shapes := $Hud.get_shapes()
for i in shapes.size():
	var shape: Dictionary = shapes[i]
	if shape.id == "title" and shape.kind == "letter":
		# Shapes with the same key have the same outline: keep what you make of one by it.
		for curve: Curve2D in $Hud.get_shape_outline(i).curves:
			var line := Line2D.new()
			line.points = shape.transform * curve.tessellate()
			line.default_color = shape.color
			line.width = 2
			$Hud.add_child(line)
```

Shadows, pictures, emoji, effects and what's drawn in perspective aren't among them.

### The game's textures on a page

Any `Texture2D` can be a picture on the page, what a camera draws into a `SubViewport` among them:

```gdscript
set_image_texture("minimap", $MinimapViewport.get_texture())  # <img src="minimap">, or url(minimap) in the page's styles
```

The page draws from the texture itself, which is never copied, so what the camera draws shows each frame, with the page's
corners, fits, masks and filters. Say `RuinView.TRANSPARENT` after it for a viewport whose background is
transparent, or `RuinAlpha.Transparent` in C#. It stays for the pages opened after
this one, and `null` takes it back.

### 3D scenes in a page

<img src="scene3d.webp" width="100%" alt="A page in Godot: a planet with a ring, two moons on their orbits with their names over them, one with a station, and a card that says what was clicked">

An element can show a 3D scene: spheres, blocks, lines, rings and text, lit and with depth, for a map, a model of a ship or
a diagram. It's a `<scene>`, written as [Ruin's guide](../../docs/guide.md) shows, and it takes the page's CSS variables:

```gdscript
func _on_page_loaded() -> void:
	set_element_scene("system", FileAccess.get_file_as_string("res://pages/system.scene"))
	set_scene_property("system", "Lumen", "fill", "gold")

func _process(_delta: float) -> void:
	set_scene_transform("system", "inner", Transform3D(Basis(Vector3.UP, time), Vector3.ZERO))
	set_element_camera("system", camera_position, Vector3.ZERO, 38)
```

Its nodes go by their `name`, and `scene_clicked` says which was clicked. The GPU draws it with the samples a pixel that Project
Settings has under Anti Aliasing, MSAA 3D, none by default. These are Ruin's own shapes, not Godot's nodes: to show Godot's
own 3D in a page, give it [a SubViewport's texture](#the-games-textures-on-a-page). For a scene file in an exported game, add
`*.scene` to the files the preset takes. `scene3d.tscn` is the example in the picture.

### Pages in the world

<img src="panel.webp" width="100%" alt="A curved panel stands over a bed of ferns at dusk: buttons for the time of day, one of them lifted off it, and sliders for a lamp and for how fast the plants turn">

Put the `RuinView` in a `RuinPanel3D`, and its page stands where that node is instead of on the screen:

```
Glasshouse
└─ Panel     RuinPanel3D   page_size 1000 x 560, width 1.9
   └─ View   RuinView      page res://pages/panel.html
```

Each camera draws it straight into its picture, with no texture of the page between. So it's as sharp as the screen from
any distance, what's in front hides it, and what the page lifts with `translateZ` stands off it.
[Pages in a 3D world](../../docs/world.md) says how to write one. `panel.tscn` is the example in the picture.

| Property | Meaning |
|---|---|
| `page_size` | The size the page is laid out at. |
| `width` | How wide the panel is, along its curve. Its height follows from `page_size`. |
| `curve` | How far it goes around its reader, in degrees; less than 0 bulges toward them. The page's own `-ruin-host-bend` comes first. |
| `bend` | Which way it goes: side to side, top to bottom, or both ways as a dome. |
| `resolution` | Pixels to one of `page_size` in its blurs, masks and faded groups. The rest needs none. |
| `brightness` | How bright its white is. Over 1, bright parts glow with the environment's glow. |
| `opacity` | How much of it shows. |
| `ghost` | How much of its text shows through what's in front. |
| `behind` | How much shows from behind, mirrored. |
| `scan_lines`, `fade` | Scan lines over it, and how far behind something it fades rather than ends. |
| `interactive` | Whether the mouse and fingers use it, where the viewport's camera sees it. |
| `pointer_color` | The mark that `point_at` leaves. |

It faces along its z axis, as a `Sprite3D` does. The view inside is the same node as on the screen, with the same signals and
methods, and in C# it's a `RuinPage`.

The mouse and fingers find panels by themselves, once no control on the screen has taken them. A crosshair or a hand points
with a ray:

```gdscript
func _process(_delta: float) -> void:
	$Panel.point_at(camera.global_position, -camera.global_basis.z)

func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("use"):
		$Panel.press()
	elif event.is_action_released("use"):
		$Panel.release()
```

`get_point_at` says which point of the page a ray meets, and `get_point_position` where in the world a point of it is. None of
them looks at what's between: check that with a ray of your own.

It needs the Forward+ or Mobile renderer and a camera with a perspective: with Compatibility, or an orthogonal camera, there's
no panel. It's lit by nothing, as a screen is, and drawn after the scene's see-through things, which don't cover it, and before
glow and tonemapping. It works with MSAA on both.

### A page that shows the game's values

A page can say itself what it shows, and the game give it the values:

```html
<p>{{gold}} gold</p>
<ul>
  {{for item in shop}}<li class:dear="{{item.price > gold}}">{{item.name}}: {{money(item.price)}}
    <button on:activated="{{buy(item)}}">Buy</button></li>{{/for}}
</ul>
<input type="range" value="{{volume}}">
```

```gdscript
func _ready() -> void:
	set_data("gold", 25)
	set_data("shop", [{"name": "Lamp", "price": 12}, {"name": "Map", "price": 40}])
	set_data("volume", 5)
	set_function("money", func(n): return "%d g" % n)
	set_handler("buy", func(item): set_data("gold", get_data("gold") - item.price))
	value_changed.connect(func(_id, _value): print(get_data("volume")))
```

**Or let your script be the page.** With no `set_data` at all, `{{gold}}` is the `gold` of the script that extends
`RuinView`:

```gdscript
extends RuinView

var gold := 25
var shop := [{"name": "Lamp", "price": 12}, {"name": "Map", "price": 40}]
var volume := 5

func money(n: int) -> String:
	return "%d g" % n

func buy(item: Dictionary) -> void:
	gold -= item.price
	shop.erase(item)
```

Nothing is registered, and nothing has to say that it changed: Ruin reads the variables the page uses each frame, writes what
differs, and sets `volume` when the slider moves. `value="{{item.count}}"` in a list sets that item's `count`, in your own
Dictionary or object. When they're on another node, the player say, it's `$Hud.bind_object(self)`
in its `_ready`.

- **A list** is an Array of Dictionaries, of plain values, or of objects with a script of their own: `{{item.price}}` is
  an `Item`'s `price`. A Dictionary is a list of its entries, `{{entry.key}}` and `{{entry.value}}`.
- **`buy(item)` gets the item itself,** and `buy(row)`, with `{{for item, row in shop}}`, its place in the list by now.
- **A function that says what to show** can read your variables: `func can_buy(price)` may compare it with `gold`.
- **A wrong name is a warning** with its line: ``hud.html:3:4: `helth`: hud.gd has no `helth`. Did you mean `health`?``

`set_data`, `set_function` and `set_handler` win over a variable or a function of the same name. They're also what's
cheaper for a list of thousands, which is only read when you give it.

With `set_data`, set a value again whenever it may have changed: only what reads it is written to the page, and rows are added, removed
and changed in place. A function works out what to show from its arguments, and a handler does something when an element
is used. Both are given what you gave `set_data`: an int is an int, and `buy(item)` gets your own Dictionary, so
`shop.erase(item)` works, and what's typed in `value="{{item.count}}"` is set in that Dictionary. For its place in the Array write `{{for item, row in shop}}` and `buy(row)`: it's the place
the item has now, even if the Array changed after the page was drawn. In C# there's less to do: [your class is the page](#your-class-is-the-page). A name the page reads and the game never gave is a warning with its line.
[docs/binding.md](../../docs/binding.md) has everything markup can say.

A script that extends `RuinView` can have any of Godot's callbacks, `_ready`, `_process`, `_draw` and `_gui_input`
included: none takes the place of one of Ruin's. What `_draw` draws goes over the page.

The node takes the mouse, the wheel, and keys and gamepads while it has focus. It shows the page's CSS cursor, uses
Godot's clipboard and gets the screen density from `DisplayServer.screen_get_dpi`. An input method, such as those that
Chinese, Japanese and Korean are typed with, composes in the page's text fields, with its candidates by the caret; nobody has
typed with a real one there yet. `<img src="pad:south">`
shows [that button](../../docs/input.md#pictures-of-the-buttons) as it is on the gamepad in use, or its key for the keyboard
and mouse. In a window that the project stretches (Display, Window, Stretch), the page is laid out as the project says and drawn
with the window's own pixels, so its text is sharp.

### Input

`takes_input` says what the page keeps from what's behind it, be that the game, Godot's own buttons or another page:

- **`TAKES_SHOWN`**, the default: the mouse and touches where the page shows something, and all over it when its `html` or
  `body` has a background or a modal dialog is open. Elsewhere they go to what's behind, `mouse_filter` or not.
- **`TAKES_EVERYWHERE`**: the mouse and touches anywhere on it, for a page that's a window.
- **`TAKES_NOTHING`**: the page hears all of the player's input before any control, and all of it goes on: for one that only
  watches.

An element that lets clicks by has `pointer-events: none`. A heading is as wide as what it's in, so a HUD wants that on `body`,
and `pointer-events: auto` on its panels.

**Keys for buttons.** `<button accesskey="m pad:select">Map</button>` is pressed with M and with Select, whichever page or
control has the focus, unless the player is typing. So a HUD made of several pages hears its keys as one would, with nothing to
set up. A key that no page has goes on to your `_unhandled_input`. A page that takes everything keeps them from the pages
behind it, by their order in the tree. [docs/input.md](../../docs/input.md#a-key-for-a-button-accesskey) has the names of the keys.

A script on the page with a `_has_point` of its own decides instead of `takes_input` where the page is.

### Touch controls

Fingers reach the page as fingers, each its own, and the mouse that Godot makes of the first one is left out. An element with
a `touch-control` is a stick, a d-pad or a button of a gamepad ([docs/touch-controls.md](../../docs/touch-controls.md)):

```html
<link rel="stylesheet" href="ruin:touch">
<div id="move" touch-control="left-stick" touch-origin="floating"></div>
<button id="jump" touch-control="south">Jump</button>
<div id="look" touch-control="look gestures"></div>
```

The view sends what they hold as `InputEventJoypadButton`s and `InputEventJoypadMotion`s of gamepad `touch_device`, so the
project's input actions work as they are, and so do `Input.get_joy_axis(0, JOY_AXIS_LEFT_X)` and the rest. What a camera turns
by is `take_look()`, each frame. The controls hide while the player uses a gamepad or a keyboard, and come back at a touch.

### Translation

A page's words are translated as the rest of the game's are, by the project's translations. Write them in the page, with a key
beside each ([localization.md](../../docs/localization.md)):

```html
<button>{{t('repair', 'Repair all of it')}}</button>
<p>{{t('crew', '{count} hand', plural: '{count} hands', count: crew)}}</p>
```

**For translators.** In Project Settings, Localization, Template Generation takes a page as it takes a scene, and puts its words in
the POT file. A message's key is its context, that of `t_attr('repair', 'title')` is `repair.title`, and the words Ruin says
itself, such as Copy in a text field's menu, are there with the context `Ruin`. A translation in a CSV file has the page's keys
in its first column.

**In the game.** Nothing to call: the page has the player's language when it opens, and changes with
`TranslationServer.set_locale`. What has no translation shows the page's own words. The node's `auto_translate_mode` and
translation domain count as they do for a Label, and Godot picks the plural that `count` needs. It writes a number as `1250`:
give the page text for one written the language's way.

**`lang` and `dir`.** A page that has keys gets the language's `lang` on its `html` element, and `dir="rtl"` for Arabic or
Hebrew, so its layout turns around. While the game isn't translated to the player's language, it has its own. Put `dir="ltr"`
on an element inside it that should never turn.

### Screen readers

In Godot 4.5 and newer a screen reader reads the page as part of the game: what each thing on it is, its name, value and
state, where the focus is, and what `aria-live` announces. What the reader clicks or steps is the user's own input, signals
included. There's nothing to turn on: Godot does it while a reader runs, unless the project's **Accessibility > General**
settings say otherwise. To have it without one, for a tool that shows the elements, start Godot with
`--accessibility always`. Godot has no headings and no landmarks: they're panels, which it names in words on Windows and
macOS.

A player who has no screen reader can have the page read to them. Set `read_aloud`, and it says what a screen reader would:
what the focus comes to, what the player changes, and what the page announces. Godot's own text to speech says it once
**Audio > General > Text to Speech** is on in the project's settings, `voice_rate` times as fast as the system's voice. The
signal `spoken` has each line for a voice of the game's own. `read_focus()` says again where the player is, `read_page()` reads
the page out, and `set_voice_word("button", "Schaltfläche")` gives the voice's own words in another language.

## C#

In a .NET project the node is `RuinPage`, a Godot C# class like one of your own.

### Your class is the page

Inherit `RuinPage`, and the page beside your class shows its properties and calls its methods, by their names:

<!-- examples/godot/project/shop/Shop.cs -->
```csharp
public record Item(string Name, int Price);

public partial class Shop : RuinPage
{
    public int Gold { get; set; } = 25;
    public List<Item> Items { get; } = [new("Lamp", 12), new("Rope", 3), new("Map", 40)];

    private void Buy(Item item)
    {
        Gold -= item.Price;
        Items.Remove(item);
    }
}
```

<!-- examples/godot/project/shop/shop.html -->
```html
<h1>{{gold}} gold</h1>
{{for item in items}}<div class="item">
  <span>{{item.name}}, {{item.price}} gold</span>
  <button on:activated="{{buy(item)}}" disabled="{{item.price > gold}}">Buy</button>
</div>{{/for}}
{{if !items}}<p>Sold out</p>{{/if}}
```

`AddChild(new Shop())` shows it, or add the class to a scene as any node. That's all of it: [the scene](project/shop.tscn)
is `godot --path project res://shop.tscn`.

- **The page is found by the class's name.** `PauseMenu.cs` shows `PauseMenu.html`, `pause_menu.html` or `pause-menu.html` in
  the same folder, unless you set `Page`. It fills its parent, or the screen, unless you give it a size or anchors.
- **An ordinary property is enough,** or a field, private ones too. `{{max_health}}` and `{{maxHealth}}` are both `MaxHealth`.
  Each frame, Ruin reads the ones the page uses and compares them with what it shows, so there's nothing to call when one
  changes, and `bool Low => Health < 20` works. You can set them before the page is open, or without one.
- **Lists** are anything C# can go through: a `List<T>`, an array, a LINQ query. `{{item.name}}` is the object's `Name`.
- **`buy(item)` gives your method the object itself,** out of your list. Numbers, texts and bools go as they are.
- **`buy(row)` gives its place,** an `int`: `{{for item, row in items}}` names it. It's the place of what was pressed, even if
  the list has changed since it was drawn, and nothing is called for an item that's gone.
- **A `Dictionary`** is a list of its entries: `{{for entry in prices}}`, then `{{entry.key}}`, and `{{entry.value}}` or
  `{{entry.value.price}}`. `buy(entry.key)` gives the key.
- **`{{percent(health, max)}}`** shows what your `Percent` returns.
- **`value="{{volume}}"`** goes both ways: a slider moves, and `Volume` is set. If its setter clamps it, the slider follows.
- **`style:width="{{health + '%'}}"`** sets a style, every frame if you like ([how](../../docs/binding.md#what-markup-can-say)).
- **A button by its id** is `this["pause"].Pressed += Pause;`, at any time, before the page is open too.
- **A wrong name is a warning** with its line: ``hud.html:3:4: `helth`: Hud has no Helth. Did you mean Health?``

Reading a list of a thousand rows every frame takes time and makes garbage, so page through one that long. `SetData`,
`SetList`, `SetFunction` and `SetHandler` are there as well, and win over a member of the same name.

[docs/binding.md](../../docs/binding.md) has everything markup can say.

### The node

- It's in the Add Node dialog and has the same properties in the inspector. `new RuinPage { Page = "res://hud.html" }`
  and `GetNode<RuinPage>("Hud")` work too.
- Its signals are C# events, and its methods are typed, with their docs in your editor.
- You can inherit it and override any callback, with no `base` call to remember.
- `page["count"]` is an element, with `Text`, `Value`, `Checked`, `Rect`, `SetClass`, `SetStyle` and the rest. With a
  wrong `id` they throw, and `Exists` is false. The methods are there as well: `SetElementText("count", "3")` returns
  false.
- `page["shop", "potion"]` is the row with that `data-key` in the list `#shop`, wherever it is by now.
- Keep either in a field. It's looked up each time it's used, so it's still good when the page was opened again.
- In the inspector, and to GDScript, its names are C#'s: `Page`, `Activated`, `SetElementText`.

See [Demo.cs](project/Demo.cs) and `csharp.tscn`.

### "Godot doesn't generate C# for a GDExtension's classes"

It doesn't: Godot makes its C# classes when the engine is built, so an extension's aren't among them, and to C# an
extension's node is its nearest built-in class. `RuinView` is a `Control`. The usual way around that is a generated
wrapper that calls it by name, which you can't inherit, make with `new` or get from `GetNode<T>`.

`RuinPage` isn't a wrapper around a node somewhere else. It's a C# class that inherits `Control`, which Godot supports
in full, and the extension has a node inside it (an internal child, which `GetChildren` leaves out) that draws on it and
takes its input. So there's no glue for you to write.

What to know about it:

- It's `RuinPage` and not `RuinView`, because Godot can't tell two classes of one name apart in its dialogs. In a .NET
  project both are in the Add Node dialog. Take `RuinPage` for C#.
- To use a `RuinView` that's already in a scene from C#, put a script that inherits `RuinPage` on it.
- [RuinPage.g.cs](project/addons/ruin/RuinPage.g.cs) is generated from the extension's source by
  [csharp.py](csharp.py). CI fails when it's out of date, and the C# self-test compares it with what Godot says the
  extension registered.
- A call goes through Godot's `Call`, as any C# call to an extension does. That's cheap for a UI's text and classes, and
  nothing goes through it for a frame or for input.
- The page doesn't run in the editor, as `RuinView`'s doesn't.

To build the demo's C#, use Godot's .NET build:

```sh
cd examples/godot
cargo build
dotnet build project/RuinInGodot.sln
godot --headless --path project --import  # once
godot --path project res://csharp.tscn
```

## Development inspector

**Ctrl+Shift+W** opens [Ruin's inspector](../../docs/inspector.md); the same shortcut, Escape
or its Close button closes it. Pick selects an element without activating it, Cost records what frames cost and why, and
Draw captures a frame and steps through what it drew. `show_inspector(true)` opens it from a debug menu. It
doesn't open over a page in the world. The panel has its own document, texture and renderer, so it
does not change the inspected tree. It works with both RenderingDevice and the CPU fallback, follows the
view's size and zoom, and releases its textures and rendering resources when closed. It stays open, with what you
picked, when the page's files are saved; `reload` and another page close it. Pointer gestures keep their original owner across the panel edge.

The sample enables the `inspector` Cargo feature by default. Exclude the overlay, shortcut, reflector and
inspector widgets from a shipping extension with:

```sh
cargo build --release --no-default-features --features emoji
```

That leaves out the self-test nodes too (the `selftest` feature). The setup builds it with the inspector and without those nodes, and
`--no-inspector` leaves both out. In a release export the shortcut does nothing either way.

Features are additive: another dependency enabling `ruin/reflector` or `ruin/widgets` still includes those
libraries. The feature-disabled sample itself requires neither.

The dedicated runtime test uses Godot key/mouse events and checks CPU/GPU overlay images, picking, resizing
and close/reopen behavior:

```sh
godot --path project res://inspector-selftest.tscn
```

## The self-tests

Four play a page through the node's API and as a user, and need no window:

```sh
godot --headless --path project res://api-selftest.tscn
godot --headless --path project res://takes-selftest.tscn   # a page's size, and whose the clicks and keys are
godot --headless --path project res://csharp-selftest.tscn  # Godot's .NET build, after dotnet build
godot --headless --path project res://binding-selftest.tscn  # the same, for a class that is its page
```

And one has the editor list a page's words for translators:

```sh
python translation_test.py path/to/godot
```

The next checks the drawing:

```sh
godot --path project res://selftest.tscn [--rendering-driver d3d12] [-- --ruin-save]
```

So does the last, for pages in the world: it reads what cameras see, with and without MSAA, and uses a panel with the mouse
and with a ray. Run it with `--rendering-method mobile` too.

```sh
godot --path project res://panel-selftest.tscn [--rendering-method mobile] [-- --ruin-save]
```

`selftest.tscn` opens a window, draws 15 pages (the pages in `project/pages` and several of `examples/`) on the GPU, reads
each frame back and compares it with Ruin's CPU renderer, once drawn with the shader for whole pages and once with the
three that stand in for it while it compiles. Then it changes each page and compares again: a
class change, a text change, a hover, and a wheel scroll where the page scrolls. These cover the full,
paint-only and nothing-changed paths. It prints one line a check and exits by itself with
`RUIN SELFTEST PASSED` (exit code 0) or `FAILED` (exit code 1). A check fails if a pixel differs by more
than 3 in a channel. With `-- --ruin-save`, or when a check fails, it writes both frames and their difference as PNGs to
`user://ruin-selftest/`.
Then it draws the pages every renderer of Ruin's is compared on (`ruin::test::PAGES`), and each of their changes.
Then it draws two 3D views, and compares them as their cameras move, a model fades, one changes size, goes and comes back:
the CPU smooths edges with its samples in other places than a graphics card, so up to 1.8 pixels in 100 may differ there.
It also checks that a page is drawn again after a resize, a zoom, a hover, a lost texture, an animation, a moving
`scene`, and when the GPU takes over from the CPU, and isn't drawn while nothing on it changes.

[selftest.html](project/pages/selftest.html) covers gradients (linear, radial, conic), an isolated layer
and plain opacity, a rounded clip, transforms, a box shadow, a transition, `filter` (blur, drop-shadow,
grayscale, sepia, hue-rotate, saturate, contrast), `backdrop-filter` (over the page and inside an isolated
layer), an image, inline SVG, a dashed border and styled text.

## How it's put together

| File | Does |
|---|---|
| [view.rs](src/view.rs) | `RuinView`: properties, the frame loop, input, the signals |
| [elements.rs](src/elements.rs) | `RuinView`'s methods on the page's elements |
| [scenes.rs](src/scenes.rs) | Its methods on the 3D scenes in them |
| [surface.rs](src/surface.rs) | The canvas item the page is drawn in, under the control's own drawing |
| [jobs.rs](src/jobs.rs) | The threads big batches of work are split across, which end before Godot unloads the library |
| [files.rs](src/files.rs) | Reads a page's files from Godot's file system, and says when one changed |
| [page.rs](src/page.rs) | Opens a document, runs a frame, the CPU's drawing: the fallback, and while the shaders compile |
| [sync.rs](src/sync.rs) | Keeps a `RenderCore` in step with the document through `ruin::ScaledList`: a time step, a patch, a splice or a full build |
| [gpu.rs](src/gpu.rs) | The `RenderingDevice` backend: buffers, atlases, layer targets and passes |
| [gpu/programs.rs](src/gpu/programs.rs) | The shaders and their pipelines, made once for every page, in the background |
| [background.rs](src/background.rs) | Slow calls to Godot, on Godot's own threads |
| [gpu/views.rs](src/gpu/views.rs) | 3D views: their geometry's buffers, and a draw list with depth and samples for each, into the texture the page draws it from |
| [gpu/views/programs.rs](src/gpu/views/programs.rs) | Their pipelines, made the first time a page has a view |
| [gpu/backdrop.rs](src/gpu/backdrop.rs) | `backdrop-filter`: the copy of what's under the box, and the filter passes after it |
| [panel.rs](src/panel.rs), [panel/pointer.rs](src/panel/pointer.rs) | `RuinPanel3D`, and the mouse and fingers on it |
| [panel/effect.rs](src/panel/effect.rs) | The compositor effect that draws panels for each camera |
| [gpu/world.rs](src/gpu/world.rs) | The page's draws in a camera's picture, and their pipelines |
| [gpu/samples.rs](src/gpu/samples.rs) | The scene's depth without MSAA, for the Mobile renderer, which doesn't make it |
| [build.rs](build.rs), [shader.rs](src/shader.rs) | The shaders, translated to SPIR-V with naga as the extension builds, one module a stage |
| [baked.rs](src/baked.rs) | The shaders compiled for Godot's driver: read from the game, or compiled once and kept |
| [baked/export.rs](src/baked/export.rs) | The export plugin that puts them in the game |
| [paint_godot.wgsl](src/paint_godot.wgsl), [fx_godot.wgsl](src/fx_godot.wgsl), [view3d_godot.wgsl](src/view3d_godot.wgsl), [world_godot.wgsl](src/world_godot.wgsl) | Bindings for Ruin's shader math in Godot's model |
| [scene_godot.wgsl](src/scene_godot.wgsl) | Copies the `scene` into the page's texture |
| [touch.rs](src/touch.rs) | The page's touch controls as a gamepad of Godot's |
| [listen.rs](src/listen.rs) | What a page hears without being under the mouse or having the focus |
| [input.rs](src/input.rs) | Godot input events, key names and cursors in Ruin's terms |
| [access.rs](src/access.rs) | The page for screen readers: Godot's accessibility elements, kept as the page is |
| [voice.rs](src/voice.rs) | The page read aloud |
| [language.rs](src/language.rs) | The page in the player's language, and its words in the editor's POT file |
| [inspector.rs](src/inspector.rs) | Optional inspector surface; its input goes through `ruin::reflector`'s router |
| [selftest.rs](src/selftest.rs) | `RuinSelftest` |
| [addons/ruin](project/addons/ruin) | The C# node, and [csharp.py](csharp.py), which generates its API |

`RenderingDevice` has no dynamic uniform offsets and no base instance, so the bindings read every record from
storage buffers, and each draw gets a 16-byte push constant with its first instance, its pass's globals
slot and its first vertex. The shader math is Ruin's own (`ruin::render::SHADER_CORE` and `ruin::fx::SHADER_CORE`). Only the
bindings are written here, so the two can't drift. Each frame copies only what Ruin lists as written:
contiguous buffer writes go in one `buffer_update`, and atlas writes are packed into one staging texture and
copied into place. A backdrop closes the target's draw list, copies the region under the box with
`texture_copy`, draws its filter passes, and opens the list again over what it holds.

A 3D view is drawn when what's in it, its camera or its size changes, before the page is, from what
`ruin::render::Passes3d` lists. A camera that moves writes its place and nothing else. Until its pipelines are made, which
starts with the first view a page has, its picture is the CPU's.

The node draws the page only in a frame where what it shows changed, and uploads only what changed. Over a `scene` it
draws every frame, as the scene behind it may have moved.

The node renders on the main thread, through the main `RenderingDevice`, once every node's `_process` is done. That
works with Godot's default thread model. With the render thread separate, the calls would have to move to
`RenderingServer.call_on_render_thread`. The same goes for panels, though Godot calls their effect itself.

## Not done yet

- `<canvas>` elements for the game to draw in are skipped (Ruin's host items).
