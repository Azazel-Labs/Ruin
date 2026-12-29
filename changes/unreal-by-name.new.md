**In Unreal, a page over the game takes one line:** `URuinViewBase::ShowPage(this, TEXT("Pages/shop.html"))`,
or with `ERuinPage::Menu` after it for one that takes the mouse and the gamepad. `{{gold}}` is then
your class's own `UPROPERTY() Gold`, `buy(row)` calls its `UFUNCTION() Buy`, and arrays, maps, structs and objects work the
same way, with nothing to register. A Blueprint's variables and events do too, and a page in the world has `Bind`
([how](https://github.com/Azazel-Labs/Ruin/blob/main/examples/unreal/README.md#your-class-is-the-page)).
