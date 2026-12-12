# Backdrop animation oracle

Captured with Chrome 158.0.8127.108 on Windows using an isolated headless profile.
The HTML samples paused Web Animations at explicit times and reads `getComputedStyle().backdropFilter`.
Run `node backdrop-animation-browser.mjs` to recapture; `SPRIG_CHROME` overrides the executable path.
The script uses Node's built-in WebSocket client and leaves the isolated profile in the temporary directory.

The TSV has 55 rows: from value, to value, easing, progress and computed value, separated by tabs.
It covers all ten supported filter functions, identity padding, incompatible lists, multiple blurs,
negative and multi-turn hue angles, relative lengths, steps and easing overshoot. The JSON records the
browser version. This is an interpolation oracle, not a browser screenshot or backdrop-root geometry oracle.

The document test renders Sprig's CSS animation and an independent static page using the captured value.
One channel value of rounding is allowed because Chrome limits precision when serializing computed colors
and numbers. Separate tests cover transitions, cancellation, fill, pause, importance, retained/fresh frames,
CPU/GPU agreement, nested filters, clipping, transforms, overlapping backdrops and source-content edits.

The [Filter Effects 2 draft](https://drafts.csswg.org/filter-effects-2/#BackdropFilterProperty) delegates animation
to [Filter Effects 1](https://www.w3.org/TR/filter-effects-1/#animation-of-filters).
