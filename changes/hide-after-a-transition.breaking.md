Breaking: `TransitionProperty` gains `Display` and `Visibility`: code that matches on every one needs an arm for them. `transition: all` now
takes in `visibility`, as in browsers: what turns `hidden` is visible until the end (name the properties you mean to leave it
out). `ComputedStyle` has `own` in place of `font_size_base`, which is a method: `style.font_size_base()`. `AnimatedValues` gains
`shown` and `Styles` gains `leaving`: `Shown::of(style)` and `false` where one is built by its fields.

<!-- upgrade: none, a compiler finds it in code, and in a page only its author knows whether a late hide matters -->
