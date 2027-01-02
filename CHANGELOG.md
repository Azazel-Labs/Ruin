# Changelog

## 0.222.0

**Websites in the Browser component have the scrollbars they were designed with.** Its pages can use `::-webkit-scrollbar` and
its `-thumb`, `-track`, `-track-piece`, `-button` and `-corner`: sizes, colors, gradients, borders, rounded corners and shadows, with
`:hover` and `:active`, or `display: none` to have none. No standard has these, so pages of your own still can't use them:
`scrollbar-width` and `scrollbar-color` are for those.

**`content` takes images.** `content: url(coin.png) " 250"` puts one on the line with a `::before`'s or `::after`'s text, and gradients
and `image-set()` work too.
- An image alone is what the box is: `width`, `height` and `object-fit` size it as they do an `img`.
- On an element, `content: url(logo.svg)` shows the image in the place of what the element holds.
- A screen reader says what comes after a `/`: `content: url(logo.svg) / "Acme"`.

**In C++, an element of a page has everything on it,** with the new header `ruin_element.hpp`: `ruin::element(doc, "shop").children()`,
`row.set_text("Potion")`, `row.set_class("new", true)`, `list.add_element("li", {{"class", "row"}})`. It needs C++17, and neither
exceptions nor RTTI. A misspelled `id` says so to your own log. [Elements in C++](docs/guide.md#elements-in-c)

**A page can have its boxes on whole pixels.** `-ruin-box-rendering: crisp-edges`, on `:root` or on one element, draws the edges of boxes, borders, outlines and tables' lines at the nearest pixel of the screen, so that all are sharp, as browsers do. Without it a box is drawn where layout has it, as before, so that it moves smoothly.

**In C#, an element of a page is a value with everything on it:** `doc.Element("list").Children`, `row.Text = "Potion"`,
`row.SetClass("new", true)`, `e.Element.Text` for the element an event happened to. An id that isn't there says so when it's
used: ``no element has the id `shop` ``. It's still a `ulong` wherever one is asked for. [Elements in C#](docs/csharp.md#elements)

**A page can hold its files itself, in `data:` addresses:** `url("data:image/svg+xml,...")` and `data:image/png;base64,...` work for pictures,
style sheets, fonts and Lottie animations, in every engine and from C. Ruin reads them without asking the app for a file.
Only the browser component did before. An app that loads what `wanted_images` names by itself reads them with
`ruin::document::data_address`.

**Wrappers with no box.** `display: contents` takes an element's own box away and leaves what's in it to the grid, flex row, table or
text around it, so a component or a list can hold several cells of one grid: `.row { display: contents }`.
- What's in it still inherits from it, and its text is clicked and read as its own.
- It works around the shapes in an svg, on `::before` and `::after`, and in live changes.
- `ruin check` says when the rule that takes a box away also gives it a padding, a background or a place in a grid.

**Docs you can start from.** [Getting started](docs/start.md) goes from an empty folder to a window with working UI, with a whole program to copy for each way of writing it: HTML and CSS, immediate mode and widgets. The [API docs](https://docs.rs/ruin) open with one too, and the common widgets each have an example. [All the docs](docs/README.md) are listed by subject.

**An element is an object in Python, Godot, Unreal and Rhai too, to keep in a variable.** In Python that's `play = page.element("play")`, then
`play.text = "Resume"`. It's looked up when it's used, so it still works after the page is loaded again. A row of a list is
`page.row("shop", "potion")`, by its `data-key`, wherever it is now.

**Keep the Play button in a variable, and it still works after the page is loaded again.** An `ElementRef` is an element's name, which finds it when
it's used: `let play = ElementRef::id("play")`, then `play.of(&mut doc).set_text("Resume")`. `ElementRef::row("shop", "potion")` is the row of an
item in a list with a `data-key`, wherever it is now. It remembers what it found, and searches only when that isn't there any more.

**Godot: your first page is there when the setup is done.** It adds a small one to a new project, with its script beside it:
open the scene, press F6, and change the HTML while the game runs. A page that nobody sized now fills the screen wherever you
add it, under a `Node2D` too, where it showed its corner. `hud.gd` finds `hud.html` by its name, as C# classes do. The inspector
is in the library the setup builds, and Ctrl+Shift+W opens it in a game run from the editor.

**Godot: clicks go through a page where it shows nothing,** to the controls and the game behind it, with no `mouse_filter` to
set. `takes_input` (`TakesInput` in C#) has the page keep all of them, as a window does, or none.

**Masks of pictures.** `mask-image` takes picture files, so an icon can be any color:
`background: currentColor; mask: url(icon.svg) center / contain no-repeat`.
- It takes several images, too, joined as `mask-composite` says. Two of them draw a border with a gradient: `background: linear-gradient(red, blue);
  padding: 2px; mask: linear-gradient(#000, #000) content-box exclude, linear-gradient(#000, #000)`.
- All of it works on the shapes in an svg, which took only an svg `mask` before. `width` and `height` in a style sheet size an svg's `rect`.
- Masks fade into each other in keyframes and transitions, picture or gradient, and what a gradient hides isn't clicked.

**`line-clamp` works on whole blocks, as in the current standard.** It counts the lines of the paragraphs, lists and other blocks
inside, and what comes after the last line kept takes no room and can't be tabbed to.
- `line-clamp: auto` keeps the lines that fit in the block's `height` or `max-height`.
- `line-clamp: 3 " (more)"` ends the last line in words of your own, and `line-clamp: 3 no-ellipsis` in nothing.
- `max-lines`, `block-ellipsis` and `continue` set each part by itself.
- `display: -webkit-box` with `-webkit-box-orient: vertical`, which `-webkit-line-clamp` needs elsewhere, is no longer a warning.
- The last line gives up whole words to make room for the ellipsis, where it gave up letters.
- `text-wrap: balance` balances the lines that are kept.
- `lh` and `rlh` are the font's own line height with `line-height: normal`, where they were 1.2 of the font's size.
- The margins of what is in a `fieldset` stay inside it, as the standard has it.

**A line behind a solid in a 3D view is dashed, and one inside it isn't.** Both were only drawn faint, so a wireframe in a ball looked like one behind it. They're as faint as before, and `Stroke::hidden` still sets how faint: 0 leaves them out and 1 draws them as if in sight, unbroken. On OpenGL and WebGL 2 both are dashed.

**The rows of a list follow their items:** `data-for="item in shop" data-key="item.name"`. When the shop is sorted, or something is
added above it, Potion's row stays Potion's, and goes where Potion goes: with its focus, what was typed in it, and the animation it's in
the middle of. Before, each row stayed in its place and showed another item. Without a `data-key` it's still so.
[Lists and records](docs/binding.md#lists-and-records)

**In Lua, an element of a page has everything on it:** `page:element("shop").children`, `row.text = "Potion"`,
`row:set_class("new", true)`, `list:add_element("li", { class = "row" })`. A misspelled `id` or name is an error at your line that
says what was looked for. [Elements in Lua](docs/lua.md#elements)

**Lumina: a HUD can be clicked, and its buttons can have keys.** While the cursor shows, a page opened as a `Hud` has the mouse where
it shows something, and `<button accesskey="m pad:select">` is pressed with its key or its gamepad button. Several pages share the
player's input, with the one opened last in front. `ERuinPage::Watch` opens a page that keeps none of it, and
`FRuinPage::HasPointer()` tells the game whether a click was for a page.

**Lumina: the setup comes with your first page.** `FirstPage`, in the module it copies, has a small HUD and the C++ that shows it,
and the setup's README says how your own game opens it.

**Masonry layout.** `display: grid-lanes` stacks cards of any height in columns, each in the column with the most room:
`display: grid-lanes; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 12px`.
- With `grid-template-rows` alone they're stacked in rows, from the side the text starts on.
- A card can span columns or ask for one (`grid-column: span 2`), `grid-auto-flow: dense` fills the holes above wide ones, and
  `auto-fill` and `auto-fit` count columns that are as wide as their content too.
- `fit-tolerance` says how much longer than the shortest a column may be and still take the next card in turn: `normal` (`1em`),
  a length, a percentage, or `infinite` for cards that go strictly from side to side.
- `column-rule` and `row-rule` draw lines between the columns, and between the cards of each.
- `flow-start` and `flow-end` are read wherever things are aligned.

**An engine can tell by a list's `data-key` which item was pressed.** `ruin_model_call_key` says which fields of an item the key of
the list that an argument is from reads, beside `ruin_model_call_origin`, which says which list and row that is.

**Remotes you swipe.** `Input::Swipe` takes a finger on a touch surface that isn't the screen, such as an Apple TV's
remote or a gamepad's touchpad. A swipe moves the focus as arrows do and goes on when it's flicked, scrolls, and winds a
slider, also round the edge like a knob. `Document::swipe_lean` lets what's focused lean toward the finger. In C it's
`ruin_document_swipe`, `ruin_document_swipe_end` and `ruin_document_swipe_lean`, and Lua, Python and C# have it too
([how](docs/input.md#remotes)).

**In Rust, an element has its own methods too:** `doc.element("health").set_class("low", true)`, `doc.element("name").value()`,
`doc.element("sure").show_modal(user)`. An `id` that isn't in the page is no panic: nothing's there to read, and what's set fails and says so. The
document's own methods that take a `NodeId` stay as they are.

**A 3D editor's boxes, cylinders and perimeter volumes have handles for their whole shape.** `GizmoFrame::prism` shapes a
perimeter volume: drag its corners along the floor, its walls in and out and its top and bottom up and down, drag from
an edge to add a corner, and drag a corner onto the next, or pick it and call `Prism::remove`, to take it out. `bounds_by`
adds handles on a box's corners, and `cylinder`, `capsule` and `cut_cone` have them at their ends and round them. With Alt held,
a shape grows from its middle.

**Subgrid.** A grid in a grid can share its rows or columns, so that the parts of cards side by side line up however long
each one's text is: `display: grid; grid-row: span 3; grid-template-rows: subgrid`.
- It works for rows, columns or both, in subgrids of subgrids, in masonry (`display: grid-lanes`), and where the text runs the other way.
- A subgrid can have a `gap`, padding and borders of its own, and place its items by the outer grid's line names or its own
  (`subgrid [start] [middle] [end]`).
- `column-rule` and `row-rule` draw lines in its gaps.

**In Swift, an element of a page has everything on it:** `RuinElement(doc, id: "shop")?.children`, `row.text = "Potion"`,
`row.setClass("new", on: true)`, `list.addElement("li", ["class": "row"])`. What isn't there is `nil`, and a misspelled `id` says so to
your own log. It's one file beside `ruin.h`, or a package that `cargo xtask wrappers` writes. [Ruin from Swift](docs/swift.md)

**Unity: clicks on a page stop there.** A button of Unity's own UI behind a page isn't pressed with it anymore, and
`EventSystem.current.IsPointerOverGameObject()` is true over a page. `takesInput` has a page keep every click, as a window does, or
none. Pages over one another share the player's input, so the one in front has the click.

**Unity: your first page is there when the setup is done.** Open its scene, press Play, and change the HTML while the game runs. An
overlay with no page to show says what to do about it.

**Unreal: pages share the screen, and the player's input.** Lay one page over another, or over Unreal's own widgets, each as big
as the screen: a click goes to what shows under it, and through the empty parts to what's behind. `SetTakes` has a page keep every
click, as a window does, or none, and `ERuinPage::Watch` opens one that only watches. A HUD made of three pages hears the keys of
its buttons (`accesskey`) as one page would.

**Unreal: the setup comes with your first page.** `Pages/first_page.html` is there to start from, and the plugin's README shows it
from a level in three steps of Blueprint, or a few lines of C++.

**A page can be a window over your game, or only watch.** `Document::set_takes` says what a page keeps from what's behind it:
the pointer where it shows something (`Takes::Shown`, as until now), anywhere on it, as a window does (`Takes::Everywhere`), or
nothing, for a panel over the whole screen that sees the input and leaves it to the game (`Takes::Nothing`). `Document::covers`
tells ahead whether a click there would be the page's. In C they're `ruin_document_set_takes` and `ruin_document_covers`.

**A button can have a key.** `<button accesskey="m pad:select">Map</button>` is pressed with M and with a gamepad's Select,
wherever the focus is. It's HTML's attribute, with a gamepad's buttons (`pad:select`) and the keys that type nothing
(`pad:key/Tab`) besides. `Document::access_key`, and `ruin_document_access_key` in C, ask a page that hasn't the keyboard, so a HUD
made of several pages hears its keys as one.

**In Bevy and macroquad, `#[derive(Bind)]` compiles in a game that patches Ruin.** With `ruin` under `[patch.crates-io]` in the
game's `Cargo.toml`, the macro looked for a dependency that the game doesn't have.

- Breaking: `flow::Style` has `scrollbars` in place of `scrollbar_width`, as a horizontal scrollbar can be thicker or thinner than a
  vertical one. Write `Scrollbars::new(15.0, 15.0)` where you had `15.0`.
- Breaking: `ClipPathValue` gains `Clipped`, for an element with the older `clip: rect()`. It holds the four edges and
  the `clip-path` beside them. A `match` on it needs an arm: `ClipPathValue::path` gives the `clip-path` alone, as
  before.
- Breaking: in Rust, `ContentPart` has a new variant, `Image`, for the images in `content`. A `match` on every part of a `Content`
  needs an arm for it.
- Breaking: in Rust, `ComputedStyle` gains `crisp_edges`, 0 unless a page asks for crisp edges, and `Decl` has
  `BoxRendering`, which a `match` on every declaration needs an arm for.
- Breaking: in C#, `Document.Element` returns an `Element`, which converts to the `ulong` it was. `ulong play =
  doc.Element("play")` and passing it to a call do what they did; for a list of numbers, a `var` that has to be one,
  or a test's `Assert.AreEqual` with a number, write `doc.Element("play").Node`. `Document.Events` returns
  `PageEvent[]`: each has `RuinEvent`'s fields and converts to one, so for an array of `RuinEvent` write `PageEvent[]`
  or `var`. `Element.cs` and `Element.g.cs` are new files beside `Ruin.cs`: a project that lists the bindings' files
  needs both.
- Breaking: `ruin::components::browser::url::data` is `ruin::document::data_address`, which is there without the
  browser component.
- Breaking: in Rust, `Display` has a new variant, `Display::Contents`. A `match` on every one of them needs an arm for it: an element with it
  has no box, and `Styles::laid_in` goes over what's laid out in an element with what's in such elements in their place.
- Breaking: in Godot, a script on a page no longer hears of the mouse in `_gui_input` where the page shows nothing, as
  that input goes to what's behind the page. Listen in `_unhandled_input`, or set `takes_input` to `TAKES_EVERYWHERE`
  and the page has it.
- Breaking: `mask: url(#id)` that names no `mask` element hides the box, as the standard says, where it was drawn whole. An svg's
  shape is still drawn.
- Breaking: in Rust, `ComputedStyle::mask` is now `ComputedStyle::mask_image`, a list of `MaskImage`s, which take the place of
  `MaskValue`. `ComputedStyle::mask_layer` takes the layer's index and returns a `MaskLayer` rather than a reference.
- Breaking: `Decl::Mask` is now `Decl::MaskImage`, and `Decl::MaskPosition`, `Decl::MaskSize`, `Decl::MaskRepeat`, `Decl::MaskOrigin`, `Decl::MaskClip`,
  `Decl::MaskMode` and `Decl::MaskComposite` each hold a list with a value for each layer. In transitions, `SoleImage::Mask` is `SoleImage::Masks`, and
  `AnimatedValues::mask` and `AnimatedValues::mask_layer` are `mask_image` and `mask_layers`.
- Breaking: `line-clamp` counts the lines of the blocks inside a block, too. In Rust, `ComputedStyle::line_clamp` is a `LineClamp`, with the
  number in its `lines`, and `Decl::LineClamp` is `Decl::Clamp`. `Spacing` has a new variant, `BlockEllipsis`. A `FontUnits` you
  make yourself needs its new field, `line`: how tall the font's lines are, in em. `flow::Style` has a new field, `clamp`, and
  its `item_is_table`, `item_is_replaced` and `item_is_compressible_replaced` are one, `item`: write `item: ItemKind::Table`
  for the first of them.
- Breaking: in Lua, `page:element` returns an element with everything on it, where it returned a number. For a
  function of the C API write `page:element("menu").node`, and to compare it with a number the C API gave,
  `page:element(node) == page:element "menu"`: LuaJIT calls a number and an element different, without an error. For
  an `id` that isn't in the page, `page:element` itself is no error anymore: the first use of the element is, and
  `page:element("menu").exists` asks.
- Breaking: in Rust, `ruin::style::computed::Display` has new variants, `GridLanes` and `InlineGridLanes`, and `ruin::flow::Display` has
  `GridLanes`. A `match` on every one of them needs an arm for those: treat them as `Grid` and `InlineGrid` where you don't care which.
- Breaking: `ruin::flow::Style` has a new field, `fit_tolerance`. Code that names every field needs it: `LengthPercentage::length(0.0)`, or
  end with `..Default::default()`.
- Breaking: a page whose `html` or `body` has a background takes the pointer anywhere on it, so `Response::taken`
  (`taken` in C and the engines) is true beside its elements too, though not beside the page. Until now a click on an
  opaque menu's empty part also fired the game's gun. For a page that should let those clicks by, take the background
  off, or put `pointer-events: none` on the element that has it, `html` or `body`, and `pointer-events: auto` on the
  page's panels.
- Breaking: in Python, a `@page.handler` and a `@page.function` get your own object, no longer a `dict` made of it:
  `finish(book)` gets the very `Book` that's in `page["books"]`, and `book.status = "read"` shows on the page.
  Breaking: for an item that's a dataclass, a named tuple or an object of yours, write `book.title` where you wrote
  `book["title"]`. A dict or a list is your own too, so take a copy where you change one and don't mean the page's,
  and what's in it is as you gave it: `12.0` stays a float, and an `Enum` member a member. For another language's
  layer over `ruin-app`, `Call` and `Function` have an `Argument` for each argument, its `value` and where it's from.
- Breaking: `GizmoInput` gains `from_middle`, and `HandleStyle` and `TransformGizmo` gain `locked`: make the first
  with `GizmoInput::new`, and end the others with `..Default::default()`. In C, `RuinGizmoInput` gains `from_middle`
  at its end, `RuinHandleStyle` gains `locked` after `hot`, and `RuinTransformGizmo` gains `locked` after `colors`; 0
  is what they did before. `RUIN_ABI_VERSION` is 27.
- Breaking: in Rust, `ruin::style::values::Track` has a new variant, `Subgrid`, and so does `ruin::flow::GridTemplateComponent`. A `match` on
  every one of them needs an arm for it: treat it as no template where you lay out grids yourself.
- Breaking: `ComputedStyle::row_gap` (and `Decl::RowGap` and `LayoutValues::row_gap`) is an `Option<Length>`, with `None` for `normal`, as
  `column_gap` was already. Read it with `.unwrap_or(Length::ZERO)`. A transition from `row-gap: normal` to a length changes at once.
- Breaking: `ruin::flow::DetailedGridTracksInfo` has a new field, `subgrid`: `false`, in one you make yourself.
- Breaking: an `<img>` of an SVG file with a `viewBox` and no `width` or `height` is as wide as the room it's in, as
  CSS has it, and not fitted in 300 by 150: give it a `width` for a size of its own. In Rust, `Picture` has `natural`,
  what the file says of its size, in place of `sized` and `proportional`. `Styles::natural_sizes` holds a
  `NaturalSize` for each image and no longer a pair: `insert(img, NaturalSize::of(width, height))`.
- Breaking: `overflow: auto` and `overflow: scroll` do nothing on a `<table>` or `display: table`, as CSS has it: such
  a table used to scroll. Put the table in a box that scrolls instead.
- The TV sample is an Apple TV app too, with its remote's buttons and swipes: `cargo xtask ios --run examples/tv` on a
  Mac ([examples/tv](examples/tv/README.md#on-an-apple-tv)). It hasn't run on a real Apple TV yet.
- `aspect-ratio: auto 16 / 9` gives a picture its own proportions once it's loaded, and 16 by 9 until then.
- In Bevy and macroquad, the setup adds a page to start from: `cargo run --example first_page` in your game.
- In Bevy, `RuinPage::takes` has a page keep all of its input from the game and the pages behind it, as a window does, or none.
- In macroquad, several pages share the player's input: update the one in front first, and the others have what it left. A struct
  with `#[derive(Bind)]` is its page's values and handlers there too.
- `bdi` and `bdo` work, and `dir` on an inline element sets its text apart, as in browsers: a name in Arabic or Hebrew
  no longer moves the number or the punctuation beside it. `<bdi>` is for text whose direction you don't know, as it
  reads the way its first letter does. A list's marker is set apart from its item's text the same way.
- The Browser component reads the `-webkit-` names websites still write, in style sheets and `style` attributes:
  `-webkit-transform`, `-webkit-user-select`, `-webkit-box-shadow` and the like for the properties Ruin has, the old
  flexible box, and `@-webkit-keyframes`. Text a website clamps to a few lines is clamped even in a `span`. It no
  longer warns of those that have nothing to do in Ruin, such as `-webkit-tap-highlight-color`. Pages of your own
  still take the standard names alone.
- `clip: rect(0, 40px, 20px, 0)`, which older sheets and screen reader classes use, clips boxes that are `absolute` or
  `fixed`.
- The JSON description of the C API says which functions are about one element, and what each is to it: a value to read, one
  to set, or a method. A wrapper for any language can [make such a type from it](docs/other-languages.md#an-element-type).
- In C, `ruin_document_has_class` says whether an element has a class, `ruin_document_contains` whether it's still in the
  page, and `ruin_clear_last_error` forgets the last failure, for a call whose answer could be one.
- **Python:** `text`, `value`, `checked`, `rect` and `exists` are properties, and `set_class`, `set_style`, `append_html`, `focus`, `click` and the rest
  are methods. Without the element they raise `ruin.NoElement`. The same object is there for Kotlin, Swift and Ruby.
- **Godot:** `$Hud.get_element("play").text = "Resume"`, and `$Hud.get_row("shop", "potion")`. In C#, where `page["play"]` was one already, a row is
  `page["shop", "potion"]`. Every method that takes an `id` takes a row's name too, `"shop potion"`.
- **Rhai:** `let play = by_id("play"); play.text = "Resume";`, and `row("shop", "potion")`. It was a number before.
- **Unreal:** `View->Element(TEXT("play")).SetText(TEXT("Resume"))`, and `View->Row(TEXT("shop"), TEXT("potion"))`. Its other methods take a row's name too.
- [One element, in Python](docs/python.md#one-element)
- It's `ElementRef.Id("play").In(doc)` in C#, `ruin::ElementRef::id("play").in(doc)` in C++, `RuinElementRef(id: "play").in(doc)` in
  Swift, and `page:element(ruin.ref "play")` in Lua.
- C has `ruin_document_find`, for a wrapper to make its own of: it takes a name and the number it gave before.
- [An element by its name](docs/guide.md#an-element-by-its-name)
- The ESP32 sample runs on a real board: the thermostat for the ESP32-2432S028R, the "cheap yellow display", which has
  its own touchscreen and draws all of it anew 61 times a second
  ([examples/esp32](examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- `::first-line` takes `vertical-align`: the first line's text, and the backgrounds behind it, move up or down in the
  block's line.
- `position: relative` with `top`, `left`, `right` or `bottom` moves an inline element such as a `<span>`: its text,
  its background and borders, and the boxes and inline elements in it, while the text around it stays where it is.
  `ruin check` said that the insets weren't used.
- `ruin::gpu::Renderer::with_blend_in_background` makes a renderer that blends in linear light without waiting for its
  shaders, as `Renderer::new_in_background` does for one that blends in sRGB.
- A backend that draws 3D views on its own GPU gets the same with `ruin_core_far_calls3d`: what to draw into a depth
  texture first, for `fs_hidden` to look up (`ruin.h` has the steps). One that goes on using `fs_flat` for hidden
  lines dashes them inside solids too.
- `<menu>` is a list, as HTML has it: its `<li>`s get the same marks, numbers and indents as in a `<ul>`. It was an
  unknown element.
- A page can say what language it's in with `<meta http-equiv="content-language" content="fr">`, for all of it that
  has no `lang` around it: `:lang()`, quotes, a font's shapes for the language and what a screen reader hears go by
  it.
- `text-indent` takes a percentage of its block's width, alone or added to a length: `text-indent: 10%` and `calc(5% +
  1em)`, with `each-line` too. It was ignored with a warning.
- `Document::text_content` is all the text in an element, and `Document::row_by_key` the row of a list with a key.
- Handles can be limited: `locked` in `HandleStyle` and `TransformGizmo` keeps axes or single sides as they are
  (`Locked::Y`, `Locked::all_but(Locked::X)`), and `PrismGizmo` turns moving, adding and removing corners, walls, top
  and bottom off one by one. C has all of it as `ruin_gizmos_*`, and C# in `Gizmos3D`.
- Samples for small devices with 16-bit screens share one painter, in which a device can fill boxes and draw letters
  with hardware of its own, and send one part of the page while it draws the next
  ([examples/small](examples/small/README.md#drawing-in-16-bit-colors)). The Raspberry Pi Pico's whole screen takes 23
  ms instead of 77 in its emulator.
- `unicode-bidi` puts text that mixes left-to-right and right-to-left in the order you mean. `isolate` keeps a name or
  a number in the other direction from moving the words around it, `embed` gives part of a text its own `direction`,
  `bidi-override` turns every letter, and `plaintext` goes by the text's first letter.
- In C#, Unity, Godot, Unreal, Lumina and Lua, `buy(item)` isn't called when the object that was pressed has gone from
  its list, even if a new one that's like it has taken its row. It's told by the object itself, or by the list's
  `data-key`. In a list whose objects were all made anew, `buy(item)` gets the one that's in the list now.
- A box with a `z-index` below 0 in an absolute box that nothing positioned is around goes under that box, as it does
  in browsers, where Ruin kept it over the background.
- In the Bevy sample, pages show as soon as the shaders they need have compiled, instead of when all of Ruin's have,
  the first time a game runs on a graphics driver.
- An inline element with a block in it, such as a link around a card, is split around the block as CSS has it: its
  text before the block is on the line it starts on, with the text before the element, and its text after is on the
  line that goes on after it. It was a block of its own, with its padding, borders and background around everything in
  it. To have that, make the element `display: block`.
- Tables and pictures that don't fit beside a float go under it instead of over it, a float with no width takes no
  room, and a float in `white-space: nowrap` text goes under the whole of that text when there's no room beside it.
- A box with an `aspect-ratio` gets taller when its content doesn't fit, or wider when its width follows from its height, instead of having the content stick out. `min-height: 0` (or `min-width: 0`) keeps it in proportion whatever is in it, and so does `overflow: hidden`.
- `aspect-ratio` works together with minimum and maximum sizes, `flex-grow` and `flex-shrink`, padding, and `stretch` in a grid as the CSS standard has it: 303 of the 332 web standards tests about ratios pass, up from 228.
- An `img`, `svg` or `canvas` as wide as a percentage of a flex box that fits its content no longer makes that box as wide as the picture's own size.
- A line may break between a picture, a button or another inline box and the punctuation or no-break space beside it,
  as CSS has it: a comma after one could make its line too wide before. So it may between a bracket that opens, with a
  space after it, and the box after that.
- What's after a `<br>` with a `clear`, in CSS or as its attribute (`<br clear="all">`), goes on under the floats, and
  `<body bgcolor="..." text="...">` colors the page: these did nothing.
- A list's bullet stays as close to its item when that has `letter-spacing` or `word-spacing`.
- `text-transform: capitalize` capitalizes a word after a no-break space (`&nbsp;`) too.
- A table with `overflow: hidden` cuts what's in its cells at its border, and no longer its captions.
- A `<td>` or `<th>` straight after an open `<colgroup>` or `<caption>` is a cell of the table, as HTML has it. It was
  put inside the column group, and drew nothing.
- A table's columns are drawn under its rows when they come after them, and `contain: paint` on a table cuts its
  captions as well.
- An `outline` on a table's `<col>` or `<colgroup>` isn't drawn, as CSS has it.
- A counter that one element resets partway through its siblings goes on from there in those after it: `<li
  style="counter-reset: n 98">` is followed by 99 and 100. They went back to the count of the element around them.
  Headings numbered that way can change: with `main, .sub { counter-reset: s }`, the `h2` after a `<div class="sub">`
  of `h3`s was 2 and is 1.3 now, as it goes on from the `div`'s count. Put each `h2` and its `div` in a `section`, or
  give the `h3`s a counter with a name of their own, and they're 1, 1.1, 2 again. Lists aren't changed: each still
  counts its own items.
- A mistake in a style sheet costs what CSS says it does, no more and no less. A `}` or `;` left over between two
  rules is an error, and the rule after it is ignored, as in browsers (Ruin read that rule before). A `}` in
  parentheses or square brackets no longer ends the rule it's in, what's still open where a sheet or a `style`
  attribute ends is closed there (with an error), and `<!--` and `-->` between rules are skipped.
- An inline element with nothing in it is laid out and drawn as CSS says: its padding, border and margins make a line,
  its line height counts in the line it's on, and its border and background show. An inline element's background and
  border also go around the margins, padding and borders of the inline elements in it.
- An empty inline element in a table's row, or a `::before` that holds only spaces, has a cell of its own as CSS says,
  so the cells after it line up with their columns.
- A page or style sheet whose file starts with a byte order mark, as Notepad and PowerShell write them, is read whole:
  the mark was taken for part of the sheet's first rule, which then did nothing, and for a line of text at the page's
  top. Files in UTF-16 that say so with one are read too.
- A float in an inline element takes a percentage `height` of the block around both, as a block in one does.
- A float with `clear` goes right under the floats it clears. When floats on the other side divided the room there, it
  went a step further down than it had to, and so did a box with `clear` that keeps beside floats.
- Godot: in a window that the project stretches, a page is drawn with the window's own pixels. Its text lost rows of
  pixels before, or was blurred.
- An image named through a custom property loads with the page's others: `--art: url(card.png)` shown by
  `background-image: var(--art)`, in a style sheet or a `style` attribute, was never read from its file, so nothing
  was drawn and nothing said why. One that an `@function` or an `@property` rule names loads too. So do pictures in
  `mask` and `content`, which are new: an icon with `mask: var(--icon)` is drawn.
- An image that `max-width`, `max-height`, `min-width` or `min-height` limits keeps its shape, in a line, a block, a
  flexbox, a grid or placed by its insets: a 200 by 100 image with `max-width: 100px` is 50 pixels high. One with a
  `width` of its own keeps that when only its height is limited, and so does any box with an `aspect-ratio`.
- An `@import` after a rule that isn't one, such as `@media;` with no block, is read.
- A background or border of an inline element is drawn over the text before it, as in CSS: tall padding covers the
  line above, and a negative margin the letters beside it. It went under all of its paragraph's text.
- Inline blocks take `width: min-content` and `width: max-content`. They were as wide as the room, or their text on
  one line.
- The border, padding and margin of an inline element, and `text-indent`, are at the ends of what each line shows of
  it in text that goes both ways. They could be drawn around the wrong letters, over others. Spaces with a direction
  mark between them are one space, as CSS has it.
- An inline element whose negative margin is as wide as its border and padding keeps its line and draws its border,
  even with nothing else on the line. A positioned block after an inline element's border, padding or margin goes
  under that line.
- An inline element whose text ends with a line break ends on the line that it breaks: its end padding and border are
  drawn there, and no longer make an empty line after it. Preserved spaces at the end of a line are in the background
  of the element around them.
- `vertical-align: middle`, `text-top` and `text-bottom` place an inline element's text by its line height, as in CSS,
  where they went by its letters alone.
- Percentages in the `padding` and `margin` of inline elements, such as a `span`, are of their block's width. They
  counted as 0 before.
- The inspector keeps its place when the page is loaded again, as it is each time you save its HTML or CSS. In Unity,
  Godot, Unreal and over the C API (`ruin_document_keep_state_from`) it stays open and no longer closes. What you
  picked in `ruin view` stays picked, and a row you folded in the outline stays folded with its element when others
  are added before it.
- Justified right-to-left text reaches both sides of its box, where the space that a line ends in took a share of the
  room.
- Letters in inline elements of one font and size are shaped together, as in browsers: `A<span>V</span>` is kerned,
  `f<span>i</span>` can be a ligature, and Arabic letters take the shapes they have in one element.
- A list inside another list no longer has empty space over and under it, as HTML says and browsers have it: `ul`,
  `ol`, `menu` and `dl` have their margins of 1em only when they aren't in one of those. If a page counted on the
  space, give the inner lists `margin-block: 1em`.
- The margins above and below a paragraph whose `line-height` is 0 stay apart, as around any line of text, where they
  were made one.
- When `max-height` cuts a box short of what's in it, the margin under its last child no longer pushes what's below
  the box away.
- A list item's marker goes outside the item's border, not over it, and past a float the item's first line is beside.
- A mask is cut along the rounded corners of its box, whichever box `mask-clip` names, as a background is. A border made
  by masking out the inside (`mask: ... content-box exclude, ...`) had gaps at its corners.
- Columns are balanced past the words of a box that's taller than they are, and a multi-column box lines up with what's beside it by the highest
  of its columns' first lines.
- A box of vertical text on a line of horizontal text stands on its bottom margin, instead of on a line of its own that runs the other way.
- An element's number (a `NodeId`, or a `RuinNode` in C) that you got before a page was loaded again names nothing in the
  new page. It used to name whatever was in the same place there: with a heading added above two buttons, the old number
  of Quit was Play's, and `set_text` with it changed Play. Look elements up again after a reload, as before.
- `rgb()`, `hsl()` and `hwb()` are 8 bits a channel, as in browsers: `rgb(0% 50% 0%)` is exactly `green`. Colors in
  the newer spaces keep all their precision.
- A box as wide as its text is as wide as its widest line when a negative `text-indent` pulls the first one out: it
  was narrower, and the text went over its edge.
- Blocks that overlap are drawn in CSS's order: where a negative margin pulls one over another, all their backgrounds
  are drawn first, then floats, then text and what's in its lines, then what's positioned. A block pulled up over the
  last line of the one before it doesn't cover the text any more. A float is drawn over the background of a block
  after the one it's in.
- A background picture or gradient on `html` or `body` fills the whole window, as its color did, and not only as far down as
  the page's content goes. `opacity`, `filter`, `clip-path` and `mask` on `html` apply to the page's background too, and
  a `transform` on `html` leaves it where it is.
- The page's background color runs its transitions.
- The margins of `html` and `body` add up, where the larger of the two was used.
- `writing-mode` and `direction` on `body` are the whole page's, so a right-to-left or vertical page starts at the right
  side of the window without setting them on `html` too.
- Paragraphs, headings, lists, quotes and `hr` keep their margins before and after them in vertical text, where they had
  them at the ends of their lines.
- `height: auto` and any other size in CSS win over an `img`'s `width` and `height` attributes, so
  `img { max-width: 100%; height: auto }` does what it does on the web.
- A `canvas` and an `svg` in the page keep their shape under `max-width` and the other limits, as an image does, and so
  does any picture in a flexbox whose `box-sizing` is `border-box`.
- A picture with `height: 100%` in a box that's as tall as what's in it shows at its own size, as if it had no
  `height`: it came out empty. So does one that has a `width` too, in its shape, and a box with an `aspect-ratio`
  keeps to that there.
- What's `position: absolute` in a float or an inline block in an inline element with `position: relative` is placed
  in that element's box, not in the block around it. That box is now as CSS has it: as tall as the element's font, and
  out to its padding.
- In Rust, C#, Unity, Godot, Unreal, Lumina and Lua, a press in a list with a `data-key` reaches the item with the
  same key, whatever else about it has changed, and nothing is called when that key is gone. It could reach another
  item in the same row when at least half of their fields were alike. Have the key read the item's fields, as
  `item.id` and `slug(item.name)` do: one that a function makes of the whole item, `slug(item)`, goes by the object
  itself.
- A Python program with a `@page.function` no longer crashes on Windows as it ends (code 0xC0000005, with Python 3.12
  and before). Another language's layer over `ruin-app` can do the same with `ending()`.
- In Python, a press reaches the item that was drawn even if your list has changed since: `buy(item)` gets that item,
  `buy(i)` the row it's in now, and nothing is called for an item that's gone. A list's `data-key` says which item is
  which.
- An inline element raised or lowered by `vertical-align` takes its background, border, outline and underline with it:
  they stayed where its text would have been without it. An underline, overline or line through some text is placed by
  the font of the element that has it, whatever the sizes and fonts of the elements in it, and has no seam where one
  of them starts.
- An underline that a raised element sets for itself, such as a `sup` in an underlined paragraph with
  `text-decoration: underline` of its own, is drawn at that element's height.
- A space of a set width, such as an en quad (U+2000), that a font lacks is that font's own space made that wide,
  rather than one from another font.
- Line names inside `repeat()` work when no other line of the template has a name.
- A flex or grid box lines up with what's beside it by its first item when that has no text, rather than by its bottom.
- Vertical text in a grid is as short as its longest word where a row asks for its `min-content`, rather than as long as its longest line.
- Percentage gaps of a grid that's as tall as its content are of that height, whatever its `min-height`.
- An SVG file with only a width or only a height is sized as CSS says when it's a background: the side it gives is
  kept under `background-size: auto 32px` and `auto`, and with no `viewBox` there's no shape to keep, so `contain` and
  `cover` fill the box.
- A tab in an inline element with a font or spacing of its own goes to the tab stops of its block, as CSS has them.
- Text that's half a pixel from a whole one is drawn at the same place however its box is made: a list's marker, which
  is left of its item's corner, moved a pixel when something before it in the page was laid out another way.
- An inline element's background and borders end with the last word on each line, where they went on under the space
  that the line broke at.
- Underlines and other `text-decoration` lines stop at pictures, controls and inline blocks in the text, instead of
  being drawn under them.
- An underline goes on under letters that a negative margin puts past the end of their line. It stopped at the line's
  end.
- A box shadow with an enormous spread or offset is drawn on the CPU too.
- `z-index`, `order`, `line-clamp`, `steps()` and grid lines take whole numbers only as CSS writes them: `2`, and not
  `2.0` or `1e1`, which browsers drop as well.
- A window where most of the page changes every frame, such as while it's resized, a list scrolls or many numbers
  count, now takes less time to draw: the page goes straight into the window rather than being drawn in pieces and
  copied. Small changes are drawn as before.
- Costs more, on purpose: `ruin_web_bg.wasm` (web) goes from 13,962,080 to 14,591,843, +4.5%. 0.222 has more of CSS:
  grid lanes, subgrids, lines cut short after a number of them, layers of masks and more. It's 0.6 MB, or 4.5%, more
  than 0.221. It isn't measured which part takes how much. 0.223 is to win size back.
- Costs more, on purpose: `libruin_capi.so` (library) goes from 20,056,272 to 20,928,952, +4.4%. 0.222 has more of
  CSS: grid lanes, subgrids, lines cut short after a number of them, layers of masks and more. It's 0.9 MB, or 4.4%,
  more than 0.221. It isn't measured which part takes how much. 0.223 is to win size back.
- Costs more, on purpose: `ruin-layout` (crate) goes from 1,365,667 to 1,461,778, +7.0%. Most of what's new in its
  code is grid lanes, subgrids, columns, and lines cut short after a number of them. It's 96 KB, or 7%, more than
  0.221. It isn't measured which part takes how much. 0.223 is to win size back.
- Costs more, on purpose: `scrolling (ruin-im), peak` (memory) goes from 3,223,280 to 3,387,312, +5.1%. Nearly all of
  it came before 0.222, which adds 20 KB, or 0.6%, to 0.221's, as it does to every page. What it's from isn't
  measured.
- Costs more, on purpose: `feed (ruin-im)` may be slower than in 0.180.0. 14% slower than 0.180.0, and not explained
  yet: at most 4% of it is from 0.222's new CSS, and the rest came before. It's held to 0.221.0 from now on, and 0.223
  is to win speed back.

## 0.221.0

**3D scenes in Unreal.** A page in Unreal can show a 3D scene, which the graphics card draws: a game puts it in an element with `SetElementScene`, and moves and changes it with `SetElementCamera`, `PlaceSceneNode` and `SetSceneProperty`. `SceneNodeAt` says what is under a point.

**3D views in Unity are drawn by the graphics card.** The Unity package drew each one on the CPU, all of it again whenever the camera moved. Where the card can't, it still does.

**Animated GIFs, WebPs and PNGs play**, in an `img`, a background, a border image or a list marker. They keep their
files' timing and number of plays, and stand still while they're out of view. A page with nothing else to draw rests
between their frames.

**Animations start when they scroll into view.** `animation-trigger` and `timeline-trigger` play, pause, reverse or
reset a keyframe animation as an element comes into view or a scroll container reaches a range, and then the animation
runs by the clock like any other.

**`cargo library` builds the C library to ship with a game.** Against the one from `cargo build --release -p ruin-capi`, a page opens in 7 to 11% less time and changes in 1 to 6% less, measured on Windows and Linux. Drawing it on the CPU takes as long. On Linux the library is also 7% smaller; on Windows it's as big. It takes about a minute longer to build. It takes `--features` as that does, and puts the library in the same place. The plugins for Unity and Lumina, and `cargo xtask wrappers`, build it that way now. The plugins for Unreal and Godot build a library of their own, which this doesn't change.

**Carousels, tabs and menus need no code.** `::scroll-button()` gives a scroll container its buttons,
`::scroll-marker` and `scroll-marker-group` its dots or tabs, and `scroll-target-group` lights up the link of what's
scrolled to in a menu, with `:target-current` to style it. They work by mouse, touch, keyboard and gamepad, and screen
readers read them. `scroll-initial-target` starts a scroll container at an item, and
`overflow: hidden` leaves the buttons, markers and snapping alone to scroll one. The new sample
`examples/carousels.html` is a game's season page made this way.

**Many points, amounts and land in 3D views.** `Terrain` makes a relief map of a height map: in the sun with the shadows its hills
throw, with height lines, water, sand, grass and snow, or in your own colors. `Shells` shows where most of a cloud of points is,
`Spread` the ball that holds 95 in 100 of them, `Stream` the way a wind takes, as a tube in the colors of its speed, `Rulers` a box to
read three amounts by, and `Towers` how much there is on each square of a level. `Mesh::tube` and `Mesh::shell` make a pipe of a line
and a surface of an amount. All are in `ruin::view3d`, in C and in C#, and in the playground's Visualizers.

**Long pages lay out and draw only what's near the view.** Give the sections of a long page, or the posts of a feed, `content-visibility: auto` and a guess at their height (`contain-intrinsic-size: 200px`), and what's in the others is left out of layout and drawing until it's scrolled near. Tab, focus, text selection (Ctrl+A too) and screen readers still reach it. On a page of 500 sections, 48 texts are laid out rather than 1,500, and 96 things drawn rather than 3,000. `content-visibility: hidden` leaves a box's content out until you show it again. A list of sections with no guess at their height is a warning, `no-size-guess`. See [Long pages](https://github.com/Azazel-Labs/Ruin/blob/main/docs/guide.md#long-pages) in the guide.

**Unreal and Unity parse your pages when they package your game.** Ruin's plugins do it by themselves, as Godot's does: the
game then opens a page without parsing its HTML and CSS, and the build's log says what's wrong with a page, with its file and
line. In Unreal it's the pages in the folders your project packages ("Additional Non-Asset Directories to Package"), in Unity
those of your `RuinPage` classes and in `StreamingAssets`. In the editor nothing changes, and a page that isn't the one that was
cooked is parsed.

**The C++ kit for Unreal opens a page without parsing it.** `Page->Cook()` gives a page as bytes to keep, which
`FRuinPage::FromMemory(Html, Files, Cooked)` opens it from. Bytes that another version of Ruin made, or another page, aren't used:
the page is parsed then.

**Pages can be parsed when your game is built, not when it runs.** Godot's extension does it by itself when you export a game:
opening a page then reads what it found instead of the page's HTML and CSS, and the export's log says what's wrong with a page,
with its file and line. In Rust, `ruin::page!("menu.html")` puts a page in the program that way, and `ruin cook` (or
`ruin::cook::folder` in a build script) does a folder of pages, for Bevy and apps of your own. In C and C# it's
`ruin_document_cook` and `Document.Cook`. A page looks the same either way, and while you make it nothing changes: a page or a
Ruin that's another than the one cooked is parsed.

**Corners of any shape.** `corner-shape` cuts a box's rounded corners as a `squircle`, `bevel`, `scoop`, `notch` or any `superellipse()`, for one corner, a side or all four. Backgrounds, borders, shadows, outlines and clipped content follow the cut, and it transitions and animates. It's CSS Borders 4's ([the example](https://github.com/Azazel-Labs/Ruin/blob/main/examples/corner-shapes.html)).

**C# has all of 3D views.** `Drawing3D` now has polylines, polygons, rings, arcs, discs, sectors, grids, arrows, text, light and the
visualizers, and `View3D` has the orbit camera, fitting, projecting and pinned labels, which were only in `RuinNative` before.

**`attr()` works in every property.** `width: attr(data-size px, 10px)` reads an attribute as a length, with a fallback; `number`, any unit and `type(<color>)` work too, and `@property` takes `<string>`. An attribute never gives a URL or chooses one, through variables and animations too, so a page can't tell what it says to a server.

**Style sheets can define functions, pick values by conditions, and count from the parent.** `@function --pad(--n) { result: calc(var(--n) * 4px); }` names a value to reuse as `padding: --pad(3)`, `if(style(--tone: warm): orange; media(width < 600px): black; else: gray)` picks one where it's used, and `inherit(--depth, 0)` reads the parent's custom property.

**Native dialogs and popovers.** `<dialog>` and `popover` open over the whole page, whatever clips, moves or fades what they're in: `Document::show_modal`, `show_dialog`, `close_dialog`, `show_popover`, `hide_popover` and `toggle_popover`, or a button with `popovertarget`, `commandfor` and `command`, or a `form method="dialog"`. They take the focus and give it back, a modal one keeps every user in it, Escape and a press outside close them as `closedby` and `popover` say, and CSS has `:modal`, `:popover-open`, `:open` and `::backdrop`.

**A plugin for your engine, with a setup script.** Each release now has a download for Unreal, Unity, Godot, Bevy,
macroquad and Lumina. Unpack it, run `setup.bat` or `setup.sh`, and give it your game's folder: it installs Rust if you
need it, builds Ruin from source for your computer, and puts the plugin where the engine looks for it. For Unreal it takes
an engine you build yourself, too. Run the next release's to update.

**A sample for e-readers, the reMarkable and Kobo's newer ones:** a reading app whose pages turn in one refresh, with a
flash only about every sixth page, and whose buttons answer in black and white at once
([`examples/ereader`](examples/ereader/README.md)).

**Input starts animations with no code.** `event-trigger: --claim click()` on a button plays any animation with
`animation-trigger: --claim replay`, and `pointerenter() / pointerleave()` with `play-forwards play-backwards` turns one
round halfway. Clicks, presses, hover, focus, typing and keys all work. `view()` triggers follow a page its host scrolls.
The new sample `examples/triggers.html` is a reward screen made this way.

**More of what everyday style sheets have.**
- `field-sizing: content` makes a text field or a `<textarea>` as big as its text, growing as someone types, between its
  `min-*` and `max-*` sizes.
- `scrollbar-gutter: stable` keeps room for a classic scrollbar (`Document::set_scrollbar_width`) before there is one, so
  nothing moves when it comes, and `stable both-edges` keeps the same on the other side.
- `will-change` makes the stacking context and the containing block that the properties it names would. Ruin needs no
  hint to draw them quickly.
- The `grid` shorthand, as in `grid: auto-flow / 1fr 2fr`, and `overflow-inline` and `overflow-block`.

**What's taken out of the page can leave by itself.** `@-ruin-exit-style { opacity: 0; transform: translateX(100%) }` in a rule
with a transition says where an element goes when it's removed, as `@starting-style` says where it comes from. The
element is gone at once, with nothing to wait for or clean up: a picture of it fades, moves, shrinks, blurs or plays keyframes
where it was.

**Variable fonts, all of their axes.** `font-variation-settings` sets any axis a font has, `font-width` (or
`font-stretch`) picks a family's narrow or wide faces and sets a variable font's width, `font-style: oblique 10deg` leans
one that can, and fonts with an optical size axis are drawn for the size of their text (`font-optical-sizing`).
`@font-face` takes `font-width` and `font-variation-settings` too, and with no `font-weight` a variable font in it has all
of its weights.

**Bold for fonts that have none.** Bold text in a font with no bold face has its letters thickened, as browsers do;
`font-synthesis: none` turns that and slanted italics off.

**Color fonts in your colors.** `font-palette` draws emoji and other color letters in another of the font's palettes,
`light` or `dark`, or in one of yours: `@font-palette-values --team { font-family: Bixa; override-colors: 0 #0af }`.

**A font's other letters, by name.** `@font-feature-values Fira { @styleset { open-digits: 3 } }` names what a font has by
number, for `font-variant-alternates: styleset(open-digits)`, and `font-feature-settings` works in `@font-face`.

**Fonts that match each other in size.** `font-size-adjust` draws each font of a text at the size that makes its small
letters (or capitals, or digits) as tall as the others', and `size-adjust` in `@font-face` sizes one font. With
`ascent-override`, `descent-override` and `line-gap-override`, a font that stands in for another keeps the page's layout.

**A way of your own to write Ruin.** Markup and immediate mode aren't the only ways any more: a game can add one, in Rust or
over the C API. `ruin::reconcile` and `ruin_reconciler_*` take the whole page each time and change only what differs, so
elements keep their focus, scroll offset and typed text. Mistakes are reported at the author's own line, and the page
can be edited while it's open. The [guide](docs/front-ends.md) shows a small one in Rust, and Lua with HTML and CSS in
it, as TSX has HTML in TypeScript.

**Gizmos for level editors.** `Gizmos` draws handles in a 3D view that move, rotate and scale what you give it, each frame, in
one call: `g.transform(id, &mut place, &gizmo)`. They work on one thing or several, in world or local axes, snap to steps or
a grid, stay the same size on the screen, and say when a drag ends, for undo. There are handles for gizmos of your own too: a
point along a line, on a plane or across the screen, an angle, a radius, a box's sides, and a rectangle to pick with. Each
writes the amount dragged beside it.
`Document::gizmo_input` gives them the page's pointer. A drag begins where the button went down and ends where it came up, even
when the pointer went on before the frame. The playground's Level editor uses them all. C has them
as `ruin_gizmos_*`, and C# as `Gizmos3D`.

**In Godot, a C# class is its page.** Inherit `RuinPage`, and `{{gold}}` shows the class's `Gold`, `data-for="item in items"`
goes through its `Items`, a list or a dictionary, and `data-on-activated="buy(item)"` calls its `Buy` with your own object. The page beside the
class, `shop.html` for `Shop.cs`, is found by its name. There's nothing to register, generate or call when a value
changes, and a wrong name is a warning that says what you may have meant. `this["pause"].Pressed` is a button by its id.
[How it works](https://github.com/Azazel-Labs/Ruin/blob/main/examples/godot/README.md#your-class-is-the-page).

**A GDScript that extends `RuinView` is its page:** `{{gold}}` shows its `gold`, `data-for="item in shop"` goes through its `shop`, and `data-on-activated="buy(item)"` calls its `buy`, with nothing to register and nothing to call when a value changes. For a script on another node, `$Hud.bind_object(self)`. `set_data` and the others work as before, and win ([how](https://github.com/Azazel-Labs/Ruin/blob/main/examples/godot/README.md#a-page-that-shows-the-games-values)).

**A sample for Linux retro handhelds, such as Anbernic's:** a game launcher played with the handheld's own buttons, with
five small games in it. It draws on the CPU straight into the kernel's framebuffer, so it needs no desktop and no GPU
([`examples/handheld`](examples/handheld/README.md)).

**Ruin draws apps for HarmonyOS.** With `Document::set_system_fonts` a page there has the phone's own font and emoji.
[A shopping list](https://github.com/Azazel-Labs/Ruin/tree/main/examples/harmony) shows how to make one, with touch, the
phone's keyboard and its dark mode, and `cargo xtask harmony` builds it without an account. It has run in an emulator of
OpenHarmony, the open-source system under HarmonyOS, and on no real phone yet.

**What's hidden can leave first.** `display` and `visibility` transition: with `transition: opacity 0.2s, display 0.2s
allow-discrete`, a panel that a class gives `opacity: 0; display: none` fades and then is gone, with no timer to take it
away. Shown again halfway, it turns back from where it is.

**Style sheets can import others.** `@import "theme.css" layer(theme) supports(display: grid) (width > 600px);` works in a
sheet, a `<style>` and a sheet a host sets, and in turn in what it imports. `Document::open`, `PageFiles`, the browser
component and the C API's `ruin_document_wanted_file` read imported sheets with the page's own.

**Gamepads and keys have names in C.** `ruin_document_pad_button` takes `RUIN_PAD_BUTTON_SOUTH` and the rest, and
`ruin_document_pad_axis` takes `RUIN_PAD_AXIS_LEFT_X` and the rest, with the same numbers as before; C# and Lua have them
too. The docs now say that a stick's y is positive down, so an engine with up positive sends `-y`. `ruin_key_code_glfw`,
`ruin_key_code_sdl` and `ruin_key_code_win32` say where a key is (`"KeyC"`), which Ctrl+C needs on a layout whose letters
aren't Latin. A key sent by a name no key has, such as `"enter"` or `"Return"`, is now one of the page's problems
(`unknown-key`), with the right name.

**Curves of every kind in 3D views.** `Spline::fit` makes a curve of points as you need it: through them, through them without
overshooting where they're close (centripetal), past them with no jerk for a camera (a B-spline), or with an animation tool's tension,
continuity and bias. `Spline::hermite` and `Spline::quadratic` take curves kept those ways, `Spline::thrown` is a throw's path, and
`Spline::helix` a spring. All are splines, so they have the same handles and ribs. In C they're `ruin_spline3d_fit` and the like, and
in C# `Curve.Fit`.

**Boxes glide to where a change puts them.** `transition: -ruin-move 0.25s` on a list's rows is all it takes: sort, filter,
insert or remove them, move one to another list, resize a panel or change a text, and each box is drawn from where it
was, and as big as it was, to where it's laid out now. The page is laid out once, whatever moved.

**Grids, flex boxes and columns draw lines in their gaps.** `column-rule` and `row-rule` (or `rule` for both) put a divider
between items with no elements or borders of its own, and it moves as the gaps do:
`.inventory { display: grid; gap: 12px; rule: 1px solid #ffffff30 }`. A list gives each gap its own line, `repeat()` fills
one in, `rule-inset` stops lines short of the edges or joins them where they meet, and `rule-break` and
`rule-visibility-items` say where they leave off around items that span and cells that are empty.
- A page's lines go between up to 262,144 cells, empty ones too. A box past that has none, and `ruin check` says so
  (`too-many-lines`).
- `grid-gap`, `grid-row-gap` and `grid-column-gap`, the old names of `gap` and its longhands, are read too.

**In Lumina, a page over the game takes two lines:** `RuinLumina::FRuinPage Page;` in your class, and
`Page.Open(this, "Source/shop.html")`. `{{gold}}` is then the class's own `PROPERTY() Gold`, `buy(row)` calls its
`FUNCTION() Buy`, and lists, maps, structs and objects work the same way, with nothing to register
([how](https://github.com/Azazel-Labs/Ruin/blob/main/examples/lumina/README.md#your-class-is-the-page)).

**Find, highlight and link to text on the page.** `Document::find_text` finds what a page says, and
`Document::set_highlight` draws it as the page's `::highlight(found) { background-color: gold }` has it: a search, code in
many colors or a log need no element for each piece, and nothing is laid out again.

**Gradients that move.** `background-image` transitions and animates: a gradient's angle, center, size, stops and colors go smoothly to another's, and any other two images cross-fade, `none` included. Browsers switch gradients halfway instead.

**Backgrounds, masks and border images that move.** `background-position`, `background-size`, `mask-image`, `mask-position`, `mask-size` and `border-image-source` transition and animate: a mask can wipe a box in, a pattern can scroll, and a border's gradient can turn, all with no layout.

**Ask which button was pressed.** `Document::closest_id`, and `ruin_document_closest_id` in C, give the `id` of an
element or of the nearest one around it that has one. An event names the deepest element under the pointer, such as the
icon in a button, so programs had to climb up from it themselves. `Document::id` gives an element's own.

**Ruin on the Nintendo 3DS.** [A game's inventory](examples/3ds/README.md) in HTML and CSS on both of the console's
screens, by button and by touch, with real depth in the top one. It's the whole of Ruin, drawn on the CPU and shown by the
console's graphics chip. An emulator plays it every night, and it hasn't run on the console itself yet.

**Ruin on the Nintendo DS.** A toy xylophone in HTML and CSS, with a page on each of the console's screens: tap a tune into the touch screen with the stylus, and the bars above play it ([examples/nds](examples/nds/README.md)). It runs in an emulator, and hasn't run on a real DS yet. <!-- The illustrated notes: show the film with its sound, xylophone.mp4, as Nick asked. -->

**One call keeps a page drawn on your own wgpu device.** `ruin::gpu::Renderer::update` updates the document, uploads
what changed and says whether there's a new frame to draw. `Damage` and a scaled display list no longer need following
by hand, and the guide's sample is the whole of it.

**One scale from amounts to colors.** `ruin::view3d::show::ColorScale` turns a value into the color of metal that hot, from black through
red, orange and yellow to white, so more is always brighter. It's what every visualizer colors by, gives a legend its round
ticks and its CSS colors, and takes a `Ramp` of your own. C has it as `RuinColorScale`.

**A camera to look round with.** `Orbit` turns round what it looks at, and `Document::orbit3d` moves it by the mouse, the wheel,
two fingers and the keyboard, and says when a press was a click. It holds to the angles and distances you give it, can have no
perspective, and turns smoothly to a side of the view cube. C has it as `ruin_document_orbit3d`.

**3D views can be orthographic.** `Camera::orthographic(height)` draws what's far as big as what's near, for a level editor's top,
front and side views, with shapes, picking, gizmos, fitting and a game's depth working through it as through any camera. In a
scene file it's `<camera height="20">`, and in C `RuinCamera::height`.

**A page as shapes.** `Document::shapes` lists each letter, box, border and vector path a page draws, with its element, its place and color at that moment of a transition, and the curves around it: [make solid letters, particles or splines of them](docs/guide.md#a-pages-shapes) that follow the page. It's in C (`ruin_document_shapes`), C# and Unity, Lua, Godot (`get_shapes`) and Unreal (`GetShapes`, for Blueprints too).

**Plain elements and styles in immediate mode and C.** `Ui::element("ul", ..)` builds any tag with what's inside it, and `Ui::style("width: 40%")` gives the next widget a style that can change every frame, as `ruin::widgets` and `ui!` could already. In C they're `ruin_ui_element` and `ruin_ui_style`.

**`mix-blend-mode: plus-lighter`** adds a layer to what's under it, for glows and for crossfades that don't dim halfway.

**Ruin on the PS Vita.** [A game's "Where to?" screen](examples/vita/README.md) in HTML and CSS: a row of postcards to
swipe, or to go through with the D-pad. It's the whole of Ruin, drawn on the CPU, with the pictures that slide and grow left
to the console's graphics chip. An emulator plays it every night, and it hasn't run on the console itself yet.

**Handles for the rarer things.** Beside moving, turning and scaling, `GizmoFrame` has handles for a spot light's angles, a camera's
field of view and focus, a spline's tangents, a dial that counts whole turns, a joint's limits and a slice through a volume. C has
them as `ruin_gizmos_*`, and C# on `Gizmos3D`.

**Screen readers follow the caret in a text field.** In Ruin's window and in Bevy, a reader says each letter, word and line as the
arrow keys move through a field, and what Shift selects. It can move the caret too. A host of your own has the text by
lines and characters in `AccessNode::text`, and moves the caret with `AccessAction::Select`.

**Screen readers know which language a page is in.** They're told the `lang` of the page and of each part that has another,
in Ruin's window, on the web, in Bevy and Godot, and through the C API, so that a reader with several voices picks the one that
speaks it.

**Property rows in `ruin::widgets` and `ui!` do what immediate mode's do.** A row can have a tip, be turned off or say
that several objects differ (`Prop::new("Speed").tip("..").enabled(..)`, or `prop("Speed", tip = "..")` in `ui!`).
`prop_many` edits the same property of several objects, and `prop_list` and `prop_list_nodes` a list, whose items are
added, removed, duplicated and dragged to another place.

**In Rust, a struct is its page.** With `#[derive(Bind)]`, `{{gold}}` shows its field `gold` and `data-for="item in items"` goes
through its `items`, a `Vec` or a map, and with `#[calls]` on its `impl`, `data-on-activated="buy(item)"` calls its `buy` with
the item. There's nothing to register, and nothing to call when a value changes. `ruin::window::run_game` opens a window with
the two, and in Bevy the struct is a component beside the page. It's the feature `derive`.
[How it works](https://github.com/Azazel-Labs/Ruin/blob/main/docs/binding.md#rust).

**Screen readers through the C API.** An engine can give its platform's screen reader Ruin's page:
`ruin_document_access_update` says which nodes changed since the last frame, `ruin_document_access_nodes` has each
one's role, name, value, states and place, its row and column in a table too, `ruin_document_access_announcements` has what
the live regions say, `ruin_document_access_controls` says which nodes change which others, and
`ruin_document_access_action` does what the reader asks. The C# and Lua bindings have them too.

**Style a box by how it scrolls.** `container-type: scroll-state` and `@container scroll-state()` say whether there's more
to scroll to (`scrollable: bottom`, for a hint at the edge), which way it last went (`scrolled: top`, for a header that comes
back) and which item it's snapped to (`snapped: x`), with no code.

**Selected text, placeholders and things that appear take the page's style.** `::selection` colors the text a user selects,
on the page and in text fields (`::selection { color: #fff; background: #7a5cff }`), and `::placeholder` styles a field's
placeholder. `@starting-style` says what an element transitions from when it first shows, so a toast or a menu fades or
slides in with a transition alone: `.toast { transition: opacity 0.3s; @starting-style { opacity: 0 } }`.

**Every setter says what it did, the same way everywhere: changed, unchanged or failed.** In Rust it returns `Change`:
`doc.set_text(node, "3 left").changed()` says whether there's anything to do about it, and `Change::Failed(why)` says
why it didn't work. A setter's answer can be ignored without a warning. In C it's `RuinChange`, and `ruin_last_error`
has the reason.

**Text wraps around shapes.** `shape-outside` has the lines beside a float go around a circle, a polygon, a path, the box's rounded corners or what's opaque of a gradient or an image, as far away as `shape-margin` says.

**Sliders and pickers work without a mouse**, in immediate mode, `ruin::widgets`, `ui!` and C. Tab, or a gamepad's
direction, goes to a slider: the arrow keys and the gamepad move it by a hundredth of its range, Page Up and Page Down
by a tenth, and Home and End go to its ends. On a picker (`combo` and the like), Down, Up, Enter or typing opens it, the
arrow keys, Home, End and typing go to an option, Enter chooses it, and Escape closes it with nothing changed. In a page
written right to left, a slider fills from the right, and Left makes it more.

**A page's letters as solid meshes.** `Outline::solid` gives a letter, an icon or a border thickness and a sloped edge, as triangles for a renderer to draw, for [buttons and words that stand in the world](docs/guide.md#a-pages-shapes). It's in C (`ruin_shape_outline_solid`), C# and Unity (`ShapeOutline.Solid`), Lua (`ruin.solid`) and Unreal (`MakeSolid`, for Blueprints too), and works on any thread.

**More solids in 3D views, filled or as wires.** `wedge` draws what a guard sees or a turret reaches, and `Wedge::holds` says what's in
it. `prism` pulls a floor's outline up into a room, `torus`, `ellipsoid`, `half_sphere` and `solid_arrow` are what they say, and
`wire_mesh` draws any mesh as its edges, for colliders. They're in Rust, C and C#.

**Ruin on the PSP.** [A night market](examples/psp/README.md) in HTML and CSS, gone through with the D-pad, L and R. It's the
whole of Ruin, drawn on the CPU of a console from 2004. An emulator plays it every night, and it hasn't run on the console
itself yet.

**Widgets in the cells of `ruin::widgets`' tables.** `Ui::table_with`, and `table_with` in `ui!`, build a cell with any widgets, as immediate mode's and C's tables do. A cell's item is a `Var` that writes back to the app's rows, and only the rows in view are built. `table` stays, for cells of text.

**Text that's zoomed or turned stays sharp from 20 pixels up**, where only text of 48 and up was drawn from distance fields
(MSDF). That goes for the whole of an animation: a label that grows is sharp from its first frame. Still text looks and costs
the same as before. An app can choose from what sizes, and how fine the fields are: `Document::set_text_fields`,
`ruin_document_set_text_fields` in C and C#, `set_text_fields` in Godot and `SetTextFields` in Unreal.

**The C API takes text one way: a `RuinStr`, a pointer and a length.** `RUIN_STR("health")` makes one of a literal
without measuring it, and `ruin_str(s)` one of any C string. C++ needs neither: a literal, a `std::string` or a
`std::string_view` goes in as it is. `examples/c/strings.c` and `examples/c/strings.cpp` show each.

**Text can be set on an element with nothing in it.** `Document::set_text` and C's `ruin_document_set_text` put the
text into an empty `<p id="gold"></p>`, where before Rust did nothing and C failed, so a page needed a placeholder in
every element a program fills. An element that holds only other elements still takes none, and neither does an `img`,
an `input` or a `select`. `Document::takes_text` asks which it is, and C's error says it.

**A page can draw its own title bar.** `window-drag: move` in its CSS is what the window is dragged by, as in Chrome: a
double click there maximizes it, and a right click opens the system's menu on Windows and Wayland. `app-region: drag`, the
older name that Electron apps use, works too.

**Toasts**: short messages in the page's corner that go away by themselves. The app keeps a `Toasts`, adds to it from
anywhere with `toasts.show("Saved")`, and draws it with `ui.toasts(..)` in immediate mode, in `ruin::widgets` and in
`ui!`. A toast can have a level, a time of its own, or stay until it's closed; the time stops while the pointer is over
them or the focus is in them, and screen readers say each one.

**Touch controls play as a gamepad in Unity and Unreal.** The `touch-control` elements of a page reach a Unity game through the Input System, and an Unreal game through Enhanced Input, with no code of the game's own.

**A sample for Android TV and Google TV:** an app that shows what's on and plays it, used from the couch with a remote. The
guide says what a TV needs of a page, from the size of its letters to what the Back button does
([`examples/tv`](examples/tv/README.md)).

**In Unity, a C# class is its page.** Inherit `RuinPage`, and `{{gold}}` shows the class's `gold`, `data-for="item in items"`
goes through its `items`, a list or a dictionary, and `data-on-activated="buy(item)"` calls its `Buy` with your own object. The page beside the
script, `shop.html` for `Shop.cs`, is found by its name, shows at once when it's saved, and goes into a build with the files
it names. There's nothing to register, and nothing to call when a value changes. Any other C# app has the same with
`Model.Of(doc, shop)`.
[How it works](https://github.com/Azazel-Labs/Ruin/blob/main/examples/unity/README.md#your-class-is-the-page).

**In Unreal, a page over the game takes one line:** `URuinViewBase::ShowPage(this, TEXT("Pages/shop.html"))`,
or with `ERuinPage::Menu` after it for one that takes the mouse and the gamepad. `{{gold}}` is then
your class's own `UPROPERTY() Gold`, `buy(row)` calls its `UFUNCTION() Buy`, and arrays, maps, structs and objects work the
same way, with nothing to register. A Blueprint's variables and events do too, and a page in the world has `Bind`
([how](https://github.com/Azazel-Labs/Ruin/blob/main/examples/unreal/README.md#your-class-is-the-page)).

**`ruin upgrade` moves a project to a newer Ruin.** It shows what it would change in your pages, style sheets and code where
something has another name now, and `ruin upgrade --write` changes it. It touches only what it's sure of, and lists the rest
with what to do there. In C it also mends the comparisons with `RUIN_OK` that this release would turn into their opposite.
`ruin check` warns about old names in a page: [moving to a newer Ruin](docs/guide.md#moving-to-a-newer-ruin).

**One page becomes another with a view transition.** Call `Document::start_view_transition`, change the page, and the page
as it was fades into what it is, while each element with a `view-transition-name` travels to where the one with that name
is now: a card's picture grows into its screen's. `::view-transition-group()` and the rest style it, as in a browser. The page
takes input as what it has become from the first frame.

**A game's walls can hide what a 3D view draws over them.** With wgpu, `Renderer::set_view3d_depth` lays a view over the game's
scene and takes its depth buffer: lines and shapes behind a wall fade, by as much as you say, or go, and those drawn
`on_top()` always show. It takes a depth of any size, multisampled or not. `Document::view3d_key` says which view is which.

**Pictures of what can't be seen, in 3D views.** One call each draws a spot light's cone, a camera's frustum, a spline and the
road on it, a turn dial, a joint's limits, a skeleton, a field of arrows, forces and contacts, ray casts and sweeps, a path over
time with ghosts of where it was, sizes and angles, heat maps with contours and a probe, slices through a volume, a graph that
follows an object, a ground that fades out and a view cube. They're in `ruin::view3d::show`, and the playground's Visualizers
has them all. C has them as `ruin_view3d_*`, and C# on `Drawing3D`.

**Ruin draws with WebGL 2 in browsers without WebGPU.** The web build picks WebGPU, then WebGL 2, then the CPU, so more
phones, Macs and Linux computers draw with their graphics card. Build `ruin-web` a second time with its feature `webgl`,
as `ruin_webgl`, and put it beside the first: only browsers that need it download it, in place of the first. It's about
0.8 MB more for them, 6.0 MB compressed where the first is 5.2. On Windows, and where a browser draws WebGL in software,
the CPU still draws, as that's quicker there.

**A page in your own winit window takes two calls.** With the feature `winit`, `ruin::winit::WindowInput::input` gives a
page each `WindowEvent`: the mouse, wheel, fingers, touchpad gestures, keys and what they type, and an input method's
text. It says whether the page took it or it's the game's. `WindowInput::show` gives the window the page's cursor and
turns the input method on at the caret. `key_name`, `code_name` and `mouse_button` translate winit's names by
themselves. The feature adds only winit, which Ruin's own window already used.

**Wire shapes and vectors.** `Draw3d` draws the edges of blocks, balls, rods, cylinders, cones and frustums (`wire_block` and the
rest), for triggers and colliders. `cut_cone` and `cut_pyramid` are solids whose ends are different sizes, such as a plinth or a
lamp shade, or whole cones, pyramids and cylinders. `ruin::view3d::math` has the small functions on points that go with them, such as `add`,
`cross` and `distance`, and `Transform::way` and `degrees` say how something is turned.

**`ui!` has every widget**: `split_h`, `split_v` and `pane`, `tree_view` and `tree_item`, `table`, `log`, `dock`,
`tooltip`, `context_menu`, `combo_enum`, `combo_with` and `option`, and `prop_node`, which had to be built with calls
to `Ui` beside the macro.

**A page fits its window at once when the app maximizes it, on Windows with everything on one thread.** With
`threads: false`, the page kept its old size until the next event, and missed a click that came first.

**Vertical text is set as Japanese and Chinese typesetting has it.** In `writing-mode: vertical-rl` and `vertical-lr`, characters take the room down the line that the font gives them, and its own vertical forms: small kana and punctuation sit where they should, and brackets and long vowel marks are the ones drawn for vertical lines. Letters set `text-orientation: upright` no longer overlap, and `text-combine-upright: all` takes one character's room however many digits it combines.

- Breaking: every call that changes a 3D view has `3d` in its name. `Document::set_camera` is `set_camera3d`, `fit_camera` is
  `fit_camera3d`, `camera_fit` is `camera_fit3d`, `unfit_camera` is `unfit_camera3d`, and `rank_pin` is `rank_pin3d`.
- Breaking: 3D setters that answered with a bool, or nothing, say `Change`: `Document::fit_camera3d`, `unfit_camera3d`,
  `draw3d`, `remove_view3d`, `pin3d`, `pin3d_to`, `rank_pin3d`, `unpin3d`, `load_scene3d` and `remove_scene3d`, and
  `Scene::use_material`. Write `.changed()` where you used the bool, and `.failed()` for a node that can't be a view.
- Breaking: the same in C, where these return a `RuinChange`: `ruin_view3d_fit`, `ruin_view3d_fit_points`, `ruin_view3d_end`,
  `ruin_view3d_remove`, `ruin_view3d_pin`, `ruin_view3d_rank_pin`, `ruin_view3d_unrank_pin`, `ruin_view3d_unpin`,
  `ruin_scene_use_material`, `ruin_scene_pin`, `ruin_scene_clear` and `ruin_gizmos_end`. **Look for `== RUIN_OK` on each**: it
  still compiles, and now means that the call failed. Write `!= RUIN_CHANGE_FAILED`. `ruin_view3d_end` and
  `ruin_gizmos_end` no longer take `out_changed`: they return `RUIN_CHANGED` or `RUIN_UNCHANGED`.
- Breaking: `Live` gains `Off`, for `aria-live="off"` and timers in a live region, and `AccessNode` gains `atomic` and
  `relevant`. A `match` on `Live` needs an arm for `Off`, which announces nothing. `AccessNode` also gains `text`
  (`None` but for a text field) and `language` (`None` when nothing says), and `AccessAction` gains `Select`: a
  `match` on it needs an arm, which can do nothing.
- Breaking: a bend is a `ruin::render::Bend` (`Bend::Y(40.0)`, `Bend::X` or `Bend::Dome`) and no longer a number of
  degrees. `Document::curve` is `Document::host_bend`, and the `curve` of `WorldView`, `WorldPanel` and Bevy's
  `RuinPanel` is `bend`: write `view.bend = doc.host_bend().unwrap_or_default()`. `Decl::HostBend`,
  `AnimatedValue::HostBend` and the `host_bend` of `ComputedStyle` and `AnimatedValues` hold one too. In C,
  `ruin_document_curve` also says which way, and `RuinWorldView` and `RuinWorldPanel` gain `bend`, after `curve`: 0,
  `RUIN_BEND_Y`, is what they did before. `RUIN_ABI_VERSION` is 26.
- Breaking: in Rust, these take an enum where they took a bool. `Document::focus_next` takes `Toward::Next` or
  `Toward::Previous` (`true` was back); `Document::commit_text` takes `Submit`; `Document::register_property` takes
  `Inherits`; `Document::open_keyboard` takes `KeyboardFocus`; `Ui::option` and `Ui::tool` take `Selected`, and
  `Ui::tree_item` takes `Selected` and `TreeNode`; `Fx::polyline`, `Fx::polyline_widths` and `PathBuilder::polyline`
  take `Polyline`, as do `Polylines::push_run` and `Polylines::end`; `PathBuilder::arc_to` takes `ArcSize` and
  `ArcTurn`; `Image::from_blocks` takes `Alpha`; `write_hex` takes `Hex`; `TextEngine::choose` takes `FontStyle`;
  `Playback::frame`, `Playback::moving`, `Playback::from_now` and `Animation::frame_at` take `Repeat`, and a playing
  Lottie's `Playing::looping` is `Playing::repeat`: compare it with `Repeat::Loop`; `Viewer::pick` takes `PickBy`;
  `PerfOverlay::sync`, `FrameRecorder::record` and `FrameReport::of` take `CostSource`;
  `PerfOverlay::step_rebuilt`, `FrameRecorder::step_rebuilt`, `Reflector::next_section` and
  `InspectorPanel::next_section` take `Toward` (`true` was forward); `InspectorPanel::sync` takes `PageUpdate`.
- Breaking: `Modifiers::new(shift, ctrl, alt, meta)` is gone. Write `Modifiers::SHIFT | Modifiers::CTRL`, or
  `Modifiers::NONE.with_shift(shift)`. `Document::key_down`, `menu::key`, `select_click` and `DragSpec::scrub` take
  the `Modifiers` that are held, in place of a bool for each.
- Breaking: `PageFrame::new`, for the inspector and for a remote one, takes the scale alone; a frame is a changed one
  until `.with_changed(false)`.
- Breaking: `Picture::from_list` leaves out `uniform`; set the picture's own field where you passed `true`.
- Breaking: `TextInputHints::default_autocorrect` takes the mode alone: a password's field is never corrected.
- Breaking: what draws for Ruin takes enums too: `DrawnIn` in `placement_of`, `projection_layers` and `Scene::drawn`;
  `MaskBy` in `mask_value`, which leaves an inverted mask to its caller; `EmojiAt` in `emoji_at`; `ImageFilter` in
  `level_sampling`; `FilterPart` in `filter_geometry_track`; `Ray` in `winding`; and `edge_crossing` takes
  `Some(control point)` for a curve and `None` for a line.
- Breaking: in C, `ruin_document_key` and `ruin_document_pad_button` take `RUIN_PRESS_DOWN`, `RUIN_PRESS_HELD` or
  `RUIN_PRESS_UP`; `ruin_document_add_font` and `ruin_browser_add_font` take a `RuinFontStyle`;
  `ruin_document_commit_text` a `RuinSubmit`; `ruin_document_register_property` a `RuinInherits`;
  `ruin_document_set_screen_kind` a `RuinScreenShape`; `ruin_document_record_frame` a `RuinFrameKind`;
  `ruin_ui_option`, `ruin_ui_tool` and `ruin_ui_tree_item` a `RuinSelected`, and the last a `RuinTreeNode` too;
  `ruin_fx_polyline` and `ruin_view3d_polyline` a `RuinPolyline`. Each has 0 and 1 for what `false` and `true` were,
  so a bool you still pass does what it did. `ruin_document_key` has one press for what were `down` and `repeat`.
  `ruin_document_claim_look(doc, name, false)` is `ruin_document_release_look(doc, name)`, and
  `ruin_document_open_inspector` is `ruin_document_show_inspector`.
- Breaking: `PseudoElement`, `Pseudo`, `Decl`, `ContentPart` and `Overflow` gain the variants that scroll buttons, markers and
  animation triggers need. A `match` on one needs an arm for them, or `_`. The parts of a `content` after
  `ContentPart::Alt` are its alternative text, not shown,
  and `Overflow::Held` is a `hidden` that its style scrolls, which clips as `Hidden` does.
- Breaking: `Animations`, `Timing` and `Selector` gain fields. Where you write one out, add them: empty lists, `None`, or
  the type's `Default` leave everything as it was.
- Breaking: `ClipPathValue::Shape` holds the box its shape is in beside the shape, and `ClipPathValue::Box` is a box
  alone; `BasicShape::Polygon` has `round`, how round its corners are, and `ShapeRadius` has `ClosestCorner` and
  `FarthestCorner`. A shape in Rust that named no box is in `GeometryBox::Border`, and a polygon with sharp corners
  has `round: Length::ZERO`. A basic shape on an svg element is in its stroke's bounds, as the standard has it, and
  not its fill's: write `fill-box` after the shape for those.
- Breaking: in Rust, `ComputedStyle` gains `skipping`, and `Splice` gains `turned`, `&[]` when no box's content is
  left out or put back. `Decl` has `ContentVisibility`, `ContainIntrinsic` and `OverflowAnchor`, which a `match` on
  every declaration needs arms for.
- Breaking: `Animatable` gains `CornerTopLeftShape` and the other three corners', `AnimatedValue` gains `CornerShape`, and `AnimatedValues` gains `corner_shape`. A `match` on every one needs an arm for them: a renderer that reads tracks can ignore them, as the display list already has their values.
- Breaking: in ruin-css, `ComputedStyle` gains `corner_shape` and `Decl` gains `CornerShape`. A `match` on every `Decl` needs another arm.
- Breaking: in Rust, `StyleSheet` gains `functions`, `scopes` and `owner`, `Rule` gains `scope`, `Pseudo` gains
  `ScopeRoot`, which `:scope` is parsed to, `CssWide` gains `RevertRule`, `Component` and `Item` in `style::property`
  gain `String`, and `Track` there gains `told`. A `match` on every variant of these enums needs an arm.
- Breaking: `Timelines` gains the field `events`, the event triggers an element names, and `Decl` the variants
  `EventTriggerName` and `EventTriggerSource`. Where you match on a `Decl`,
  add an arm for them, or `_`.
- Breaking: in Rust, an `Event` is made with `Event::new(user, node, kind)`, not `Event { user, node, kind }`, and a
  pattern that takes one apart ends in `..`. A later release can then add to what an event says without breaking your
  code.
- Breaking: a page keeps its events from the start, so `Document::events`, `Document::animation_events` and
  `Document::transition_events`, and `ruin_document_event` and the rest in C, have them without
  `set_event_log(true)`. A call that turns the log on does nothing now and can go; in C it answers `RUIN_UNCHANGED`. An
  animation or transition that starts with the page's first update reports its start. `set_event_log(false)` keeps none,
  on a page whose events nobody reads.
  `Document::is_animating` counts an animation that an `!important` style hides, as it has events to come.
- Breaking: `ruin_document_event` takes the size of your event too, so an event can gain fields in a later release
  without breaking the programs built before it. Write `ruin_document_event(doc, i, &e, sizeof e)`.
- Breaking: `Size` has a `Size::TwoRows`, the height of a `<textarea>` that's given none, `ComputedStyle` a
  `will_change`, a `scrollbar_gutter` and a `field_fits`, and `Decl` a declaration for each. A `match` on `Size` or
  `Decl` needs arms for them, or a `_`: `TwoRows` is `Size::TWO_ROWS`, or `auto` where `field_fits` is set.
- Breaking: an element with a `perspective`, or `transform-style: preserve-3d`, holds the absolute and fixed boxes in
  it, as the standard says. A page whose `body` has a `perspective` and whose parts are absolute needs `height: 100vh`
  on its `body`: without it the body is only as high as what's in its flow, and `inset: 0` or `bottom: 0` are measured
  from that.
- Breaking: `ComputedStyle::font_feature_settings` moved: read `style.font_details().features`. `FontStyle` has
  `Oblique`, with its angle, so a `match` on it needs an arm for that, or a `_`, and it's no longer `Eq`. In
  `FontFaceRule`, `style` takes the place of `italic`, `width` and `variations` are new, and `weight` is `None` when a
  rule doesn't give one. `Decl` has `FontDetail`, which a `match` on every one of them needs an arm for.
- Breaking: `ruin::layout::font_features` takes the text engine and the font too, as a font's `@font-face` rule has a
  say in its features. `Decl::FontVariantAlternates` has the names as well, `FontFaceRule` has `features`, and
  `StyleSheet` has `font_values`.
- Breaking: `FontFaceRule` has `metrics`, for `size-adjust` and the metric overrides.
- Breaking: `PseudoElement` gains `ControlPart`, for a selector that ends in a form control's part, such as
  `::checkmark`. A `match` on every one needs an arm for it. The rule is the part's element's own, as with
  `Placeholder`.
- Breaking: in Godot, a handler and a function get your own values back: an int is an int, no longer a float, and
  `buy(item)` gets the Dictionary that you gave `set_data`, no longer a copy. So `shop.erase(item)` and
  `names[item.id]` work. `get_data` returns your own Array or Dictionary too: call `duplicate()` where you change it
  and mean a copy. In a function that divides, `gold / 2` is now a whole number when `gold` is an int: write `gold /
  2.0`.
- Breaking: `TransitionProperty` gains `Display` and `Visibility`: code that matches on every one needs an arm for
  them. `transition: all` now takes in `visibility`, as in browsers: what turns `hidden` is visible until the end
  (name the properties you mean to leave it out). `ComputedStyle` has `own` in place of `font_size_base`, which is a
  method: `style.font_size_base()`. `AnimatedValues` gains `shown` and `Styles` gains `leaving`: `false` where you
  build a `Styles` by its fields.
- Breaking: `Decl::Bend`, `AnimatedValue::Bend`, `Animatable::Bend` and the `bend` of `ComputedStyle` and
  `AnimatedValues` are `HostBend` and `host_bend`, as the property they're for is `-ruin-host-bend` now. In a page,
  write `-ruin-host-bend` where you had `-ruin-bend`. The old name still works in this release and goes in the next
  breaking one: `ruin check` points it out and `ruin upgrade` changes it.
- Breaking: `BgImage` has a `BgImage::Set`, for `image-set()`, and `Root` a `density`. A `match` on `BgImage` needs an
  arm for it, or a `_`: `BgImage::picture` gives the file a computed image draws and its density. A `Root` made by
  hand can end in `..Root::default()`.
- Breaking: `ruin::image::Error::Unsupported` and `Malformed` hold a `Cow<'static, str>`, where they held a `&'static
  str`, so that they can say what's wrong with the very file. Code that makes one adds `.into()`:
  `Error::Malformed("no pixels".into())`.
- Breaking: an address in a linked sheet is from where that sheet is, as the web has it, not from the page. A page
  that links `ui/main.css` and has `url(ui/dot.png)` in it needs `url(dot.png)` there now, and `ruin check` says so
  where the file isn't found. Sheets beside their page, `<style>` blocks and `Document::set_stylesheet` are as they
  were. `Document::load_links_with` and `Document::wanted_stylesheets` also ask for the sheets that sheets import, so
  ask again after each until there are none. `StyleSheet` has new fields, `address` and `imports`.
- Breaking: two things in 3D views look different. The outline of text (`Draw3d::text` with a stroke) is behind its
  letters, as a map's labels have it, so it no longer eats into them. It reaches as far out as it did; write
  `.no_fill()` before the text for letters that are lines alone. And the lines of a `Draw3d::grid` aren't seen through
  what stands on it. Write `.hidden(0.3)` on the grid for how it was, or `ruin_view3d_hidden_lines(doc,
  RUIN_HIDDEN_LINES)` before it in C.
- Breaking: `Animatable` gains `Place` and `AnimatedValue` gains `Place`, a transition of `-ruin-move`. Code that
  matches on every one needs an arm for it: it needs nothing drawn, as paint has moved the box already.
- Breaking: `Columns` has no `rule_width`, `rule_style` and `rule_color`, and `ColumnDecl` no `RuleWidth`, `RuleStyle`
  and `RuleColor`: a line can be in any box's gaps now, and each gap can have its own. Read
  `ComputedStyle::gap_rules()`, and match `Decl::Rule`. `LayoutResult::column_rules` is gone: the display list has the
  lines, as borders.
- Breaking: `window::Options` gains `app_id`. Code that writes out every field needs it, or `..Options::default()`.
- Breaking: `ruin::paint::edges::covers` takes the path's transform after the path and its style after that, as a stroke too long for a mask is covered from its edges now. Pass the `transform` and `style` of the `Cmd::Path` you ask about.
- Breaking: `PseudoElement` gains `Highlight`, `TargetText`, `SpellingError` and `GrammarError`. A `match` on it needs an
  arm for each; none of them is ever a box.
- Breaking: `paint::Highlight` has a `style`, a `HighlightStyle`, in place of `color`: its
  `background`, `ink`, `lines` and `shadow` are what's drawn. List only the text that shows it, as the painter no longer
  looks at `user-select`.
- Breaking: a `Draw3d::mesh` with a color at each corner draws in them when nothing is said about its fill. It took a
  fill of white to see them, and without one the mesh wasn't drawn at all. If you hid such a mesh by giving it no
  fill, leave it out instead.
- Breaking: `Animatable` and `AnimatedValue` gain members for backgrounds, masks and border images that animate (`BackgroundImage`, `BackgroundPositionX`, `BackgroundPositionY`, `BackgroundSize`, `MaskImage`, `MaskPosition`, `MaskSize`, `BorderImageSource`; `Images`, `SoleImage`, `Positions`, `Sizes`), and `AnimatedValues` gains the fields they start from, `background_image` among them. A `match` on every one needs an arm for them: a renderer that reads tracks can ignore them, as the display list already has their values.
- Breaking: `GradientKind::Linear` has another field, `keyword`, which says its direction was written as sides (`to left`). Code that makes one adds `keyword: false`.
- Breaking: in C and C#, `near` in `RuinCamera` and `RuinWorldView` is `near_plane`, and `far` in `RuinVoxelHit3d` is
  `distance`. Windows' headers define `near` and `far` as nothing, so a program that included `windows.h` before
  `ruin.h` didn't compile, or, in C with MinGW's gcc, went on with structs that were too small. Rust's names are as
  before.
- Breaking: `Shape3d` gains the field `on_top`, and can gain more without breaking again: it can't be built with a
  literal outside Ruin any more. Record shapes with `View3d::record` or `View3d::add` and take them with
  `into_shapes`.
- Breaking: for a renderer of your own: `Pieces::new` takes an iterator of shapes, where it took a slice. Give it
  `shapes.iter()`.
- Breaking: a model drawn in a 3D view is placed by the same `Transform` as a node of a scene:
  `draw.model(&house).placed(Transform::default().rotate([0.0, 1.0, 0.0], 30.0).at([4.0, 0.0, 0.0]))`. `Placement` was
  a second type for the same thing. Its opacity is now said beside it, with `.fade(0.5)`.
- Breaking: `Camera` gains the field `height`, and `RuinCamera` in C gains one too. Code that writes out every field
  needs it: `None` in Rust, 0 in C, for the perspective camera it was. `Camera::look_at` and `Camera::orbit` are as
  before.
- Breaking: for a renderer of your own: `Frame3d` gains the field `range`, how deep an orthographic camera sees, and 0
  for a perspective one.
- Breaking: the C library built with `--no-default-features` (`ruin-capi`) leaves out the functions of immediate mode,
  values in markup, 3D views and your own GPU drawing too. Add `--features api` for all the functions in `ruin.h`, or
  name the ones you use of `im`, `bind`, `views3d` and `gpu`. A build with the default features is as it was.
- Breaking: in the Unreal plugin, what a bool didn't explain is an enum. `URuinPanelComponent::PointerButton` and
  `KeyInput`, `URuinControlComponent::PointerButton`, `URuinPointerComponent::Press` and `URuinViewBase::KeyOrPadInput`
  take an `ERuinPress` (Down, Up or Held); `URuinControlComponent::PointerMove` takes an `ERuinAim`, and
  `URuinViewBase::SetImageTexture` an `ERuinAlpha`. In C++
  the old calls still compile, with a warning that says what to write. In a Blueprint, set the new pin of these nodes
  again, as the checkbox it was doesn't carry over.
- Breaking: in the Unreal plugin, `URuinViewBase::SetTextFields` returns an `ERuinChange` (Changed, Unchanged or Failed). A size
  less than 0, or an `Em` that isn't from 16 to 256, fails and changes nothing, where it was brought into range before.
- Breaking: in the Unreal kit of the C API, `FRuinPage::Key` and `FRuinPage::PointerButton` take `FRuinPage::EPress`,
  `FRuinPage::CommitField` takes `FRuinPage::ESubmit`, and `FRuinPage::SetGamepad` is `GamepadConnected` and
  `GamepadDisconnected`. The old calls still compile, with a warning.
- Breaking: in Unity, `RuinPanel.PointerButton` takes `RuinPress`, `RuinKeys.Name` the `EventModifiers` that are held,
  and `SetImageTexture` and `RuinTextures.Set` a `RuinAlpha`; `RuinTextures.Set` takes a `RuinFirstRow` too. The old calls
  still compile, with a warning, unless they name the argument `topRowFirst:` and leave out `transparent`: write
  `firstRow: RuinFirstRow.Top`.
- Breaking: in Godot, `set_image_texture` takes `RuinView.TRANSPARENT` or `RuinView.OPAQUE`, and in C# `RuinAlpha`. A
  `true` still works in GDScript, and in C# with a warning. `RuinPanel3D.press()` needs no argument, and `release()` lets
  go; `press(true)` and `press(false)` do what they did.
- Breaking: in C, `ruin_document_checked`, `ruin_document_is_valid`, `ruin_document_option_selected`,
  `ruin_document_is_open` and `ruin_document_indeterminate` answer with a `bool`. They returned -1 for an element they
  don't fit, which `if (ruin_document_checked(doc, node))` took for a yes. That's `false` now, and `ruin_last_error`
  says why. **Take out a comparison with -1:** C still compiles it, and it's never true now.
- Breaking: `Recording`'s field `frames` is private now, as a recording has more than its reports. Read them with
  `Recording::frames()`, and make a recording of reports alone with `Recording::new(reports)`. Files have a new
  version: an older Ruin can't open a recording this one saves, and this one still opens the old files.
- Breaking: in `ruin::widgets`, `Ui::prop`, `Ui::prop_or`, `Ui::prop_when` and `Ui::prop_node` take `impl Into<Prop>`
  where they took a `&str`. A `&str`, a `&String` or a `String` still goes there as it is. A name of another type,
  such as `&Box<str>`, needs `&*name`.
- Breaking: `Container` gains `scroll`, `QueryContainer` gains `state`, and `Decl::ContainerType` a second value, whether the
  box answers scroll-state queries. Where you make or match one, add `false`, and `ScrollState::default()` for the state.
- Breaking: `PseudoElement` gains `Selection` and `Placeholder`. A `match` on it needs an arm for each; neither is ever a
  box of its own.
- Breaking: in C, the functions that set something return `RuinChange`, not `RuinStatus` or `bool`:
  `RUIN_CHANGE_FAILED` is 0, `RUIN_CHANGED` 1 and `RUIN_UNCHANGED` 2. **Look for `== RUIN_OK` and `!= RUIN_OK` on a
  `ruin_..._set_...` call: C still compiles them, and they now mean the opposite**, as `RUIN_OK` is 0 too. Write `if
  (ruin_document_set_text(doc, node, text) == RUIN_CHANGE_FAILED)`, or `if (!ruin_document_set_text(…))`.
  `ruin_document_focus`, `ruin_document_scroll_to` and `ruin_document_select_option` return it as well. A `bool` that
  said "changed" is `== RUIN_CHANGED` now. `ruin_core_set_blocks` is `ruin_core_set_reads_blocks`.
- Breaking: in Rust, every public `set_...` method returns `Change`. They're in `Document`, `Scene`, `View3d`,
  `Renderer`, `Surface`, `RenderCore`, `AppFrame`, `Browser`, `VirtualList`, `DockLayout`, `PlayingWith`,
  `PerfOverlay`, `FrameRecorder`, `EventTrace`, `Reflector`, `PageInspector`, `InspectorPanel`, `InspectorInput`,
  `Device`, `Animation`, `TextEngine`, `Layouter`, `Tree`, the terminal's `Frame` and `Painter`, and `cast::Host`,
  with `set_flavor`. So do `Document::focus`, `Document::scroll_to`, `Document::select_option` and
  `VirtualList::scroll_to_item`. Where one returned `bool`, add `.changed()`. Where one returned a `Result`, add
  `.result()` for `?`, or match `Change::Failed(e)` in place of `Err(e)`; `unwrap` and `expect` are there too. Where a
  closure or a `match` arm ended in a setter that returned nothing, end it in `;`, or write `_ = doc.set_time(t)`.
- Breaking: `Document::set_animation` returns `Change<String>`, and `Document::animation_warnings` has the warnings
  that were in its `Ok`. `AppFrame::set_cursor_grab`, which returns the grab it got, is `AppFrame::grab_cursor`.
- Breaking: these are named as setters now: `PerfOverlay::show` is `set_shown`, `Reflector::record_frames` and
  `InspectorPanel::record_frames` are `set_recording`, `Model::accept_late_names` is `set_accepts_late_names`,
  `DockLayout::hide_tab_action` is `set_tab_action_hidden`, `RemoteInspector::outline_on_device` is
  `set_outlined_on_device`, and `RenderCore::set_blocks` is `set_reads_blocks`.
- Breaking: `BasicShape` has a `BasicShape::Shape`, for `shape()`, and `Decl` a `Decl::FloatShape`. A `match` on every
  one of either needs an arm for it, or a `_`: `ShapePath::resolve` gives a shape's path data in a box of a size.
- Breaking: `Decl` gains `Spatial` and `SpatialNavigationContain`, so a `match` on every one needs an arm for each,
  and `ComputedStyle` gains `spatial`.
- Breaking: `DisplayList` and `Media` gain `text_fields`, which text is drawn from distance fields. A `DisplayList`
  written out in full needs it: `TextFields::default()` is what a page has. `Xf` gains `motion` and `keeps_pixels`:
  make one with `Xf::new`. `Xf::draws_from_fields` takes the list's text fields, and `cpu::field_corner` takes the
  place of the letter's origin, which a renderer of your own that draws text as Ruin does gets from `cpu::field_at`.
- Breaking: `TextRun` and `TextSpacing` have a `language`, which the text's nearest `lang` sets. If you make either
  yourself, add `language: Language::UNKNOWN`. `TextSpacing::chinese_or_japanese` is now
  `language.chinese_or_japanese()`, and `Spacing::ChineseOrJapanese` is `Spacing::Language`.
- Breaking: every function of the C API that took text as a `const char *`, with or without a length, takes a
  `RuinStr`: `ruin_document_set_text(doc, node, "3 left", 6)` is `ruin_document_set_text(doc, node, RUIN_STR("3
  left"))`, and `ruin_document_element(doc, name)` is `ruin_document_element(doc, ruin_str(name))`. A compiler finds
  each one. For no text, where a function takes that, pass `ruin_str(NULL)`. In C++, leave out the length and pass the
  text itself.
- Breaking: the text in `RuinEvent`, `RuinTransitionEvent`, `RuinAnimationEvent`, `RuinDragItem`, `RuinAttr` and
  `RuinShape3d` is a `RuinStr` too: `event.name.ptr` and `event.name.len`, for `event.name` and `event.name_len`.
  `ruin_str_is(event.name, "click")` compares one.
- Breaking: `RunStyle` keeps only `synthetic_italic`. Its `node` is `TextLayout::node_of(style)` now, or
  `TextLayout::nodes()` for all of a text's, as texts that differ only in whose they are share one record. What else
  it had, a run's `font`, `letter_spacing`, `line_height`, `align`, `spaces`, `features`, `language` and `spacing`, is
  in the `TextRun` beside it, but for `align`, which is gone: `TextRun::vertical_align` says where the run sits.
  `TextLayout::upright` is an `Uprights`, which reads as a slice and is made from a `Vec` with `into()`.
- Breaking: in C, `RUIN_VALUE_STRING` is `RUIN_VALUE_TEXT`: the kind of a `RuinModelValue` whose value is in its
  `text`. It's the same number, so only the name changes, in C# and Lua too.
- Breaking: in Rust, the types that grow with CSS and with what a screen reader is told can gain parts without
  breaking your code again. A `match` on a `Decl`, `Pseudo`, `PseudoElement`, `CssWide`, `TransitionProperty`, `Live`
  or `AccessAction` needs a `_` arm now; `Live::ALL` and `PseudoElement::ALL` list them all, for a test that you
  handle each. `ComputedStyle`, `TextDecor`, `Timelines`, `Generated`, `ScrollSnap`, `TextSpacing`, `Columns`,
  `Media`, `Frame3d`, `StyleSheet`, `Rule`, `FontFaceRule`, `FontDetails`, `AnimatedValues`, `Own`, `InlineText` and
  `AccessNode` can't be built with a literal outside Ruin, and a pattern that takes one apart ends in `..`. Where you
  built a style, start from `ComputedStyle::initial()` and set the fields you want. `Own` is no longer `Copy`: clone
  it.
- Breaking: `RunSpacing` gains `standing`, how a run's characters stand in vertical lines. Code that names every field
  adds `standing: Default::default()`. `Upright::scale` squeezes a glyph of combined text across alone, where it
  scaled it both ways.
- Breaking: `BlendMode` gains `PlusLighter`, `Decl` gains `ViewTransitionName` and `ViewTransitionClass`, and
  `Fallback` gains `ViewTransition`: code that matches on every one needs an arm for it. A renderer's `PlusLighter` is
  the sum of what's drawn and what's under it, clamped. `ComputedStyle` and `Media` gain `view_transition`, `Media`
  gains `leaving`, and `Rule` gains `moment`, which is `Moment::Starting` in `@starting-style`. `Position` gains
  `Held`, for boxes of Ruin's own that are out of the flow: lay it out as `Absolute`, always in its parent.
- Breaking: `SHADERS` in `ruin::render::shaders` has 8 shader sets, where it had 7: the new one is for 3D views over a
  game's own scene. Code that writes its length out, as in `[ShaderSet; 7]`, needs the new one, or `SHADERS.len()`.
- Breaking: a release build of `ruin-web` with `--no-default-features`, as an app of your own has it, leaves out the
  inspector (Alt+Shift+W) and the perf overlay, so it's about 0.3 MB less to download. Add `--features inspector` to
  keep them. The playground and debug builds still have them.
- A game can read its pages aloud where no screen reader does, such as on a console: a `Narrator` follows a player
  through a page and gives lines of text for the game's own voice to say, as a screen reader would say them. It has
  what the focus comes to, what the player changes, the letters they type and what the page announces. C has
  `ruin_narrator_new`, `ruin_narrator_update` and the rest, and C# a `Narrator`
  ([how](https://github.com/Azazel-Labs/Ruin/blob/main/docs/engines.md#a-voice-of-the-games-own)).
- A sample for the Analogue Pocket: a game's menu in HTML and CSS at 320 by 240, on openfpgaOS
  ([examples/pocket](examples/pocket/README.md)). It runs in an emulator, and hasn't run on a real one yet.
- `Document::next_frame_at` says when a page next changes by itself, so an app can sleep until then:
  `ruin_document_next_frame_at` in C, `NextFrameAt` in C#, and `next_frame_at` in Lua and Python.
- `aria-owns` puts elements in the accessibility tree under the element they belong to, wherever they are on the page.
- `aria-atomic` and `aria-relevant` are read, and screen readers on the desktop hear which live regions to read whole.
- `Announcer` says what a page's live regions announce (`aria-live`, `role="status"`, `alert` and `log`), for a game or
  an engine that speaks with a voice of its own.
- A page bends its panel three ways: `-ruin-host-bend: y 40deg` brings its sides toward the reader, as before, `x
  40deg` its top and bottom, and `dome 40deg` all of it, as the inside of a ball. Less than 0 bulges it out. They work
  in Rust, C, Bevy, Godot, Unity, Unreal and Lumina, and the pointer finds what's under it on each: [bent
  panels](docs/world.md). In C, `ruin_world_place` says where a point of a page is on its panel.
- A call says what it means: `doc.focus_next(user, Toward::Previous)`, not `doc.focus_next(user, true)`. Functions
  that took a bool that only their documentation explained take an enum, in Rust and in C. From a bool you have, most
  of them come with `when`: `ui.tool("Play", Selected::when(playing))`. `Modifiers` has `SHIFT`, `CTRL`, `ALT`, `META`
  and `ALT_GRAPH`, joined with `|`.
- Markup can bind one CSS property: `data-style-width="health + '%'"`, in every language. The property and its unit
  are read once, and a number that changes goes to the style as it is, with no CSS parsed again. `Model::uses` lists
  the names a page's markup reads and calls, and as what, for a host that finds them by itself.
- [The film about Ruin](https://azazel-labs.github.io/Ruin/film/) speaks 16 more languages in its subtitles and
  labels, from Arabic to Vietnamese. It starts in your browser's, and the player has a menu to change it. The voice is
  still English.
- The film about Ruin shows how far it is while it loads, in 17 languages, and starts sooner: the browser compiles it
  as it arrives.
- [The film about Ruin](https://azazel-labs.github.io/Ruin/film/) has a new narrator.
- [The film about Ruin](https://azazel-labs.github.io/Ruin/film/) goes in a new order, with seven steps, and says
  where you are in them. New in it: buttons made of a picture cut in nine, GIFs, how Ruin goes from the CPU to the GPU
  and back when a GPU fails, and the same button in four more parallel universes: React Native, Unreal's widgets, the
  browser and Dear ImGui. It's twenty-nine minutes now.
- The film about Ruin starts after about 4 MB on the website instead of 18: its voice and pictures arrive as it plays,
  and it waits and says so where they're late. The film as one file that needs no other is there too, to keep or send.
- C has lists in property grids: `ruin_ui_prop_list` says what the user asked for, and `ruin_list_edit_apply` does it
  to an array.
- C has tooltips: `ruin_ui_tooltip` after a widget, with what the widget answered.
- In C, `ruin_model_call_origin` says which list, row and field an argument of a handler is from. Markup reads a field
  of a field, `{{entry.value.price}}`.
- Ruin compiles for 32-bit chips that have no 64-bit atomics, such as the Nintendo 3DS's.
- `clip-path` takes the box its shape is in, or a box alone: `circle(50%) content-box`, `padding-box`. `margin-box`,
  `border-box`, `half-border-box`, `fill-box`, `stroke-box` and `view-box` work too, a box alone clips to its rounded
  corners, a circle or an ellipse can reach its `closest-corner` or `farthest-corner`, and `polygon(round 10px, ...)`
  rounds a polygon's corners.
- A sample for Cloud Phone, which gives cheap phones with buttons apps from a browser on a server: a till for a market
  stall, worked by the number keys ([examples/cloud-phone](examples/cloud-phone/README.md)). Ruin runs there as
  WebAssembly, and `ruin::cast` makes its page the browser's own. The sample has run in Chrome set up like the phone,
  and not on Cloud Phone yet.
- `ruin::test::Drawing` tests a renderer of your own: it compares what it drew with Ruin's CPU renderer by the rule
  Ruin's GPU renderer is held to, says where they differ, and saves pictures of both and of the difference.
  `ruin::test::PAGES` has pages that are hard to draw right, with changes to make to them. In C it's
  `ruin_image_compare`, in C# `Drawing.Compare`.
- A guide for studios that bring Ruin to a console, [docs/consoles.md](docs/consoles.md): what the library needs of a
  platform, and the smallest program to run there first, `examples/c/first.c`. No console has been tested.
- Ruin's own style sheet is built in already parsed, so opening the first page costs less.
- `@counter-style` takes `pad`: `pad: 3 "0"` numbers a list 001, 002, 003.
- A call that comes to nothing says why: no such function, a missing argument, a value of the wrong type, or a cycle.
- They work in `@keyframes` too, with each element's own values: `to { rotate: random(-10deg, 10deg) }`.
- `@container` in a function's body asks how big the container around the element is.
- `random(10px, 50px)` in a style sheet is a number for each element that stays the same from then on, with steps, and
  names to share one by. `random-item(auto, red, green, blue)` picks one of a list in the same way.
- `revert-rule` as a property's value takes it back to what the element's other rules say, as if this rule didn't set
  it.
- `@scope (.card) to (.content) { img { ... } }` limits rules to a part of the page: what's inside a card, down to its
  content. Of rules as specific as each other, the nearest card's win, so a light card inside a dark one looks right
  whichever is written first.
- The C API opens and closes dialogs and popovers: `ruin_document_show_modal`, `ruin_document_show_dialog`,
  `ruin_document_close_dialog`, `ruin_document_show_popover`, `ruin_document_hide_popover` and
  `ruin_document_toggle_popover`. Its event log says when one opens or closes, by a button or Escape too.
- The engine integrations in `examples/` take Ruin from crates.io, so a copy of one in a game or an engine of your own
  builds without a checkout of Ruin around it. The Unreal plugin gets Ferreal from GitHub, with no checkout of that
  either.
- An event says which modifier keys were held when it happened, for a Ctrl or Shift click read once the keys may be up
  again: `Event::mods` in Rust, `RuinEvent.mods` in C.
- A C event has the `id` of the element it happened in, so `ruin_str_is(e.id, "buy")` says which button was pressed, even
  for a press on the picture in it.
- `fieldset` and `legend` are block containers, named to screen readers as before. They have no border until a page
  gives them one.
- `::first-letter` styles the letter a block's text starts with, and the punctuation around it. With `float: left` it's a drop cap, the lines beside it going around it.
- `::first-line` styles a block's first line of text, wherever it breaks: its font, color, background, spacing,
  decoration lines and case. It goes beside floats and with a `::first-letter` drop cap.
- A sample for the Flipper Zero: a dice game in HTML and CSS, on its 128 by 64 screen
  ([examples/flipper](examples/flipper/README.md)). It runs in an emulator, and hasn't run on a real Flipper yet.
- The parts of form controls have the standard's names: `::checkmark`, `::picker-icon` and `::picker(select)`, as in
  Chrome and Safari, and `::-ruin-slider-track`, `::-ruin-slider-fill` and `::-ruin-slider-thumb`, which are only
  proposed for CSS and so have a prefix. A switch's knob is its `::-ruin-slider-thumb`. A state and `::before` or
  `::after` may follow one: `select::picker(select):hover`, `select::picker-icon::before`. The elements' own names,
  such as `ruin-check`, still work in this release and go in the next breaking one: `ruin check` points them out and
  `ruin upgrade` changes them.
- `FrameCapture::steps` lists a captured frame in the order it paints, a step for each thing drawn, with its element,
  where it draws and what it costs, and `FrameCapture::replay_step` draws the page as it stood after any of them.
  Captures saved before have them too.
- The overdraw heat map, in the inspector, `ruin render --overdraw` and `Overdraw::heat_map`, has the colors of metal
  getting hotter: black, deep red, orange, yellow, then white where a pixel is shaded 32 times or more. Each doubling
  is evenly brighter, so more always looks like more. The inspector's track of steps is colored by cost the same way,
  and both have a scale with numbers.
- A page bends the panel it's on with `-ruin-host-bend: y 40deg`, which was `-ruin-bend` in 0.220. It's the panel that
  bends, not an element, and a proposal for CSS has `bend()` for elements.
- `image-set()` gives a background, a border image or a list marker a picture for each density of screen, sharp on a
  phone and small on an old monitor: `background-image: image-set("logo.png" 1x, "logo-2x.png" 2x)`. The picture
  changes as a window moves to another screen and stays the same size. An option can say its `type("image/webp")`, and
  those of a type that Ruin doesn't read are left out.
- Pictures can be ICO files too, and DDS and KTX2 files whose blocks are BC6H, ETC2, EAC, ASTC or PVRTC, which are decoded as they load. A KTX2 may be compressed with Zstandard or zlib, and have had its blocks rearranged by mipple to be smaller. [pixelsmelt](https://github.com/Azazel-Labs/pixelsmelt) reads all of Ruin's image files now. An app that depends on it as well and turns on its `tiff` or `psd` feature has those kinds in Ruin.
- A picture file that's cut short shows the part it has, as in browsers, where it showed nothing.
- A picture that can't be read says more about why: that it's an AVIF, say.
- In Unity, Unreal and Godot, Chinese, Japanese and Korean can be typed in a page's text fields: the system's input
  method composes in the field, with its candidates by the caret.
- A C++ game can use Ruin without Rust or this repository. `cargo xtask kit` puts together the header, the shaders,
  CMake rules and samples, and `cargo xtask package` makes the other half: the library for one platform, with a
  manifest. The rules stop the build, and say why, when a package is missing, is for something else, or was made from
  another Ruin. A licensed studio packages its own library for a console the same way
  ([docs/consoles.md](docs/consoles.md)).
- `ruin::gpu::is_cpu_adapter` says whether a wgpu adapter is a CPU standing in for a GPU, such as WARP on Windows or
  lavapipe on Linux, where Ruin's CPU renderer is the better choice.
- In the integration kit's plugin for Unreal, the one in C++ alone, `Page->Bind(this)` has a page show your class's
  `UPROPERTY`s and call its `UFUNCTION`s, or a Blueprint's, by their names
  ([docs/consoles.md](docs/consoles.md#in-unreal-engine)). The kit has `ruin_by_name.hpp` too, which does the same for
  any engine in C++ that knows its classes' members.
- A text's `lang` picks the shapes its font has for that language, such as Urdu's own 4, 6 and 7, and text in Urdu
  uses an installed Nastaliq font. With system fonts on, macOS, iOS, Android and Linux now have fallback fonts for
  many more scripts, among them Bengali, Tamil and Amharic's.
- A page's letters are drawn on several threads the first time it's shown, where there are enough of them, so a page
  full of text shows sooner. They're the same letters, pixel for pixel. The threads are rayon's by default, as for
  layout; give a renderer your engine's own with `RenderCore::set_jobs` or `gpu::Renderer::set_jobs`. In C, a page's
  letters are drawn on the threads its document was given.
- `ruin check` and `Document::lints` warn about more of what goes wrong without a word: characters no font has, a rule for `body` on a page without one, a class that's a letter off from a rule's, `{{name}}` in an attribute, which only text fills in, JavaScript that Ruin doesn't run, and style sheets, images, animations and fonts that a page made from text was never given.
- In C, `ruin_document_check` and `ruin_document_problem` read a page's problems one by one, each with its severity, kind, file, line, column and fix, for a host that shows them its own way. It also warns when a page asks for values, as in `{{gold}}`, and no model was bound to it, which `ruin::bind::unbound` says in Rust.
- Ruin runs on Linux phones, with Phosh and Plasma Mobile: in the phone's look, with its own keyboard, and with an
  icon among its apps through the new `window::Options::app_id`. The sample is a garden's diary
  ([examples/linux-phone](examples/linux-phone/README.md)). It runs on virtual phones, and hasn't run on a real one
  yet.
- A C++ engine that knows its classes' members can bind a page to an object by name too, with `ruin_by_name.hpp`.
- In Lumina, a menu has `OnBack`, for Escape, B and Start, and `Focus`, for where the arrow keys and the d-pad start,
  and pictures of buttons (`<img src="pad:south">`) follow what the player uses, in a HUD too. A second page opens
  without compiling Ruin's shaders again. The new sample, a small game with a HUD and a pause menu with settings,
  shows them: [A HUD and a
  menu](https://github.com/Azazel-Labs/Ruin/blob/main/examples/lumina/README.md#a-hud-and-a-menu).
- `Document::set_text_marks` marks what a spelling or grammar checker found, which `::spelling-error` and
  `::grammar-error` style: a wavy line unless the page says otherwise.
- `Document::follow_fragment` goes where a link leads, to the element it names or the text it quotes
  (`#:~:text=quick,fox`), which `::target-text` styles. The browser component does so too.
- `::selection` takes `text-decoration` and `text-shadow` besides its colors.
- `Document::text_rects`, `range_text` and `scroll_text_into_view` say where a range of text is and what it says, and
  scroll to it.
- C and C++ have all of these: `ruin_document_find_text`, `ruin_document_set_highlight`, `ruin_document_follow_fragment` and
  the rest.
- Modal windows, in every way of writing Ruin: `ui.modal("Quit?", &mut open, |ui| ..)` in `ruin::im`, `Ui::modal` in
  `ruin::widgets`, `modal("Quit?", open) { .. }` in `ui!`, and `ruin_ui_modal` in C. The page under one waits, the
  focus stays in it and goes back after, and Escape or its button closes it.
- `-ruin-spatial-navigation-contain: contain` has the arrow keys, the d-pad and the stick look inside a panel for
  somewhere to go before anything nearer outside it, and leave once nothing inside lies that way. It's
  `spatial-navigation-contain` from the CSS Spatial Navigation draft, with a prefix as no browser has it. `navscope`
  still never lets the focus out.
- On a Windows PC without a graphics driver, the GPU renderer can draw on the newer WARP that Microsoft ships apart
  from Windows, which doesn't crash on Ruin's shaders as the one in Windows does. Put `d3d10warp.dll` of the NuGet
  package `Microsoft.Direct3D.WARP`, 1.0.23 or newer, in a folder `WARP` beside your program, or its full path in the
  environment variable `RUIN_WARP`: `ruin::gpu::headless_device`, `ruin render --gpu` and the playground then use it.
  Ruin's CPU renderer still draws on such a PC by itself, without any extra file.
- A sample for NumWorks graphing calculators: what grade you need on the final, in HTML and CSS
  ([examples/numworks](examples/numworks/README.md)). It runs in NumWorks' own simulator, and hasn't run on a real
  calculator yet.
- `Draw3d::on_top` draws the shapes after it over a 3D view's scene, whatever is in front of them, for a gizmo inside
  what it moves. A click takes them first.
- A C or C++ game can hand a page all its files from memory: `ruin_document_wanted_file` names each style sheet,
  animation, image and font the page still wants, `ruin_document_load_file` gives it one, and
  `ruin_document_file_failed` says that the game hasn't got it, which the page's diagnostics then show. Rust gains the
  same for style sheets, one at a time: `Document::load_stylesheet` and `stylesheet_failed`.
- `ruin::PageFiles` opens a page with everything it links to from a game's own files, an archive say, and says when one of them changed, so the page can open again as you edit it. A host that reads files in its own time asks it what the page waits for and gives each as it comes.
- In Godot and Unreal, a page on screen opens again when you save it, its style sheet or a picture of it, with what the player did on it. Godot tells the game with `page_loaded`, Unreal with `OnReloaded`. Games that players have never look.
- In Unreal, a page, its style sheets, pictures and fonts can be in a packaged game's `.pak`.
- An app in another language says which of Ruin's features it needs in a `ruin.toml`, and `cargo xtask wrappers ruin.toml` builds the C library with those and writes the C header, C# and Lua that go with it: what's left out isn't declared either. See [docs/wrappers.md](docs/wrappers.md).
- The C library can leave out immediate mode (`im`), values in markup (`bind`), 3D views (`views3d`) and drawing with your own GPU code (`gpu`), each a feature that's on by default.
- C#: a page follows a view model with `Model.Follow(page, viewModel)`: its properties, collections and commands are there for the markup, and what's typed goes back into it. [examples/csharp](examples/csharp/README.md) is an app that does it.
- `ruin.abi.json` says which feature a function can be left out with, in `default_feature`.
- Pages in Unreal, Unity, Godot, Bevy and the browser hear what the player set in their system, as they do in Ruin's
  own window: less motion (`prefers-reduced-motion`), more contrast (`prefers-contrast`), the text size and the accent
  color. Each integration has a switch to turn it off. In an engine of your own, call
  `ruin_document_follow_user_settings`, or `Document::follow_user_settings` with the new feature `settings`, before
  each update. `Document::set_user_settings` takes them from a host that asks the system itself.
- A sample for the Raspberry Pi Pico: a tea timer in HTML and CSS on a plug-on screen with four buttons, in 76 KB
  ([examples/pico](examples/pico/README.md)). It runs in an emulator, and hasn't run on a real Pico yet.
- The inspector goes from a recording to a fix: **Record to fix**, in its **Draw** section and in the playground's
  toolbar, records the page while you use it, then names the slowest moment, what you did just before it, and what to
  change, with the CSS line it's on. **Try it** makes the change on the page and says what it saves. From code it's
  `InspectorPanel::record_to_fix`, then `stop_recording_to_fix`.
- Any frame of a recording opens as a capture does: `FrameRecorder::capture` gives what it drew, step by step, and for
  which elements, after the page has moved on. The recorder keeps the drawings in at most 32 MB
  (`FrameRecorder::set_drawing_limit`), the slowest frames' longest, and `FrameRecorder::has_drawing` says which it
  has. A saved recording doesn't hold them yet.
- A saved recording now keeps what its frames drew. Open the file on any machine and each frame can be watched as it
  draws, taken apart, and checked for what to fix, as if it was just recorded. `ruin capture recording.ruincap --frame
  212` opens one from the command line, and `Recording::capture` from code.
- A handler or function called from markup in C and C# can be given a whole record, `buy(item)`: it comes as the
  list's name and the row. `ruin_model_find_uses` lists the names a page reads and calls.
- In Bevy, screen readers read a page with `bevy_ruin`, through Bevy's own support for them.
- In Godot 4.5 and newer, screen readers read a page in the sample's `RuinView`, through Godot's own support for them.
- In Unity 6000.3 and newer, screen readers read a page that `RuinOverlay` shows, through Unity's own support for
  them.
- The Unreal plugin's pages are in Unreal's own support for screen readers: NVDA and JAWS on Windows, VoiceOver on
  iOS. A game turns that on with `Accessibility.Enable`.
- Screen readers read pages drawn on the web: the playground and sites exported from it keep elements for them over
  the canvas, made of the page's accessibility tree, and what a screen reader does there happens in the page. Your own
  renderer on the web can do the same with `AccessMirror`.
- What's in a scroll container's view stays where it is when what's above it changes size or is added to, as in a
  browser. Before, it moved down the view. Set `overflow-anchor: none` on a scroll container for it to stay at its
  offset, or on an element to keep it from being what stays. A list that builds only the rows in view, between two
  spacers it sizes itself, needs that too; one made with immediate mode's `ui.space` doesn't. A host that scrolls its
  own view of the page asks `Document::take_page_shift` how much further to scroll it after each update. Ruin's
  window, the terminal and the web build do.
- `Document::set_style(element, "width", Some("40%"))` changes one CSS property of an element and leaves the rest of
  its `style` alone. It's `ruin_document_set_style` in C and Lua, `SetStyle` in C#, `set_style` in Bevy and macroquad,
  and `SetElementStyle` in Unreal. The same value again does nothing, and a misspelled property is an error that says
  what you may have meant.
- `clip-path`, `offset-path` and `shape-outside` take `shape()`, `xywh()` and `rect()`: `shape()` is a path in lengths
  and percentages, and mixes with another, or with a `path()`, in transitions and keyframes.
- Screen readers now hear both: a slider's name, value and range, and a picker's choice, whether it's open, and its
  options. They can move the slider and open the picker too.
- A sample for smart glasses, Meta Ray-Ban Display and the Even Realities G2: a guide to five constellations in thin
  lines of light, one page in HTML and CSS for both ([examples/glasses](examples/glasses/README.md)). It runs in
  Chrome at the glasses' size and in Even's simulator, and hasn't run on real ones yet.
- On a page in a 3D world, `:root { -ruin-spatial: page }` is all it takes for `translate: 0 0 24px` to stand
  something off the panel, where it took a `perspective` and a `transform-style: preserve-3d` on everything between.
  It's `spatial` from the CSS Spatial Layout draft, with a prefix as no browser has it.
- Names of Ruin's own that a proposal for CSS has too follow the proposal, with `-ruin-` in front until browsers ship
  it: `:-ruin-drag` (was `:dragging`), `:-ruin-drop` and `:-ruin-drop(active)` (were `:drop` and `:drop(active)`), and
  `display: -ruin-layout(<name>)` (was `layout(<name>)`). The old names still work in this release and go in the next
  breaking one: `ruin check` points them out and `ruin upgrade` changes them.
- The [list of what Ruin adds to CSS](https://azazel-labs.github.io/Ruin/conform/#additions) names the closest
  proposal for each addition, how far along it is, and how Ruin's differs.
- A sample for the Stream Deck: one page in HTML and CSS behind all fifteen keys, for someone who's about to go live
  ([examples/streamdeck](examples/streamdeck/README.md)). It runs with a virtual Stream Deck, and hasn't run on a real
  one yet.
- The inspector's Draw section can take a captured frame apart: its parts stand in 3D as see-through sheets that you
  turn, pull apart and lay flat, each in its own colors or in the color of what it costs, down to a single step.
- A sample for the TI-89, a graphing calculator from 1998: a periodic table in HTML and CSS, which the calculator lays
  out itself ([examples/calculator](examples/calculator/README.md)). It runs in an emulator, and hasn't run on a real
  one yet.
- `AppFrame::is_maximized` says whether the window is maximized, for a maximize button's icon.
- `Document::window_drag_at`, and `ruin_document_window_drag_at` in C, say whether a press at a point moves the window, for
  a host with a window of its own.
- C has toasts too: keep a `RuinToasts` (`ruin_toasts_new`), add to it at any time with `ruin_toasts_show`, or with
  `ruin_toasts_show_with` for a level or a time of its own, and draw it with `ruin_ui_toasts`.
- [Fireflies](examples/unreal/README.md#fireflies), an Unreal sample whose menu is drawn by a swarm: the page is ordinary HTML and CSS, and each of 40,000 Niagara particles has a place on one of its letters, through hover, focus and sliders. [A short film](https://azazel-labs.github.io/Ruin/fireflies/) shows how.
- An Unreal project can use Ruin in C++ alone, with no Rust and no Ferreal: the integration kit has a plugin,
  `RuinKit`, that links the library from a package and draws on Unreal's GPU, and a sample menu for two players that
  checks itself against Ruin's CPU renderer. A studio's own package for a console goes in the project's `RuinPackages`
  folder, and nothing else changes ([docs/consoles.md](docs/consoles.md#in-unreal-engine)).
- In Unreal, a panel in the world lets the pointer through where its page is see-through, to the page or the control
  behind it, following `pointer-events`. `bTakesPointer = false` has the pointer pass a panel by altogether.
- Unreal: a view's `SetStylesheet` adds a style sheet to its page while the game runs, or replaces the one it added before.
  It says whether the page took all of it, and the log says what's wrong in it.
- The inspector's **Draw** section plays a captured frame step by step: press **Capture frame**, then **Play**, and
  watch the page being painted. Each step says what it paints, what part of the frame's painting work it is, and which
  CSS it comes from. Click the picture to see everything that paints that point.
- `ruin::gpu` draws on devices whose shaders read fewer than four storage buffers: ask for a device with
  `ruin::gpu::wanted_limits(&adapter)`.
- `Cargo.lock` gains `wgpu-core-deps-wasm`, a part of wgpu. Only a web build with the feature `webgl` compiles it.
- A widget in `ui!` takes classes of the page's own after its arguments, `button("Save", class = "big", class:busy =
  saving.get())`, and some an `icon`, `hints` or `hooks`. `ruin::widgets` has `Ui::class`, as immediate mode does, and
  `Ui::class_when` for a class that comes and goes.
- 3D views now draw on WARP 1.0.21 to 1.0.23, Microsoft's software renderer, with Direct3D's older shader compiler
  (FXC), wgpu's default. Direct3D dropped the device there, as those versions fail at a shader that returns early
  where depth is tested.
- Text and filled polygons in 3D views are far fewer triangles. A small label's letters were cut across at every
  height a curve had a point at, thousands of triangles made and sent to the GPU again each frame it moved; it's now a
  few hundred.
- A 3D view that changes each frame, as one with a handle being dragged does, sends its shapes to the GPU through
  memory that Ruin keeps, rather than new memory for each write, which now and then held a frame up.
- A page with a positioned box in it is itself again once a view transition ends or is skipped: what the transition
  last drew stayed on it, faded into the page.
- Opening a page does 5% less work: buttons that look alike share one worked-out style, and a label's widest word is
  found without looking for every place a line could break.
- Opening a page of many alike cards, rows or list items does less work: each label's font, spacing and line settings
  are worked out once for all those styled alike.
- An app from `cargo xtask android` takes a third less room on the phone, 17 MB for the sample where it was 25:
  Android runs its library from the APK, where it unpacked a second copy. The APK itself grows from 8 to 17 MB, as the
  library is in it uncompressed. An app of your own needs `android:extractNativeLibs="false"` in its manifest for it.
- An animation no longer shows its other end for a frame just as it finishes, as it could on Apple's graphics chips: a
  card that had shrunk back flashed in its grown shape.
- Very large, heavy letters made of strokes that share corners, as many Arabic letters are, no longer have pale specks
  inside.
- A picture drawn on the CPU of a page with many `backdrop-filter: blur()` boxes no longer takes gigabytes of memory.
- In a flex or grid row with `align-items: baseline`, text lines up with the text of a button, or of a flex box that
  centers its own, when that is taller than its text. It sat too high.
- A grid with `align-items: baseline` lines its items up by the lines they have at their columns' widths. They were
  found before the columns had widths, so an item with a float, or text that wraps when it's narrow, could be lined up
  by the wrong line.
- A box's background no longer shows as a hairline around the outside of a border that hides it. Thin borders, borders
  of uneven or missing sides, double and ridged ones, and those over an image did this at rounded corners and at
  positions between pixels. An inner shadow no longer leaves such a line along the border's inner edge.
- Broken fonts are read with more care: a letter made of far too many parts, or drawn millions of pixels from its
  place, is left empty.
- Tables on a page in the `Browser` component are laid out as they are anywhere else in Ruin: columns as wide as
  what's in them needs, with `colspan`, `rowspan` and the rest. Every cell of a row used to be as wide as the others,
  whatever it held.
- In [the film about Ruin](https://azazel-labs.github.io/Ruin/film/), the letters of the Arabic word join with no gaps
  between them.
- The button film's player keeps its letters sharper until the GPU takes over, and its picture gets its full size back
  after a slow moment instead of staying small until the page is loaded again.
- Opening a page of buttons does 6% less work: a button alone on its line is placed without laying that line out as
  text.
- Opening and resizing a page of many buttons does less work: a line of nothing but a button is no longer drawn as
  text, and lines alike share how their text is set.
- A page can call a method with its optional argument in one place and without it in another, `{{money(n)}}` and
  `{{money(n, '!')}}`, and a C# or C++ class can have two methods of one name. Only one of the calls worked before, and the
  other showed its braces. In C, `ruin_model_function` and `ruin_model_handler` can name one for each number of arguments.
- A call with the wrong number of arguments no longer takes the right calls of the same method with it, in C#, Rust and C++.
- Changing many short texts at once, such as a table of live numbers, takes less work.
- Opening a page with no touch controls or drop targets no longer looks at every element for mistakes in them.
- HTML's form attributes that Ruin leaves to the app (`pattern`, `action`, `method`, `novalidate`, `autocomplete`) say what
  to do instead.
- The error for `var(--n)px` quotes what the page wrote and says to write `calc(var(--n) * 1px)`.
- An svg `clipPath`, the shapes in it and a `use` there move by their CSS `transform`, and not by the attribute alone.
- SVG groups in each other that each have a basic shape or a box as their `clip-path` draw as quickly as those with
  `url()`, however many shapes are in them.
- Elements and attributes that code makes are checked as markup's are: a tag, attribute, role, input type or keyboard hint Ruin doesn't know, given to `Document::create_element`, `Document::set_attr` or their C calls, is in `Document::diagnostics` with the name you may have meant, until it's put right or gone. They used to be ignored. An attribute of your own needs a `data-` name for it, as in markup.
- What's wrong with an element code made, its inline style too, is reported at the line of code that made it, when `Document::set_site` or `ruin_document_set_site` said which that is, and `Document::written_at` gives that line. It used to be reported at the start of the page's markup.
- An attribute given twice to `Document::create_element` keeps its first value, as in markup.
- The lines between a scroll container's columns (`column-rule`) scroll with the columns, and one 1px wide is drawn sharp,
  on a whole pixel: it could be a blur over two.
- A page of many elements keeps less memory: its list of drawing commands gives back the room its first drawing
  guessed for and didn't use, 0.26 MB of 1,500 cards'.
- Text that a console's or a phone's own keyboard hands over (`Document::commit_text`, `ruin_document_commit_text`)
  reaches the values and handlers a page is bound to, as typed text does. So does text from `Document::paste`. Both
  are in `Document::events`, set off `event-trigger: input()`, and count as the user's for `:user-invalid`.
- Boxes turned in 3D count what they really shade in `ruin capture`, the inspector's **Frame** section, the overdraw
  map and `RenderCore::frame_stats`: their quads were placed as if they were flat, mostly in the page's corner or
  nowhere, so a page of 3D cards looked nearly free.
- The CPU renderer draws gradients, scaled images, shadows and blurs several pixels at a time, on every processor and
  with the same pixels as before.
- In C# and Unity, a method that a page asks about each row of a list makes less garbage: 24 bytes a call for a whole number
  under 1,024, where it made 152.
- C#: with `Model.Of`, a method that's given an item of a list gets the item itself too when the list was empty at first.
- C#: with `Model.Of`, a page that names a field of a list's numbers or texts says so, instead of ending in an exception.
- C#: a row of a followed list that changes on another thread while the page is being shown its last change is shown
  too.
- Escape closes a color picker after a drag in its square or strips, in immediate mode, `ruin::widgets`, `ui!` and C:
  it did only while one of the picker's fields had the focus. The focus goes back to the color's button.
- `perspective` and `transform-style: preserve-3d` hold the absolute and fixed boxes in them, as `transform` does. A
  box that comes to hold fixed boxes, as when it gets a `filter`, has them laid out again where it was faded already.
  `grid-auto-flow: dense column` is read as `column dense` is, and `grid-template` refuses named areas with `/ none`,
  which isn't CSS.
- A grid with nothing in it is as big as the rows and columns it's given, so a list doesn't jump when its first item
  comes.
- An element that leaves with `@-ruin-exit-style` sends no animation or transition events for the picture that stays
  behind, whose node an app doesn't know.
- A faded 3D model shows its near side alone, whichever of its shapes that is. Before, a wall could show through a
  tree in front of it on the graphics card, and a tree through a wall in front of it on the CPU. Ruin's own renderers
  and every engine's draw it alike.
- Blurs draw in a fraction of the time on the CPU: empty pixels and those that don't show cost nothing, and one that
  reaches far takes the same work however far. A small box with `filter: blur(200px)` took seconds, and a shadow
  blurred by a million pixels could hang a program.
- A page whose background shows between many small panels takes fewer draw calls: the background is cut into pieces
  only where each piece leaves out at least 4,096 pixels. The dashboard example takes 23 in place of 54, for 1% more
  pixels.
- A letter takes less work to draw the first time a page uses it.
- A text field someone clicks or taps matches `:focus-visible`, as in browsers, so a page's own ring shows there too
  and not only when they reach the field with Tab.
- Text whose weight a family doesn't have is drawn in the face CSS says is nearest: light text looks for a lighter
  face first, and bold text for a bolder one. A page that brings an `Inter` of its own is drawn in that one, italics
  too, rather than in Ruin's.
- Letters set apart with `letter-spacing` no longer join into ligatures, as CSS asks, and characters without width,
  such as a zero-width space, add no spacing of their own.
- A character that a font lacks comes from the next family in `font-family` that has it, as in a browser, where it
  came from Ruin's own font before; and where it does come from that one, it's bold or italic when the text is. `ex`
  and `cap` are the heights a font says it has, rather than those of its `x` and `H`.
- `font-style: oblique` slants a family's upright letters rather than drawing its italics, as CSS has it now; `italic`
  still draws them. Of two `@font-face` rules for the same face the later one counts, and a page's own over one the
  app added.
- What `ch` and `ic` are of a font is worked out once, not again for each element styled in it.
- With `system_fonts`, an installed font is in memory once. A font file with several names was read once for each, as
  Android's Roboto is, three times 2.3 MB, and each document and overlay of a program read files of its own.
- A page with a frosted panel (`backdrop-filter`) or an effect draws fewer pixels: what opaque boxes hide is left out
  there too, where one such panel used to have the whole page drawn. With a frosted bar over them, pages such as a
  store or a settings screen draw 20 to 40% fewer. On an RTX 2080 Ti the newspaper example takes a quarter less GPU
  time.
- A function that a page calls in your class, `data-if="can_buy(item.price)"`, is asked again each frame, so a button whose price didn't change follows the gold that `CanBuy` reads. Before, it kept its first answer until an argument was different. That's so in Unity, C#, Godot's C#, Unreal, Lumina and C++. A `static` one is still asked only about new arguments: use one for what's slow to work out.
- With `#[calls]` in Rust, a method that takes `&self` can say what's shown, `fn can_buy(&self, price: u32) -> bool`. Before, a page could only show what a function without `self` returned, or a method with no arguments.
- In GDScript, a press reaches the item that was drawn even if your list has changed since: `buy(row)` gets the row
  it's in now, and nothing is called for an item that's gone. `set_data` takes typed dictionaries, `Dictionary[String,
  int]`.
- Godot: a page saved as something other than UTF-8 while the game runs keeps the page on screen with its data, and
  says so once.
- A radial gradient that follows the pointer under a transition no longer gets slower the longer it moves.
- Opening and resizing a page of cards in a grid does less work: a grid whose items plainly fit their columns no
  longer lays each one out again to find how narrow it can be.
- On a live page, a `position: fixed` or `absolute` box in one of a set size is no longer drawn twice when a box between them starts to hold it, as one does that gets a `transform`.
- Holding the d-pad or the stick on a slider now tells the game of each step. The knob moved on, but a bound value
  stopped after the first.
- A page keeps less memory for each of its elements, lines and paragraphs: one of 6,000 texts holds 3% less.
- A page with a 3D view or a video that's updated again and again without being drawn, such as one behind a loading
  screen, no longer takes more GPU memory with each update until it's next drawn.
- Resizing a page of many boxes that hide little of it does less work: Ruin looks for what they hide less often while
  it finds little, and draws the page whole.
- Resizing a page does less work to find what opaque boxes hide: it looks at a card's texts together, not one at a
  time.
- An `<html>` or `<body>` with `display: none` no longer fills the page with its background color.
- Resizing a page of many opaque boxes does 14% less work: telling which of them hide what's under them looks once at
  a card, not at each part of it.
- Colors in between a BC1 to BC5 block's two are rounded to the nearest when the CPU decodes them, as Direct3D asks of
  GPUs, and so are pictures of 16 bits a channel. Both were up to one step of 255 too dark.
- `text-indent` indents a block's first line when a float or an absolutely positioned box comes before its text.
- A program whose pages have no italic text keeps 0.3 MB less memory: the built-in italic font isn't copied until a
  text is drawn in it.
- A `<label>` with two fields in it, or two labels that each hold the other's field, no longer ends the app when a
  screen reader or `ruin check --access` reads the page. Each field's name has the other's value in it, as in
  browsers.
- Adding a row of labels to a list takes a little less work: how narrow a label may get is found in one short pass
  over its letters.
- Shadows of very large letters, very wide shadows and very wide text strokes are drawn in little memory, on the CPU
  and the GPU.
- In `ruin::widgets`, a tree view's row that's added later under another, by a list or a condition that changes, is
  indented under it. It was drawn at the left edge until its parent was closed and opened again.
- In Ruin's own window, every page is told when the user asked their system for less motion (Windows, macOS and Linux)
  or more contrast (macOS and Linux), so `@media (prefers-reduced-motion: reduce)` and `@media (prefers-contrast:
  more)` work without the native style. What an app sets itself stays, and light or dark is still up to a page with
  the native style.
- Drawing a letter for the first time makes about half as many small memory allocations, so a page opens with fewer.
- A positioned box is drawn over an absolutely positioned or fixed one before it that's placed against a box further
  out, such as a glass bar over a light behind it, both in `body`, as in browsers. The light was drawn over the bar.
- On a Linux touch screen, a password field brings up the keyboard on the screen, a second tap brings back a keyboard that was put away, and the page scrolls so that the keyboard doesn't cover the field.
- On Linux, touching the page takes away the highlight of what the mouse pointer happened to lie on.
- On Wayland, a window that changes size no longer shows its last picture stretched for a frame or two.
- Text set on an empty element shows after a list item was added to something hidden, such as a closed menu, and
  `Document::frame` drew the page in between: it had no room and was drawn over what's below.
- Scrolling, long lists and feeds that rows are added to take up to a fifth less work each frame: looking for what's
  hidden under opaque boxes costs little on a page with few of them, and a row that only a list moves is placed
  directly.
- A box that starts or stops clipping or scrolling on a live page (`overflow`, `scrollbar-gutter`) has the size a
  fresh page gives it, also with an `aspect-ratio`, a `max-width` or in a table.
- A live page no longer panics, hangs or draws text in the wrong place when elements are removed or moved: a button
  beside a block, a box's `::before`, a block inside a `span`, or an element moved out of a box that is then removed.
- An SVG `clip-path` longer than 2048 pixels clips to its whole shape, and a very wide stroke on a long path is drawn
  to its end. Both were cut off after 2048 pixels, as a clip still is with more than about 130 edges side by side.
- A long, flat SVG shape, such as a wave across the bottom of a 4K screen, is drawn whole. One more than 2048 pixels
  long was cut off there when it was too low to be drawn another way.
- A long word set in a grid's text widens its column after the page was resized too.
- In Lua, a press reaches the item that was drawn even if your list has changed since: `buy(item)` gets that table,
  `buy(row)` the place it has now, and nothing is called for an item that's gone.
- A page with many big GIF, WebP or PNG animations stays quick: together they draw at most 1920 by 1080 pixels 24
  times a second, and play slower past that. A file of more than 4096 by 2048 pixels shows its first frame.
- A paragraph with thousands of inline elements that have padding, borders or margins is laid out several times
  sooner.
- Expressions in a page's bindings take less work to run: the names they read are looked up once, when the page is
  bound, not each time. In a list whose rows all change each frame, a condition that reads five values takes about a
  fifth less.
- For screen readers, a label, table cell or heading with a password field in it is named by its other words, and such a field is one for passwords whatever `role` it's given.
- The background of an inline element in another one with a background shows over it, rather than under it.
- `random()`s in each other work, up to 32 deep, where a value with more than about five was left out. An infinite
  limit or step comes out as the web's standards tests have it.
- A page with thousands of different letters drawn big or in a 3D scene, as a Chinese one can have, shows them all.
  Past about 2,300 Chinese letters at once, the rest were left out; now all of that page's are drawn a little softer
  instead. The first frame of such a page is slow, as its letters are made twice: seconds for thousands of them.
- In a 3D view drawn on the CPU, a surface of many small triangles no longer has single pixels missing where they
  meet.
- A 3D view given a number that's endless, far too big or not a number leaves out what it can't draw, in `wire_mesh`,
  `Terrain::model`, `slice`, `ground` and the handles of a light cone too, where these could stop the app or never
  come back.
- A frame of a page many buttons are on allocates less: looking for what they hide keeps its lists.
- A program with one GPU renderer takes about 2 MB less memory: Ruin's parsed shaders are kept only once a second
  renderer asks for them.
- A field or checkbox that shows part of something, `data-value="settings.volume"`, looked as though typing in it
  changed the value. It never did, and Ruin now tells you, with the line.
- Pages open faster: a box styled like the one before it, with no columns, shape, ruby or anchor of its own, isn't
  looked through for them again, and a page with no animations isn't searched for them.
- The guide, the engines' and samples' pages and `ruin spec` say what Ruin does today: wrong limits, names of
  functions that are gone and features called planned that have shipped are corrected. `ruin spec` also lists
  `@position-try`, `light-dark()`, `contrast-color()` and `alpha()`.
- The overdraw map counts a big blur where it is on the page: a blur of 4px or more is drawn shrunk, and its shrunk
  passes were counted nearer the page's top left corner, where nothing had been drawn that often. Each now counts its
  part of a fragment for the page's pixels it covers. The same goes for the draws of a pixel, and their quads, in
  `ruin capture` and the inspector's **Frame** section.
- A component listed in `ui!`'s `use [..]` is the app's own even when Ruin has a widget of that name, so none of the
  new widgets' names (`pane`, `table`, `log`, `tooltip` and the rest) takes the place of one an app has already.
- Adding to a page restyles only what's new again: since view transitions came, every page matched all of a new
  element's neighbors again too.
- A table with a column in percentages, in another table, gets its width afresh when a box around them becomes a grid
  or flex container, or gets or loses a width of its own.
- A window draws the page on the CPU where the only graphics driver is an OpenGL one without storage buffers in vertex
  shaders, as Arm's are on phones without Vulkan. Making Ruin's shaders fails there, which would end the app as it
  opens. It hasn't been tried on such a phone yet.
- Texts and buttons with padding or a border are measured with less work, so an immediate-mode page of numbers that
  change updates faster.
- Pages open faster: a box with no more than a background and a border, and a line of text in one style, are drawn by
  a short path that looks a style through once rather than for every element that has it.
- Resizing a page of cards that stack a few texts and buttons takes less work: such a flex column is laid out by a
  short way of its own, as plain rows are.
- A list whose rows are plain flex rows (a label and a number, say) updates with less work: such a row is laid out by
  a short way of its own.
- Reading a page's boxes back out of its layout takes less work, which a list that gets a new row in immediate mode
  does each time.
- The web playground says how much of Ruin is still to download, and Safari and Firefox download about a quarter less.
- In Rust, an item with a field that's NaN is given to the method a press calls, as any other is. It was taken for one that
  was gone.
- In C#, `look(item.inner)` where the item has none calls the method with `null`, as `look(item)` does for an item that's
  `null`. It wasn't called, and the problem said it "was given """.
- Finding what's under the pointer takes about a third of the work on a page of many boxes: those it's nowhere near
  are passed over without looking into them.
- Ruin's vertex shader compiles in 30 to 50% less time with Windows' older Direct3D compiler (FXC), which Unity uses
  on Direct3D 11: Unity's took 38 seconds rather than 54 in that compiler by itself, and 62 rather than 89 for a page
  in the world. It works out transitions, animated corners and fades in one place rather than six.
- A frame where nothing changed takes less time: a page asks once, at the start, whether there's anything to do.
- A screen reader can choose an option of a `select`: pressing one closed the list and chose nothing.
- Recording frames in the inspector, and the perf overlay's costs, take much less time for a page that's drawn on the
  CPU or on another thread: each count drew every letter on the page again, which took 111 ms a frame on the heaviest
  example page. A host of its own counts them the same way with `PerfOverlay::count_costs`.
- Recording frames in the inspector no longer counts what each one's drawing cost as it happens, which could itself
  make a page slow. A frame's costs are counted when you go to it. `FrameReport::of_capture` counts them from a
  capture in code.
- A record is true in a condition, so `data-if="enemy"` shows its element while there is one. It was always hidden. A
  C# `float` of 0.1 shows as `0.1` in a view model's page, not `0.10000000149011612`.
- A page that opens again as its file is saved hovers what's under the mouse at once, in every engine and the window,
  and not only once the mouse moves.
- `ruin render --scale 2` and `ruin record --scale 2` tell the page so: `@media (min-resolution: 2dppx)` applies and
  `image-set()` gives its `2x` picture.
- Resizing a page and switching its theme take less work: a box with no more than a background and a border is drawn
  again by the short way that opening a page has.
- A frame of a window's resize no longer works out again which boxes there are and what order they're drawn in: when
  only the room changed, only their places and sizes are read.
- A mouse that rests hovers what the page brings under it: when a layout or a scroll moves things, `:hover` follows
  at that update, where it waited for the mouse to move.
- Changing the look of many elements with a `transition` takes less work: only the properties a `transition` names are
  compared, where all that can animate were.
- Fields of right-to-left text put the caret, clicks and selections where the letters are, Left and Right go the way
  they point, and long text scrolls. A right-to-left line that's cut short ends in its `…` at the left. Letter spacing
  and lines that break inside a word no longer pull joined Arabic letters apart.
- A page of thousands of elements keeps less memory: the lists it's drawn from keep at most 64 KB each of empty room
  to grow into, where they kept an eighth of their size.
- A page with a button or another inline box on most of its lines takes less memory: its lists of boxes no longer
  double to fit those lines, lines alike share their layout, and each text takes less room.
- Taking a row out of a list does less work: only an element that a rule in `@-ruin-exit-style` could be for is looked
  up.
- In `ruin::widgets` and `ui!`, a list's row that holds an `if` or another list straight in it, not in an element of
  the row's own, keeps them where they were written when the list changes. They were drawn above what comes before
  them.
- Opening and restyling a page do less work to find each element's CSS rules: elements with the same tag and classes
  share it.
- On Direct3D 12, `ruin::gpu::Renderer::new` and `with_blend` say so before they wait for FXC, the old shader compiler
  Windows has, which can take minutes: the message names the feature `precompiled` and `Renderer::new_in_background`,
  which avoid the wait.
- A scene file read into a 3D view that has no camera is a warning, `no-camera`, that says how to give it one. It drew
  nothing, and said nothing.
- Screen readers are told of changes they could miss: a name that comes from a hidden label that is removed, a heading
  whose own name stays while its text changes, a language that starts to differ from what is around it, and
  `aria-controls` once the element it names is there. A long chain of `aria-owns` ends at 128 levels.
- A desktop screen reader hears of an `aria-label` or other attribute that changes while nothing on the page is drawn
  again. `Document::access_revision` tells a host of its own when to build the tree again.
- A sheet with rules for `::-webkit-scrollbar` and its parts is told once, not at every rule, that `scrollbar-width`
  and `scrollbar-color` are what to write, as a warning rather than an error, and not at all when it has one of those
  too.
- A program with Ruin's GPU renderer takes about 3 MB less memory at the most, as it starts: the vertex and the
  fragment half of the shader are read one after the other.
- A program with the GPU renderer keeps 0.8 MB less memory: the shaders it was handed keep no empty room.
- A shadow that reaches far past the page, as one that dims all around a box does, is drawn around a box with a
  `corner-shape` too, at little cost.
- A page of animated pictures, such as spinners, takes about 5% less work a frame: where each shape's edges are is
  found four numbers at a time.
- A box as wide as its content (a float, `width: fit-content`, an absolute one, an item that isn't stretched) takes
  all the room there is when its text wraps, as in a browser, where it was as wide as its longest line. Text in one
  that sits in the middle may start further left: `text-align: center` centers its lines.
- A few bytes that claim to be a large bitmap (`.bmp`) of less than 8 bits a pixel are refused before any memory is taken for them. Up to eight times too much was allowed.
- Ruin with no features builds one crate fewer: `twox-hash`, which worked out a checksum that nothing compared.
- Hovering over buttons that fade, on a page of many, takes less work each frame: what they hide isn't looked for
  again for each one.
- What the C library's functions do when a call fails is in it once, not again in each of them. Without that it would
  be about 0.5 MB larger on Windows and 0.3 MB on Linux.
- A program that draws with Ruin's GPU renderer is about 0.9 MB smaller, as it carries the text of Ruin's shaders once
  instead of six times.
- A page with an `@starting-style` or `@-ruin-exit-style` rule opens and changes with less work: an element that no
  such rule is for no longer has all of its rules matched twice.
- Drawn on the CPU, a 3D view's lines and edges that fall exactly on the middles of pixels, as a grid's do seen
  straight on, are where a graphics card puts them. They were a pixel to the right.
- `Document::set_style` on an element whose `style` attribute has a parenthesis or a string that's never closed sets
  the property, instead of adding it again each time without effect.
- A shape or group in an inline SVG whose animation ended is drawn where it should be as soon as the clock is set
  back, as by a seek bar. It was drawn one update late.
- Items lined up by their baselines line up with the first line of a text that sits beside a float, and stay lined up
  when the float goes away or moves.
- A debug build no longer stops at text placed billions of pixels off the page, in any direction.
- A page's first drawing makes its big letters' distance fields on several threads, and each in less time: about a
  fifth less for Latin letters, and half for Chinese ones.
- A page keeps less memory for each of its texts, and buttons of one size that are alone on their lines share theirs,
  so a page of cards opens with less work.
- Text beside many floats with a `shape-outside`, one under another, is laid out sooner.
- Switching a theme on a page of thousands of elements takes less work: finding a style to share touches little
  memory, and what's animated or glides is asked of the page's few styles rather than of every element.
- Switching a theme, or restyling much of a page in its colors, takes less work: the texts it draws again aren't
  sorted from scratch, and what's opaque isn't looked for again when only colors changed.
- A thin `-webkit-text-stroke` around large text is as dark as it should be, and takes no memory of its own; hairlines
  in large letters are no longer pale in places.
- Opening a page does 3% less work: what its touch controls might have wrong is looked for only on elements that have
  one.
- Unity's sample of a page in the world has its floor and parcels in a built game, where they were pink.
- In Unity on Vulkan, Ruin's shaders compile in seconds rather than minutes the first time a project shows a page.
- A Unity game built for Direct3D 11 has all of the shader that draws pages in the world. Windows' old shader compiler
  gave up on most of it, and Unity called the build a success without it. The build takes about seven minutes for that
  shader, the first time.
- A `z-index` on an `inline-block` that isn't positioned no longer draws it over the rest of its page: it counts only
  on positioned boxes and on flex and grid items.
- Unreal: a panel that was just destroyed no longer takes the pointer from the one that stands there now. It did until
  Unreal collected it, for as long as a minute.
- In Unreal, `GetData` has what the player just did in a control bound to the value, instead of what it was at the
  last frame.
- In Unreal, `GetShapes` no longer works out each element's CSS again to name it, which development builds did for
  every element in every frame.
- Reading a style sheet takes fewer allocations: a value's brackets are matched without any, about 900 fewer as a page
  of Ruin's components opens.
- `text-overflow: ellipsis` works in vertical text: a line is cut where it ends down the page, not by how wide its box
  is, the letters after the ellipsis are hidden, and with `text-orientation: upright` the ellipsis stands as they do.
- Vertical text that keeps changing between Latin letters and Chinese or Japanese is laid out in a time that grows
  with its length, not with its square, and `font-feature-settings` and `font-variant` hold where they're set after a
  line break in the same text, with Glyphux 0.24.3.
- `ch` and `ic` are measured down the line where a `0` or a `水` stands upright in it, so `5ch` is as long as five upright digits.
- Changing only `writing-mode`, `text-orientation` or `text-combine-upright` lays the text out again.
- A page that starts a view transition before the last is over, again and again, no longer draws more for each one.
- Text with a very wide `-webkit-text-stroke` is ready to draw on the GPU sooner: each letter's outline is worked out once, and no more of them than there's room for.
- On a Windows PC without a graphics driver, `ruin playground`, `ruin render --gpu` and programs that use
  `ruin::gpu::headless_device` or `headless_renderer` no longer crash. Direct3D offers WARP there, the CPU standing in
  for a GPU, whose shader compiler can't take Ruin's shaders: the playground now draws on the CPU, and the two
  functions return `None` unless `WGPU_ADAPTER_NAME` names it (`"basic render"`). A `ruin::gpu::Renderer` made on WARP
  says on standard error to use the CPU renderer instead.
- A damaged WOFF2 file is refused where the standard says so, and `missing-font` says why: one that isn't as long as
  it says, whose parts overlap or have something between them, or whose `loca` or `hmtx` table can't be right. Ruin
  used to draw with what it could read of it.
- A `display: block` button whose label wraps gets wider again when its page does, in a flex or grid item with a set
  height.
- In immediate mode and C, a press on the text or widgets in a table's cell now chooses its row, as a press beside them
  did.
- `ruin::widgets`' property grid now says "No properties match" when its search finds none, and lights the whole divider
  while the pointer rests on it, as immediate mode's does.
- In immediate mode and C, the button beside a property grid's search now has a name for screen readers, and a row
  changed from its default has the class `modified`, for style sheets to use.
- A map or a drawing with many vector shapes no longer stutters as it starts to zoom: each shape is prepared once for
  the zoom rather than up to four times in three frames, and on several threads. The world map sample's slowest frame
  takes about a third as long, and opening a zone in it less than a third of the renderer's time.
- Costs more, on purpose: `starting up (the middle scene), peak` (memory) goes from 4,264,234 to 6,842,010, +60.5%.
  Shaders compile on several threads at once since 0.184, so a window opens sooner and holds more for that moment;
  0.180 compiled one after another. This is the first mark for it, measured apart from what a scene itself takes.
- Costs more, on purpose: `ruin_web_bg.wasm` (web) goes from 13,004,838 to 13,962,080, +7.4%. 0.220 added 0.7 MB.
  0.221 adds 0.2 MB more: about 0.5 MB of CSS, 0.3 MB that decodes pictures, 0.15 MB for pages cooked ahead and 0.1 MB
  for screen readers, less the inspector and a second copy of the shaders.
- Costs more, on purpose: `libruin_capi.so` (library) goes from 16,611,912 to 20,056,272, +20.7%. The C API has 720
  functions, where 0.220.1 had 517, and about half of the new ones are for 3D views. It's counted as `cargo library`
  builds it now, as a game ships it.
- Costs more, on purpose: `idle (ruin), held` (memory) goes from 18,281,870 to 19,551,691, +6.9%. Each card's button
  sits on a line of text, as the web's standards say (0.9 MB), and a page keeps lists of what's hidden behind others,
  so as not to draw it (0.3 MB).
- Costs more, on purpose: `spinners (ruin), held` (memory) goes from 1,444,557 to 1,594,484, +10.4%. Every page holds
  about 0.15 MB more: mostly what the graphics library keeps of Ruin's shaders, which draw more than they did, and
  Ruin's own style sheet, which has more rules.
- Costs more, on purpose: `spinners (ruin), peak` (memory) goes from 1,425,301 to 1,638,335, +14.9%. Every page holds
  about 0.15 MB more: mostly what the graphics library keeps of Ruin's shaders, which draw more than they did, and
  Ruin's own style sheet, which has more rules. While a frame is made it has up to 0.06 MB more than that, which isn't
  explained.
- Costs more, on purpose: `spinners (ruin-im), held` (memory) goes from 2,061,975 to 2,232,289, +8.3%. Every page
  holds about 0.15 MB more: mostly what the graphics library keeps of Ruin's shaders, which draw more than they did,
  and Ruin's own style sheet, which has more rules.
- Costs more, on purpose: `spinners (ruin-im), peak` (memory) goes from 2,087,116 to 2,298,426, +10.1%. Every page
  holds about 0.15 MB more: mostly what the graphics library keeps of Ruin's shaders, which draw more than they did,
  and Ruin's own style sheet, which has more rules. While a frame is made it has up to 0.06 MB more than that, which
  isn't explained.
- Costs more, on purpose: `long-list (ruin), held` (memory) goes from 1,788,640 to 1,928,041, +7.8%. Every page holds
  about 0.15 MB more: mostly what the graphics library keeps of Ruin's shaders, which draw more than they did, and
  Ruin's own style sheet, which has more rules.
- Costs more, on purpose: `long-list (ruin), peak` (memory) goes from 1,767,912 to 1,933,625, +9.4%. Every page holds
  about 0.15 MB more: mostly what the graphics library keeps of Ruin's shaders, which draw more than they did, and
  Ruin's own style sheet, which has more rules.
- Costs more, on purpose: `long-list (ruin-im), held` (memory) goes from 2,561,024 to 2,699,326, +5.4%. Every page
  holds about 0.15 MB more: mostly what the graphics library keeps of Ruin's shaders, which draw more than they did,
  and Ruin's own style sheet, which has more rules.
- Costs more, on purpose: `long-list (ruin-im), peak` (memory) goes from 2,575,528 to 2,719,102, +5.6%. Every page
  holds about 0.15 MB more: mostly what the graphics library keeps of Ruin's shaders, which draw more than they did,
  and Ruin's own style sheet, which has more rules.
- Costs more, on purpose: `feed (ruin), held` (memory) goes from 1,760,615 to 1,900,573, +7.9%. Every page holds about
  0.15 MB more: mostly what the graphics library keeps of Ruin's shaders, which draw more than they did, and Ruin's
  own style sheet, which has more rules.
- Costs more, on purpose: `feed (ruin), peak` (memory) goes from 1,740,087 to 1,906,601, +9.6%. Every page holds about
  0.15 MB more: mostly what the graphics library keeps of Ruin's shaders, which draw more than they did, and Ruin's
  own style sheet, which has more rules.
- Costs more, on purpose: `feed (ruin)` may be slower than in 0.170.0. A frame runs 6% more instructions than
  0.170.0's: about half of them write changed boxes to the graphics card's records, and the rest measure the new row's
  text and ask whether newer features, such as scroll anchoring and transition events, have anything to do. 11% and
  13% slower than 0.170.0 on two machines, and 17% and 24% faster than 0.220.1. Held to 0.220.1 until 0.221 is out,
  whose own time is then the mark.
- Costs more, on purpose: `long-list (ruin)` may be slower than in 0.170.0. A frame runs 9% more instructions than
  0.170.0's, to measure the changed rows' text, ask whether newer features have anything to do and write the graphics
  card's records. 8% and 14% slower than 0.170.0 on two machines, and 21% and 22% faster than 0.220.1. Held to 0.220.1
  until 0.221 is out, whose own time is then the mark.
- Costs more, on purpose: `long-list (ruin-im)` may be slower than in 0.180.0. Not explained: a frame runs 4% fewer
  instructions than 0.180.0's. 2% and 11% slower than 0.180.0 on two machines, and 18% and 14% faster than 0.220.1.
  Held to 0.220.1 until 0.221 is out, whose own time is then the mark.
- Costs more, on purpose: `scrolling (ruin-im)` may be slower than in 0.180.0. Not explained: a frame runs 4% fewer
  instructions than 0.180.0's. As fast as 0.180.0 on one machine and 11% slower on another, and 18% and 13% faster
  than 0.220.1. Held to 0.220.1 until 0.221 is out, whose own time is then the mark.
- Costs more, on purpose: `ruin` (crate) goes from 2,232,346 to 2,700,819, +21.0%. New code, 17% more than in 0.220.1:
  mostly the inspector's reflector, what screen readers are told, page overlays and carousels.
- Costs more, on purpose: `ruin-css` (crate) goes from 464,100 to 677,083, +45.9%. New code, 43% more than in 0.220.1:
  mostly the cascade, style sheets, more properties, transitions and pages cooked ahead.
- Costs more, on purpose: `ruin-layout` (crate) goes from 1,229,469 to 1,365,697, +11.1%. New code, 7% more than in
  0.220.1: mostly block, flex and grid layout, gaps and text.
- Costs more, on purpose: `ruin-paint` (crate) goes from 570,937 to 735,451, +28.8%. New code, 27% more than in
  0.220.1: mostly 3D views.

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
