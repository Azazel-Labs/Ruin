An app hears of every click and every key. `EventKind::Clicked` is a click or a tap on any element, with where it was and how
many there were in a row, and `EventKind::Keyboard` is a key going down or up by the web's own names, with the focus anywhere or
nowhere. Templates write them as `on:clicked` and `on:keyboard`, and C has `RUIN_EVENT_CLICKED` and `RUIN_EVENT_KEYBOARD`.

`Document::submits_form` says which form a button or a field sends, and `Document::report_validity` shows the user the first
field that isn't filled in as it asks, as HTML's `reportValidity()` does.
