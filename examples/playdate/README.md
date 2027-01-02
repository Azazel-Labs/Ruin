# Ruin on the Playdate

A game's menu, written in HTML and CSS ([`page.html`](page.html)), on [Panic's Playdate](https://play.date): 400 by 240
black and white pixels, a D-pad, two buttons and a crank. The crank scrolls the list, the D-pad moves the focus and
changes settings, and A picks. It runs in Panic's simulator, and hasn't run on a Playdate yet.

![The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back](lantern-bay.webp)

The whole of Ruin doesn't fit a console like this, so the page is compiled ahead of time, as
[Ruin on small devices](../small/README.md) says. The program on the Playdate is Ruin's own flexbox layout with a small
painter that draws grays as dots, 66 KB with everything in it. It lays out and draws only what changed.

## Running it

You need the [Playdate SDK](https://play.date/dev/) and Rust's parts for building the standard library.
[`cargo xtask sdks`](../../CONTRIBUTING.md#the-sdks) says which of them you have:

```sh
rustup component add rust-src llvm-tools
cd examples/playdate
./build.sh
```

Open `target/LanternBay.pdx` in the simulator, or side-load it onto a Playdate. B shows how long each frame takes. On
Windows, run it in Git Bash.

## Looking into it

[`ruin-small-inspect`](../small/README.md#looking-into-it) shows what the menu draws again, why and how long it takes, in
a build that has the feature `inspect`. With no Playdate, a stand-in that plays by itself is one to look into:

```sh
cargo run --features inspect --example inspected
cargo run --manifest-path ../small/Cargo.toml -p ruin-small-inspect -- page.html 400x240 dots 127.0.0.1:7879
ruin inspect 127.0.0.1:7878
```

The game answers over the USB cable's serial port, to `msg state` and `msg screen`. Its library does so in the stand-in
below, and it builds for the Playdate's chip, but no Playdate has run it yet.

## Checking it

CI does all of this on each push, and none of it needs Panic's SDK:

| | |
|---|---|
| `cargo test` | Turns the crank and presses buttons, checks that drawing and laying out only what changed match doing all of it, and draws each step in `target/tmp`. |
| `python3 stand_in.py` | Loads the simulator's library into a stand-in for the Playdate and compares its screen with those pictures. Its first lines say what to build before. |
| `./device.sh` | Builds the program for the Playdate's chip, says how big it is, and checks that the Playdate can load it. |

Every night, GitHub also gets the SDK from Panic, packs the game, and plays it in Panic's simulator with
[`simulator.py`](simulator.py): the crank, the D-pad and A, comparing each screen with those same pictures.

The animation above is `simulator.py --film`, run as its first lines say, then
`python ../../scripts/webp-anim.py target/film lantern-bay.webp --fps 30 --lossless --scale 2`.

## How it's made

[`page.html`](page.html) can have [what small devices know](../small/README.md#a-page). What the menu does is Rust, in
[`src/app.rs`](src/app.rs). [`game`](game/src/lib.rs) connects it to the Playdate through
[crankstart](https://github.com/pd-rs/crankstart), so there's no `unsafe` code here.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Panic.
