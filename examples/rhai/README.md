# Rhai in Ruin's script blocks

A sample of plugging a scripting language into Ruin. Ruin runs no language itself: a page's
`<script type="...">` blocks go to runtimes the host registers with `ruin::script::Scripts::register`, so a game
uses the language it already has. This crate is one such runtime, for [Rhai](https://rhai.rs), small enough to
copy and change, and a page that uses it.

```sh
cargo run              # opens page/counter.html; edit page/counter.rhai while it runs
cargo test             # the runtime on pages, without a window
```

What a block can call:

- `by_id(id)`: the element with that `id`, or `()`.
- `text(node)`, `set_text(node, text)`, `attr(node, name)`, `set_attr(node, name, value)` (`()` removes it) and
  `set_class(node, class, on)`.
- `on(node, event, |e| ...)`: `e` has the event's `kind`, `node`, and `x` and `y` where it has them.
- `each_frame(|dt| ...)`, `print(...)`, `debug(...)`.

`state` is a map that survives hot reloads: the block's new code runs with it. Closures see the block's variables;
functions declared with `fn` don't, as is Rhai's way, so pass them what they need. `Rhai::set_max_operations` gives
code that isn't trusted a budget. A game that keeps script state across restarts takes it with
`Scripts::save_all` and gives it back with `Scripts::restore_all`; Ruin never writes it anywhere.

It's a separate workspace, so Rhai and its dependencies (smartstring among them, under MPL-2.0) never reach Ruin's
crates.
