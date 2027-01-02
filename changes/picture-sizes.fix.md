- `height: auto` and any other size in CSS win over an `img`'s `width` and `height` attributes, so
  `img { max-width: 100%; height: auto }` does what it does on the web.
- A `canvas` and an `svg` in the page keep their shape under `max-width` and the other limits, as an image does, and so
  does any picture in a flexbox whose `box-sizing` is `border-box`.
