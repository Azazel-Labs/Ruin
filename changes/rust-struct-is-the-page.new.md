**In Rust, a struct is its page.** With `#[derive(Bind)]`, `{{gold}}` shows its field `gold` and `data-for="item in items"` goes
through its `items`, a `Vec` or a map, and with `#[calls]` on its `impl`, `data-on-activated="buy(item)"` calls its `buy` with
the item. There's nothing to register, and nothing to call when a value changes. `ruin::window::run_game` opens a window with
the two, and in Bevy the struct is a component beside the page. It's the feature `derive`.
[How it works](https://github.com/Azazel-Labs/Ruin/blob/main/docs/binding.md#rust).
