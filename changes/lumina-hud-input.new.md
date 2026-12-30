**Lumina: a HUD can be clicked, and its buttons can have keys.** While the cursor shows, a page opened as a `Hud` has the mouse where
it shows something, and `<button accesskey="m pad:select">` is pressed with its key or its gamepad button. Several pages share the
player's input, with the one opened last in front. `ERuinPage::Watch` opens a page that keeps none of it, and
`FRuinPage::HasPointer()` tells the game whether a click was for a page.

**Lumina: the setup comes with your first page.** `FirstPage`, in the module it copies, has a small HUD and the C++ that shows it,
and the setup's README says how your own game opens it.
