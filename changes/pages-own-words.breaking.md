Breaking: `Translation` gains `source` and `plural`, the page's own words for a message. Code that makes one, such as a test of
your translator, starts from `Translation::new(key, &args)` and sets its fields, so that it can gain more. An element with
`data-t` and text of its own shows that text, and not its key, when the translator has no message for it: take the text out
where you want the key.

<!-- upgrade: none, a compiler finds it in code, and in a page only its author knows whether the text or the key was meant -->
