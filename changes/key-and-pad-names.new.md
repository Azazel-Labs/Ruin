**Gamepads and keys have names in C.** `ruin_document_pad_button` takes `RUIN_PAD_BUTTON_SOUTH` and the rest, and
`ruin_document_pad_axis` takes `RUIN_PAD_AXIS_LEFT_X` and the rest, with the same numbers as before; C# and Lua have them
too. The docs now say that a stick's y is positive down, so an engine with up positive sends `-y`. `ruin_key_code_glfw`,
`ruin_key_code_sdl` and `ruin_key_code_win32` say where a key is (`"KeyC"`), which Ctrl+C needs on a layout whose letters
aren't Latin. A key sent by a name no key has, such as `"enter"` or `"Return"`, is now one of the page's problems
(`unknown-key`), with the right name.
