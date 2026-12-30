Breaking: `ClipPathValue` gains `Clipped`, for an element with the older `clip: rect()`. It holds the four edges and the
`clip-path` beside them. A `match` on it needs an arm: `ClipPathValue::path` gives the `clip-path` alone, as before.

<!-- upgrade: none, a compiler finds it -->
