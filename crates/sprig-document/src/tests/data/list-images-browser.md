# Image marker browser oracle

Captured with Chrome 158.0.8127.108 on Windows, 12 December 2026, at device scale 1.
The fixture uses the checked-in Ahem font. `marker.png` is a solid RGBA 12x18 image;
`tall.png` is 10x48. Both were embedded as PNG data URLs for capture. The missing URL
was an invalid PNG data URL. Font and image decoding completed before measurement.
`list-images-boxes.tsv` records principal boxes; `list-images-markers.tsv` records the
last DOMSnapshot layout bounds for each marker (the image or text bounds).

Chrome retains legacy image marker behavior. At 20px it uses a 7px image gap and
an 8px square for a gradient without intrinsic dimensions. Sprig follows the
[CSS Lists editor draft](https://drafts.csswg.org/css-lists-3/#image-markers): the
marker contains an inline image and U+0020, with a 1em default object size.
With Ahem this means a 20px gap and a 20px gradient. These are documented differences,
not normalized browser passes. Image natural dimensions and short-image baseline
placement agree. The tests compare principal geometry before the tall marker and
those baselines, and separately assert the draft sizing and separator geometry.

Outside markers do not increase Sprig's principal line height. Chrome's tall image
increases it from 30 to 57px; later rows therefore differ by 27px. Outside marker
placement and its influence on principal height are explicitly undefined by the
draft. Sprig aligns the image bottom to the existing first baseline, allowing it to
extend above the item. Inside images participate in ordinary line layout.
