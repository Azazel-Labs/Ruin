**Unity: clicks on a page stop there.** A button of Unity's own UI behind a page isn't pressed with it anymore, and
`EventSystem.current.IsPointerOverGameObject()` is true over a page. `takesInput` has a page keep every click, as a window does, or
none. Pages over one another share the player's input, so the one in front has the click.

**Unity: your first page is there when the setup is done.** Open its scene, press Play, and change the HTML while the game runs. An
overlay with no page to show says what to do about it.
