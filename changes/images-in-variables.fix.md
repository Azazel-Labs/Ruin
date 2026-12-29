An image named through a custom property loads with the page's others: `--art: url(card.png)` shown by
`background-image: var(--art)`, in a style sheet or a `style` attribute, was never read from its file, so nothing was
drawn and nothing said why. One that an `@function` or an `@property` rule names loads too. So do pictures in `mask` and
`content`, which are new: an icon with `mask: var(--icon)` is drawn.
