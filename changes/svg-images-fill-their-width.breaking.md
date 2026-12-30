Breaking: an `<img>` of an SVG file with a `viewBox` and no `width` or `height` is as wide as the room it's in, as CSS has it, and not fitted in 300 by 150: give it a `width` for a size of its own. In Rust, `Picture` has `natural`, what the file says of its size, in place of `sized` and `proportional`. `Styles::natural_sizes` holds a `NaturalSize` for each image and no longer a pair: `insert(img, NaturalSize::of(width, height))`.

<!-- upgrade: none, only a page's author knows how wide such an image was meant to be -->
