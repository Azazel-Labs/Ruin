**3D views can be orthographic.** `Camera::orthographic(height)` draws what's far as big as what's near, for a level editor's top,
front and side views, with shapes, picking, gizmos, fitting and a game's depth working through it as through any camera. In a
scene file it's `<camera height="20">`, and in C `RuinCamera::height`.
