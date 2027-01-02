# Rhai in Ruin's script blocks

A sample of plugging a scripting language into Ruin. Ruin runs no language itself: a page's
`<script type="...">` blocks go to runtimes the host registers with `ruin::script::Scripts::register`, so a game
uses the language it already has. This crate is one such runtime, for [Rhai](https://rhai.rs), small enough to
copy and change, with two pages that use it: a counter and a shopping list.

```sh
cargo run              # opens page/counter.html; edit page/counter.rhai while it runs
cargo run shopping     # opens page/shopping.html, a list
cargo test             # the runtime on pages, without a window
```

What's in `state`, the page's markup shows. This is the whole counter:

```html
<p class:big="{{count >= 10}}">{{count}}</p>
<button id="add">Add one</button>
```
```rust
state.count = state.count ?? 0;
on(by_id("add"), "activated", || state.count += 1);
```

`{{for item in items}}…{{/for}}` repeats a block for each entry in an array. In [the shopping list](page/shopping.html),
`<shopping-item product="{{item}}" number="{{i + 1}}">` passes the whole map and a row number into a template.
The template reads `{{product.name}}` and puts the caller's button in its `<slot>`.

What's typed in a field with `value="{{name}}"` is in `state.name`. A name markup reads needs a value by the end of
the block's top level: one with none is a problem that says where it's read. A function declared with
`fn total(items)` is the page's to call, `{{total(items)}}`, and is asked again only when its arguments differ.
[docs/binding.md](../../docs/binding.md) has all that markup can say.

What a block can call:

- `by_id(id)`: the element with that `id`, or `()`. `row(list, key)`: the row with that `data-key` in the list whose `id` is
  `list`, or `()`.
- With `let play = by_id("play")`: `play.text = "Resume"`, `play.attr(name)`, `play.set_attr(name, value)` (`()` removes it),
  `play.has_class(class)` and `play.set_class(class, on)`. `play.exists` is false once it was taken off the page.
  Rhai sets a property of a variable alone: without one it's `by_id("play").set_text("Resume")`.
- `on(play, event, |e| ...)`, not `play.on(...)`, which Rhai stops when the closure uses `play` too: `e` has the event's `kind`, `node`, and `x` and `y` where it has them, or the
  `detail` of an event of the app's own.
- `on(name, |a, b| ...)`: a handler for the page's markup, `<button on:activated="{{name(item, 2)}}">`.
- `each_frame(|dt| ...)`, `print(...)`, `debug(...)`.

`state` is a map that survives hot reloads: the block's new code runs with it. Closures see the block's variables;
functions declared with `fn` don't, as is Rhai's way, so pass them what they need. `Rhai::set_max_operations` gives
code that isn't trusted a budget. A game that keeps script state across restarts takes it with
`Scripts::save_all` and gives it back with `Scripts::restore_all`; Ruin never writes it anywhere.

It's a separate workspace, so Rhai and its dependencies (smartstring among them, under MPL-2.0) never reach Ruin's
crates.
