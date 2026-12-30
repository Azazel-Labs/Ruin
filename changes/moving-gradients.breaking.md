- Breaking: `Animatable` and `AnimatedValue` gain members for backgrounds, masks and border images that animate (`BackgroundImage`, `BackgroundPositionX`, `BackgroundPositionY`, `BackgroundSize`, `MaskImage`, `MaskPosition`, `MaskSize`, `BorderImageSource`; `Images`, `SoleImage`, `Positions`, `Sizes`), and `AnimatedValues` gains the fields they start from, `background_image` among them. A `match` on every one needs an arm for them: a renderer that reads tracks can ignore them, as the display list already has their values.
- Breaking: `GradientKind::Linear` has another field, `keyword`, which says its direction was written as sides (`to left`). Code that makes one adds `keyword: false`.

<!-- upgrade: none, a compiler finds it -->
