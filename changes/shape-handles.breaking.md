Breaking: `GizmoInput` gains `from_middle`, and `HandleStyle` and `TransformGizmo` gain `locked`: make the first with
`GizmoInput::new`, and end the others with `..Default::default()`. In C, `RuinGizmoInput` gains `from_middle` at its end, `RuinHandleStyle` gains `locked`
after `hot`, and `RuinTransformGizmo` gains `locked` after `colors`; 0 is what they did before. `RUIN_ABI_VERSION` is 27.

<!-- upgrade: none, a compiler finds it -->
