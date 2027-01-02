**In C#, an element of a page is a value with everything on it:** `doc.Element("list").Children`, `row.Text = "Potion"`,
`row.SetClass("new", true)`, `e.Element.Text` for the element an event happened to. An id that isn't there says so when it's
used: ``no element has the id `shop` ``. It's still a `ulong` wherever one is asked for. [Elements in C#](docs/csharp.md#elements)

- The JSON description of the C API says which functions are about one element, and what each is to it: a value to read, one
  to set, or a method. A wrapper for any language can [make such a type from it](docs/other-languages.md#an-element-type).
- In C, `ruin_document_has_class` says whether an element has a class, `ruin_document_contains` whether it's still in the
  page, and `ruin_clear_last_error` forgets the last failure, for a call whose answer could be one.
