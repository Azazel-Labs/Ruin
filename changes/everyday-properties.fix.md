`perspective` and `transform-style: preserve-3d` hold the absolute and fixed boxes in them, as `transform` does. A box
that comes to hold fixed boxes, as when it gets a `filter`, has them laid out again where it was faded already.
`grid-auto-flow: dense column` is read as `column dense` is, and `grid-template` refuses named areas with `/ none`, which
isn't CSS.

A grid with nothing in it is as big as the rows and columns it's given, so a list doesn't jump when its first item comes.

Text beside an inline block sits on the bottom edge of the block's last box when that one hides or scrolls its overflow.
