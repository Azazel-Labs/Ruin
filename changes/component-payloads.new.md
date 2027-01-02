A template can send a value with `emit('equip', item.id)`. HTML listeners read `$event`, Rune closures receive the value, and Rust front ends can use `ComponentLibrary::take_events_with_payload`.
