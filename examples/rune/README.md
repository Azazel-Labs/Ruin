# Low Tide: a game's UI in Rune, with HTML and CSS in it

A small game about raising what's left of old ships, and a UI for it with everything in one place: the markup, its style
and what the buttons do, in [Rune](https://rune-rs.github.io), a scripting language that a Rust game can embed. The game
itself is Rust.

![The game, played: Ada types a name and takes the keys of the harbour, sends the Tern to a wreck and watches it cross the bay. She sells a porthole it brought back, buys a second boat with the money, names it Petrel, and finds both in the harbour](low-tide.webp)

```sh
cargo run
```

Then change something in [ui/store.rnx](ui/store.rnx) and save it. The page changes, and you're still in the store, with
what you had typed in the search box.

```rust
fn Boat(p) {
    let b = p.boat;
    <li class="boat">
        <h3>{b.name}</h3>
        {if b.is_out {
            <Meter label="How far along" value={b.done} />
        } else {
            <button onclick={|| p.ui.sending = Some(b.id)}>Send out</button>
        }}
    </li>
}

<style>
    .boat { padding: 14px; border-radius: 10px; background: var(--water); }
</style>
```

It's a sample to copy, as [the Lua one](../luax/README.md) is. Pick the language you already have. If you have none yet and
your game is in Rust, start from this one: Rune's closures, `match` and `Result` are what you write all day anyway.

## In your own game

Copy [src/markup.rs](src/markup.rs) and [src/ui.rs](src/ui.rs). They use `ruin` with the `bind` feature and `rune`.
Give the page an element with `id="ui"` and a hidden `pre` with `id="problems"`, as in [ui/page.html](ui/page.html).
Then give Rune your game's type, as [src/game.rs](src/game.rs) does:

```rust
#[derive(rune::Any)]
pub struct Game { /* … */ }

impl Game {
    #[rune::function(keep)]
    pub fn sell(&mut self, find: i64) -> Result<i64, String> { /* … */ }
}
```

and open the UI on a `Document`:

```rust
let mut doc = ruin::Document::open("ui/page.html")?;
let game = rune::to_value(Game::default())?;
let mut ui = Ui::open(&mut doc, "ui/main.rnx", game.clone(), game::types);

// Once a frame:
if game.borrow_mut::<Game>()?.tick(seconds) {
    ui.refresh();       // the game changed something by itself
}
ui.frame(&mut doc);     // clicks and typing go to the UI's code, and the page follows
```

[src/main.rs](src/main.rs) is all of that in a window of Ruin's own. In an engine it's the same, with the `Document` that
the engine's integration has.

## The language

A file is Rune. The main one has two functions: `state()`, for what the UI remembers itself, such as the screen that's
open, and `view(game, ui)`, which is given the game and that state and returns the page. It runs again after each click and
each change, and Ruin changes only what came out different, so a field keeps its cursor and a list its scroll offset.

- An element is a value, wherever Rune has one: `let row = <li>…</li>;`. `<>…</>` holds several without one around them.
- `{…}` is Rune: a text, a number, an element, a list or an iterator of those. `()` and `None` show nothing, and an `if`
  needs no `else`.
- A `for` between tags is the list of what each turn made: `{for b in boats { <Boat key={b.id} boat={b} /> }}`.
- `name={…}` is an attribute from Rune. `true` is there with no value, `false`, `()` and `None` aren't there, and a list is
  joined with spaces: `class={["boat", if b.is_out { "out" }]}`.
- `<Boat …>`, with a capital, calls the function of that name with an object of its attributes, `children` among them.
- `key` tells an item of a list from the others, so that it keeps its focus when they move.
- `onclick`, `oninput`, `onsubmit`, `onfocus`, `onclose` and `onanimationend` take a function. `oninput` and `onsubmit` are
  given the field's value, and `onclose` what the dialog was closed with. An event goes to the element, then to those
  around it.
- `<style>` has CSS, for the whole page. Each file can have its own.
- `mod store;` reads `store.rnx`, as Rust does.

## HTML components in Rune

[page.html](ui/page.html) links [components.html](ui/components.html). The trip meter in
[parts.rnx](ui/parts.rnx) calls its `tide-meter` template. The Rune function decides how to round the
percentage. The HTML definition sets the progress bar's accessible value and fill width.

```rust
pub fn Meter(p) {
    let percent = (p.value * 100.0).round() as i64;
    <tide-meter label={p.label} percent={percent} />
}
```

The [HTML inventory example](../binding/inventory.html) also has a
[component file](../binding/components/inventory.html) you can link. With that definition on the page,
this Rune expression passes a record, supplies a named slot and handles the template's `emit('equip')`.

```rust
let item = #{ id: "bow", name: "Bow" };
<inventory-item gear={item} on:equip={|| ui.equipped = item.id}>
    <b slot="title">{item.name}</b>
    Made of ash
</inventory-item>
```

The expressions here are Rune. Only the HTML file uses Ruin's binding language. Inputs can be text,
numbers, booleans, Rune objects, lists or an empty value. Pass the fields you need from a native Rust
type in a Rune object. A slot's children belong to Rune, so they can have their own handlers and keys.
If a template sends a value with `emit('equip', gear.id)`, receive it with
`on:equip={|id| ui.equipped = id}`. Records and lists arrive as Rune objects and lists.
Use `<volume-slider bind:value={ui.settings.volume} />` with a template that has an
`<input type="range" value="{{value}}">`. The edit reaches the Rune field before the template's
event handler runs. A later change to that field updates the same control.

An HTML template can supply its own defaults with `{{title ?? 'Hero'}}` and `{{if showHealth ?? true}}`.
Omit those inputs in Rune or pass `()` to use the defaults. Passing `showHealth={false}` hides health.

Rune checks input and event names when it loads each view, even on screens that haven't opened yet.
An omitted required input shows a warning at the call when that screen opens. The view still runs.
If a supplied object lacks a field the template reads, the warning names its path, such as
`player.name`. Supplying the field or using `{{player.name ?? 'Guest'}}` clears it.
Save a `.rnx` file to update the running view. Saving `page.html` or a linked component file builds
a fresh page with the current game and UI state. Give fields a stable `id` so focus and edits can
follow them. A broken save displays the problem over the working view. Save the fix to try again.

## When something's wrong

The page stays as it last was, and a panel over it says what's wrong and where, in the file you wrote. The same is in
`ui.problems()`.

```text
ui/store.rnx:83:42: error[rune]: `f` has no `prize`
  83 |         <button onclick={sell}>Sell for {f.prize}</button>
     |                                          ^^^^^^^
```

Here that mistake is made on purpose, with the store open. Then the file is saved again without it and with a new heading,
and the game goes on from where it was:

![The store. A red panel comes up at the bottom with the error above, while the page stays as it was. Then the panel is gone, and the store's heading has changed from "In the store" to "Up from the deep"](mistake.webp)

The same goes for a tag that's never closed, Rune's own errors, CSS that Ruin doesn't know, a handler that returns an `Err`,
and a loop that doesn't end, which is stopped.

## Why there's a compile step

Rune has macros, so `html!(<p>…</p>)` would be the obvious way. But a macro is given what Rune's lexer made of the file, and
that stops at text such as `Café — 5€` or the apostrophe in `don't`. So [markup.rs](src/markup.rs) goes over a file
first and makes plain Rune of it, in memory, with nothing to run or install. An element becomes a call, everything else is
copied, and where each piece came from is kept for the errors.

## What's in the game

| | |
|---|---|
| [main.rnx](ui/main.rnx) | the state, the header and which screen is open |
| [title.rnx](ui/title.rnx) | a form that checks what's typed |
| [harbour.rnx](ui/harbour.rnx) | the bay, with boats that move as the game's clock runs |
| [store.rnx](ui/store.rnx) | a list with a search, filters and an order |
| [yard.rnx](ui/yard.rnx) | buying a boat, and changing the name of one |
| [logbook.rnx](ui/logbook.rnx) | what happened, newest first |
| [settings.rnx](ui/settings.rnx) | a dialog |
| [parts.rnx](ui/parts.rnx) | components that the others share |

`cargo test` plays it without a window ([tests/play.rs](tests/play.rs)), and makes every mistake above to see what's said
of it ([tests/errors.rs](tests/errors.rs)). The pictures are made with
`cargo test --release --test film -- --ignored`, then
`python ../../scripts/webp-anim.py target/film/game low-tide.webp --fps 15 --size 1100x720`, and the same with
`target/film/mistake` and `mistake.webp`.

## What's missing

- Saved games. The game's state is a Rust struct, so that's up to your game.
- An editor that knows `.rnx`. Rust's colors are close, and JSX's are too.
- Style that belongs to one component. A class name means the same in every file.

It's a workspace of its own, so Rune is never a dependency of Ruin's crates.
