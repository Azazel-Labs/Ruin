Breaking: `Media` and `DisplayList` gain `in_world`, for a page drawn straight into a 3D scene, `ComputedStyle` and
`AnimatedValues` gain `bend`, and `Persp` gains `depth`. Code that names every field of one needs it: `false`, `None` and
`1.0`.

Breaking: `Scene::drawn`, `placement_of`, `holder_eye` and `projection_layers` take `in_world` last. Pass the page's own
`Media::in_world`, or `false`. `Decl`, `AnimatedValue` and `Animatable` gain `Bend`, for `-ruin-bend`, so a `match` on
every one of them needs an arm for it. `Shading` gains `PlainGradients`, which only a page in a 3D scene draws with: draw
it as `Gradients` elsewhere.
