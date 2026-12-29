- Breaking: `Timelines` gains the field `events`, the event triggers an element names, and `Decl` the variants
  `EventTriggerName` and `EventTriggerSource`. Where you write a `Timelines` out, add `EventTriggers::default()`, and
  where you match on a `Decl`, an arm for them, or `_`.

<!-- upgrade: none, a compiler finds it -->
