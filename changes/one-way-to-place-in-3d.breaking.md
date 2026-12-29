Breaking: a model drawn in a 3D view is placed by the same `Transform` as a node of a scene:
`draw.model(&house).placed(Transform::default().rotate([0.0, 1.0, 0.0], 30.0).at([4.0, 0.0, 0.0]))`. `Placement` was a second type for the
same thing. Its opacity is now said beside it, with `.fade(0.5)`.

<!-- upgrade: none, a compiler finds it -->
