# Ruin on the Nintendo 3DS

A game's inventory in HTML and CSS on both of the console's screens. You touch the satchel on the bottom one, or go
through it with the D-pad, and the top one shows what you picked in front of a harbor, with real depth when the 3D slider
is up. A uses an item and Y sells it. It runs in the [Azahar](https://azahar-emu.org) emulator, and hasn't run on the
console itself yet, so how fast it is there isn't known.

![Both screens in the emulator: the D-pad goes through the satchel and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand](satchel.webp)

This is the whole of Ruin, not the [compiled pages of smaller devices](../small/README.md): grid, transitions, gradients,
shadows and SVG, read from HTML and CSS as the program starts. The console has 128 MB of memory and a chip that counts with
fractions, which is enough. Its graphics chip has no shaders for pixels, so Ruin draws the pages on the CPU, and the chip
puts them on the screens.

## Running it

You need [devkitPro's tools](https://devkitpro.org/wiki/Getting_Started) with the group `3ds-dev`, clang, and Rust's parts
for building the standard library:

```sh
rustup component add rust-src
cd examples/3ds
./build.sh
```

The standard library for the console isn't finished in Rust. CI builds with Rust 1.100.0, so if a newer one can't, run
`RUSTUP_TOOLCHAIN=1.100.0 ./build.sh` after installing that and its `rust-src`.

Open `out/satchel.3dsx` in Azahar, or put it in the folder `3ds` on the SD card of a console that runs homebrew and start
it from the Homebrew Launcher. Start ends it.

## Checking it

| | |
|---|---|
| `cargo test` | Plays the pages on your computer by button and by touch, and checks that nothing is drawn while nothing happens, and that Ruin understood everything in them. |
| `./build.sh clippy` | Checks the program for the console. |
| `./play.sh` | Plays the program in Azahar on a screen of no one's (Linux), presses and touches what [`tests/steps.txt`](tests/steps.txt) says, films both screens, and compares them after each step with Ruin's own pictures. |

CI does the first two and builds the program for each change, and plays it every night.

The animation above is `FILM=out/pictures ./play.sh tests/film.txt`, then
`python ../../scripts/webp-anim.py out/pictures satchel.webp --fps 30 --lossless --scale 2`.

## How it's made

There are three pages: [`back.html`](pages/back.html), the harbor, and [`front.html`](pages/front.html), what stands before
it, on the top screen, and [`touch.html`](pages/touch.html) on the bottom one. [`src/lib.rs`](src/lib.rs) gives them the
buttons and the stylus, and changes them when an item is picked, used or sold. It knows nothing of the console, so the
tests run it on any computer.

[`src/texture.rs`](src/texture.rs) keeps a page's picture in the order the graphics chip reads one, and draws only what
changed. While nothing does, nothing is drawn.

[`game`](game/src/main.rs) is the program for the console. The chip draws the top screen twice, once for each eye, with the
harbor moved one way and what's before it the other, by as much as the 3D slider says. So depth costs Ruin nothing: it
draws each page once.

There's no `unsafe` code here: [ctru-rs](https://github.com/rust3ds/ctru-rs) has the screens, the buttons and the slider,
and [citro3d-rs](https://github.com/rust3ds/citro3d-rs) the graphics chip, over devkitPro's libraries. None of it is
Nintendo's own.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Nintendo.
