# Ruin {{version}} for macroquad

Pages written in HTML and CSS as your game's UI, on every platform macroquad runs on.

On Windows, double-click `setup.bat` and give it your game's folder, the one with its `Cargo.toml` in it. On a Mac or
Linux, run `./setup.sh path/to/your-game`. It copies the crate `macroquad_ruin` to `crates/macroquad_ruin` in your game
and adds it to your `Cargo.toml`. By hand it's the same: copy the folder `macroquad_ruin`, and `cargo add macroquad_ruin
--path` it.

The first time, it adds a page to start from: `cargo run --example first_page` in your game's folder. It's
`examples/first_page.rs`, which shows `assets/first_page.html`: press its button, and change the HTML while it runs.

If your page goes over the game, leave `html` and `body` without a background, as this one does: with one, even a see-through one,
the page keeps every click on the screen from the game. Give the background to the panels instead.

Emoji are drawn in Google's Noto Color Emoji, which is built in and takes 5 MB: `default-features = false`
leaves it out. Ship the font's license with your game: it's `crates/macroquad_ruin/ruin-emoji/OFL.txt`.

Ruin draws on the CPU here, which is slow without optimizations. This in your `Cargo.toml` keeps your dependencies fast
in a debug build:

```toml
[profile.dev.package."*"]
opt-level = 2
```

[Ruin in macroquad](https://github.com/Azazel-Labs/Ruin/blob/v{{version}}/examples/macroquad/README.md) says how to use
it.
