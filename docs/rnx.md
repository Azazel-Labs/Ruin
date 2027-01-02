# Pages in Rune, with HTML and CSS in them

An `.rnx` file is to [Rune](https://rune-rs.github.io) what `.tsx` is to TypeScript: the markup, its style and what the
buttons do, in one place. Rune is a small scripting language that looks like Rust and runs inside a Rust program. Save a
file while your app runs and the page follows, with everything the user had open and typed still there.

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
- `<!-- … -->` is a comment, and so is `{/* … */}`.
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

### Attributes

Names are HTML's: `class`, `for`, `onclick`.

- `name={…}` is a value from Rune. `true` is there with no value. `false`, `()` and `None` aren't there.
- `class` takes text, a list, or an object whose names are the classes: `class={["boat", #{ picked, sunk: boat.sunk }]}`.
- `style` takes text or an object: `style={#{ left: `${x}%`, font_size: "14px" }}`. An `_` is a `-`.
- `{..object}` gives each of its fields. What comes later wins.

### Style

`<style>` has CSS for the page, and each file can have its own. It's read as Ruin reads any stylesheet, so a mistake in it
is told at its line.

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

- A type is optional. With one, a wrong value is told where the component is used. They're `String`, `i64`, `f64`, `bool`,
  `Fn`, `Object`, `Vec`, `Vec<String>` and so on, `Element` for anything that can be shown, and the names of your own types.
- `note?` can be left out, and is an `Option`. `wide = false` has a default.
- `children` is what's between its tags.
- `..rest` has all the others, to pass on: `<button class="main" {..rest}>`.
- A component that takes one plain argument, `fn Panel(props)`, has them all in an object.

A prop that's misspelled or missing is told before the page runs, on every screen, also those that haven't opened yet.

Files are Rune's modules. `mod store;` reads `store.rnx` beside the main file, and `use store::Store;` brings in what it
has as `pub`.

## What a component remembers

A component runs again when something may have changed: after a handler, a `refresh`, or an effect that set a state. Ruin
then changes only what came out different. Hooks are how it remembers from one run to the next.

| | |
|---|---|
| `let n = use_state(0);` | `n.value` reads it and `n.value = 1`, `n.value += 1`, `n.set(1)`, `n.update(\|n\| n * 2)` and `n.toggle()` change it. `use_state(\|\| …)` makes the first one only once. |
| `let times = use_ref(0);` | `times.current`, for what the page doesn't show, or for [an element](#elements). |
| `let sorted = use_memo(\|\| sort(list), [list]);` | Works something out again only when what's in the list changes. |
| `use_effect(\|\| …, [id]);` | Runs once the page is there, and again when what's in the list changes. A function that it returns ends what it began. |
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

## Events

`onclick={|| …}` runs on a click. A handler that takes an argument is given the event:

```text
<input value={name.value} oninput={|e| name.value = e.value} />
<div onkeydown={|e| if e.key == "Escape" { e.stop(); close(); }}>…</div>
```

An event goes to the element first and then to those around it, until `e.stop()`. It has these fields, and `()` for what
doesn't apply: `name`, `value`, `checked`, `x`, `y`, `dx`, `dy`, `key`, `shift`, `ctrl`, `alt`, `meta`, `open`, `dropped`,
`detail`, `animation` and `property`. `target` is the element it happened to, and `current_target` the one whose handler this
is: both are [elements](#elements).

The names are the web's: `onclick`, `oninput`, `onsubmit`, `onfocus`, `onkeydown`, `onpointerdown`, `onpointermove`,
`onpointerup`, `oncontextmenu`, `onwheel`, the `ondrag…` ones and `ondrop`, `ontoggle`, `oncancel`, `onclose`, and those of
animations and transitions. `onnavblocked` is Ruin's own, for a gamepad that has nowhere further to go.

A handler may return a `Result`. An `Err` is told like any mistake, so `game.sell(find)?` is enough.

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
| The rest | `id`, `tag`, `text`, `attr("href")`, `contains(other)`, `is_in_page()`, `emit("app-saved", "draft")`, `restart_animations()` |

- It all happens at once. What an effect measures is as the change before it has it, so a tooltip can be put beside its button
  before anyone sees it somewhere else.
- `input.current` is `()` while there's no such element: `if menu.current != () { … }`.
- A component hands a ref on as it does any prop: `<Field input={input} />`, and in it `<input ref={input} />`.
- `ref={|el| …}` is called with each new element. A function that it returns runs when the element leaves. That's for a list,
  where every row has one.
- While the page is being built, there's no page to ask, and a message says so.

A program that runs the page with `Ui::frame` and no window of Ruin's tells the page its size first, with
`Document::set_viewport`, for what's measured on the very first frame.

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

The page stays as it last was. In a debug build a panel over it says what's wrong and where, in the file you wrote, and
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
| `<Theme.Provider value={x}>` | `<Provide theme={x}>` |
| `onChange` for each key typed | `oninput` |
| `const el = useRef(null)`, `forwardRef` | `let el = use_ref()`, and a prop like any other |
| `el.current?.focus()` | `el.current.focus()`, as it's there in handlers and effects while the element is |
| `useLayoutEffect` | `use_effect`, which runs before the page is drawn |

Its compile step is small and in memory: markup becomes calls, and the rest of the file is handed to Rune as it is. There's
nothing to install, and no folder of output. All of it is built on what any front end can use,
[the reconciler and the component library](front-ends.md), so a language of your own can do everything that this one does.
