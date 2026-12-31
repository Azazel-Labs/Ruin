**Keep the Play button in a variable, and it still works after the page is loaded again.** An `ElementRef` is an element's name, which finds it when
it's used: `let play = ElementRef::id("play")`, then `play.of(&mut doc).set_text("Resume")`. `ElementRef::row("shop", "potion")` is the row of an
item in a list with a `data-key`, wherever it is now. It remembers what it found, and searches only when that isn't there any more.

- It's `ElementRef.Id("play").In(doc)` in C#, `ruin::ElementRef::id("play").in(doc)` in C++, `RuinElementRef(id: "play").in(doc)` in
  Swift, and `page:element(ruin.ref "play")` in Lua.
- C has `ruin_document_find`, for a wrapper to make its own of: it takes a name and the number it gave before.

[An element by its name](docs/guide.md#an-element-by-its-name)
