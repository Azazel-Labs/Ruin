# HDR and glow

How Ruin draws colors brighter than white, what works, what nobody has tried yet, and what comes next. It's milestone
G23 of [design.md](design.md#optional-hdr-and-emissive-bloom), and a prototype: the parts below work and are tested,
on a real GPU too, but nobody has looked at it on an HDR display. **It's parked on the branch `dev/hdr-glow` until someone
can:** the glow and the tone curve have to be tuned by eye.

To see it: `ruin render examples/glow.html --hdr -o glow.png`, against the same without `--hdr`, or
`ruin view examples/glow.html --hdr`, which prints what it found the display to show. **That window is the thing to try
first on an HDR display.** With the display's HDR off, or on a system that doesn't say, it has the glow alone. The
playground has the sample too: `?hdr#glow.html` after its address, `?hdr=glow` for the glow alone on any screen, and
`?hdr=screen` for the HDR canvas on any.

## In a page

A color of `color()` may be brighter than white, whose channels are 1:

```css
.lamp { background: color(srgb-linear 4 2 0.5) }        /* 4 times white's red, twice its green */
.pq   { color: color(rec2100-pq 0.7 0.7 0.7) }          /* 621 cd/m², where white is 203 */
.sign { --glow: color(from var(--accent) srgb-linear calc(r * 4) calc(g * 4) calc(b * 4)); color: var(--glow) }

@media (dynamic-range: high) { :root { --lit: 4 } }     /* only where it shows */
```

A picture may be brighter than white too: a PNG whose colors are BT.2100's PQ or HLG (its cICP chunk says so), a DDS or
KTX2 of half or full floats or of BC6H blocks, which are linear light, or `Image::from_light`, an app's own. It's drawn as it is, and glows
like a color.

There's no glow property: what's past white where it shows is what glows. So a lamp that's covered, clipped away or
faded out gives no light, with nothing to keep in step, and the same page is right on an HDR display, which needs less
glow or none.

An ordinary renderer clips such a color to white, channel by channel as browsers do, which moves its hue: orange at
four times its light is yellow. Say what else to draw with `dynamic-range`, as the sample does.

## In an app

| The app has | It uses |
|---|---|
| An ordinary window or target | Nothing: `Renderer::new`, as before |
| One of Ruin's windows | `Options::hdr`, off at first |
| An SDR display, and wants the glow | `Renderer::hdr(device, HdrOutput::PAGE_FORMAT, Blend::Srgb)` and an `HdrOutput` |
| An HDR display | The same, with `HdrOutput::set_display` saying what the display takes and its headroom |
| A page in a browser | The same, with a `Rgba16Float` canvas in wgpu's `ExtendedSrgb` where the browser's own `dynamic-range` is high (`crates/ruin-web` does this) |
| C or C# | `ruin_core_set_keeps_light`, `ruin_core_lights` in a texture, the HDR shaders (`ruin_shader_wgsl_hdr`, or the HLSL with `RUIN_HDR` defined as 1), and `ruin_document_set_high_dynamic_range`. The bloom is the engine's own |
| An engine that blooms and tone maps its scene | `Renderer::hdr(device, format, Blend::Linear)` into the scene's float target, and no `HdrOutput` |

`MediaScreen::high_dynamic_range` answers `dynamic-range: high`. The app sets it, but for one of Ruin's windows.

## How it works

- **A palette, not wider records.** Every record keeps its 32-bit color. An HDR renderer puts the few colors past white
  in a small float texture, and the record names one by an alpha of 1/255, which no color there is packed with. An
  ordinary renderer has no palette, texture or binding.
- **The page is drawn in extended sRGB,** premultiplied, in `Rgba16Float`: up to white it's what 8 bits hold, so every
  blend, antialiased edge and filter looks the same, and past white it goes on along the curve. `Blend::Linear` draws
  linear light instead, for an engine.
- **The shader is the ordinary one's text,** with `HDR` true and `lights.wgsl` after it, put together when an HDR
  renderer is made. In the ordinary shader `HDR` is a false constant, whose branches compile to nothing.
- **A picture brighter than white** keeps its pixels as half floats: premultiplied and sRGB-encoded as an ordinary
  one's 8 bits are, on past 1. An HDR renderer gives it a float texture, never a place in the 8-bit atlas, and the shader
  reads it as it reads any other. Any other renderer gets 8 bits, clipped to white and made when it asks. A file that says
  it's HDR but has nothing past white becomes an ordinary picture as it's read. BC6H stays blocks on a GPU that reads
  them, whichever renderer it is, at a byte a pixel.
- **Blend modes** keep light where CSS's math has a meaning for it: `multiply`, `darken`, `lighten` and `difference`
  work past white as they do below, and the rest mix colors clipped to white, then give the result the brighter one's
  light. `screen` and the others that lighten were made for 0 to 1, and past it would turn brightness around.
- **An effect's shapes** say how many times past white they are in a word the instance had to spare, up to 128.
- **Transitions** through a color past white are worked out on the CPU each frame, into the palette: their records hold
  still. Every other transition runs on the GPU as before.
- **The output** (`ruin::render::hdr`, a list of passes that any backend can replay) takes what's past white, halves it
  a few times, adds it back doubled, fits the result to the display's headroom, and encodes it. Up to white nothing
  changes. Light past what the display shows eases off, and some goes to white, as a lamp's core looks. The bloom is
  weaker the more headroom there is. A page with nothing past white takes one pass and no bloom textures.

## What it costs a page that doesn't use it

Nothing that could be measured. When this was written, each of the 74 other examples was drawn by main's `ruin` and this one: the images are
the same to the byte on the CPU and on the GPU, and so are the passes, draws, instances and fragments, but in
`combat-text.html`, whose numbers are random and differ from run to run. A
display list's border has one pointer more in it, within the size a command had. CPU and GPU time weren't measured:
that takes CI's bench.

## What's tested

On an NVIDIA RTX 2080 Ti and on the CPU standing in for a GPU (lavapipe), in `crates/ruin/tests/gpu/hdr.rs`, reading back floats: an ordinary page
is the same through the HDR renderer; every kind of drawing, blend mode and effect keeps its light, and so does an
engine's float texture and a picture, at any mip level; a frame patched, spliced or moved by the clock is what a fresh
one is; light blooms only where it shows; and each encoding (sRGB, extended sRGB, scRGB, PQ) puts white and what's past it where it should be. The window
has been open on a virtual screen (Xvfb), with the glow alone; how it reads what Windows and macOS say of a display has a
test of its own.

A PNG's colors are checked against what `color()` makes of the same numbers, and BC6H's to the bit, in each of its modes,
against bcdec, another decoder.

The playground has drawn the sample in headless Chrome on SwiftShader each way, its frames read back from the canvas
(`node scripts/web-draws.mjs --software --query hdr=screen glow.html`): that says the browser takes the float canvas and
what's in it, not how a screen shows it. The C API's palette has a test in `ruin-capi`. Its HLSL with `RUIN_HDR` compiles
with glslang; CI's `hlsl` job is set to compile it with dxc too, and hasn't yet.

The rest of the GPU suite passes there too.

## What needs a real machine

- **An HDR display.** Whether the window gets one at all: it takes an scRGB surface (`Rgba16Float`, linear) when the
  system says there's room past white. Whether white matches the desktop's white beside it, whether the glow should be weaker than
  1 / headroom, and whether the ease toward the display's peak looks right. The numbers are tested; the look isn't.
- **Times on a real GPU.** The bloom's at 4K, the time an HDR renderer takes to compile its shader (it has no
  precompiled one), and that the ordinary shader's time hasn't moved.
- **Windows' and macOS' own numbers.** `Surface::display_hdr_info` in wgpu 31 had no answer on the Linux machine this was written on. On macOS it
  answers on the main thread alone, so the headroom is read as the window opens and not followed after.

## What doesn't work yet

- 3D views, tinted images (`image-tint`) and Lottie clip to white. For an icon that glows, use it as a `mask` over a box
  with a lit `background` instead of tinting it. Filters keep light but never make any: `brightness(4)` of a white box is
  white.
- Gain-map JPEGs, AVIF and JPEG XL aren't read as HDR, nor the kind of BC6H with colors below 0. A PNG's cICP is used
  for PQ and HLG alone: one that says Display P3 or BT.2020 with an ordinary curve is still read as sRGB. A captured
  frame keeps its pictures in 8 bits.
- An HDR picture isn't tone mapped for an ordinary renderer: what's past white is clipped by channel, as colors are, so a
  photograph loses its highlights. A browser eases them off.
- The CPU renderer, a terminal and e-paper draw SDR.
- A window on Linux glows but never goes past white, as wgpu can't ask the display there. A see-through window with
  `Options::hdr` hasn't been tried, and one whose GPU is lost while it's open says `dynamic-range: high` while the CPU
  draws it.
- A browser doesn't say how bright its screen gets, so the playground takes 4 times white for granted. It asks as it
  starts: move it to another screen, and it has to be loaded again.
- The engine integrations (Bevy, Unity, Unreal, Godot and the rest) don't ask for it yet.

## What's next, in order

1. **On an HDR display:** `ruin view examples/glow.html --hdr`, and tune `Bloom` and the tone curve by eye. On an SDR
   display the curve turns the star's orange pink, as it takes bright colors toward white: that's the thing to tune first.
2. **The playground with `?hdr` on the same display,** in Chrome and Safari, beside the window: they should match.
3. **The engines.** One that draws a page into its scene before its own bloom needs only the `Blend::Linear` renderer, or
   its shaders, into the scene's float target. The Bevy plugin draws pages after the camera's post-processing, so there
   it's a choice: draw pages with light before Bevy's bloom, which then blooms and tone maps the whole page, or keep them
   where they are, with a bloom of their own from `HdrOutput`'s passes. The first looks best in a world, the second on a
   HUD, so it's likely a setting of the page's.
4. **Pictures:** gain-map JPEGs, which phones take, and a gentler way down to SDR than clipping.
5. **`dynamic-range-limit` and `hdr-color()`:** both depend on the display's headroom, so the palette is where to
   apply them: each entry limited as it's written. A picture would need its limit in the shader, or its 8-bit self for
   `standard`. `:root { dynamic-range-limit: standard }` would be a page's own switch.
6. **Tints and 3D views past white,** and a precompiled HDR shader for Direct3D 12.

## Choices made on the way, all easy to change

- No property of Ruin's own for emission; the plan in design.md had an emissive buffer beside the color.
- 1 is SDR white, and `rec2100-*` puts it at 203 cd/m² (BT.2408), as the CSS Color HDR draft does.
- Colors go up to 128 times white, which is past PQ's 10,000 cd/m².
- Past white is clipped by channel in an ordinary renderer, where it was gamut mapped before (to white, mostly).
- The bloom is one shape: a strength and a radius, 1 and 64 px.
