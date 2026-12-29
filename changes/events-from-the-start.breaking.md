- Breaking: a page keeps its events from the start, so `Document::events`, `Document::animation_events` and
  `Document::transition_events`, and `ruin_document_event` and the rest in C, have them without
  `set_event_log(true)`. A call that turns the log on does nothing now and can go; in C it answers `RUIN_UNCHANGED`. An
  animation or transition that starts with the page's first update reports its start. `set_event_log(false)` keeps none,
  on a page whose events nobody reads.
  `Document::is_animating` counts an animation that an `!important` style hides, as it has events to come.

<!-- upgrade: none, the call that isn't needed does no harm -->
