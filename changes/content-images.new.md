**`content` takes images.** `content: url(coin.png) " 250"` puts one on the line with a `::before`'s or `::after`'s text, and gradients
and `image-set()` work too.
- An image alone is what the box is: `width`, `height` and `object-fit` size it as they do an `img`.
- On an element, `content: url(logo.svg)` shows the image in the place of what the element holds.
- A screen reader says what comes after a `/`: `content: url(logo.svg) / "Acme"`.
