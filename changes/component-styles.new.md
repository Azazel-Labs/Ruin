A front end of your own can give each of its components styles that reach that component alone. `Document::set_component_stylesheet`
has the CSS, with mistakes told at their line of the author's file, and `Element::styled_by` says whose styles an element has.
In C they're `ruin_document_set_component_stylesheet` and `ruin_document_set_styled_by`.
