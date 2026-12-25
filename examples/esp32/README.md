# Ruin on the ESP32-C3

A thermostat for a 320 by 240 touchscreen, written in HTML and CSS ([`page.html`](page.html)), on Espressif's ESP32-C3: a
chip with 400 KB of memory, no operating system and no floating point of its own. + and − change the temperature, and
repeat when held, and the buttons below pick one. There's no sensor or heater: the room is made up. It runs in the
[Wokwi](https://wokwi.com) simulator, and hasn't run on a real board yet, so how fast it is there isn't known.

![The thermostat in the simulator: a finger taps + twice and holds it, from 21.5° to 25.5°, then picks Away, which stops the heating, Night, and Home again](thermostat.webp)

The whole of Ruin doesn't fit a chip like this, so the page is compiled ahead of time, as
[Ruin on small devices](../small/README.md) says. The program on the chip is Ruin's own flexbox layout with a small
painter, about 125 KB with everything in it. It lays out, draws and sends to the display only what changed.

## Running it

| Display (ILI9341) | | Touch panel (FT6206) | |
|---|---|---|---|
| SCK | GPIO 6 | SDA | GPIO 4 |
| MOSI | GPIO 7 | SCL | GPIO 5 |
| CS | GPIO 10 | | |
| D/C | GPIO 3 | | |

Reset and the backlight go to 3.3 V. [`board/diagram.json`](board/diagram.json) is the same wiring for Wokwi. With the
board plugged in and [espflash](https://github.com/esp-rs/espflash) installed, which
[`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) does with `install esp32`:

```sh
rustup target add riscv32imc-unknown-none-elf
cd examples/esp32/board
cargo run --release
```

The serial port says how long each frame takes. The layout is quick because `.temp` and `.now` have a width and a height
of their own, so a new number can't move anything else.

## Checking it without a board

The [nightly](../../.github/workflows/nightly.yml) does both of these:

| | |
|---|---|
| `cargo test` | Taps and holds the buttons, checks that drawing and laying out only what changed match doing all of it, and that the screen is close to Ruin's own picture of the page. It draws each step in `target/tmp`. |
| `python3 wokwi.py` | Runs the chip's program in Wokwi, taps it there, and compares its display with those pictures. Its first lines say what to build before. It needs a free Wokwi account and uploads the program. |

The animation above is `python3 wokwi.py --film`, then
`python ../../scripts/webp-anim.py target/film thermostat.webp --fps 20 --lossless --scale 2`.

## How it's made

[`page.html`](page.html) can have [what small devices know](../small/README.md#a-page). What the thermostat does is Rust,
in [`src/app.rs`](src/app.rs), and [`src/paint.rs`](src/paint.rs) draws it in 16-bit color, 16 rows at a time.
[`board`](board/src/main.rs) connects them to the chip through [esp-hal](https://github.com/esp-rs/esp-hal), so there's no
`unsafe` code here.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Espressif or Wokwi.
