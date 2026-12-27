# Ruin on the PS Vita

A game's "Where to?" screen in HTML and CSS: a row of postcards to swipe, or to go through with the D-pad. The one in the
middle is picked, and ✕ or a tap on the button sets sail for it and stamps it. It runs in the
[Vita3K](https://vita3k.org) emulator, and hasn't run on the console itself yet, so how fast it is there isn't known.

![The screen in the emulator: a finger swipes through the postcards, a voyage is stamped SAILED, and the D-pad goes on to a market on a raft](voyages.webp)

This is the whole of Ruin, not the [compiled pages of smaller devices](../small/README.md): scrolling that snaps, transitions,
shadows and SVG, read from HTML and CSS as the program starts.

## Running it

You need [VitaSDK](https://vitasdk.org) and [cargo-vita](https://github.com/vita-rust/cargo-vita):

```sh
cargo install cargo-vita
cd examples/vita
./build.sh
```

Rust's standard library for the console is built along with the program, which takes a nightly Rust.
[`game/rust-toolchain.toml`](game/rust-toolchain.toml) names one that works, and rustup gets it by itself.

Open `out/voyages.vpk` in Vita3K, or install it with VitaShell on a console that runs homebrew. Start ends it.

## Checking it

| | |
|---|---|
| `cargo test` | Plays the page on your computer by button and by touch, and checks that nothing is drawn while nothing happens, that a swipe draws no postcard again, and that Ruin understood everything in the pages. |
| `./build.sh clippy` | Checks the program for the console. |
| `./play.sh` | Plays the program in Vita3K on a screen of no one's (Linux), presses, taps and swipes what [`tests/steps.txt`](tests/steps.txt) says, and compares the screen after each step with Ruin's own picture. |

CI does the first two and builds the program for each change, and plays it every night.

The animation above is `FILM=out/pictures ./play.sh tests/film.txt`, then
`python ../../scripts/webp-anim.py out/pictures voyages.webp --fps 30 --quality 90`.

## How it's made

Ruin draws on the CPU here, and the console's CPU is a slow one for a screen this size. So it draws each postcard once, from
[a page of its own](card.html), and the graphics chip moves the pictures: a swipe costs Ruin only its layout and the few words
below the row.

[The page](page.html) still has a button for each postcard, with `appearance: host(postcard)`. That tells Ruin that the
program draws it, while its place, its size, the focus, the touch and the scrolling stay the page's.
[`src/lib.rs`](src/lib.rs) gives the page the buttons and the fingers, and says each frame where the postcards are. It knows
nothing of the console, so the tests run it on any computer.

[`game`](game/src/main.rs) is the program for the console. There's no `unsafe` code here:
[Rust's SDL](https://github.com/Rust-SDL2/rust-sdl2) has the screen, the touch panel and the buttons, over the SDL that comes
with VitaSDK. None of it is Sony's own.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Sony.
