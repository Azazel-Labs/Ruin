# Ruin on small devices

What the examples for devices with no room for the whole of Ruin share. The page is still HTML and CSS. Ruin itself reads
it and works out its styles, but on the computer that builds the program, and the device gets tables, a layout and a
painter: about 66 KB in all on the [Playdate](../playdate/README.md).

| | |
|---|---|
| [`bake`](bake/src/lib.rs), `ruin-small-bake` | The page compiler, for a program's `build.rs`. `compile(html, width, height, format)` gives the page as Rust, with its colors in the screen's own `Format`, and pictures of only the letters it uses. `picture` is Ruin's own picture of it, to compare with. |
| [`core`](core/src/lib.rs), `ruin-small` | `Page`: lays the page out with Ruin's own flexbox layout, again only where something changed, and keeps the focus, the second classes and the list that scrolls. `no_std`, with an allocator. `ruin_small::epaper` is `ruin::epaper`. Turn on `single-core` for a chip without atomics that swap, such as the Game Boy Advance's or the ESP32-C3's. |
| [`std`](std/src/lib.rs), `ruin-small-std` | What the layout code uses of Rust's `std`, for the two above. |

A device adds its painter, which draws `Page`'s boxes and letters on its kind of screen, its input, and what the page
does. Each is a workspace of its own, with its chip's settings, that uses these by path. There's no `unsafe` code in
them: a crate that wraps the device's own API does that part.

## A page

- Flexbox in whole pixels: rows and columns, `gap`, `padding`, `margin`, `flex-grow`, `flex-shrink`, `align-items` and
  `justify-content`.
- Borders in one color, one radius for all corners, plain colors, and text in Ruin's built-in font, kerned. Small letters on
  a screen with many colors are drawn at each quarter of a pixel, so that they're evenly spaced; others go on whole pixels.
- The element with the id `list` scrolls. Elements with a `tabindex` can have the focus, with `:focus` styles.
- `data-alt` is a second set of classes an element can switch to: a switch that's on, say.
- `data-also` lists the letters an element may show later, for text that changes.
- With `Format::Paper`, for electronic paper ([asleep](../epaper/README.md) or [moving](../papers3/README.md)), an `img` with a size and a `src`, drawn ahead of time in
  black and white. `data-also` lists the other pictures it may show.
- Up to 254 elements and pieces of text, and as many different styles.

Layout beyond that stops the build. What only the painter lacks, such as pictures elsewhere, shadows and animations, is left out.
