**In Rust, an element has its own methods too:** `doc.element("health").set_class("low", true)`, `doc.element("name").value()`,
`doc.element("sure").show_modal(user)`. An `id` that isn't in the page is no panic: nothing's there to read, and what's set fails and says so. The
document's own methods that take a `NodeId` stay as they are.

- `Document::text_content` is all the text in an element, and `Document::row_by_key` the row of a list with a key.
