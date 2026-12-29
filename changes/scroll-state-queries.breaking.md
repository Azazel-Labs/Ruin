- Breaking: `Container` gains `scroll`, `QueryContainer` gains `state`, and `Decl::ContainerType` a second value, whether the
  box answers scroll-state queries. Where you make or match one, add `false`, and `ScrollState::default()` for the state.

<!-- upgrade: none, a compiler finds it -->
