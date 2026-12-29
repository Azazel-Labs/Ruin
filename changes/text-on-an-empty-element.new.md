**Text can be set on an element with nothing in it.** `Document::set_text` and C's `ruin_document_set_text` put the
text into an empty `<p id="gold"></p>`, where before Rust did nothing and C failed, so a page needed a placeholder in
every element a program fills. An element that holds only other elements still takes none, and neither does an `img`,
an `input` or a `select`. `Document::takes_text` asks which it is, and C's error says it.
