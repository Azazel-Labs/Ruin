Give a component named slots with `<slot name="title">` and fill them with `slot="title"`. A button can
call `emit('equip')` for the caller to handle with `on:equip`. Inputs and slot content keep the caller's
loop variables, and a slot can contain another instance of the same component.
