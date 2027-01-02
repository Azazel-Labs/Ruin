# Low Tide: a game's UI in RNX (Rune + HTML)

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
fn Boat({ boat, pick }) {
    <style>
        li { padding: 14px; border-radius: 10px; background: var(--water); }
        h3 { font-size: 16px; }
    </style>
    <li>
        <h3>{boat.name}</h3>
        {if boat.wreck.is_some() {
            <Meter label={`${boat.name}'s trip`} value={boat.done} />
        } else {
            <button onclick={pick}>Send out</button>
        }}
    </li>
}
```

Its `<style>` is for this component alone, so it can say `li` and mean just that one.

That's RNX, which mixes HTML and Rune as TSX mixes HTML and TypeScript. Ruin reads its `.rnx` files when it's built
with the feature `rnx`, and [docs/rnx.md](../../docs/rnx.md) has all of it: components, hooks, events, and how to put it in a
program of yours.

## How the game and its page meet

[src/game.rs](src/game.rs) is the game, and doesn't know it has a page. It says which of its types and functions Rune may
use:

```rust
#[derive(rune::Any)]
pub struct Game { /* … */ }

impl Game {
    #[rune::function(keep)]
    pub fn sell(&mut self, find: i64) -> Result<i64, String> { /* … */ }
}
```

[src/main.rs](src/main.rs) gives that game to the page, in a window of Ruin's own. In an engine it's the same, with the
`Document` that the engine's integration has:

```rust
let game = rune::to_value(Game::default())?;
let mut ui = App::new("ui/main.rnx")
    .page("ui/page.html")
    .module(game::types)
    .prop("game", game.clone())
    .mount(&mut doc, body);

// Once a frame:
if game.borrow_mut::<Game>()?.tick(seconds) {
    ui.refresh();       // the game changed something by itself
}
ui.frame(&mut doc);     // clicks and typing go to the page's code, and the page follows
```

The game's own state stays in Rust. What only the page has to know, such as the screen that's open, its components
remember with `use_state`.

[page.html](ui/page.html) links [components.html](ui/components.html), which has the trip meter as a component made in HTML.
[parts.rnx](ui/parts.rnx) uses it by its tag, `<tide-meter>`, so the two ways to make a component meet there.

## When something's wrong

The page stays as it last was, and a panel over it says what's wrong and where, in the file you wrote.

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

## What's in the game

| | |
|---|---|
| [main.rnx](ui/main.rnx) | the header with the money, which counts up frame by frame, which screen is open, and Alt+1 to Alt+4 to change it. A screen that fails keeps it to itself, and what's said at the bottom of the page goes by a reducer |
| [title.rnx](ui/title.rnx) | a form, and what the game says of the name in it |
| [harbour.rnx](ui/harbour.rnx) | the bay, with boats that move as the game's clock runs |
| [store.rnx](ui/store.rnx) | a list with a search, filters and an order, which has its own type |
| [yard.rnx](ui/yard.rnx) | a form to buy a boat with, and one for the name of each |
| [logbook.rnx](ui/logbook.rnx) | what happened, newest first, and a button that waits for Rust to write it to a file while the game goes on |
| [settings.rnx](ui/settings.rnx) | a dialog |
| [parts.rnx](ui/parts.rnx) | components that the others share, such as a tip that's over the rest of the page |

`cargo test` plays it without a window ([tests/play.rs](tests/play.rs)). The pictures are made with
`cargo test --release --test film -- --ignored`, then
`python ../../scripts/webp-anim.py target/film/game low-tide.webp --fps 15 --size 1100x720`, and the same with
`target/film/mistake` and `mistake.webp`.

The files are laid out with `ruin fmt`, which the tests check.

Saved games are left out: the game's state is a Rust struct, so how to keep it is up to your game.
