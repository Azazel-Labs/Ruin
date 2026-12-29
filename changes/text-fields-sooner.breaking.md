Breaking: `DisplayList` and `Media` gain `text_fields`, which text is drawn from distance fields. A `DisplayList` written out in full needs it: `TextFields::default()` is what a page has. `Xf` gains `motion` and `keeps_pixels`: make one with `Xf::new`. `Xf::draws_from_fields` takes the list's text fields, and `cpu::field_corner` takes the place of the letter's origin, which a renderer of your own that draws text as Ruin does gets from `cpu::field_at`.

<!-- upgrade: none, a compiler finds it -->
