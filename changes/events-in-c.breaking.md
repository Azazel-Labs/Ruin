- Breaking: `ruin_document_event` takes the size of your event too, so an event can gain fields in a later release
  without breaking the programs built before it. Write `ruin_document_event(doc, i, &e, sizeof e)`.

<!-- upgrade: none, a compiler finds each call -->
