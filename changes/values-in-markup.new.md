**A page's markup calls your program by name.** `{{money(gold)}}` shows what a function of yours answers, and
`<button data-on-activated="buy(item.id)">` calls a handler of yours, in Rust, C, C#, Godot or a script. A function is
asked again only when an argument, or a value it read, is different. In Rust they're `Model::function` and
`Model::handler`. One that's missing, given the wrong number of arguments, or fails is a problem with its place in the
page, never a crash.

**Lists and records from every language.** `data-for="item in shop"` and `{{hero.name}}` read lists and records given
from C (`ruin_model_set_list`, `ruin_model_set_record`), C# (`Model` in `Model.cs`, and in Unity the overlay's `Model`)
and Godot (`set_data`), as they do from Rust. In C a function is `ruin_model_function`, and a handler's calls are read
with `ruin_model_next_call`.

**A script's values show in the page.** A runtime in a script block gives markup values, lists, functions and handlers
with `Cx::set`, `Cx::function` and `Cx::handler`. The Rhai sample does: `state.count += 1` changes `{{count}}`, and it has
a new shopping list page.

- `Model::data` names a value whose shape is only known as the program runs, `Data`: a list, a record or a plain value.
- `Model::bind` turns the document's event log on when the page has two-way fields or handlers.
- `ruin::document::EVENTS` has the names of events, for markup and scripts alike.
- A `BindError`'s message starts with the line and column of the markup it's about.
- The feature `script` brings `bind` with it.
