Breaking: `Translation` gains `source` and `plural`, the page's own words for a message. Code that makes one, such as a test of
your translator, starts from `Translation::new(key, &args)` and sets its fields, so that it can gain more.

<!-- upgrade: none, a compiler finds it -->
