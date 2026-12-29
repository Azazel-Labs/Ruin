Breaking: in Rust, an `Event` is made with `Event::new(user, node, kind)`, not `Event { user, node, kind }`, and a pattern
that takes one apart ends in `..`. A later release can then add to what an event says without breaking your code.

<!-- upgrade: none, a compiler finds it -->
