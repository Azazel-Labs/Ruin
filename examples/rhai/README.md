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
<p data-class-big="count >= 10">{{count}}</p>
<button id="add">Add one</button>
```
```rust
state.count = state.count ?? 0;
on(by_id("add"), "activated", || state.count += 1);
```

An array is what `data-for="item in items"` copies its element for, a map's fields are read as `{{item.name}}`, and
what's typed in a field with `data-value="name"` is in `state.name`. A name markup reads needs a value by the end of
the block's top level: one with none is a problem that says where it's read. A function declared with
`fn total(items)` is the page's to call, `{{total(items)}}`, and is asked again only when its arguments differ.
[docs/binding.md](../../docs/binding.md) has all that markup can say.

What a block can call:

- `by_id(id)`: the element with that `id`, or `()`.
- `text(node)`, `set_text(node, text)`, `attr(node, name)`, `set_attr(node, name, value)` (`()` removes it) and
  `set_class(node, class, on)`.
- `on(node, event, |e| ...)`: `e` has the event's `kind`, `node`, and `x` and `y` where it has them, or the
  `detail` of an event of the app's own.
- `on(name, |a, b| ...)`: a handler for the page's markup, `<button data-on-activated="name(item, 2)">`.
- `each_frame(|dt| ...)`, `print(...)`, `debug(...)`.

`state` is a map that survives hot reloads: the block's new code runs with it. Closures see the block's variables;
functions declared with `fn` don't, as is Rhai's way, so pass them what they need. `Rhai::set_max_operations` gives
code that isn't trusted a budget. A game that keeps script state across restarts takes it with
`Scripts::save_all` and gives it back with `Scripts::restore_all`; Ruin never writes it anywhere.

It's a separate workspace, so Rhai and its dependencies (smartstring among them, under MPL-2.0) never reach Ruin's
crates.
