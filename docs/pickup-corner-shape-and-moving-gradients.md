# Pickup note: moving gradients and `corner-shape`

A note for whoever picks this branch (`claude/project-thread-e1u9bd`) up. Take it out before landing.

## What's here

1. **`background-image` transitions and animates** (G18). Gradients of one kind mix part by part; any other two images
   cross-fade. `mix-blend-mode: plus-lighter` came with it, since a cross-fade of see-through images needs it.
2. **`corner-shape`**, all its longhands and shorthands, and `superellipse()`: backgrounds, borders, shadows, outlines and clips
   follow the cut. Shapes transition and animate.

3. **The rest of a background, masks and border images animate**: `background-position` (each axis), `background-size`,
   `mask-image`, `mask-position`, `mask-size` and `border-image-source`.

All draw on the CPU and the GPU. How they work is in docs/design.md ("Background images move from one to the next" and
"Corner shapes"), what they do for a page in docs/guide.md, and `examples/corner-shapes.html` shows the first two.

## Choices made, each easy to change

- **Gradients go smoothly where browsers don't.** Chrome 159 switches halfway. The CSS Images 4 draft says to mix, and the
  roadmap asked for it.
- **`transition: background` moves the color, the images, their positions and their sizes.** A `background`, `mask` or
  `border-image` shorthand in a keyframe sets the parts that animate, with a warning for the rest.
- **A mask or a border image switches halfway from and to `none`,** where a background fades. A mask that faded in would
  need a value for "masks nothing", which CSS doesn't have; Chrome switches too.
- **Positions and sizes go as Chrome's do**, whose halfway values the tests hold. Lists that only end together past 64
  entries switch.
- **Shaped boxes are drawn as paths,** by code both renderers have, so nothing was added to the records or uploads and round boxes
  cost what they did. The price: a blurred shadow on a shaped box takes a filter layer, and one that animates has its
  commands written again each tick.
- **Opposite corners that would cross** (scoops or notches of 80% and 10%) get the standard's exact radii. Chrome's come out smaller,
  with a gap between them.
- **C ABI:** no struct or function changed, so `RUIN_ABI_VERSION` is as it was. The HLSL has the new blend mode.

## Checked here

- After merging main with 0.219.0: the tests of `ruin` (1,239), `ruin-css` (466), `ruin-layout` (388), `ruin-paint` (296) and the C
  API, the smoke test, and the 6,909 pages of layout conformance, with nothing newly failing.
- The GPU's tests: 176 of 177 pass. `parity::examples_match_the_cpu_reference` fails on `examples/blend.html` (0.119% of its pixels
  off), and does the same on main here, so it looks like Mesa's rounding. With that page left out, every other example matched,
  `corner-shapes.html` among them.
- `corner-shape` beside Chrome 159: 21 boxes in a test (docs/fixtures/superellipse-oracle.html), and 66 by eye and by pixels, 62 of
  them close. The other 4 are the opposite corners above, where Chrome doesn't do what the standard says.
- Live changes and clock ticks of all three draw what a fresh frame draws, on both renderers.

## Not checked

- CI hasn't run on the branch: there's no pull request.
- macOS, Windows, phones, the web build, Unreal, Godot, and a real GPU (these runs used Mesa's software Vulkan).
- Speed: nothing was measured. A page of many shaped boxes with blurred shadows is the one to look at first.

## Next

1. Land it: rebase, let CI run, and take this note out. The features are separate commits, but share `transition.rs`.
2. Draw superellipses in the fill shader, as round corners are, if the paths show up in a profile. Shadows could then be computed
   without a layer as well.
3. Animate `list-style-image`, the one image left. Markers are laid out, so it takes a restyle each time the size moves.
4. Shaped corners for effects and canvases that a host draws, and the `corner` shorthands that set a radius and a shape
   together (no browser has those yet).
