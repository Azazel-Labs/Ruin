# Ruin on the Raspberry Pi Pico

A tea timer, written in HTML and CSS ([`page.html`](page.html)), for the [Raspberry Pi
Pico](https://www.raspberrypi.com/products/raspberry-pi-pico/): a board for a few dollars, whose chip has 264 KB of memory,
no operating system and no floating point of its own. The screen is Pimoroni's [Pico Display Pack
2.0](https://shop.pimoroni.com/products/pico-display-pack-2-0), which plugs onto the Pico and has four buttons around it, so
the page says beside each what it does. Two pick a tea, one starts it, and one gives it half a minute more. The tea sinks in
the cup as it steeps, and the pack's light is amber until it's done, then blinks green.

It runs in an emulator of the Pico's chip, and hasn't run on a real one yet.

![The timer in the emulator: buttons pick Oolong and start it, the tea sinks in the cup as three minutes go by quickly, picking another tea says to stop it first, and at zero it says to take the leaves out](tea-timer.webp)

The whole of Ruin doesn't fit a chip like this, so the page is compiled ahead of time, as [Ruin on small
devices](../small/README.md) says. The program on the chip is Ruin's own flexbox layout with a small painter: under 64 KB
with everything in it, using 54 KB of memory. Ruin is 29 KB of that, the timer's page, letters and code 21, and what runs
the chip and its display 11. Linking a program over 64 KB fails, and so does [the check](#checking-it-without-a-pico)
when Ruin's part is over 30 KB, so that an app has room on chips with no more. It lays out, draws and sends to the
display only what changed, and sends one strip of the page while it draws the next. Between two looks at the buttons the
chip sleeps.

## Running it

You need a Pico or Pico W with its headers on, and the pack. There's nothing to wire. Hold the Pico's BOOTSEL button while
you plug it into USB, and with [picotool](https://github.com/raspberrypi/picotool) installed, which
[`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) does with `install pico`:

```sh
rustup target add thumbv6m-none-eabi
cd examples/pico/board
cargo run --release
```

Pin GP0 says how long each frame takes, at 921,600 baud, to a [debug
probe](https://www.raspberrypi.com/products/debug-probe/) or another serial port.

Another display with an ST7789 takes the same commands, wired like the pack:

| Display | Pico | | Buttons and light | Pico |
|---|---|---|---|---|
| SCK | GP18 | | A, B, X, Y, to ground | GP12, GP13, GP14, GP15 |
| MOSI | GP19 | | Red, green, blue, lit when low | GP6, GP7, GP8 |
| CS | GP17 | | | |
| D/C | GP16 | | | |
| Backlight | GP20 | | | |

## Checking it without a Pico

CI does both of these on each push:

| | |
|---|---|
| `cargo test` | Goes through [`tests/steps.txt`](tests/steps.txt), a list of buttons to press and when, and then 6,000 frames of anything at all. It checks that drawing and laying out only what changed match doing all of it, compares the page with Ruin's own picture of it, and draws the steps in `target/tmp`. |
| `node emulator/check.mjs` | After `cargo test`, `cargo build --release` in `board`, and `npm ci` in `emulator`: runs the chip's program in [rp2040js](https://github.com/wokwi/rp2040js), presses the same buttons, and compares each pixel with those pictures. It takes a few seconds, opens no window and needs no account. |

rp2040js is the chip. The pack on it is [ours](emulator/pack.mjs), from its schematic, and fails on a command that the
display doesn't know, or that comes before the display is ready for it. The emulator counts the chip's cycles but not its
waits for the flash, so its times are a little better than a real Pico's: the whole screen takes 23 ms, once, as it
starts, of which 20 are what the display's bus needs.

The animation is `node emulator/check.mjs --film`, then
`python ../../scripts/webp-anim.py target/film tea-timer.webp --fps 20 --lossless --scale 2`. While the tea steeps it leaves
out most of the time.

## How it's made

[`page.html`](page.html) can have [what small devices know](../small/README.md#a-page). What the timer does is Rust, in
[`src/app.rs`](src/app.rs). The painter is [the one for 16-bit colors](../small/README.md#drawing-in-16-bit-colors).
[`board`](board/src/main.rs) connects them to the chip through [embassy-rp](https://github.com/embassy-rs/embassy), so
there's no `unsafe` code here.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Raspberry Pi, Pimoroni or
Wokwi.
