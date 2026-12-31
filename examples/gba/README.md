# Ruin on the Game Boy Advance

A game's menu, written in HTML and CSS ([`page.html`](page.html)), on the Game Boy Advance: 240 by 160 pixels, a 16.8 MHz
chip that has no floating point, and 288 KB of memory. The D-pad moves the focus and changes settings, A picks, and L and R
go to the ends of the list. It runs in the [mGBA](https://mgba.io) emulator, and hasn't run on the console itself yet.

![The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back](lantern-bay.webp)

The whole of Ruin doesn't fit a console like this, so the page is compiled ahead of time, as
[Ruin on small devices](../small/README.md) says. The program on the cartridge is Ruin's own flexbox layout with a small
painter, 116 KB with everything in it. It shows every frame on time, 60 a second, and starts in a tenth of a second.

## Running it

You need Rust's parts for building the standard library:

```sh
rustup component add rust-src llvm-tools
cd examples/gba
./build.sh
```

agb, the crate that starts the program, uses features Rust hasn't finished. CI builds with Rust 1.100.0, so if a newer one
can't, run `RUSTUP_TOOLCHAIN=1.100.0 ./build.sh` after installing that and its `rust-src` and `llvm-tools`.

Open `out/lantern-bay.gba` in mGBA. Select shows the longest frame since you last pressed a button, once the menu is still:
a picture is late if it's over 16.74 ms. On Windows, run the scripts in Git Bash.

A real console looks for Nintendo's logo at the start of a cartridge and won't start one without it. It isn't in this one:
that part is empty, which mGBA doesn't mind. agb's own tool makes a cartridge that has it:

```sh
cargo install agb-gbafix
agb-gbafix target/armv4t-none-eabi/release/lantern-bay -o out/console.gba -t "LANTERN BAY"
```

## Checking it

| | |
|---|---|
| `cargo test` | Presses buttons at random for 20,000 frames in a pretend console, and checks that drawing and laying out only what changed match doing all of it, that nothing is ever drawn where it shows, and that the page looks like Ruin's own picture of it. |
| `./mgba.sh` | Fetches mGBA's source and builds its library. |
| `./play.sh` | Plays the cartridge in mGBA with no window, presses the buttons in [`tests/steps.txt`](tests/steps.txt), and compares every picture with the pretend console's. It says how long each frame took, and fails when one is late. `ROM=out/console.gba BIOS=bios.bin ./play.sh` starts the other one through a BIOS, as a console does, and checks its logo: [this one](https://github.com/Cult-of-GBA/BIOS) is free. |

CI does the first and builds the cartridge for each change, and plays it every night.

The animation above is `FILM=out/film ./play.sh tests/film.txt`, then
`python ../../scripts/webp-anim.py out/film lantern-bay.webp --fps 30 --lossless --scale 2`.

After changing the page, run `cargo run --example start > start.rs && mv start.rs src/`. That lays it out on your computer
and writes down where everything is, so the console starts with that done. `cargo test` says when you need to.

## How it's made

[`page.html`](page.html) can have [what small devices know](../small/README.md#a-page), in up to 255 colors with those at the
soft edges of letters. What the menu does is Rust, in [`src/app.rs`](src/app.rs).

The console makes its picture from tiles of 8 by 8 pixels. [`src/paint.rs`](src/paint.rs) draws lines of them in memory,
and [`src/tiles.rs`](src/tiles.rs) keeps 31 lines on the console, 9 more than show. A line that changed goes in one that
isn't on the screen, and they swap between two pictures. The console scrolls the list itself, so scrolling draws only the
lines that come into view.

[`game`](game/src/main.rs) connects that to the hardware through two crates, so there's no `unsafe` code here:
[agb](https://agbrs.dev) starts the program and has its memory, and [gba](https://github.com/rust-console/gba) has the
screen, the buttons and the clock. agb's license is the MPL 2.0, which asks you to share changes to agb itself, not your
game.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Nintendo.
