Breaking: a page whose `html` or `body` has a background takes the pointer anywhere on it, so `Response::taken` (`taken` in C and
the engines) is true beside its elements too, though not beside the page. Until now a click on an opaque menu's empty part also
fired the game's gun. For a page that should let those clicks by, take the background off, or put `pointer-events: none` on the
element that has it, `html` or `body`, and `pointer-events: auto` on the page's panels.
<!-- upgrade: none, only the page's author knows whether a click beside its elements is the game's -->
