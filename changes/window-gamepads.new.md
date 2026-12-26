**Ruin's own window reads gamepads.** Plug one in and the d-pad and sticks move through the page, on Windows, macOS and
Linux, for up to eight players. An app hears what the page didn't take, with `AppInput::PadButton`, `frame.is_pad_down`
and `frame.pad_axis`. `Options::gamepads` makes them all one player's, or turns them off. In an engine nothing changes:
the engine reads them.

<!-- allow: dependencies -->
