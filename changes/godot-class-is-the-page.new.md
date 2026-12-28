**In Godot, a C# class is its page.** Inherit `RuinPage`, and `{{gold}}` shows the class's `Gold`, `data-for="item in items"`
goes through its `Items`, a list or a dictionary, and `data-on-activated="buy(item)"` calls its `Buy` with your own object. The page beside the
class, `shop.html` for `Shop.cs`, is found by its name. There's nothing to register, generate or call when a value
changes, and a wrong name is a warning that says what you may have meant. `this["pause"].Pressed` is a button by its id.
[How it works](https://github.com/Azazel-Labs/Ruin/blob/main/examples/godot/README.md#your-class-is-the-page).
