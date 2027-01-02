Breaking: in C#, `Document.Element` returns an `Element`, which converts to the `ulong` it was. `ulong play = doc.Element("play")`
and passing it to a call do what they did; for a list of numbers, a `var` that has to be one, or a test's
`Assert.AreEqual` with a number, write `doc.Element("play").Node`.
`Document.Events` returns `PageEvent[]`: each has `RuinEvent`'s fields and converts to one, so for an array of `RuinEvent`
write `PageEvent[]` or `var`. `Element.cs` and `Element.g.cs` are new files beside `Ruin.cs`: a project that lists the
bindings' files needs both.

<!-- upgrade: none, a compiler finds it -->
