**Ask which button was pressed.** `Document::closest_id`, and `ruin_document_closest_id` in C, give the `id` of an
element or of the nearest one around it that has one. An event names the deepest element under the pointer, such as the
icon in a button, so programs had to climb up from it themselves. `Document::id` gives an element's own.
