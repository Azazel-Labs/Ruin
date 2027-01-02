# Pages in RNX (Rune + HTML)

RNX is a language of Ruin's own that mixes HTML with [Rune](https://rune-rs.github.io), as TSX mixes it with
TypeScript: the markup, its style and what the buttons do, in one `.rnx` file. Rune is a small scripting language made for
Rust. It reads like Rust and runs inside your program, so your own types and functions are right there, with no JavaScript
engine to bring along. Save a file while your app runs and the page follows, with everything the user had open and typed still
there.

```text
pub fn App({ name }) {
    let count = use_state(0);
    <main>
        <h1>Hello, {name}</h1>
        <button onclick={|| count.value += 1}>{count.value} clicks</button>
    </main>
}

<style>
    button { border-radius: 8px; padding: 8px 14px; }
</style>
```

It's optional. The feature `rnx` adds it, and an app without that feature has nothing of it in its build:

```sh
cargo add ruin --features window,rnx
```

[Low Tide](../examples/rune/README.md) is a whole small game with its UI written this way.

## In an app

In a window of Ruin's own, this is the whole program:

```rust,no_run
use ruin::rnx::App;
use ruin::window::Options;

fn main() -> Result<(), String> {
    App::run(|| App::new("ui/main.rnx").prop("name", "Ada"), Options::default())
}
```

With a `Document` of your own, as in an engine or a tool that draws more than this page, mount it on an element and run it
once a frame:

```rust,no_run
# use ruin::Document;
# use ruin::rnx::App;
# let mut doc = Document::new();
let body = doc.body().unwrap();
let mut ui = App::new("ui/main.rnx").prop("name", "Ada").mount(&mut doc, body);

// Once a frame:
ui.frame(&mut doc);         // clicks and typing go to the page's code, and the page follows
if !ui.problems().is_empty() {
    eprint!("{}", ui.problems());
}
```

| | |
|---|---|
| `App::new("ui/main.rnx")` | The main file, on disk. What it shows is its function `App`. |
| `App::new(files!["ui/main.rnx", "ui/store.rnx"])` | The files are in the program, so it ships as one file. A debug build still reads them from disk and follows each save. |
| `.prop("game", game)` | What `App` is given. |
| `.module(types)` | Types and functions of your own: see below. |
| `.page("ui/page.html")` | An HTML file with your stylesheets and HTML components, for `open` and `run`. The app goes in its element with the id `app`. |
| `.overlay(false)` | No panel over the page when something's wrong. Without this, a debug build has one and a release build doesn't. |
| `ui.refresh()` | Something your app gave the page has changed, so it's built again. |
| `ui.set_prop("name", "Grace")` | Another value for a prop of `App`. |
| `ui.unmount(&mut doc)` | Takes the app out of the page, and ends what its effects began. |

### Without an app

The `ruin` command opens, draws and checks these files as it does HTML, so you can try one before there's an app around it:

```sh
ruin view ui/main.rnx --prop name=Ada       # in a window, which follows each save
ruin render ui/main.rnx -o page.png         # as a picture
ruin check ui/main.rnx --json               # what's wrong with it, for an editor or a build
```

`--prop` gives `App` text, a number, or `true` and `false`. `--in ui/page.html` has the page it goes in, with its stylesheets.
What only your app can give, such as the game below, isn't there: `check` then checks all that's written and says what it
couldn't run. A test of your app can do the rest, where `ui.problems()` is empty and `ui.diagnostics()` has each mistake with
its file, its place and its code.

### One layout for every file

```sh
ruin fmt                                    # every .rnx file in this folder and those in it
ruin fmt ui/main.rnx                        # one
ruin fmt --check                            # changes nothing, and exits with 1 when a file would change
ruin fmt - < ui/main.rnx                    # from an editor: the file comes in, and goes out laid out
```

`ruin fmt` is to these files what Prettier is to `.tsx`. It lays out the code, the markup in it and the CSS in that, with four
spaces a level and lines of up to 120 characters (`--width 100` for another). Where you start a new line in code stays yours, as
does an empty line, so a short `if` can be one line or three. Markup that fits on a line is on one, and words wrap.

It never changes what a file does: a space that's on the page stays there, none is added, and a file is only written when it
compiles to what it did before. One with a mistake in it is left alone, and the mistake is told as `ruin check` tells it. A comment
`// fmt: skip` leaves what comes after it as it is, and so does `<!-- fmt: skip -->` before an element. In Rust it's
`ruin::rnx::format`.

### In your editor

VS Code has an extension, in [plugins/vscode](../plugins/vscode/README.md), with what you're used to from `.tsx`: colors,
mistakes as you type with a fix for many of them, completion that brings the `use` along, a component's props and comment under
the pointer, go to definition, find all references, rename across files, tags that close themselves, and `ruin fmt` on each save.

All but the colors is `ruin lsp`, which speaks the Language Server Protocol over its input and output, so other editors have it
too. In Neovim 0.11 or newer:

```lua
vim.filetype.add({ extension = { rnx = "rnx" } })
vim.lsp.config("ruin", { cmd = { "ruin", "lsp" }, filetypes = { "rnx" }, root_markers = { "Cargo.toml", ".git" } })
vim.lsp.enable("ruin")
```

In Helix's `languages.toml`:

```toml
[language-server.ruin]
command = "ruin"
args = ["lsp"]

[[language]]
name = "rnx"
scope = "source.rnx"
file-types = ["rnx"]
comment-token = "//"
indent = { tab-width = 4, unit = "    " }
language-servers = ["ruin"]
```

It knows what the files say: a component's props and their types, what's `use`d, the styles on the page, and what Rune's own
types can do. What comes from your Rust isn't in them, so after `game.` it offers the names that your files already use there.

### Your own types

The page's code can call your Rust. Give it a type, and say which methods it may use:

```rust
use ruin::rune::{self, Any, ContextError, Module};

#[derive(Any, Default)]
struct Game {
    #[rune(get)]
    crowns: i64,
}

impl Game {
    #[rune::function(keep)]
    fn sell(&mut self, price: i64) -> Result<i64, String> {
        self.crowns += price;
        Ok(self.crowns)
    }
}

fn types() -> Result<Module, ContextError> {
    let mut m = Module::new();
    m.ty::<Game>()?;
    m.function_meta(Game::sell__meta)?;
    Ok(m)
}

# use ruin::rnx::{App, Files};
# let mut doc = ruin::Document::new();
# let body = doc.body().unwrap();
# let files = Files::new("main.rnx", "pub fn App({ game }) { <p>{game.crowns}</p> }");
let game = rune::to_value(Game::default()).unwrap();
let ui = App::new(files).module(types).prop("game", game.clone()).mount(&mut doc, body);
# assert_eq!(ui.problems(), "");
```

Your app and the page then have the same game. Change it from Rust with `game.borrow_mut::<Game>()`, and call
`ui.refresh()` so that the page shows it. `ruin::rune` is the Rune that Ruin was built with, so the two can't differ.

## Markup

An element is a value, wherever Rune has one: `let row = <li>…</li>;`. A function returns its last expression, so a
component ends with its markup.

- `{…}` is Rune: text, a number, an element, a list or an iterator of those. `()`, `None`, `true` and `false` show nothing.
- `<>…</>` holds several elements without one around them. A component gives one element, so two side by side need it.
- `<!-- … -->` is a comment, and so is `{/* … */}`. Among a tag's attributes it's `// …` and `/* … */`.
- Text is as JSX has it: a line's indentation and the line break after it are gone, and a space within a line stays.

### Conditions and lists

They're the language's own. An `if` needs no `else`, and a `for` is the list of what each turn made:

```text
{if boat.docked { <b>In the harbour</b> }}

{match screen.value {
    "store" => <Store />,
    _ => <Harbour />,
}}

<ul>
    {for boat in boats {
        if boat.sunk { continue; }
        <li key={boat.id}>{boat.name}</li>
    }}
</ul>
```

`key` tells an item from the others, so that it keeps its state, its focus and its scroll offset when the list changes.
Without keys, an item is known by its place in the list. That's fine for most lists. When items move and one of them has
something that stays behind, such as a state or a text field, you're told, with the tag that the `key` goes on.

A new `key` also starts something over: `<Chart key={boat.id} boat={boat} />` forgets what it had for the last boat.

### Attributes

Names are HTML's: `class`, `for`, `onclick`.

- `name={…}` is a value from Rune. `true` is there with no value. `false`, `()` and `None` aren't there.
- `class` takes text, a list, or an object whose names are the classes: `class={["boat", #{ picked, sunk: boat.sunk }]}`.
- `style` takes text or an object: `style={#{ left: `${x}%`, font_size: "14px" }}`. An `_` is a `-`.
- `{..object}` gives each of its fields. What comes later wins.

### Style

A `<style>` in a component is for that component alone, so its rules can be short:

```text
pub fn Boat({ name, class = "" }) {
    <style>
        div { display: flex; gap: 8px }
        b { color: gold }
    </style>
    <div class={class}>
        <b>{name}</b>
    </div>
}
```

- **It reaches what's written in that function,** and nothing else: not another component's `<b>`, nor what the caller puts
  between the tags, which is the caller's. A function that isn't a component, but returns markup, has styles of its own too.
- **Who uses a component can style what it's made of.** The element that `Boat` returns has the styles of both, and the
  caller's rule wins over one of `Boat`'s that's as specific. So with `.first { gap: 20px }` in the caller's `<style>`,
  `<Boat class="first"/>` has that gap. Inside, the caller's rules reach nothing: give the component a prop, or a custom
  property, which is inherited as usual.
- **A component's rule wins over one of the page's** that's as specific.
- `@media`, `@container`, `@scope`, nesting and `@import` work in it. `@keyframes`, `@font-face` and `@property` name things
  for the whole page, so give them names of their own. A rule for `:root`, `html` or `body` reaches nothing from here, and
  you're told.

It goes anywhere in the function that markup does, and there can be several. One outside the functions is for the whole page,
which is the place for colors, fonts and what every screen has in common. Both are read as Ruin reads any stylesheet, so a
mistake in them is told at its line.

## Components

A function whose name starts with a capital is a component. It names its props where its arguments are:

```text
pub fn Panel({ title: String, note?, wide: bool = false, children }) {
    <section class={["panel", #{ wide }]}>
        <h2>{title}</h2>
        {note}
        {children}
    </section>
}

<Panel title="The bay" wide>
    <Chart />
</Panel>
```

- A type is optional, and says what's [told of](#types) where the component is used.
- `note?` can be left out, and is an `Option`. `wide = false` has a default.
- `children` is what's between its tags.
- `..rest` has all the others, to pass on: `<button class="main" {..rest}>`.
- A component that takes one plain argument, `fn Panel(props)`, has them all in an object.

A prop that's misspelled or missing is told before the page runs, on every screen, also those that haven't opened yet.

### Types

A prop can say exactly what it takes, and a type that's used more than once can have a name:

```text
type Size = "small" | "large";
type Crew = { name: String, age?: i64 };

fn Boat({ name: String, size: Size = "small", crew: Vec<Crew>, mooring: 1 | 2 | "buoy" }) { … }
```

```text
ui/main.rnx:12:24: error[component]: `size` of `<Boat>` is `"small"` or `"large"`, and not `"smal"`: did you mean `"small"`?
 12 |     <Boat name="Tern" size="smal" …/>
    |                       ^^^^^^^^^^^
```

What's written in the markup, such as `size="smal"` or `age={3}`, is checked before the page runs. What an expression gives is
checked each time the component is shown.

| | |
|---|---|
| `String`, `i64`, `f64`, `bool` | Rune's own. A whole number is fine as an `f64`, and becomes one. |
| `Fn` | A function, whatever it takes |
| `Element` | Anything that can be shown |
| `Vec<String>`, `Vec` | A list of them, or of anything |
| `"small"`, `3`, `true` | This very value |
| `A \| B` | One or the other |
| `{ name: String, age?: i64 }` | An object with these. It may have others. `age` may be left out, or be `()` or `None`. |
| `Object` | Any object |
| `Boat` | A type with a name: of this file, of one it has a `use` for, or else of your app, `#[derive(Any)] struct Boat` |

All the props can have theirs in one place, which is good for those that components share. A component that takes its props
whole is checked too:

```text
pub type BoatProps = { name: String, docked?: bool };

fn Boat({ name, docked = false }: BoatProps) { … }
fn Ship(props: BoatProps) { <Boat {..props} /> }
```

When an object is one of several, a field with one value says which: `{ kind: "buoy", light: bool } | { kind: "wreck", depth: i64 }`.
A mistake in a wreck is then told as one, ``needs `depth` ``.

Types are for props alone. A `let` or a function of yours that isn't a component has none, as in all of Rune.

### Files

Files are Rune's modules. `mod store;` reads `store.rnx` beside the main file, and `use store::Store;` brings in what it
has as `pub`.

## What a component remembers

A component runs again when something may have changed: after a handler, a `refresh`, or an effect that set a state. Ruin
then changes only what came out different. Hooks are how it remembers from one run to the next.

| | |
|---|---|
| `let n = use_state(0);` | `n.value` reads it and `n.value = 1`, `n.value += 1`, `n.set(1)`, `n.update(\|n\| n * 2)` and `n.toggle()` change it. `use_state(\|\| …)` makes the first one only once. |
| `let cart = use_reducer(change, []);` | A state that changes by [what happened](#a-state-with-rules): `cart.value`, and `cart.dispatch("empty")`. |
| `let times = use_ref(0);` | `times.current`, for what the page doesn't show, or for [an element](#elements). |
| `let sorted = use_memo(\|\| sort(list), [list]);` | Works something out again only when what's in the list changes. |
| `use_effect(\|\| …, [id]);` | Runs once the page is there, and again when what's in the list changes. A function that it returns ends what it began. |
| `use_event("onkeydown", \|e\| …);` | Hears an event wherever on the page it is, while the component is there: a shortcut, say. |
| `let boat = use_resource(\|\| load(id), [id]);` | [Something that's loaded](#what-has-to-be-loaded): `boat.value`, `boat.loading` and `boat.error`. |
| `use_timeout(\|\| …, 1.5);` | Runs once, so many seconds after the component is there. `()` instead of the seconds pauses it. |
| `use_interval(\|\| …, 1);` | The same, again and again. |
| `use_frame(\|dt\| …);` | Runs for every frame that's drawn, with the seconds since the last. |
| `let id = use_id();` | An `id` that nothing else in the page has, for a label and its field. |
| `let theme = use_context("theme");` | What the nearest `<Provide theme={…}>` around it gives. A second argument is for when there's none. |

A hook may be in an `if`, and a component may return before one: each is known by the name of its variable and not by its
order. Your own functions may use hooks too, and each component that calls one has its own:

```text
fn use_game() { use_context("game") }

fn use_open() {
    let open = use_state(false);
    #{ open: open.value, toggle: || open.toggle() }
}
```

### A state with rules

When a state changes in many ways, `use_reducer` has them in one function. It's given the state and what happened, and returns
the next state. It can change the one it was given and return that:

```text
fn change(cart, action) {
    match action {
        "empty" => [],
        #{ add } => {
            cart.push(add);
            cart
        }
        #{ remove } => cart.iter().filter(|item| item.id != remove).collect::<Vec>(),
    }
}

let cart = use_reducer(change, []);
<button onclick={|| cart.dispatch(#{ add: boat })}>Add {boat.name}</button>
```

An action is anything you like. Hand `cart` on as a prop or with `<Provide>`, and what's deep in the page can dispatch too.

## Time, and things to wait for

A component that does something later says so with a hook, `use_timeout`, `use_interval` or `use_frame`. Its function always
sees what the component last had, and it's over when the component leaves:

```text
fn Saved({ gone }) {
    use_timeout(gone, 3);
    <p role="status">Saved</p>
}

fn Clock({ running }) {
    let seconds = use_state(0);
    use_interval(|| seconds.value += 1, if running { 1 } else { () });
    <time>{seconds.value}</time>
}
```

`use_frame` is for what moves by your own rules, as most things move better with a CSS transition or animation. A state that
changes each frame builds the page each frame, so keep the number in a `use_ref` and put it on the element:

```text
let angle = use_ref(0.0);
let needle = use_ref();
use_frame(|dt| {
    angle.current += dt * wind.turning;
    needle.current.set_style("rotate", `${angle.current}deg`);
});
<div class="needle" ref={needle} />
```

A handler or an effect may be `async`, and then it can wait. The page goes on meanwhile:

```text
<button onclick={async || {
    saving.value = true;
    game.save().await?;
    saving.value = false;
    saved.value = true;
    sleep(2).await;
    saved.value = false;
}}>Save</button>
```

| | |
|---|---|
| `sleep(2).await;` | Waits for two seconds. |
| `let timer = after(2, \|\| …);` | Runs it in two seconds. `timer.stop()` calls it off, and `timer.is_running` says whether it's still to come. |
| `let timer = every(0.5, \|\| …);` | The same, each half second. |
| `spawn(save(game));` | Starts an `async` function and doesn't wait for it. |
| `std::future::join((a(), b())).await` | Waits for both, and gives a tuple of what they returned. |
| `select { it = load() => it, _ = sleep(5) => () }` | Goes on with whichever is there first, and leaves the other. |

- All of it is by the page's own clock, so it stops when a game stops the page's time, and a test can go through a minute at
  once.
- What a handler began goes on when its component leaves. What an `async` effect was doing is over when it runs again, or when
  its component leaves.
- An `async` function does nothing until it's waited for, returned or given to `spawn`, as in Rust.
- The seconds are seconds: `after(1.5, …)`, and not 1500.

### What has to be loaded

`use_resource` loads something for a component, and loads it again when what's in its list changes:

```text
fn Save({ slot }) {
    let save = use_resource(|| game::load(slot), [slot]);
    if let Some(why) = save.error {
        return <p role="alert">{why} <button onclick={|| save.reload()}>Try again</button></p>;
    }
    match save.value {
        Some(it) => <h2>{it.name}</h2>,
        None => <p>Reading the save…</p>,
    }
}
```

- `value` is what was loaded, as `Some`, and stays while it's loaded again, when `loading` is `true`. `error` is the `Err` that the
  function gave, if it did.
- Only the last one counts: an answer for the slot before this one comes to nothing.
- `save.reload()` loads it again, and `save.set(it)` puts something else there, such as what the user just changed.

What it waits for is your app's. A module's function can return any Rust future, from the runtime your app has. Without one,
`ruin::rnx::background` does the work on a thread of its own:

```rust
use ruin::rnx::background;
use ruin::rune::{ContextError, Module};

fn types() -> Result<Module, ContextError> {
    let mut m = Module::with_crate("game")?;
    m.function("load", |slot: i64| {
        background(move || std::fs::read_to_string(format!("save-{slot}.txt")).map_err(|e| e.to_string()))
    })
    .build()?;
    Ok(m)
}
# ruin::rnx::App::new("main.rnx").module(types);
```

`App::run` draws the page again once there's something. In a loop of your own, `ui.frame(&mut doc)` goes on with it, and
`doc.next_frame_at()` says when it's next to be called, so that an app can rest. Give `ui.wake_with(waker)` what wakes your loop.
Without that, the page asks 20 times a second while something's being loaded.

## Events

`onclick={|| …}` runs on a click. A handler that takes an argument is given the event:

```text
<input value={name.value} oninput={|e| name.value = e.value} />
<div onkeydown={|e| if e.key == "Escape" { e.stop(); close(); }}>…</div>
```

An event goes to the element first, then to those around it, and then to each `use_event`, until `e.stop()`. Every event has
a `name`, `target` (the element it happened to), `current_target` (the one whose handler this is), `shift`, `ctrl`, `alt` and
`meta`. Both targets are [elements](#elements). What else it has is in this table, and is `()` in the others:

| | When | What it has |
|---|---|---|
| `onclick`, `ondblclick` | Anything is clicked or tapped, or a button is pressed with a key or a gamepad | `x`, `y`, and `count`: 2 for the second click in a row, 0 without a pointer |
| `oninput` | A control has another value | `value`, `checked` |
| `onchange` | The same, once the user is done: they left the field or pressed Enter, or let go of the slider | `value`, `checked` |
| `onsubmit` | [A form](#forms) is sent, or Enter is pressed in a field | `data`, `submitter`; `value` on a field |
| `onfocus`, `onblur` | The focus comes, or goes | `related_target`: where it was, or is now |
| `onkeydown`, `onkeyup` | A key goes down or up. Without a focus, a `use_event` hears it | `key` and `code`, as the web names them, and `repeat` |
| `onpointerdown`, `onpointermove`, `onpointerup` | A mouse, a finger or a pen | `x`, `y` |
| `onpointerenter`, `onpointerleave` | The pointer comes over the element, or goes. Only the element hears | `x`, `y`, `related_target` |
| `oncontextmenu` | A right click, or a long press | `x`, `y` |
| `onwheel` | The wheel turns | `x`, `y`, `dx`, `dy` |
| `ongesture` | Two fingers move | `x`, `y`, `dx`, `dy`, `scale`, `rotation` |
| `onscroll` | The element has scrolled. Only it hears, and its `current_target.scroll_top` says how far | |
| `onresize` | The element has another size, and once as it begins. Only it hears | `width`, `height` |
| `ondragstart`, `ondragenter`, `ondragleave`, `ondrop`, `ondragend` | Something is dragged | `x` and `y` of a drop, `dropped` at the end |
| `ontoggle`, `oncancel`, `onclose` | A `<details>`, popover or dialog opens or closes. Only it hears | `open`, or a closed dialog's `value` |
| `onanimationstart` and so on, `ontransitionend` and so on | As on the web | `animation`, `property` |
| `onnavblocked` | Ruin's own: a gamepad has nowhere further to go | `key` |
| `on:name` | An event of your own, or [an HTML component's](#html-components) | `detail` |

A handler may return a `Result`. An `Err` is told like any mistake, so `game.sell(find)?` is enough.

### Forms

A `<form>` is sent by its button, or by Enter in one of its fields. Ruin sends it nowhere: `onsubmit` is given what's in it,
by the `name` of each control.

```text
<form onsubmit={|e| game.enter(e.data.boat, e.data.crew)}>
    <input name="boat" required/>
    <input name="crew" type="number" value="2" min="1"/>
    <button>Set out</button>
    <button type="button" onclick={|| leaving.value = true}>Not today</button>
</form>
```

- Number fields and sliders are numbers, a checkbox is `true` or `false`, and radio buttons of one name are the value of the one
  that's chosen, or `()`. Checkboxes that share a name are a list of the values ticked. The button that sent it counts if it has
  a name.
- A form that isn't filled in as it asks (`required`, `type="email"`, `pattern`) isn't sent: its first wrong field gets the
  focus and `:user-invalid`. `novalidate` on the form, or `formnovalidate` on a button, sends it anyway.
- A button is for sending unless it says `type="button"`, as on the web. `e.stop()` in its `onclick` keeps the form from being
  sent.

## Elements

`ref={input}`, with a `use_ref()`, puts the element in `input.current` for as long as it's in the page. Handlers and effects can
then do what markup has no word for:

```text
fn Search({ open }) {
    let input = use_ref();
    use_effect(|| { input.current.focus(); }, [open]);
    <input ref={input} type="search" />
}

let sure = use_ref();
<>
    <button onclick={|| sure.current.show_modal()}>Sell the boat</button>
    <dialog ref={sure} onclose={|e| if e.value == "yes" { sell(); }}>
        <button onclick={|| sure.current.close("yes")}>Yes, sell it</button>
    </dialog>
</>
```

| | |
|---|---|
| Focus | `focus()`, `blur()`, `is_focused` |
| Place and size | `rect()` has `x`, `y`, `width`, `height`, `left`, `top`, `right` and `bottom`, in the page. `client_width`, `client_height`, `scroll_width`, `scroll_height` |
| Scrolling | `scroll_into_view()`, `scroll_to(x, y)`, `scroll_by(dx, dy)`, and `scroll_left` and `scroll_top`, which can be set |
| Dialogs and popovers | `show_modal()`, `show()`, `close("answer")`, `return_value`, `show_popover()`, `hide_popover()`, `toggle_popover()`, `is_open` |
| Controls | `value` and `checked`, which can be set, `is_valid`, `click()`, `select_all()`, `select_range(from, to)`, `selection_start`, `selection_end` |
| The rest | `id`, `tag`, `text`, `attr("href")`, `contains(other)`, `is_in_page()`, `emit("app-saved", "draft")`, `restart_animations()`, `set_style("left", "4px")`, with `()` to take it back |

- It all happens at once. What an effect measures is as the change before it has it, so a tooltip can be put beside its button
  before anyone sees it somewhere else.
- `input.current` is `()` while there's no such element: `if menu.current != () { … }`.
- A component hands a ref on as it does any prop: `<Field input={input} />`, and in it `<input ref={input} />`.
- `ref={|el| …}` is called with each new element. A function that it returns runs when the element leaves. That's for a list,
  where every row has one.
- While the page is being built, there's no page to ask, and a message says so.

A program that runs the page with `Ui::frame` and no window of Ruin's tells the page its size first, with
`Document::set_viewport`, for what's measured on the very first frame.

## Somewhere else in the page

A tooltip or a menu belongs to a component that's deep in the page, where a panel that scrolls would cut it off. `<Portal>` puts
what's in it at the end of the page, over the rest:

```text
fn Menu({ label, children }) {
    let open = use_state(false);
    <button onclick={|| open.toggle()}>{label}</button>
    {if open.value {
        <Portal><div class="menu">{children}</div></Portal>
    }}
}
```

- `<Portal to="sidebar">` puts it in the element with that `id`, and `to={side}` in the one that a `use_ref()` has, after what's
  there already. With `()`, it isn't in the page.
- For your code it's still where you wrote it. It has the same context and the same component's style, and its events go on to
  the elements around the `<Portal>`.
- CSS goes by where it is in the page: that's where it inherits its color and font from.
- A modal `<dialog>` and a `popover` are over everything without one.

## When one part fails

`<ErrorBoundary>` keeps a mistake in one part of the page from being everyone's. It shows its `fallback` instead of what's in
it, and the rest goes on:

```text
<ErrorBoundary fallback={|e| <p>No chart today: {e.message} <button onclick={|| e.reset()}>Try again</button></p>}>
    <Chart of={game.tides()} />
</ErrorBoundary>
```

- It catches what the components in it do wrong as they're shown, and in their effects: a mistake that Rune finds, or an `Err` that
  a component returns. So a component may use `?`: `let tides = game.tides()?;`.
- `e.message` says what's wrong, and `e.value` is what the `Err` had. A `fallback` that says the same for all of them can be
  markup, `fallback={<p>No chart today</p>}`, or text.
- It tries again after `e.reset()`, with another `key`, and when you save a file.
- The nearest one has it. What a `fallback` does wrong goes to the next one out.
- Handlers, timers and `async` code aren't part of what's shown, so what goes wrong in them is told as always, and the page stays.
- You still hear of a mistake that Rune finds, in the panel and in `ui.problems()`. An `Err` is something your app meant to
  happen, so the `fallback` is all that's said of it. And a mistake that you save while the page runs leaves the page as it was,
  with its state, until you've put it right.

## HTML components

Components made in HTML, as in [Values in markup](binding.md), work in an `.rnx` file by their tags. Link them from the
page's HTML file:

```text
<inventory-item gear={#{ id: 3, name: "Bow" }} on:equip={|id| equipped.value = id}>
    <b slot="title">The good one</b>
</inventory-item>
<volume-slider bind:value={settings.volume} />
```

Attributes become its inputs, `on:name` hears what it emits, and `bind:name` ties a field of an object to an input both ways.

## When something's wrong

The page stays as it last was, unless [an `<ErrorBoundary>`](#when-one-part-fails) has something to show instead. In a debug build a panel over it says what's wrong and where, in the file you wrote, and
`ui.problems()` has the same text in any build:

```text
ui/store.rnx:83:42: error[rune]: `f` has no `prize`
  83 |         <button onclick={sell}>Sell for {f.prize}</button>
     |                                          ^^^^^^^
```

That goes for a tag that's never closed, a prop or an event that doesn't exist, Rune's own errors, CSS that Ruin doesn't
know, a handler that returns an `Err`, and a loop that never ends, which is stopped.

## If you know React

| In TSX | In `.rnx` |
|---|---|
| `className`, `htmlFor`, `onClick` | `class`, `for`, `onclick` |
| `{ok && <p/>}`, `{ok ? <A/> : <B/>}` | `{if ok { <p/> }}`, `{if ok { <A/> } else { <B/> }}` |
| `{list.map(x => <Row key={x.id}/>)}` | `{for x in list { <Row key={x.id}/> }}`. `list.iter().map(\|x\| …)` works too. |
| `const [n, setN] = useState(0)` | `let n = use_state(0)`, then `n.value` |
| `{...rest}` | `{..rest}` |
| `type Props = { size?: "s" \| "m", of: string[] }` | `type Props = { size?: "s" \| "m", of: Vec<String> }`, checked as the page runs too |
| `(e) => …`, `===`, `null`, `export` | `\|e\| …`, `==`, `()` or `None`, `pub`. Write the other, and the mistake says so. |
| `useReducer(change, [])` | `use_reducer(change, [])`, with `cart.value` and `cart.dispatch(…)`. It may change the state it's given. |
| `{...state, count: 1}` | `let next = state.clone(); next.count = 1; next` |
| `useId()` | `use_id()` |
| `createPortal(<Menu/>, document.body)` | `<Portal><Menu /></Portal>` |
| A class with `componentDidCatch`, or `react-error-boundary` | `<ErrorBoundary fallback={\|e\| …}>` |
| `useCallback`, `memo` | Nothing: write the function as it is, and only what came out different is changed |
| `<Theme.Provider value={x}>` | `<Provide theme={x}>` |
| `onChange` for each key typed | `oninput`. `onchange` is the web's own: once they're done. |
| `onMouseEnter`, `onMouseDown`, `onTouchStart` | `onpointerenter`, `onpointerdown`, for all of them |
| `e.preventDefault()` | Nothing: a form goes nowhere, and what an event does is done before a handler hears of it |
| `e.stopPropagation()` | `e.stop()` |
| `new FormData(e.target)` | `e.data` |
| `window.addEventListener("keydown", …)` in an effect | `use_event("onkeydown", \|e\| …)` |
| `const el = useRef(null)`, `forwardRef` | `let el = use_ref()`, and a prop like any other |
| `el.current?.focus()` | `el.current.focus()`, as it's there in handlers and effects while the element is |
| `setTimeout`, `setInterval` | `after(1.5, \|\| …)`, `every(1.5, \|\| …)`, in seconds. For as long as the component's there, `use_timeout` and `use_interval`, with nothing to clear |
| `requestAnimationFrame` | `use_frame(\|dt\| …)` |
| `async () => { await save(); }` | `async \|\| { save().await; }` |
| `useQuery`, or `fetch` in an effect | `use_resource(\|\| load(id), [id])` |
| `Promise.all`, `Promise.race` | `std::future::join((a, b)).await`, `select { … }` |
| `console.log(x)` | `println!("{x}")`, or `dbg(x)` |
| `useLayoutEffect` | `use_effect`, which runs before the page is drawn |

Its compile step is small and in memory: markup becomes calls, and the rest of the file is handed to Rune as it is. There's
nothing to install, and no folder of output. All of it is built on what any front end can use,
[the reconciler and the component library](front-ends.md), so a language of your own can do everything that this one does.
