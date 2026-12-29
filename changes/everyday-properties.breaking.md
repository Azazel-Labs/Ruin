Breaking: `Size` has a `Size::TwoRows`, the height of a `<textarea>` that's given none, `ComputedStyle` a `will_change`,
a `scrollbar_gutter` and a `field_fits`, and `Decl` a declaration for each. A `match` on `Size` or `Decl` needs arms for
them, or a `_`: `TwoRows` is `Size::TWO_ROWS`, or `auto` where `field_fits` is set.

Breaking: an element with a `perspective`, or `transform-style: preserve-3d`, holds the absolute and fixed boxes in it, as the
standard says. A page whose `body` has a `perspective` and whose parts are absolute needs `height: 100vh` on its `body`: without
it the body is only as high as what's in its flow, and `inset: 0` or `bottom: 0` are measured from that.

<!-- upgrade: about page property perspective: the absolute and fixed boxes in an element with a `perspective` are placed in it now, not in the window: give this one `height: 100vh` if it holds any -->
