**Godot translates a page as it does the rest of the game.** Its editor puts a page's words in the POT file, plurals and Ruin's
own words among them, and the node shows the project's translations, from PO files by the page's words or from CSV files by its
keys. It follows `TranslationServer.set_locale`, and turns the page around for Arabic and Hebrew: see
[Translation](https://github.com/Azazel-Labs/Ruin/blob/main/examples/godot/README.md#translation).
