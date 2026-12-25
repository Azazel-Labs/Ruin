# Pickup note: text around shapes

A note for whoever picks this branch (`claude/project-thread-noi2ie`) up. Take it out before landing.

## What's here

1. **`shape-outside`, `shape-margin` and `shape-image-threshold`**: lines go around a float's circle, ellipse, polygon, path,
   rounded box, gradient or image (a PNG or an SVG file).
2. **`shape()`, `xywh()` and `rect()`**, there and in `clip-path` and `offset-path`. `shape()` transitions and animates, into a
   `path()` as well.

How it works is in docs/design.md ("Lines beside a float's shape"), what's left out in its Status section ("Float shapes"),
what it does for a page in docs/guide.md, and `examples/shapes.html` shows it.

## Choices made, each easy to change

- **Strips, not a question for each line.** Glyphux's paragraphs take a list of bands beside them, so a shape is handed over
  as strips of up to a pixel, in step with the lines. Lines of one height come out exact. A line taller than the others may
  count up to a pixel more of the shape. No change to Glyphux was needed.
- **The standard, where Chrome isn't it.** `padding-box`, `content-box` and `margin-box` corners, the margin below a path,
  an image stretched over a box of another size (Firefox does that too; Chrome and Safari keep the image's own size,
  but on an `img`), and the line that a float after some text is met in, which Chrome runs over the shape. The test has
  these eleven cases by hand (`by_the_standard`).
- **`xywh()` and `rect()` become `inset()`** as they're read, which is what they compute to. Nothing after the parser knows
  them.
- **`BasicShape` gained `Shape` and `Decl` gained `FloatShape`,** which breaks code that matches on all of either: there's a
  `breaking` note. The C API didn't change.
- **An image's opaque pixels are found by drawing it** with the CPU renderer when the float's content box changes size.
  A float that grows every frame, with an image for a shape, draws it every frame. `circle()` and `polygon()` cost far less.

## Checked here

- 92 floats beside Chrome 159's (docs/fixtures/shape-outside-oracle.html), line by line, and 38 pairs of clip paths halfway
  through a transition. `examples/shapes.html` breaks its lines where Chrome does.
- The tests of `ruin` (1,226), `ruin-css` (458), `ruin-layout` (391) and `ruin-paint` (289), the smoke test with two new tiles, the
  layout conformance pages, and the compatibility report's. Clippy adds no warnings.
- The GPU's tests on Mesa's software Vulkan: 173 of 174 pass. `parity::examples_match_the_cpu_reference` stops at
  `examples/blend.html` (0.119% of its pixels off), as the `corner-shape` branch's note says it does on main. With that page left
  out, every other example matches, `shapes.html` among them.

## Not checked

- CI hasn't run on the branch: no pull request, so as to stay out of the way of the release.
- The web platform tests for CSS Shapes: they aren't among the conformance pages. They're the best next check.
- Speed: nothing was measured. The page to look at first is a long text beside a tall shape, where there's a strip for
  about each pixel (at most 4,096 for a float).
- macOS, Windows, phones, the web build and a real GPU (these runs used Mesa's software Vulkan).

## Next

1. Land it: rebase, let CI run, and take this note out. The branch with `corner-shape` (`claude/project-thread-e1u9bd`)
   changes `clip.rs`, `decor.rs` and `computed.rs` in ruin-paint and ruin-css too: small conflicts. Its corners aren't in
   `margin-box` and the other boxes' shapes yet, which stay round.
2. Transition and animate `shape-outside`, `shape-margin` and `shape-image-threshold`. The mixing is there, as `clip-path`
   uses it. What's missing is a layout track for it, as `width` has.
3. `object-fit` and `object-position` for the shape of an `img`, as Chrome has them.
4. The rest of G14: `float: inline-start | inline-end`. Then shapes in vertical writing modes.
5. `border-shape`, which most of `shape()` is there for once `corner-shape` lands.
