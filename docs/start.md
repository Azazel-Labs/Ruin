# Getting started

This takes you from an empty folder to a window with working UI in it, then shows the other ways to write the same
thing, so you can pick the one that suits you.

You need [Rust](https://rustup.rs) 1.93 or later. On Linux you also need libudev's headers, because the window reads
gamepads: `apt install libudev-dev`, or `dnf install systemd-devel`.

If you work in Unity, Unreal, Godot or Bevy, start with [your engine's plugin](#in-your-engine) instead. You can also
[try Ruin in your browser](https://azazel-labs.github.io/Ruin/playground/) with nothing installed.

## Your first window

```sh
cargo new hello
cd hello
cargo add ruin --features window,im
```

Put this in `src/main.rs`, then run `cargo run`:

```rust,no_run
use ruin::Document;
use ruin::im::Context;
use ruin::window::{Options, run_app};

fn main() -> Result<(), String> {
    run_app(
        "Hello",
        Document::new(),
        Options::default(),
        Box::new(|doc, _| {
            // Runs once, as the window opens. The app's state is plain Rust values.
            let mut im = Context::new(doc);
            let mut name = String::from("Ada");
            let mut age = 36.0;
            // Runs each frame: build all of the UI.
            Box::new(move |doc, _| {
                im.frame(doc, |ui| {
                    ui.window("My first app", |ui| {
                        ui.input_text("Your name", &mut name);
                        ui.slider("Age", &mut age, 0.0..=120.0);
                        if ui.button("Have a birthday").clicked() {
                            age += 1.0;
                        }
                        ui.text(format_args!("Hello {name}, age {age:.0}"));
                    });
                });
            })
        }),
    )
}
```

<img src="readme/hello-im.png" width="337" alt="A window titled My first app, with a text field that says Ada, a slider at 36, a button that says Have a birthday, and the line: Hello Ada, age 36">

This is immediate mode, as in Dear ImGui or egui. The closure you give `im.frame` runs every frame and says what's on
screen now. Your state is plain Rust: `name` is a `String`, `age` is an `f32`, and a widget borrows the one it changes. A
frame that builds the same UI as the last one changes nothing, so it isn't laid out or drawn again.

The first build takes a while, since it compiles a GPU renderer. Later ones only compile your code.

### Rows, lists and names

`ui.row` puts things side by side, `ui.grid` lines them up in columns, and `ui.window` makes a window you can drag.
Everything else goes top to bottom.

Ruin knows a button from one frame to the next by its label. When two have the same label, as in a list, put each row in
a `scope` with something that tells it apart:

```rust,ignore
let mut gone = None;
for (id, name) in &players {
    ui.scope(id, |ui| {
        ui.row(|ui| {
            ui.text(name);
            if ui.button("Remove").clicked() {
                gone = Some(*id);
            }
        });
    });
}
players.retain(|(id, _)| Some(*id) != gone);
```

[`im::Ui`](https://docs.rs/ruin/latest/ruin/im/struct.Ui.html) lists every widget, with an example for each of the
common ones: tables, trees, menus, tabs, color pickers, docking and more.

### Change how it looks

Each widget is an ordinary element with a class, so CSS restyles it. Give the page a style sheet after you make the
`Context`:

```rust,ignore
doc.set_stylesheet("app.css", "
    body.ru-root { --ru-accent: #ff8a3d }
    body .ru-button { border-radius: 999px }
    body .ru-button.danger { background: #b3261e; color: white }
");
// `class` is for the next widget only.
if ui.class("danger").button("Delete save").clicked() { /* ... */ }
```

`ruin::components::set_flavor` changes all of them at once: `Editor` is dark and dense, `App` is light and roomy, and
`Hud` goes over a game.

## Pick a way to write it

There are three, and they all make the same kind of page. The CSS that styles one styles the others, and you can mix them:
an HTML menu can have an immediate-mode debug panel in it.

| | What you write | Pick it for |
|---|---|---|
| **HTML and CSS** | A page, and a Rust struct with the values it shows | Menus, HUDs, and anything a designer works on. You see each edit when you save. |
| **Immediate mode** | Rust that says what's on screen each frame | Tools, debug panels and prototypes. It's the least to set up. |
| **Widgets** | Rust that builds a tree once, and values it follows | Large apps and long lists, where most of the screen stays as it is. |

If you aren't sure, use HTML and CSS for what players see and immediate mode for what you see.

## The same idea in HTML and CSS

```sh
cargo add ruin --features window,derive
```

Save this as `hello.html`, beside `Cargo.toml`:

```html
<style>
  body { display: grid; place-content: center; justify-items: center; gap: 16px; height: 100vh; margin: 0; background: #f6f1e7 }
  h1 { margin: 0; color: #2b2620 }
  button { padding: 12px 24px; border: 0; border-radius: 10px; background: #2b2620; color: white }
  button:hover { background: #c4562b }
</style>
<body>
  <h1>Clicks: {{clicks}}</h1>
  <button data-on-activated="add()">Click me</button>
</body>
```

And this as `src/main.rs`:

```rust,no_run
use std::path::Path;

use ruin::bind::{Bind, calls};
use ruin::window::{Options, run_game};

/// What the page shows: `{{clicks}}`.
#[derive(Bind)]
struct Hello {
    clicks: u32,
}

/// What the page calls: `data-on-activated="add()"`.
#[calls]
impl Hello {
    fn add(&mut self) {
        self.clicks += 1;
    }
}

fn main() -> Result<(), String> {
    // The closure runs each frame, for what your app does by itself.
    run_game(Path::new("hello.html"), Options::default(), Hello { clicks: 0 }, |_hello, _frame| {})
}
```

<img src="readme/hello-html.png" width="337" alt="A cream window with the heading Clicks: 3 over a dark rounded button that says Click me">

`{{clicks}}` shows the struct's field, and `add()` calls its method. Leave it running, change a color in `hello.html` and
save: the window shows it, and your clicks are still counted. [Values in markup](binding.md) has lists, conditions,
two-way form fields and the rest.

Two things to know if you come from the web:

- Write the `<body>` tag when your CSS has a rule for `body`. A browser adds one that's missing, and Ruin doesn't:
  `ruin check` tells you when that happens.
- There's no JavaScript. The page shows values and calls methods, and the logic is in Rust.

The `ruin` command is handy while you work on a page:

```sh
cargo install ruin --features cli,inspector
ruin view hello.html    # opens the page by itself, and draws it again each time you save
ruin check hello.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Ruin supports a large part of CSS, and not all of it. [What it supports](guide.md#what-it-supports) has the list.

## The same idea in widgets

```sh
cargo add ruin --features window,widgets
```

```rust,no_run
use ruin::Document;
use ruin::widgets::{Ui, ui};
use ruin::window::{Options, run_app};

fn main() -> Result<(), String> {
    run_app(
        "Hello",
        Document::new(),
        Options::default(),
        Box::new(|doc, _| {
            // Runs once, as the window opens: make the values, and the widgets that show them.
            let mut ui = Ui::new(doc);
            let app = ui.root();
            let name = ui.var(String::from("Ada"));
            let age = ui.var(36.0);
            ui! { &mut ui, doc, app; [name, age]
                window("My first app") {
                    field("Your name", name)
                    slider("Age", age, 0.0..=120.0)
                    button("Have a birthday") => age.set(age.get() + 1.0)
                    text("Hello {}, age {:.0}", name.get(), age.get())
                }
            }
            // Runs each frame: handle what the user did, and update what read a value that changed.
            Box::new(move |doc, _| {
                ui.update(doc);
            })
        }),
    )
}
```

`ui.var` makes a value that widgets can follow, and `ui!` builds the tree. The names in brackets, `[name, age]`, are the
values its closures use. When you `set` one, only what reads it changes, so a screen with thousands of rows does no work
for the ones that stay as they are. A mistake in the tree, such as an attribute that doesn't exist, is a compile error on
its line.

[`ui!`](https://docs.rs/ruin/latest/ruin/widgets/macro.ui.html) lists what a tree can hold: `if`, `for`, `match`,
events, and components of your own.

## When something looks wrong

- Ruin tells you what it couldn't use. `doc.diagnostics()` has a page's problems with their lines, and
  `ruin check page.html` prints them.
- In immediate mode, `im.problems()` names two widgets that have the same label, and the line that made the second.
- [The inspector](inspector.md) shows a running page's elements, boxes and styles. `ruin view` has it built in.
- [`ruin::test`](https://docs.rs/ruin/latest/ruin/test/index.html) clicks and types in a page from an ordinary
  `#[test]`, with no window.

Still stuck? [Ask on Discord](https://discord.gg/utUp8xXV9e).

## In your engine

- **Unity, Unreal, Godot, Bevy, macroquad and Lumina** have a plugin with
  [each release](https://github.com/Azazel-Labs/Ruin/releases/latest). Unpack it and run its `setup.bat` or `setup.sh`
  with your game's folder.
- **An engine of your own** gives Ruin its input, calls `update` once a frame, and draws what comes back.
  [Ruin in a foreign engine](engines.md) goes through it.
- **C, C++, C#, Lua, Swift and Python** can use it too. [All the docs](README.md#other-languages) has a page for each.

## Where next

- [The examples](https://azazel-labs.github.io/Ruin/playground/) run in your browser, with their code beside them.
- [The guide](guide.md) explains everything at length.
- [The API docs](https://docs.rs/ruin) have every type and method.
- [All the docs](README.md), by subject.
