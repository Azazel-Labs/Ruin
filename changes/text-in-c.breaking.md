- Breaking: every function of the C API that took text as a `const char *`, with or without a length, takes a
  `RuinStr`: `ruin_document_set_text(doc, node, "3 left", 6)` is `ruin_document_set_text(doc, node, RUIN_STR("3
  left"))`, and `ruin_document_element(doc, name)` is `ruin_document_element(doc, ruin_str(name))`. A compiler finds
  each one. For no text, where a function takes that, pass `ruin_str(NULL)`. In C++, leave out the length and pass the
  text itself.
- Breaking: the text in `RuinEvent`, `RuinTransitionEvent`, `RuinAnimationEvent`, `RuinDragItem`, `RuinAttr` and
  `RuinShape3d` is a `RuinStr` too: `event.name.ptr` and `event.name.len`, for `event.name` and `event.name_len`.
  `ruin_str_is(event.name, "click")` compares one.

<!-- upgrade: none, a compiler finds each call -->
