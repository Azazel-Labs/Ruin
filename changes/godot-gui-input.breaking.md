Breaking: in Godot, a script on a page no longer hears of the mouse in `_gui_input` where the page shows nothing, as that input
goes to what's behind the page. Listen in `_unhandled_input`, or set `takes_input` to `TAKES_EVERYWHERE` and the page has it.
<!-- upgrade: none, only the game knows what it listened for -->
