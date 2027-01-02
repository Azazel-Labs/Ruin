# Ruin on the Analogue Pocket

A game's menu written in HTML and CSS ([`page.html`](page.html)), for the [Analogue Pocket](https://www.analogue.co/pocket):
320 by 240 pixels in 16-bit color, with a list that scrolls. The Pocket's chip is an FPGA, which becomes whatever computer
its memory card holds. Here that's [openfpgaOS](https://github.com/openfpgaOS/openfpgaOS), a 95 MHz RISC-V computer made
for games. It runs in openfpgaOS's emulator, and hasn't run on a real Pocket yet.

![The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, tips are turned off and on, the list scrolls to its end, the music goes down, and Select shows how long the longest frame took](lantern-bay.webp)

The page is compiled ahead of time, as [Ruin on small devices](../small/README.md) says. The program is 102 KB, with Ruin's
own flexbox layout and the painter of the [ESP32's sample](../esp32/README.md), and draws with the processor alone. By the
emulator's reckoning the longest frame of the animation after the first takes 10 ms, of the 16.7 that 60 a second leave.

The Pocket also runs the [Game Boy Advance's sample](../gba/README.md), in a core for that console.

## Running it

You need Linux or WSL, with openfpgaOS's SDK and a C compiler for RISC-V:

```sh
sudo apt-get install gcc-riscv64-unknown-elf
cargo xtask sdks install pocket
eval "$(cargo xtask sdks env)"
cd examples/pocket
./build.sh
```

Copy what's in `out/card` to the root of the Pocket's memory card. On the Pocket, it's under openFPGA as Lantern Bay. The
D-pad moves and changes settings, A picks, L and R go to the ends of the list, and Select shows the longest frame since a
button was last pushed.

This uses the SDK's version 1.0.0. The next ones run the Pocket's memory faster than they can show on paper to be safe.

## Checking it

| | |
|---|---|
| `cargo test` | Plays the menu with a script of buttons, checks that drawing and laying out only what changed match doing all of it, and compares the screen with Ruin's own picture of the page. |
| `cargo test -p lantern-glue --features headers` | Checks that [`ruin.h`](os/ruin.h) is what the Rust half's functions are. |
| `python3 emulator/check.py "$OPENFPGA_SDK"` | After `cargo test` and `./build.sh`: plays the same script in the SDK's emulator, qsim. Each picture must be the one `cargo test` drew, pixel for pixel, and be ready for the screen's next turn. |

CI does the first two on each push and builds the Rust half for the chip. The nightly does all of it, with the SDK.

qsim is made for games that draw with openfpgaOS's graphics hardware, so [a patch](emulator/qsim.patch) gives it 16-bit
pictures, frames the processor drew, and the timer. It counts the program's time, but not the system's own.

The animation above is `python3 emulator/check.py "$OPENFPGA_SDK" --film film`, then
`python ../../scripts/webp-anim.py film lantern-bay.webp --fps 30 --lossless --scale 2`.

## How it's made

[`page.html`](page.html) can have [what small devices know](../small/README.md#a-page). What the menu does is Rust, in
[`src/app.rs`](src/app.rs). openfpgaOS takes turns with three pictures in memory, so the menu keeps what's old in each.
Its API is C, so [`main.c`](os/main.c) passes on the buttons and the picture to draw in, and [`glue`](glue/src/lib.rs) is
what it calls. There's no `unsafe` code here: the crates [safer-ffi](https://github.com/getditto/safer_ffi) (the functions
C calls, and `ruin.h`) and [libc_alloc](https://github.com/daniel5151/libc_alloc) (C's heap) do those parts.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Analogue.
