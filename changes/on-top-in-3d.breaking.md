Breaking: `Shape3d` gains the field `on_top`, and can gain more without breaking again: it can't be built with a literal outside
Ruin any more. Record shapes with `View3d::record` or `View3d::add` and take them with `into_shapes`.

For a renderer of your own: `Pieces::new` takes an iterator of shapes, where it took a slice. Give it `shapes.iter()`.

<!-- upgrade: none, a compiler finds it -->
