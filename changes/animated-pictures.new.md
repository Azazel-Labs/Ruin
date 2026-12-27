**Animated GIFs, WebPs and PNGs play**, in an `img`, a background, a border image or a list marker. They keep their
files' timing and number of plays, and stand still while they're out of view. A page with nothing else to draw rests
between their frames.

`Document::next_frame_at` says when a page next changes by itself, so an app can sleep until then: `ruin_document_next_frame_at`
in C, `NextFrameAt` in C#, and `next_frame_at` in Lua and Python.

`ruin::test::PAGES` has a page with a GIF, whose steps move the clock: a renderer compared on them draws at the
document's own time (`Document::time`).
