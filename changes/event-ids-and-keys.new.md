- An event says which modifier keys were held when it happened, for a Ctrl or Shift click read once the keys may be up
  again: `Event::mods` in Rust, `RuinEvent.mods` in C.
- A C event has the `id` of the element it happened in, so `ruin_str_is(e.id, "buy")` says which button was pressed, even
  for a press on the picture in it.
