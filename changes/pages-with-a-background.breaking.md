Breaking: a page whose `html` or `body` has a background takes the pointer all over it, so `Response::taken` (`taken` in C and
the engines) is true beside its elements too. Until now a click on an opaque menu's empty part also fired the game's gun. For a
page that should let those clicks by, take the background off, or put `pointer-events: none` on `body` and
`pointer-events: auto` on its panels.
<!-- upgrade: none, only the page's author knows whether a click beside its elements is the game's -->
