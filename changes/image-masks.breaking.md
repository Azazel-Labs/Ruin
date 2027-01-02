- Breaking: `mask: url(#id)` that names no `mask` element hides the box, as the standard says, where it was drawn whole. An svg's
  shape is still drawn.
- Breaking: in Rust, `ComputedStyle::mask` is now `ComputedStyle::mask_image`, a list of `MaskImage`s, which take the place of
  `MaskValue`. `ComputedStyle::mask_layer` takes the layer's index and returns a `MaskLayer` rather than a reference.
- Breaking: `Decl::Mask` is now `Decl::MaskImage`, and `Decl::MaskPosition`, `Decl::MaskSize`, `Decl::MaskRepeat`, `Decl::MaskOrigin`, `Decl::MaskClip`,
  `Decl::MaskMode` and `Decl::MaskComposite` each hold a list with a value for each layer. In transitions, `SoleImage::Mask` is `SoleImage::Masks`, and
  `AnimatedValues::mask` and `AnimatedValues::mask_layer` are `mask_image` and `mask_layers`.
<!-- upgrade: none, a compiler finds the names, and which mask was meant only its author knows -->
