# Ruin on the Pebble

A watch's day, written in HTML and CSS ([`page.html`](page.html)), for the [Pebble Time 2](https://repebble.com): 200 by
228 pixels in 64 colors, four buttons and a touchscreen. A finger drags and flicks the list and taps a card; the buttons
move the focus and pick. The steps and the heart rate are the watch's own, water is remembered for the day, and the tea
buzzes after four minutes. It runs in Pebble's emulator, and hasn't run on a watch yet.

![The app in the emulator: a finger flicks the list up, taps water three times and starts the tea, which counts down, and the buttons go back up to the steps](today.webp)

An app has 128 KB for its code and its memory, so the page is compiled ahead of time, as
[Ruin on small devices](../small/README.md) says. The program on the watch is Ruin's own flexbox layout with a small
painter: 53 KB, and it allocates 44 KB more. It lays out and draws only when something changed, and has no timer running
while nothing moves, so that the watch can sleep.

## Running it

You need Linux, macOS or WSL, [Pebble's SDK](https://developer.repebble.com/sdk/), Rust's parts for building the standard
library, and clang:

```sh
rustup component add rust-src llvm-tools
cd examples/pebble
./build.sh
pebble install --emulator emery watch/build/watch.pbw
```

`pebble install --phone <address>` puts it on a watch, through the phone's app.

## Checking it

| | |
|---|---|
| `cargo test` | Uses the app with a scripted finger and buttons, checks that laying out only what changed matches laying out all of it, and draws each step in `target/tmp`. |
| `cargo test -p today-glue --features headers` | Checks that [`ruin.h`](watch/src/c/ruin.h) is what the Rust half's functions are. |
| `./device.sh` | Builds the Rust half for the watch's chip. |
| `uv run emulator/check.py` | After `cargo test` and `./build.sh`: does the same in Pebble's emulator, with no window, by touching its screen and pressing its buttons. Its screens must match those pictures pixel for pixel, and its memory and times stay within limits. |

CI does the first three on each push. The nightly does all of it, with the SDK.

The animation above is `uv run emulator/check.py --film`, then
`python ../../scripts/webp-anim.py target/film today.webp --fps 30 --lossless --scale 2`.

## How it's made

[`page.html`](page.html) can have [what small devices know](../small/README.md#a-page). What the app does is Rust, in
[`src/app.rs`](src/app.rs). Pebble's API is C, so [`main.c`](watch/src/c/main.c) passes on the time, health, buttons and
touch, and [`glue`](glue/src/lib.rs) is what it calls. There's no `unsafe` code here: the crates
[safer-ffi](https://github.com/getditto/safer_ffi) (the functions C calls, and `ruin.h`),
[libc_alloc](https://github.com/daniel5151/libc_alloc) (the watch's heap) and
[psm](https://github.com/rust-lang/stacker) (running layout on a stack bigger than the 4 KB an app gets) do those parts.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Core Devices, who make
the Pebble.
