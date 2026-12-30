Breaking: `ComputedStyle::font_feature_settings` moved: read `style.font_details().features`. `FontStyle` has `Oblique`,
with its angle, so a `match` on it needs an arm for that, or a `_`, and it's no longer `Eq`. In `FontFaceRule`, `style`
takes the place of `italic`, `width` and `variations` are new, and `weight` is `None` when a rule doesn't give one. `Decl`
has `FontDetail`, which a `match` on every one of them needs an arm for.

<!-- upgrade: none, a compiler finds it -->
