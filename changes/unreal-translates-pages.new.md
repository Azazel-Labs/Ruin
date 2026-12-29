**A page in Unreal is translated by Unreal's own localization.** The Localization Dashboard gathers the words of your pages, by
their `data-t` keys, with those of your C++, and the page follows the player's language, plurals, numbers and right-to-left
layouts included: see [Translation](https://github.com/Azazel-Labs/Ruin/blob/main/examples/unreal/README.md#translation).
From C++ with the C API, `ruin::ByName` takes a function that sets up its model before the page is bound, such as with a
translator, and has `language_changed()`.
