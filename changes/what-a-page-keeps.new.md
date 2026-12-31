**A page can be a window over your game, or only watch.** `Document::set_takes` says what a page keeps from what's behind it:
the pointer where it shows something (`Takes::Shown`, as until now), anywhere on it, as a window does (`Takes::Everywhere`), or
nothing, for a panel over the whole screen that sees the input and leaves it to the game (`Takes::Nothing`). `Document::covers`
tells ahead whether a click there would be the page's. In C they're `ruin_document_set_takes` and `ruin_document_covers`.

**A button can have a key.** `<button accesskey="m pad:select">Map</button>` is pressed with M and with a gamepad's Select,
wherever the focus is. It's HTML's attribute, with a gamepad's buttons (`pad:select`) and the keys that type nothing
(`pad:key/Tab`) besides. `Document::access_key`, and `ruin_document_access_key` in C, ask a page that hasn't the keyboard, so a HUD
made of several pages hears its keys as one.
