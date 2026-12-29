Breaking: `Translation` gains `source`, the page's own words for a message. Code that makes one, such as a test of your translator,
adds `source: None`. An element with `data-t` and text of its own shows that text, and not its key, when the translator has no
message for it: take the text out where you want the key.
