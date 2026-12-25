# HDR and glow

How Ruin draws colors brighter than white, what works, what nobody has tried yet, and what comes next. It's milestone
G23 of [design.md](design.md#optional-hdr-and-emissive-bloom), and a prototype: the parts below work and are tested,
but nothing here has run on an HDR display or a real GPU.

To see it: `ruin render examples/glow.html --hdr -o glow.png`, against the same without `--hdr`, or
`ruin view examples/glow.html --hdr`, which prints what it found the display to show. **That window is the thing to try
first on an HDR display.** With the display's HDR off, or on a system that doesn't say, it has the glow alone.

## In a page

A color of `color()` may be brighter than white, whose channels are 1:

```css
.lamp { background: color(srgb-linear 4 2 0.5) }        /* 4 times white's red, twice its green */
.pq   { color: color(rec2100-pq 0.7 0.7 0.7) }          /* 621 cd/m², where white is 203 */
.sign { --glow: color(from var(--accent) srgb-linear calc(r * 4) calc(g * 4) calc(b * 4)); color: var(--glow) }

@media (dynamic-range: high) { :root { --lit: 4 } }     /* only where it shows */
```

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
- **Transitions** through a color past white are worked out on the CPU each frame, into the palette: their records hold
  still. Every other transition runs on the GPU as before.
- **The output** (`ruin::render::hdr`, a list of passes that any backend can replay) takes what's past white, halves it
  a few times, adds it back doubled, fits the result to the display's headroom, and encodes it. Up to white nothing
  changes. Light past what the display shows eases off, and some goes to white, as a lamp's core looks. The bloom is
  weaker the more headroom there is. A page with nothing past white takes one pass and no bloom textures.

## What it costs a page that doesn't use it

Nothing that can be measured here. Each of the 74 other examples was drawn by the `ruin` from before and after: the
images are the same to the byte on the CPU and on the GPU, and so are the passes, draws, instances and fragments. A
display list's border has one pointer more in it, within the size a command had. CPU and GPU time weren't measured:
that takes CI's bench.

## What's tested

On the CPU standing in for a GPU (lavapipe), in `crates/ruin/tests/gpu/hdr.rs`, reading back floats: an ordinary page
is the same through the HDR renderer; every kind of drawing keeps its light; a frame patched, spliced or moved by the
clock is what a fresh one is; light blooms only where it shows; and each encoding (sRGB, extended sRGB, scRGB, PQ) puts
white and what's past it where it should be. The window has been open on a virtual screen (Xvfb), with the glow alone; how
it reads what Windows and macOS say of a display has a test of its own.

The rest of the suite passes there but for `parity::examples_match_the_cpu_reference`, on `blend.html`, which fails on
lavapipe in the same 893 pixels without any of this.

## What needs a real machine

- **An HDR display.** Whether the window gets one at all: it takes an scRGB surface (`Rgba16Float`, linear) when the
  system says there's room past white. Whether white matches the desktop's white beside it, whether the glow should be weaker than
  1 / headroom, and whether the ease toward the display's peak looks right. The numbers are tested; the look isn't.
- **A real GPU.** The time of the bloom at 4K, the time an HDR renderer takes to compile its shader (it has no
  precompiled one), and that the ordinary shader's time hasn't moved.
- **Windows' and macOS' own numbers.** `Surface::display_hdr_info` in wgpu 31 has no answer on this machine. On macOS it
  answers on the main thread alone, so the headroom is read as the window opens and not followed after.

## What doesn't work yet

- CSS blend modes, custom effects (`effect:`), 3D views, tinted images and Lottie clip to white. Filters keep light but
  never make any: `brightness(4)` of a white box is white.
- Images and external textures are 8-bit. A canvas the host draws can be past white already, as it draws into the target.
- The CPU renderer, a terminal and e-paper draw SDR.
- A window on Linux glows but never goes past white, as wgpu can't ask the display there. A see-through window with
  `Options::hdr` hasn't been tried, and one that loses its GPU to the CPU renderer still says `dynamic-range: high`.
- The C API, the web build and the engine integrations can't ask for it.
- `ruin render --hdr` draws no canvases.

## What's next, in order

1. **On an HDR display:** `ruin view examples/glow.html --hdr`, and tune `Bloom` and the tone curve by eye.
2. **The web:** an `rgba16float` canvas in `ExtendedSrgb`, with `dynamic-range` from the browser's own media query.
3. **The C API and Bevy:** a flag on the renderer for light, and the screen's range. Bevy draws in linear light with a
   bloom of its own, so it needs only the `Blend::Linear` renderer.
4. **HDR sources:** float external textures first, then PNG with cICP and gain-map JPEGs.
5. **`dynamic-range-limit` and `hdr-color()`:** both depend on the display's headroom, so the palette is where to
   apply them: each entry limited as it's written.
6. **Blend modes and effects past white,** and a precompiled HDR shader for Direct3D 12.

## Choices made on the way, all easy to change

- No property of Ruin's own for emission; the plan in design.md had an emissive buffer beside the color.
- 1 is SDR white, and `rec2100-*` puts it at 203 cd/m² (BT.2408), as the CSS Color HDR draft does.
- Colors go up to 128 times white, which is past PQ's 10,000 cd/m².
- Past white is clipped by channel in an ordinary renderer, where it was gamut mapped before (to white, mostly).
- The bloom is one shape: a strength and a radius, 1 and 64 px.
