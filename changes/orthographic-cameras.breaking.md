Breaking: `Camera` gains the field `height`, and `RuinCamera` in C gains one too. Code that writes out every field needs it: `None`
in Rust, 0 in C, for the perspective camera it was. `Camera::look_at` and `Camera::orbit` are as before.

For a renderer of your own: `Frame3d` gains the field `range`, how deep an orthographic camera sees, and 0 for a perspective one.

<!-- upgrade: none, a compiler finds it -->
