# Ruin in macroquad

HTML and CSS pages as a [macroquad](https://macroquad.rs) game's UI. `macroquad_ruin` gives you a `RuinPage`: update it,
draw your game, and draw the page over it. It's made for every platform macroquad runs on, the web and phones too, and
has no shaders to compile. So far it has been played in Chrome, at a computer's size and a phone's. On Windows and
Linux it builds and passes its tests, which open no window; Android, iOS and macOS haven't been tried.

```rust
use macroquad::prelude::*;
use macroquad_ruin::RuinPage;

fn conf() -> Conf {
    Conf { window_title: "A game".to_owned(), high_dpi: true, ..Default::default() }
}

#[macroquad::main(conf)]
async fn main() {
    let mut ui = RuinPage::load("hud.html").await.expect("the HUD");
    loop {
        for event in ui.update() {
            if event.activated() == Some("heal") {
                ui.set_text("health", "100");
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) && !ui.wants_pointer() {
            // The press is the game's.
        }
        clear_background(DARKBLUE);
        // Draw the game here.
        ui.draw();
        next_frame().await
    }
}
```

Turn `high_dpi` on in your `Conf`. Without it macroquad draws at a low resolution on a screen with a scale, and the
page's text is as blurry as everything else.

## Running the example

```sh
cd examples/macroquad
cargo run --example hud
```

It's a scene with a page over it. The page's buttons hit and spin the gem, its field names it, and a drag anywhere else
moves it. Edit [`assets/hud.html`](assets/hud.html) or [`assets/hud.css`](assets/hud.css) while it runs and the page
changes, keeping what you typed.

This crate is a workspace of its own, like the [Godot extension](../godot/README.md), so macroquad never becomes a
dependency of Ruin's. Here it builds with the Ruin of this repository.

To use it in your game, download `ruin-macroquad-X.Y.Z.zip` from [the newest
release](https://github.com/Azazel-Labs/Ruin/releases/latest), unpack it, and run its `setup.bat` (`setup.sh` on a Mac or
Linux) with your game's folder. It copies the crate to `crates/macroquad_ruin` there and adds it to your `Cargo.toml`, and Ruin
comes from crates.io. The crate itself isn't there yet. The setup puts a first page in your game too, [`examples/first_page.rs`](examples/first_page.rs)
with `assets/first_page.html`: run it with `cargo run --example first_page`, and change the HTML while it runs.

### Your struct is the page

With `#[derive(Bind)]`, the page shows a struct's fields and calls its methods, by their names:

<!-- examples/macroquad/examples/first_page.rs -->
```rust
#[derive(Bind)]
struct Shop {
    gold: i32,
    bag: Vec<String>,
}

#[calls]
impl Shop {
    fn buy(&mut self) {
        self.gold -= 12;
        self.bag.push("Lamp".into());
    }
}
```

```html
<h1>{{gold}} gold</h1>
<button data-on-activated="buy()">Buy a lamp for 12</button>
```

A `PageOf` goes between the two: `take_events` after the page's `update`, and `flush` before its `draw`, as
[the example](examples/first_page.rs) has it. [docs/binding.md](../../docs/binding.md#rust) says what a field and a method can be.

## Pages

| Make one with | |
|---|---|
| `RuinPage::load("hud.html").await` | A file, read as macroquad's `load_file` reads any. Its style sheets, images, animations and fonts load from beside it. A debug build on a computer makes the page again when its HTML or a style sheet changes. |
| `RuinPage::from_html(name, html)` | HTML the game has, with `include_str!` say. |
| `RuinPage::from_document(doc)` | A `ruin::Document` made some other way. |

Emoji are drawn in Google's Noto Color Emoji, which is built in, unless a font of the page's has them. It
adds 5 MB, to a web build's download too, and leaves with `default-features = false`. The font is under the SIL Open Font License: ship [its text](../../crates/ruin-emoji/OFL.txt) with your game. A `Document` you made yourself gets it from
`ruin_emoji::add_to`.

| Field | Meaning |
|---|---|
| `area` | The part of the screen it covers, in macroquad's logical pixels. `None` is all of it. |
| `zoom` | CSS pixels to logical pixels. The screen's scale is applied by itself. |
| `visible` | Off, it isn't drawn and takes no input, keeps its state, and its animations stand still. |
| `input` | What it's given: `PageInput::ALL`, `POINTER` for a HUD, `NONE`. |

`set_text`, `set_class`, `set_style` and `set_attr` change an element by its `id`, and `doc_mut()` gives the whole
[`Document`](../../docs/guide.md). A change made before `draw` shows in the same frame. After a reload `reloaded()` is
true for one frame: say again what your code set, and look up any `NodeId`s you kept.

Call `update` every frame, for hidden pages too, as macroquad keeps their input for them until then. When you're done
with a page, `close()` it: a page that's only dropped leaves its mouse cursor behind.

## Events

`update` returns what the player did as `RuinEvent`s: the element, its `id`, and Ruin's `EventKind`.
`event.activated()` is the `id` of the button or link that was clicked, tapped or pressed with a key.

## Input, and what's left for the game

macroquad has no way to take a click or a key back from the game, so the game asks:

- `ui.wants_pointer()`: the mouse or a touch is on one of the page's elements, or dragging one.
- `ui.wants_keyboard()`: the player is typing in one of the page's fields, or the page took a key.

A press belongs to whoever took it until it's let go: a drag that starts in the game stays the game's when it crosses a
panel. See-through parts of a page take nothing, and neither do elements with `pointer-events: none`. A page over a
game played with the keyboard should have `PageInput::POINTER`, or Tab and the arrow keys move its focus; its text
fields still get what's typed in them.

**Several pages** share what the player does: update the one in front first, and draw it last. Each has what those before it left,
and the one the player is typing in has the keys. `with_takes` says what a page leaves: all but what's on something it shows
(`Takes::Shown`, the default), nothing, as a window does (`Takes::Everywhere`), or everything, for one that only watches
(`Takes::Nothing`).

`<button accesskey="m">Map</button>` is pressed with M, with `PageInput::POINTER` too, unless the player is typing. So a HUD made of
several pages hears its keys as one page would. [docs/input.md](../../docs/input.md#a-key-for-a-button-accesskey) has the names of
the keys.

Pages set the mouse cursor from CSS and use the system's clipboard. On Windows an input method shows its candidates by
the field.

| | A field you tap opens |
|---|---|
| Android | The system's keyboard. |
| iOS, and touch screens in a browser | Ruin's own on-screen keyboard, as macroquad can't open the system's there. |

## Drawing

macroquad draws with OpenGL, WebGL 1 or Metal, and Ruin's GPU renderer needs storage buffers, which WebGL has none of.
So Ruin's CPU renderer draws the page into a texture. It draws, and copies to the GPU, only the parts that change: a
page at rest costs one textured rectangle a frame.

What that means for a page:

- Small things that change or move are cheap, on any size of screen. A page that changes all over every frame, such as
  a full-screen animation, is drawn whole every frame, and that costs more the bigger the screen is.
- `filter` and `backdrop-filter` have the whole page drawn at every change. Leave them out of a page that changes often.
- `backdrop-filter` and blend modes see the page and not the game: glass over the game isn't possible this way.

`draw` draws over the screen whatever the camera, and puts the camera back. `texture()` gives you the page's texture
instead, to draw where you like.

## On the web and phones

```sh
rustup target add wasm32-unknown-unknown
RUSTFLAGS="-C target-feature=+simd128" cargo build --release --example hud --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/examples/hud.wasm .
```

Copy [macroquad's loader](https://github.com/not-fl3/macroquad/blob/master/js/mq_js_bundle.js), `mq_js_bundle.js`, from
the version you build with, here too, and serve this folder with any web server. The page needs nothing else: Ruin
without its features uses none of the browser's own functions, so there's no wasm-bindgen beside macroquad's loader.
`simd128` is optional, and has the page drawn with the processor's vector instructions. The browser's console says
`register_plugin is not defined`: that's macroquad 0.4.16's own loader, in its networking part, and the page runs.

For phones, build as you would any macroquad game, with your pages among its assets.

## Inspector

With the crate's `inspector` feature, Ctrl+Shift+W (Alt+Shift+W on the web) opens
[Ruin's inspector](../../docs/inspector.md) over the page under the mouse: what each element is and where its styles come
from, a recording of what frames cost and why, and what one frame draws, one draw at a time. The same shortcut, Escape or
its Close button closes it, and one page has it at a time. `wants_pointer` and `wants_keyboard` count what it takes.

```sh
cargo run --example hud --features inspector
```

`ui.show_inspector(true)` opens it from a debug menu, or on a phone. `ui.draw()` draws it over the page, so a page you
draw later covers it, and a page you draw with `texture()` alone has none. A line it names opens in your editor
(`RUIN_EDITOR`, or VS Code). Leave the feature out of the game you ship.

## Tests

`cargo test` checks input and drawing without opening a window: macroquad's events go to a page by hand, and what's
copied to the texture is compared with a fresh drawing after each change.

## Not done yet

- Drawing on the GPU, for full-screen animation and glass over the game.
- Gamepads, which macroquad doesn't read: give `doc_mut().input(...)` yours.
- Several pages sharing input.
- What an input method is composing, before it's committed: macroquad doesn't say.
- The mouse leaving the window, which macroquad doesn't say either: what it was on stays hovered.
- Screen readers.
