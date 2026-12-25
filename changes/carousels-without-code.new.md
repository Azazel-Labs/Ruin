**Carousels, tabs and menus need no code.** `::scroll-button()` gives a scroll container its buttons,
`::scroll-marker` and `scroll-marker-group` its dots or tabs, and `scroll-target-group` lights up the link of what's
scrolled to in a menu, with `:target-current` to style it. They work by mouse, touch, keyboard and gamepad, and screen
readers read them. `scroll-initial-target` starts a scroll container at an item, and
`overflow: hidden` leaves the buttons, markers and snapping alone to scroll one. The new sample
`examples/carousels.html` is a game's season page made this way.
