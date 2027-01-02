# Ruin on small devices

What the examples for devices with no room for the whole of Ruin share. The page is still HTML and CSS. Ruin itself reads
it and works out its styles, but on the computer that builds the program, and the device gets tables, a layout and a
painter: about 66 KB in all on the [Playdate](../playdate/README.md).

| | |
|---|---|
| [`bake`](bake/src/lib.rs), `ruin-small-bake` | The page compiler, for a program's `build.rs`. `compile(html, width, height, format)` gives the page as Rust, with its colors in the screen's own `Format`, and pictures of only the letters it uses. `picture` is Ruin's own picture of it, to compare with. |
| [`core`](core/src/lib.rs), `ruin-small` | `Page`: lays the page out with Ruin's own flexbox layout, again only where something changed, and keeps the focus, the second classes and the list that scrolls. `no_std`, with an allocator. `ruin_small::epaper` is `ruin::epaper`. Turn on `single-core` for a chip without atomics that swap, such as the Game Boy Advance's or the ESP32-C3's. |
| [`inspect`](inspect/src/lib.rs), `ruin-small-inspect` | Lets `ruin inspect` on a computer [look into the page on the device](#looking-into-it). |
| [`std`](std/src/lib.rs), `ruin-small-std` | What the layout code uses of Rust's `std`, for `bake` and `core`. |

A device adds its input, what the page does, and a painter, which draws `Page`'s boxes and letters on its kind of screen.
For a screen with 16-bit colors there's [one here](#drawing-in-16-bit-colors). Each is a workspace of its own, with its chip's settings, that uses these by path. There's no `unsafe` code in
them: a crate that wraps the device's own API does that part.

## A page

- Flexbox in whole pixels: rows and columns, `gap`, `padding`, `margin`, `flex-grow`, `flex-shrink`, `align-items` and
  `justify-content`.
- Borders in one color, one radius for all corners, plain colors, and text in Ruin's built-in font, kerned. Small letters on
  a screen with many colors are drawn at each quarter of a pixel, so that they're evenly spaced; others go on whole pixels.
- The element with the id `list` scrolls. Elements with a `tabindex` can have the focus, with `:focus` styles.
- `data-alt` is a second set of classes an element can switch to: a switch that's on, say.
- `data-also` lists the letters an element may show later, for text that changes.
- With `Format::Paper`, for electronic paper ([asleep](../epaper/README.md) or [moving](../papers3/README.md)), an `img` with a size and a `src`, drawn ahead of time in
  black and white. `data-also` lists the other pictures it may show.
- Up to 254 elements and pieces of text, and as many different styles.

Layout beyond that stops the build. What only the painter lacks, such as pictures elsewhere, shadows and animations, is left out.

## Drawing in 16-bit colors

[`ruin_small::color16`](core/src/color16.rs) draws the page for screens that take 16 bits a pixel. The
[ESP32](../esp32/README.md), the [Raspberry Pi Pico](../pico/README.md), the [Analogue Pocket](../pocket/README.md), the
[Nintendo DS](../nds/README.md), [NumWorks' calculators](../numworks/README.md) and [smart glasses](../glasses/README.md)
use it. It needs nothing but a processor, and leaves room for what a device has besides.

**A quicker way to fill or to draw letters** goes in the device's own `Brush`. It has two functions, `fill` for a part of a
box and `letter`, and what a device leaves out is drawn as before. The program picks its brush as it's built, so there's
nothing to choose while it runs, and a device without one uses `Processor`:

```rust
struct Blitter(/* the device's own */);

impl Brush<i32> for Blitter {
    fn fill(&mut self, canvas: &mut Canvas, part: Area, color: i32) {
        // All of `part` is in the canvas. Its first pixel is `canvas.row(part, part.0[1])[0]`.
    }
}

draw(page, &mut canvas, &mut Blitter(/* ... */));
```

A brush has to make the same pixels. [The ESP32's test](../esp32/tests/run.rs) of one compares them.

**Sending the pixels** isn't part of the painter, as devices differ in more than how quick they are at it. A device takes
each area that changed, cuts it into strips with `Area::rows` or `Area::columns`, and draws each in memory of its choice:

- [The Pico](../pico/board/src/main.rs) has two strips' memory, and its DMA sends one while the processor draws in the other.
- [The ESP32 with a screen of its own](../esp32/cyd/src/display.rs) draws on one core and sends on the other, in upright
  strips, in step with the lines that the display is showing.
- `color16::strips` is for a device that does one after the other.

## Looking into it

A build with `ruin-small`'s feature `inspect` can say what its page is doing, to a computer that asks, so that `ruin
inspect` shows it. The program gives [`Inspect`](core/src/inspect.rs) each line that comes in, what each frame did, and
sends the lines it has, a few each frame. They're text, next to whatever else it prints, so a serial console will do. The
[Playdate's menu](../playdate/README.md#looking-into-it) does it, with 4 KB more code.

```sh
cd examples/small
cargo run -p ruin-small-inspect -- ../playdate/page.html 400x240 dots /dev/ttyACM0 --say msg
ruin inspect 127.0.0.1:7878     # in another terminal
```

It has two pages to look at:

- `screen` is the device's own pixels, the part that it drew last, the last few times it drew with what changed and how
  long they took, and the boxes that aren't where Ruin puts them. **Capture frame** takes the newest.
- `page` is a copy of the page that Ruin keeps on the computer as the device has it: its elements, their styles and where
  those come from. The times and costs there are the computer's, not the device's.

The device sends numbers alone, so the computer needs the HTML file the program was built from, and says when it's
another. Nothing can be tried on the page, as the device has no styles to change. The device says nothing until it's
asked, and it's asked only while `ruin inspect` is open. Whoever is on the link can see its screen, so leave the feature
out of what ships.
