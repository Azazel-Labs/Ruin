**In Unity, a C# class is its page.** Inherit `RuinPage`, and `{{gold}}` shows the class's `gold`, `data-for="item in items"`
goes through its `items`, a list or a dictionary, and `data-on-activated="buy(item)"` calls its `Buy` with your own object. The page beside the
script, `shop.html` for `Shop.cs`, is found by its name, shows at once when it's saved, and goes into a build with the files
it names. There's nothing to register, and nothing to call when a value changes. Any other C# app has the same with
`Model.Of(doc, shop)`.
[How it works](https://github.com/Azazel-Labs/Ruin/blob/main/examples/unity/README.md#your-class-is-the-page).
