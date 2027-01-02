# Ruin on the ESP32-C3 and the ESP32

A thermostat for a 320 by 240 touchscreen, written in HTML and CSS ([`page.html`](page.html)), on Espressif's ESP32-C3: a
chip with 400 KB of memory, no operating system and no floating point of its own. + and − change the temperature, and
repeat when held, and the buttons below pick one. There's no sensor or heater: the room is made up. It runs every night in
[Espressif's emulator](https://github.com/espressif/qemu) of the chip, and before a release in the
[Wokwi](https://wokwi.com) simulator. It hasn't run on a real ESP32-C3 yet. The same thermostat has run on a real [ESP32
with a screen of its own](#an-esp32-with-a-screen-of-its-own).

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

## An ESP32 with a screen of its own

The ESP32-2432S028R, sold as the "cheap yellow display", has the first ESP32, a 320 by 240 display and a touch panel on one
board, so there's nothing to wire. [`cyd`](cyd/src/main.rs) is the thermostat for it. The chip's
processor isn't one that Rust itself compiles for, so it needs Espressif's Rust, which
[espup](https://github.com/esp-rs/espup) gets:

```sh
espup install --targets esp32
cd examples/esp32/cyd
cargo run --release
```

- **If the picture is upside down, or looks like a photo negative,** press the button named BOOT. Each press goes on to the
  next of four ways to show it. Boards sold under this name have an ILI9341 display or an ST7789, whose rows start at the
  other end. The program asks the display which it is, and has been tried with an ST7789 only.
- **If the computer doesn't see the board,** try another cable: some only carry power. On boards with a USB-C port, one that
  goes from USB-C to USB-C may give no power at all.
- **If there are specks in the picture,** try 40 MHz for `ST7789` in [`display.rs`](cyd/src/display.rs).
- **If a finger lands beside the button,** the numbers to turn are `EDGES`. The serial port says what was measured.

It has run on one real board, on December 29, 2026:

| | |
|---|---|
| Board | ESP32-2432S028R, the version with both a micro USB and a USB-C port |
| Chip | ESP32-D0WD, revision 3.1: two cores at 240 MHz, 4 MB of flash, no PSRAM |
| Display | 2.8 inches, 320 by 240, an ST7789 |
| Touch panel | XPT2046, which feels pressure |

On that board, all of the screen can be drawn anew 61 times a second in 16-bit color, which is as often as its
display shows it. One of the chip's cores lays out and draws, and the other sends what's drawn. It asks the display which
line it's showing, and sends the page in the same order and in step with that, so that no picture is half old and half new.

| | Until the last pixel is sent |
|---|---|
| The whole screen | 15.5 ms to send, while the next one is drawn |
| Pressing a button | 5 to 15 ms, with the layout |

The display is sent to at 80 MHz, which is more than its maker promises. After scripted presses on every button, in each of the
four ways to show the page, the picture was read back from the display's memory, and every pixel was right.

## Checking it without a board

The [nightly](../../.github/workflows/nightly.yml) does the first two of these, and all three before a release:

| | |
|---|---|
| `cargo test` | Taps and holds the buttons, checks that drawing and laying out only what changed match doing all of it, and that the screen is close to Ruin's own picture of the page. It draws each step in `target/tmp`. |
| `python3 qemu.py` | Runs the chip's program in Espressif's emulator, taps it there, and compares each pixel that it sends to the display with those pictures. Its first lines say what to build before, and `cargo xtask sdks install esp-qemu-riscv32 espflash` gets what it needs. |
| `python3 wokwi.py` | The same in Wokwi's simulator, on its servers, with a display and a touch panel that aren't ours. It needs a free account, which has 50 minutes in any 30 days, and uploads the program. |

Espressif's emulator has the processor, the memory and the clock, but not the ports that the display and the touch panel are
on. [`c3.py`](c3.py) does what those would, for just what the programs here use, with [a display and a touch
panel](qemu.py) that fail on what the real ones wouldn't take. So this checks the program and what it says to the parts, but
not how fast it is, or whether the real parts agree with ours. It takes half a minute on Linux, where it needs SDL2, slirp
and pixman (`sudo apt-get install libsdl2-2.0-0 libslirp0 libpixman-1-0`), and a few minutes on Windows.

The animation above is `python3 wokwi.py --film`, then
`python ../../scripts/webp-anim.py target/film thermostat.webp --fps 20 --lossless --scale 2`.

## How it's made

[`page.html`](page.html) can have [what small devices know](../small/README.md#a-page). What the thermostat does is Rust,
in [`src/app.rs`](src/app.rs), and it's drawn a strip at a time by [the painter for 16-bit
colors](../small/README.md#drawing-in-16-bit-colors).
[`board`](board/src/main.rs) and [`cyd`](cyd/src/main.rs) connect them to the chip through [esp-hal](https://github.com/esp-rs/esp-hal), so there's no
`unsafe` code here.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Espressif or Wokwi.
