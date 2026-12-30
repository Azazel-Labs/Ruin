- Breaking: in Rust, `Display` has a new variant, `Display::Contents`. A `match` on every one of them needs an arm for it: an element with it
  has no box, and `Styles::laid_in` goes over what's laid out in an element with what's in such elements in their place.
<!-- upgrade: none, a compiler finds it -->
