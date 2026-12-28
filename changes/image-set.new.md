`image-set()` gives a background, a border image or a list marker a picture for each density of screen, sharp on a phone
and small on an old monitor: `background-image: image-set("logo.png" 1x, "logo-2x.png" 2x)`. The picture changes as a
window moves to another screen and stays the same size. An option can say its `type("image/webp")`, and those of a type
that Ruin doesn't read are left out.
