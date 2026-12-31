# Ruin on electronic paper

A home dashboard for a 7.5 inch e-paper panel, written in HTML and CSS ([`page.html`](page.html)): the weather, the day's
plans, and what's going on at home. The panel keeps its picture without power, so the chip behind it, an ESP32-C3, wakes
every 5 minutes, and every hour at night, moves only the ink that has to change, and goes back to sleep.

It hasn't run on a real panel yet. The animation is a simulated one, a day in twelve refreshes. What the panel does and how
long it takes are from its maker's documents, but how strong its ghosts are is a guess:

![The dashboard through a day: the panel flashes to show 8:20 in the morning, then the time, the weather and the plans change with no flash, leaving faint ghosts, until another flash clears them](dashboard.webp)

What's on the page is made up, the same every day, and the clock always starts at 8:20. A dashboard of your own would ask
the network, in [`src/home.rs`](src/home.rs)'s place.

## The panel

It's for Seeed's [XIAO 7.5" ePaper Panel](https://wiki.seeedstudio.com/xiao_075inch_epaper_panel/): a black and white
panel of 800 by 480 dots, a XIAO ESP32-C3 and a battery, together in a case. Another panel with a UC8179 controller, such
as Waveshare's 7.5 inch V2, takes the same commands, wired like this:

| Panel | ESP32-C3 | | Panel | ESP32-C3 |
|---|---|---|---|---|
| CLK | GPIO 8 | | DC | GPIO 5 |
| DIN | GPIO 10 | | RST | GPIO 2 |
| CS | GPIO 3 | | BUSY | GPIO 4 |

With it plugged in and [espflash](https://github.com/esp-rs/espflash) installed, which
[`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) does with `install epaper`:

```sh
rustup target add riscv32imc-unknown-none-elf
cd examples/epaper/board
cargo run --release
```

It prints what each wake did. While the chip sleeps, its USB port is gone: to put another program on it, hold its Boot
button while you plug it in. Built with `DASHBOARD_FAST=1`, it goes through the day with a second's sleep between refreshes,
to watch it work. Don't leave a real panel like that: its maker asks for 3 minutes between refreshes.

## How it refreshes

A full refresh takes about 3.5 seconds and flashes. A quick one takes less than half a second, moves only the dots that
differ, and leaves a faint ghost of what they were. [`ruin::epaper`](../../crates/ruin-paint/src/epaper/mod.rs) compares
what the panel shows with what it should, and picks: a quick one of only the part that changed, until some part of the panel
has had 10, and then a full one, which clears the ghosts. By day that's a flash about once an hour.

The chip forgets nearly everything in its deep sleep. It keeps the minute it showed and 73 bytes about the panel, and draws
the old page again to compare. In the simulator it's awake for about 2 seconds for a quick refresh. How long the battery
lasts isn't known.

Grays are patterns of dots, which `ruin render page.html --paper bw` shows too: that's how to design a page for a panel
with no panel.

## Checking it without a panel

| | |
|---|---|
| `cargo test` | Runs the dashboard and its driver for two days on [a pretend panel](panel/src/lib.rs), which fails on anything the datasheet doesn't allow, and checks each dot after each refresh. It also compares the page with Ruin's own picture of it. |
| `python3 qemu.py` | Runs the chip's program in [Espressif's emulator](https://github.com/espressif/qemu) every night, with a panel of our own, through deep sleeps and quick refreshes, and compares each dot with those pictures. Its first lines say what to build before. The emulator has no ports for a panel and no deep sleep, so [`c3.py`](../esp32/c3.py) does what those would. |
| `python3 wokwi.py` | The same before a release in the [Wokwi](https://wokwi.com) simulator, which has both, with [the panel as a part](board/chip/uc8179.chip.c). It needs a free account, which has 50 minutes in any 30 days, and uploads the program. |

The animation is `cargo test -- --ignored`, then
`python ../../scripts/webp-anim.py target/film dashboard.webp --fps 10 --lossless`.

## How it's made

The whole of Ruin doesn't fit a chip like this, so the page is compiled ahead of time, as
[Ruin on small devices](../small/README.md) says. The program is about 140 KB, and needs 176 KB of memory for two pages of
dots and their layout. [`src/dashboard.rs`](src/dashboard.rs) fills the page in, [`src/paint.rs`](src/paint.rs) draws it,
[`src/uc8179.rs`](src/uc8179.rs) talks to the panel through [embedded-hal](https://github.com/rust-embedded/embedded-hal),
and [`board`](board/src/main.rs) connects them to the chip with [esp-hal](https://github.com/esp-rs/esp-hal), so there's no
`unsafe` code here.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Seeed, Espressif or Wokwi.
