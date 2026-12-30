**Lumina: a HUD can be clicked, and its buttons can have keys.** While the cursor shows, a page opened as a `Hud` has the mouse where
it shows something, and `<button accesskey="m pad:select">` is pressed with its key or its gamepad button. Several pages share the
player's input, with the one opened last in front. `ERuinPage::Watch` opens a page that keeps none of it, and
`FRuinPage::HasPointer()` tells the game whether a click was for a page.
