**A page in your own winit window takes two calls.** With the feature `winit`, `ruin::winit::WindowInput::input` gives a
page each `WindowEvent`: the mouse, wheel, fingers, touchpad gestures, keys and what they type, and an input method's
text. It says whether the page took it or it's the game's. `WindowInput::show` gives the window the page's cursor and
turns the input method on at the caret. `key_name`, `code_name` and `mouse_button` translate winit's names by
themselves. The feature adds only winit, which Ruin's own window already used.
