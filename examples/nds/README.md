# Ruin on the Nintendo DS

A toy xylophone in HTML and CSS on both of the console's screens. The top one has the instrument
([`top.html`](pages/top.html)), and the touch screen has its tune ([`touch.html`](pages/touch.html)): tap notes in with
the stylus or draw a line of them, and the bars play them round and round. The D-pad and A do it too, and Start plays and
stops. It runs in the [melonDS](https://melonds.kuribo64.net) emulator, and hasn't run on the console itself yet.

![Both screens in the emulator: the stylus clears the grid and taps in four notes, each bar flashing as it sounds, Play goes round them, a line drawn across the grid adds four more, plus makes it faster, and the D-pad puts in a last one](xylophone.webp)

The whole of Ruin doesn't fit a console with 4 MB of memory and a 67 MHz chip that has no floating point, so the pages are
compiled ahead of time, as [Ruin on small devices](../small/README.md) says. The program is Ruin's own flexbox layout with
a small painter, 239 KB with everything in it. In the emulator the tune shows 60 pictures a second. Eight bars struck at
once take one picture longer, and the tune stays in time.

## Running it

You need Rust's parts for building the standard library:

```sh
rustup component add rust-src
cd examples/nds
./build.sh
```

The standard library for the console's chips isn't finished in Rust. CI builds with Rust 1.100.0, so if a newer one can't,
run `RUSTUP_TOOLCHAIN=1.100.0 ./build.sh` after installing that and its `rust-src`.

Open `out/xylophone.nds` in melonDS, which needs no files of Nintendo's for it. Or copy it to a flash card, or to a DSi or
3DS that runs homebrew: that's the part nobody has tried. The game has no Nintendo logo in it, so a console won't start
it as a game card of its own. On Windows, run the scripts in Git Bash.

## Checking it

| | |
|---|---|
| `cargo test` | Taps and presses at random for 3,000 pictures on your computer, and checks that drawing and laying out only what changed match doing all of it, that the stylus does what it should, that the pages look like Ruin's own pictures of them, and that each bar is in tune. |
| `./build.sh clippy` | Checks the programs for the console. |
| `./melonds.sh` | Fetches melonDS's source and builds its core. |
| `./play.sh` | Plays the game in melonDS with no window, does what [`tests/steps.txt`](tests/steps.txt) says, and compares every picture on both screens with those your computer draws. It listens too, for the right note. `SOUND=file` keeps what it heard. |

CI does the first two and builds the game for each change, and plays it every night.

The animation above is `FILM=out/film ./play.sh tests/film.txt`, then
`python ../../scripts/webp-anim.py out/film xylophone.webp --fps 30 --lossless --scale 2 --finger 6`.

`./build.sh times` makes a game that says how long each picture took to draw, to copy to the screens, and to work out, in
millionths of a second: `LOG=1 ./play.sh` shows them. The emulator guesses at the chip's cache, so a console will differ.

## How it's made

The pages can have [what small devices know](../small/README.md#a-page). What the xylophone does is Rust, in
[`src/app.rs`](src/app.rs), which knows nothing of the console: it gets the buttons and the stylus once a picture, and
says which bars are struck. [`src/screen.rs`](src/screen.rs) keeps which parts of a page have to be drawn again.

Each screen has a page of its own with a painter of its own, which is the [ESP32's](../esp32/src/paint.rs) in the
console's colors. The game draws in memory, a strip at a time, and copies what's new to the screens between two pictures,
so nothing is ever seen half drawn. The notes are worked out as it starts ([`src/sound.rs`](src/sound.rs)), so there are
no recordings in it.

The console has two chips, and each runs a program: [`game`](game/src/main.rs) is the faster one's, and
[`arm7`](arm7/src/main.rs) the other's, which reads the touch screen and plays the sounds.
[`examples/pack.rs`](examples/pack.rs) puts both in one file.

There's no `unsafe` code here: [libnds-oxide](https://github.com/homebrew-oxide/libnds-oxide), under the zlib license, has
the screens, the stylus and the sound. It isn't on crates.io, so the sample takes one version of it by its commit.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Nintendo.
