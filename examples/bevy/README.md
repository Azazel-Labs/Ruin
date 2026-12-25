# Ruin in Bevy

HTML and CSS pages as a [Bevy](https://bevy.org) game's UI. `bevy_ruin` is a plugin: spawn a `RuinPage`, and
[`ruin::gpu`](../../crates/ruin/src/gpu/mod.rs) draws it over your camera's view on Bevy's own GPU device. Bevy 0.20
has wgpu 30, which Ruin draws with too when its feature `wgpu-30` is on, so nothing is copied between two renderers and a page's glass (`backdrop-filter`) blurs
the scene behind it.

```rust
use bevy::prelude::*;
use bevy_ruin::{RuinEvent, RuinPage, RuinPlugin};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, RuinPlugin::default()))
        .add_systems(Startup, setup)
        .add_systems(Update, clicks)
        .run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(Camera3d::default());
    commands.spawn(RuinPage::load(assets.load("hud.html")));
}

fn clicks(mut events: MessageReader<RuinEvent>, mut page: Single<&mut RuinPage>) {
    for event in events.read() {
        if event.activated() == Some("heal") {
            page.set_text("health", "100");
        }
    }
}
```

## Running the example

You need Rust 1.97.1 or newer, as Bevy 0.20 does.

```sh
cd examples/bevy
cargo run --example hud
```

The page comes up a while after the scene on the first run: see [Drawing](#drawing).

It's a 3D scene with a page over it. The page's buttons hit and spin the cube, its field names it, and a drag
anywhere else turns the camera. Edit [`assets/hud.html`](assets/hud.html) or [`assets/hud.css`](assets/hud.css) while
it runs and the page changes, keeping what you typed.

### Alien Cake Addict

<img src="cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both">

```sh
cargo run --example cake
```

Bevy's own example game with a page over it: the score and how long the sugar lasts, a minimap, a tag that follows the
cake and counts down to when it goes stale, and the game over screen. The rules are Bevy's, and
[`hud.rs`](examples/cake/hud.rs) is all that the page adds. The game is from Bevy's
[examples](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/showcase/alien_cake_addict.rs) (MIT or Apache-2.0),
and its models are [Kenney](https://kenney.nl)'s (CC0). `RUIN_FILM=folder` recorded the clip.

This crate is a workspace of its own, like the [Godot extension](../godot/README.md), because Bevy needs a newer Rust
than Ruin does. It isn't on crates.io yet: depend on it by path or git.

## Pages

A `RuinPage` is a component, on an entity of its own. Despawn the entity and the page goes.

| Make one with | |
|---|---|
| `RuinPage::load(assets.load("hud.html"))` | An asset. Its style sheets, images, animations and fonts load from beside it, off the main thread. With Bevy's `file_watcher` feature it reloads when any of them change. |
| `RuinPage::from_html(name, html)` | HTML the game has. |
| `RuinPage::from_document(doc)` | A `ruin::Document` made some other way. |

| Field | Meaning |
|---|---|
| `camera` | The camera whose viewport it covers: split screen is a page per camera. `None` is the primary window's last camera. |
| `order` | Which of a camera's pages is on top, and gets input first. |
| `zoom` | CSS pixels to logical pixels. The window's scale factor is applied by itself. |
| `visible` | Off, it isn't drawn or updated and takes no input, and keeps its state. |
| `input` | Which of the pointer, keyboard and gamepads it takes: `PageInput::ALL`, `POINTER` for a HUD, `NONE`. |

`set_text`, `set_class` and `set_attr` change an element by its `id`, and `doc_mut()` gives the whole
[`Document`](../../docs/guide.md). A change made in `Update` shows in the same frame. `doc_mut()` is `None` until an
asset has loaded; `RuinReady` is triggered on the page's entity when it has, and again after a reload, whose elements
have new `NodeId`s.

### The game's images on a page

A Bevy `Image` can be a picture on the page, one a camera draws into among them:

```rust
page.set_image("minimap", target.clone()); // <img src="minimap">, or url(minimap) in the page's styles
```

The page draws from the image's texture itself, which is never copied, so what the camera draws shows each frame, with the page's
corners, fits, masks and filters. Give the camera an `order` before the page's. For a target whose alpha counts, give a `PageImage` with
`transparent`. It stays when the page's files change, and `remove_image` takes it back.

## Events

What players do comes back as `RuinEvent`: the page, the user, the element and its `id`, and Ruin's `EventKind`. Read
them with a `MessageReader<RuinEvent>` in `Update`, or observe a page:

```rust
commands.spawn(RuinPage::load(page)).observe(|event: On<RuinEvent>| {
    if event.activated() == Some("quit") { /* ... */ }
});
```

## Input, and what's left for the game

Pages get the mouse, touches, touchpad gestures, keys, input methods and gamepads, the top page first, until one takes
the event. A press belongs to whoever took it until it's let go: a drag that starts in the game stays the game's when
it crosses a panel. See-through parts of a page take nothing, and neither do elements with `pointer-events: none`.

The game asks before acting on its own:

```rust
app.add_systems(Update, (
    fire.run_if(pointer_free),
    walk.run_if(keyboard_free),
));
```

`UiInput` has the same as fields. `RuinPlugin { absorb_input: true, ..default() }` instead takes the presses pages took
out of `ButtonInput`, for systems you can't change. A page over a game played with the keyboard should have
`PageInput::POINTER`, or Tab and the arrow keys move its focus; its text fields still get what's typed in them.

A gamepad's d-pad and left stick move the focus from the element that has it, so give a menu's first button the focus
when the menu opens (a bumper, which is Tab, does it too):

```rust
fn focus_play(ready: On<RuinReady>, mut pages: Query<&mut RuinPage>) {
    if let Ok(mut page) = pages.get_mut(ready.page)
        && let Some(doc) = page.doc_mut()
    {
        let play = doc.element_by_id("play");
        doc.focus(User::FIRST, play, FocusFrom::Keyboard);
    }
}
```

Each gamepad can be a player of its own: put `RuinPlayer(2)` on its entity.

[Touch controls](../../docs/touch-controls.md) on a page are a gamepad too. From the first touch on one there's an entity
with a `Gamepad`, a `RuinTouchPad` and the `RuinPlayer` whose thumbs they are, so a system that reads `Query<&Gamepad>`
plays with them as it is. The right thumb's `look` is a distance, not a stick, so ask the page for it:

```rust
fn turn(mut pages: Query<&mut RuinPage>, mut camera: Single<&mut Transform, With<Camera3d>>) {
    for mut page in &mut pages {
        if let Some(doc) = page.doc_mut() {
            let (x, _) = doc.take_look(User::FIRST);
            camera.rotate_y(-x * 0.005);
        }
    }
}
```

`<img src="pad:south">` shows [that button](../../docs/input.md#pictures-of-the-buttons) as it is on the gamepad the player
uses, or the key when they go back to the keyboard and mouse, on a HUD that leaves the gamepad to the game too.

Pages set the window's cursor from CSS, use Bevy's clipboard, and turn the input method on for text fields. Bevy's
clipboard only reaches the system's with Bevy's `system_clipboard` feature.

On a phone or a tablet, a text field opens the system's own keyboard. For a game played with a gamepad, as on a console,
`doc.set_keyboard_mode(User::FIRST, KeyboardMode::OnScreen)` has fields open Ruin's keyboard on the page instead, which
the gamepad types on. In a phone's browser winit has no keyboard to open, so choose Ruin's there too.

## Drawing

Pages are drawn in `Core2d` and `Core3d` after post-processing and before the camera's picture goes to the window, in
the `DrawPages` set, so tonemapping and bloom don't touch them. With the `bevy_ui` feature (on by default) they're
over Bevy's own UI. A camera's pages share one texture and are drawn into it one after another, only when one of them
changes. If a `backdrop-filter` or blend mode of one reads the scene, they're all drawn every frame.

Colors blend in sRGB, as in a browser, whichever space the camera composites in. To blend in linear light instead, as
Bevy blends its scene, ask for it:

```rust
app.add_plugins(RuinPlugin { blend: Blend::Linear, ..default() });
```

Colors that cover what's under them are the same either way. What's see-through and the edges of light text come out
lighter, so a page made in a browser won't look quite as it did there.

That texture goes onto the window in the same pass as the camera's picture, in place of Bevy's own last pass, so a
camera's pages add no full-screen pass, however many there are. They add one when another camera draws over this one's
picture, and one more when a page reads the scene, which is copied into the texture first. A render pass of your own that draws into the camera's picture has to run before `DrawPages`: what it draws
after that may not be seen.

On an HDR camera, a page with glass and those beside it are drawn in 16-bit color, so the scene behind it stays as bright as it was. Blurs keep
that brightness; filters that change colors, such as `brightness()`, and blend modes stop at white, as they do in CSS. The
first such page compiles Ruin's shaders once more, for that format, and they show in 8-bit color until that's done.

The first page appears once Ruin's shaders have compiled, on another thread, and the log says how long that took. It can
take tens of seconds the first time a graphics driver sees them, and next to nothing after that where the driver keeps them,
as with Vulkan. On Direct3D 12, use DXC (Bevy's `statically-linked-dxc` feature, or `WGPU_DX12_COMPILER=dxc` with
`dxcompiler.dll` on the path): the old compiler, FXC, which Bevy falls back to, took 7 minutes on
the laptop this was tried on. Or turn on this crate's `precompiled` feature, which compiles Ruin's shaders as the game
builds: building then needs the Windows SDK, and the game needs no compiler for them.

When the GPU is lost (its driver crashed, or was updated), Bevy ends the game unless you ask it to make a new device,
with a `RenderErrorHandler` that returns `RenderErrorPolicy::Recover` for `ErrorType::DeviceLost`. Pages then come back
as they were. Bevy 0.20 itself panics if the GPU goes while a `Readback` is on its way.

## Inspector

With the crate's `inspector` feature, Ctrl+Shift+W (Alt+Shift+W on the web) opens
[Ruin's inspector](../../docs/inspector.md) over the page under the mouse: what each element is and where its styles come
from, a recording of what frames cost and why, and what one frame draws, one draw at a time. The same shortcut, Escape or
its Close button closes it, and one page has it at a time. What it takes of the mouse and the keyboard, `UiInput` counts
as the page's, so the game leaves it alone.

```sh
cargo run --example hud --features inspector
```

`page.show_inspector(true)` opens it from a debug menu. A line it names opens in your editor (`RUIN_EDITOR`, or VS Code).
Leave the feature out of the game you ship.

## Screen readers

A screen reader finds the page in the window: what each thing on it is, its name, value and state, where the focus is, and what
`aria-live` announces. What it presses, steps or types is the user's own input, page events included. It goes through Bevy's own
support for them, so it starts when a reader asks, and the page is read with the game's other
`AccessibilityNode`s: each thing on it is an entity under the page's, with a `RuinAccessNode` that says which element it
is. Bevy's `InputFocus` follows the page's focus while a reader is on.

On Linux, Bevy has it only with its feature `accesskit_unix`:

```toml
bevy = { version = "0.20", features = ["accesskit_unix"] }
```

Bevy gives readers its primary window alone, so a page in another isn't read. The feature `access` has all of this, and is on
unless you turn it off.

## Tests

`cargo test` runs the input tests and one that loads the example's page without a window, and `tests/draws.rs`, which
draws pages over a camera's picture and checks the colors. That one needs a GPU.

## Not done yet

- WebGL2, which has no storage buffers. Bevy on the web needs its `webgpu` feature.
- Pages on objects in the world. A camera that draws to an image can have a page, but nothing maps the mouse onto it:
  call `doc_mut()?.input(...)` with positions of your own.
- `bevy_picking` doesn't know about pages: gate its systems with `pointer_free`.
- Files dropped on the window.
