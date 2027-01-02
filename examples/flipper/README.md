# Ruin on the Flipper Zero

A game of dice, written in HTML and CSS ([`page.html`](page.html)), for the [Flipper
Zero](https://flipperzero.one): a pocket tool whose screen is 128 by 64 pixels, each black or not. Roll five dice, keep the
ones you like, which come down onto the table, and roll the others twice more. Left and right go from die to die, up and
down between the dice and the button, OK keeps a die or rolls, and back leaves. A good hand buzzes.

It runs in an emulator, on the Flipper's own firmware, and hasn't run on a real one yet.

![A game of five dice in the emulator, in black on orange: they tumble and stop at two pairs, two of them are kept and come down onto the table, the others are rolled twice more, and a new game starts](five-dice.webp)

The whole of Ruin doesn't fit a chip like this, so the page is compiled ahead of time, as
[Ruin on small devices](../small/README.md) says. What's on the Flipper is Ruin's own flexbox layout with a small painter.
The firmware loads an app into the memory that it works in itself: this one's code, letters and page take 72 KB of it, and
26 KB stay free while it runs. Until a button is pressed the game waits without using the chip, so the battery lasts.

## Running it

You need a Flipper Zero with firmware 1.5 and a microSD card in it.

```sh
rustup target add thumbv7em-none-eabihf
cd examples/flipper/board
cargo build --release
```

`target/thumbv7em-none-eabihf/release/five-dice` is the app. Name it `five_dice.fap` and put it in `apps/Games` on the card,
with [qFlipper](https://flipperzero.one/update)'s file manager or a card reader. It's then under Apps, in Games.

## Checking it without a Flipper

| | |
|---|---|
| `cargo test` | Plays [`tests/steps.txt`](tests/steps.txt), a list of buttons to press, and then presses 3,000 buttons at random. It checks that laying out only what changed matches doing all of it, compares the page with Ruin's own picture of it, and draws the steps in `target/tmp`. CI does it. |
| `python3 emulator/check.py` | After `cargo test`, `cargo build --release` in `board`, and [`emulator/get.sh`](emulator/get.sh): plays the same in [FlipperEmu](https://github.com/KaraZajac/FlipperZeroEmu), which runs the firmware as it comes from the Flipper's maker, and compares each pixel with those pictures. Then it opens and closes the game twice more, to see that no memory is lost. It opens no window, and needs Linux or macOS. The nightly does it. |

The animation is `python3 emulator/check.py --film`, then
`python ../../scripts/webp-anim.py target/film five-dice.webp --fps 20 --lossless --scale 4`.

## How it's made

[`page.html`](page.html) can have [what small devices know](../small/README.md#a-page). How the game goes is Rust, in
[`src/app.rs`](src/app.rs). The painter is [the Playdate's](../playdate/src/paint.rs), as that screen has a bit a pixel too.
[`board`](board/src/main.rs) connects them to the firmware through
[flipper-platform](https://github.com/opetany93/flipper-platform-rs) and
[flipperzero](https://github.com/flipperzero-rs/flipperzero), so there's no `unsafe` code here.

This is a workspace of its own, so Ruin's crates never depend on it. It isn't made or endorsed by Flipper Devices.
