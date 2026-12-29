# Registered classes

Register a class once when a host repeatedly toggles it. The resulting `ClassId` is a
copyable, document-scoped value. Applying it compares interned names without hashing
the class string again.

```rust
let selected = doc.class("selected")?;
let card = doc.element_by_id("card").unwrap();
let changed = doc.set_class_id(card, selected, true).changed();
assert!(doc.has_class_id(card, selected)?);
assert_eq!(doc.class_name(selected)?, "selected");
```

Names are case-sensitive, nonempty tokens without ASCII whitespace. Unicode names are
accepted. Registering the same name again returns the same handle and does not invalidate
the frame. Setting an already-present class, or removing an absent one, reports no change.
The ordinary `set_class(node, name, on)` uses the same mutation path; an invalid name
fails. Both paths keep the `class` attribute synchronized and restyle class and attribute
selectors, including selectors on ancestors such as `[class~="selected"] .label`.

Handles live as long as their document. Moving the document to another thread preserves
them. Removing an element does not unregister its class names, but using the removed node
fails. Replacing a page during live reload creates a new document: register its class
handles again, even after `keep_state_from`. A foreign handle returns
`ClassError::ForeignClass`; a removed node returns `StaleNode`; text nodes and document
roots return `NotAnElement`. Class handles do not change the underlying NodeId arena rules.

## C99

`RuinClass` is a value, not an allocation the host must free. All zeroes means no class.
Do not edit its fields. A value from another document is rejected even if both documents
use the same class name.

```c
RuinClass selected = ruin_document_class(doc, RUIN_STR("selected"));
if (selected.value == 0) { /* read ruin_last_error() */ }
if (!ruin_document_set_class_id(doc, card, selected, true)) { /* read ruin_last_error() */ }
bool present = false;
RuinStatus status = ruin_document_has_class_id(doc, card, selected, &present);
/* Read present only when status == RUIN_OK. */
```

`ruin_document_class_name` returns a borrowed `RuinStr`, valid until the next call on
that document. Invalid names return `RUIN_ERROR_FORMAT`, foreign/unregistered classes
and removed nodes return `RUIN_ERROR_RANGE`, and non-elements return
`RUIN_ERROR_STATE`. Failed operations do not mutate the page. Freeing the document ends
the handle's lifetime; class values do not keep documents alive.

[The complete C example](../examples/c/classes.c) is compiled and run as C99 and C23 with
gcc and clang in CI, and its source is also checked as C++11.
