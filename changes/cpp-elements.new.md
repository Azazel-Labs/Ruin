**In C++, an element of a page has everything on it,** with the new header `ruin_element.hpp`: `ruin::element(doc, "shop").children()`,
`row.set_text("Potion")`, `row.set_class("new", true)`, `list.add_element("li", {{"class", "row"}})`. It needs C++17, and neither
exceptions nor RTTI. A misspelled `id` says so to your own log. [Elements in C++](docs/guide.md#elements-in-c)
