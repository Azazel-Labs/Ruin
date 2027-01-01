SVG transforms now use the pivot set by `transform-origin` on a shape or group, including bare coordinates
in user units. CSS can override that pivot. Absolute lengths such as `cm` and `pt` size shapes consistently
with their pivot.
