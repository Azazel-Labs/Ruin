# Lists

Ruin numbers and marks lists as CSS Lists says: `display: list-item`, the `::marker` pseudo-element,
`list-style-type`, `list-style-position`, `list-style-image` and the `list-style` shorthand. See
[the example](../examples/lists.html).

## Numbering

List items count with the implicit `list-item` counter, by the same rules as [your own counters](counters.md), and
their markers take the same counter styles: predefined names, `@counter-style` rules, `symbols()` and a literal
string. HTML's `start` and `reversed` on `ol`, `value` on `li`, and `type` on `ol`, `ul` and `li` work, and a style
sheet's rules win over them.

A `counter-increment` that names `list-item` replaces the implicit increment. `counter-increment: none`, or hiding only
the marker, doesn't stop the numbering.

## Markers

An `inside` marker comes before `::before` in the item's text. An `outside` marker sits outside the item's padding box,
on the baseline of its first line. An empty item keeps the height of a line. Markers aren't among the element's
children, so selectors and edits don't count them. A click on an outside marker goes to its list item.

`::marker` takes text properties. Those of a box (`opacity`, `transform`, backgrounds, borders, box shadows and filters)
don't apply to it. Its text properties animate, and the animation's events name the list item and `::marker`.

A `::before` or `::after` with `display: list-item` has a marker of its own: `::before::marker` and `::after::marker`.
`::marker` alone selects only the markers of elements. In such a marker `attr()` reads the element. Animation events
name them `BeforeMarker` and `AfterMarker` in Rust, `RUIN_PSEUDO_BEFORE_MARKER` and `RUIN_PSEUDO_AFTER_MARKER` in C.

## Image markers

`list-style-image` takes a URL or a gradient. A picture has its natural size, and one that's missing leaves the marker to
`list-style-type`. A gradient is 1em square. A space follows the image. `content` on `::marker` overrides it.

## Differences from Chrome

These were captured from Chrome 158:

- Its gradient markers are smaller, and a fixed gap follows an image instead of a space.
- A tall outside marker makes the item's first line taller there. It doesn't in Ruin; the draft leaves it undefined.
- It gives generated list items and their markers other counter values. Ruin's follow the draft's tree order.

The captures: [image markers](../crates/ruin/src/document/tests/data/list-images-browser.md) and
[nested markers](../crates/ruin/src/document/tests/data/nested-lists-browser.md).

Standards: [CSS Lists](https://www.w3.org/TR/css-lists-3/) and
[HTML list rendering](https://html.spec.whatwg.org/multipage/rendering.html#lists).
