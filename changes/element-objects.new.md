**An element is an object in Python, Godot, Unreal and Rhai too, to keep in a variable.** In Python that's `play = page.element("play")`, then
`play.text = "Resume"`. It's looked up when it's used, so it still works after the page is loaded again. A row of a list is
`page.row("shop", "potion")`, by its `data-key`, wherever it is now.

- **Python:** `text`, `value`, `checked`, `rect` and `exists` are properties, and `set_class`, `set_style`, `append_html`, `focus`, `click` and the rest
  are methods. Without the element they raise `ruin.NoElement`. The same object is there for Kotlin, Swift and Ruby.
- **Godot:** `$Hud.get_element("play").text = "Resume"`, and `$Hud.get_row("shop", "potion")`. In C#, where `page["play"]` was one already, a row is
  `page["shop", "potion"]`. Every method that takes an `id` takes a row's name too, `"shop potion"`.
- **Rhai:** `let play = by_id("play"); play.text = "Resume";`, and `row("shop", "potion")`. It was a number before.
- **Unreal:** `View->Element(TEXT("play")).SetText(TEXT("Resume"))`, and `View->Row(TEXT("shop"), TEXT("potion"))`. Its other methods take a row's name too.

[One element, in Python](docs/python.md#one-element)
