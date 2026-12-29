# Ruin on the M5Stack PaperS3

A shopping list that scrolls under a finger, on electronic paper. It's written in HTML and CSS ([`page.html`](page.html)),
for the [PaperS3](https://docs.m5stack.com/en/core/PaperS3): an ESP32-S3 behind a 4.7 inch touch panel of 960 by 540 dots.

**It hasn't run on a real PaperS3 yet.** The animation is a simulated panel. How it's wired and driven is as other
programs for it do it, but how fast its ink moves and how strongly it ghosts is a guess:

![The shopping list: a finger ticks three things off and the bar above fills, then the list follows the finger and glides on, smearing until it stops, and Start over unticks them one after another](shopping.webp)

## How it moves

Most e-paper has a controller that takes a picture and spends half a second or more on it. The PaperS3's panel has none:
the chip works its wires itself, row by row, and says for each dot whether to push its ink towards black, towards white, or
not at all. That's how [PaperBoy](https://github.com/lanmarc77/paperboy) plays Game Boy games on it.

Here each dot goes its own way ([`src/ink.rs`](src/ink.rs)). The panel gets 83 frames a second, and a dot takes six of them
from white to black. When the page changes under a dot that's on its way, it turns round where it is, and nothing waits for
it. So the list keeps up with a finger, and what moves fast is gray, as there's no time to make it black.

- **Once nothing moves,** the dots that did get four more pushes, which take the smear away, and the panel loses its power.
  It keeps the picture without.
- **As many pushes one way as the other.** Ink that's always pushed one way wears out. Each dot keeps count of what it got
  too many of, never more than 28, and when some are at their limit and nobody has touched it for four seconds, the panel
  flashes once: to its negative and back, with just the pushes that pay all of it back.

One of the chip's cores does only that. The other looks where the finger is and draws the page.

## Running it

It needs Espressif's Rust, as the ESP32-S3's processor isn't one that Rust itself compiles for.
[espup](https://github.com/esp-rs/espup) installs it, and [espflash](https://github.com/esp-rs/espflash) puts the program on
the device. `cargo xtask sdks papers3` says what's missing.

```sh
cd examples/papers3/board
cargo run --release
```

It prints how many frames it showed and how long the longest took. If you have a PaperS3, please
[say how it went](https://github.com/Azazel-Labs/Ruin/issues): whether the picture is upright and the finger is where it
should be, and how it scrolls. The numbers to turn are in [`src/screen.rs`](src/screen.rs) and `src/ink.rs`.

| | ESP32-S3 |
|---|---|
| Panel's data, D0 to D7 | GPIO 6, 14, 7, 12, 9, 11, 8, 10 |
| Panel's row: clock, start, latch | GPIO 16, 13, 15 |
| Panel's frame: clock, start | GPIO 18, 17 |
| Panel's output and power | GPIO 45, 46 |
| Touch panel (GT911): SDA, SCL, INT | GPIO 41, 42, 48 |

## Checking it without one

`cargo test` runs the list and its driver on [a pretend panel](panel/src/lib.rs), wire by wire. It fails on a row that comes
too soon, a clock out of turn, power in the wrong order, or a dot that's been pushed one way for too long, and its ink
follows only what the wires say. Fingers tap, drag and fling the list, and each time it comes to rest every dot has to be the
page's.

The nightly also builds the program for the chip, and runs it in
[Espressif's emulator](https://github.com/espressif/qemu) with [`qemu.py`](qemu.py), and before a release in the
[Wokwi](https://wokwi.com) simulator with [`wokwi.py`](wokwi.py). Neither has such a panel, nor the port it's on, so the
program is built with `PAPERS3_DEMO=1`: its rows go nowhere, it has a finger of its own, and it has to end up with the same
picture as on a computer. That tries its two cores and its memory, not how fast it is.

The animation is `cargo test -- --ignored`, then
`python ../../scripts/webp-anim.py target/film shopping.webp --fps 28 --quality 70 --size 270x480 --finger 11`.

## How it's made

The page is compiled ahead of time, as [Ruin on small devices](../small/README.md) says. The program is
about 240 KB, and needs 0.9 MB of memory, most of it to know where each dot of ink is. [`src/app.rs`](src/app.rs) is what
the list does, [`src/paint.rs`](src/paint.rs) draws it, [`src/epd.rs`](src/epd.rs) works the panel's wires through
[embedded-hal](https://github.com/rust-embedded/embedded-hal), and [`board`](board/src/main.rs) connects them to the chip
with [esp-hal](https://github.com/esp-rs/esp-hal), so there's no `unsafe` code here.

What the panel wants was learned from [M5GFX](https://github.com/m5stack/M5GFX), [epdiy](https://github.com/vroland/epdiy)
and PaperBoy; none of their code is in it. This is a workspace of its own, so Ruin's crates never depend on it. It isn't made
or endorsed by M5Stack or Espressif.
