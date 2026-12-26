**Pages in an Unreal level**: `URuinPanelComponent` is a page on a panel in the world, flat or curved, drawn as a hologram
that glows, has scan lines and is hidden by what's in front of it. `URuinPointerComponent` points at it with the mouse, the
middle of the screen or any ray, and it takes a gamepad.

In Unreal, a game gives a page its values by name and hears what's pressed, as in [values in markup](docs/binding.md):
`SetNumber`, `SetText`, `SetList` for an array of any `USTRUCT`, and `SetHandler`.

An Unreal view takes a gamepad: the d-pad and left stick move the focus, the right stick scrolls, and the bottom button
presses. `FocusElement` moves the focus from the game, and `GetElementRect` says where an element is.
An image named by a value or a change of the game's loads too, not only those the file names.
