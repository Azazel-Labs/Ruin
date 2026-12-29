# Ruin on the PSP

A night market in HTML and CSS: L and R go between the stalls, the D-pad through what each sells, and ✕ buys it. The picture
of a thing pops up as you reach it, and the coins count down as they go. It runs in the [PPSSPP](https://www.ppsspp.org)
emulator, and hasn't run on the console itself yet, so how fast it is there isn't known.

![The screen in the emulator: dumplings are bought at the food stall, a paper kite at the next one, and a comet jar and a paper fox among the charms](market.webp)

This is the whole of Ruin, not the [compiled pages of smaller devices](../small/README.md): transitions, gradients, shadows
and SVG, read from HTML and CSS as the program starts, on a console from 2004.

## Running it

You need `cargo psp` from the [releases of rust-psp's fork](https://github.com/AndrewAltimit/rust-psp/releases) on your
`PATH`. `cargo xtask sdks install cargo-psp` gets it. Rust's standard library for the console is written against one nightly,
which [`rust-toolchain.toml`](game/rust-toolchain.toml) names and rustup gets by itself.

```sh
cd examples/psp
./build.sh
```

Open `out/EBOOT.PBP` in PPSSPP, or put it in a folder of its own in `PSP/GAME` on the memory stick of a console that runs
homebrew. Start ends it.

## Checking it

| | |
|---|---|
| `cargo test` | Plays the page on your computer by button, and checks that nothing is drawn while nothing happens, and that Ruin understood everything in it. |
| `./play.sh` | Plays the program in PPSSPP on a screen of no one's (Linux), presses what [`tests/steps.txt`](tests/steps.txt) says, and compares the screen after each step with Ruin's own picture. |

CI does the first and builds the program for each change, and plays it every night.

The animation above is `FILM=out/pictures ./play.sh tests/film.txt`, then
`python ../../scripts/webp-anim.py out/pictures market.webp --fps 30 --lossless --scale 2`.

## How it's made

[`src/lib.rs`](src/lib.rs) gives [the page](page.html) the buttons, puts a stall's things in the rows, and keeps the coins. It
knows nothing of the console, so the tests run it on any computer.

[`game`](game/src/main.rs) is the program for the console. Ruin draws the page on the CPU, only where it changed, and only
that part goes to the screen. While nothing changes, nothing is drawn.

The program takes 11.6 MB of memory, and its library sets 8 MB aside for what it makes as it runs. That fits the 24 MB that the
first PSP gives a program, and `play.sh` has the emulator be that one. Later ones have more.
`tests/size.py` says when the program takes so much that it couldn't start there. To take less, Rust's standard
library is built for size ([`game/.cargo/config.toml`](game/.cargo/config.toml)).

There's no `unsafe` code here: a [fork of rust-psp](https://github.com/AndrewAltimit/rust-psp) has the screen, the buttons and
Rust's standard library. None of it is Sony's own.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Sony.
