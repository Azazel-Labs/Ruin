**Show a live page in OBS, a browser or another program.** `ruin view page.html --cast` prints an address to add to OBS as
a browser source: the page is there as it runs, sharp at any size and transparent where it is. In an app it's
`ruin::cast::Host`, a line a frame (feature `cast`). Only the page's changes go over, and `data-cast="none"` keeps an
element to the player. The same stream feeds a Twitch extension or another Ruin over your own network, with clicks and
typing coming back if you let them ([guide](docs/cast.md)).
