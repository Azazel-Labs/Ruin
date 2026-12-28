**In Lumina, a page over the game takes two lines:** `RuinLumina::FRuinPage Page;` in your class, and
`Page.Open(this, "Source/shop.html")`. `{{gold}}` is then the class's own `PROPERTY() Gold`, `buy(row)` calls its
`FUNCTION() Buy`, and lists, maps, structs and objects work the same way, with nothing to register
([how](https://github.com/Azazel-Labs/Ruin/blob/main/examples/lumina/README.md#your-class-is-the-page)).

A C++ engine that knows its classes' members can bind a page to an object by name too, with `ruin_by_name.hpp`.
