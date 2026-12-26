Breaking: `Animatable` and `AnimatedValue` gain `ClipPath`, and `AnimatedValues` gains `clip_path`. A `match` on every one
needs an arm for it: a renderer that reads tracks can ignore it, as the display list's clip already has its value.
