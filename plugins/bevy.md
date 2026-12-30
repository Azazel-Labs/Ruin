# Ruin {{version}} for Bevy

Pages written in HTML and CSS as your game's UI, drawn on Bevy's own GPU device. It's for Bevy 0.20.

On Windows, double-click `setup.bat` and give it your game's folder, the one with its `Cargo.toml` in it. On a Mac or
Linux, run `./setup.sh path/to/your-game`. It copies the crate `bevy_ruin` to `crates/bevy_ruin` in your game and adds
it to your `Cargo.toml`. By hand it's the same: copy the folder `bevy_ruin`, and `cargo add bevy_ruin --path` it.

The first time, it adds a page to start from: `cargo run --example first_page --features bevy/file_watcher` in your game's
folder. It's `examples/first_page.rs`, which shows `assets/first_page.html`: press its button, and change the HTML while it runs.
The first build takes some minutes, for Bevy most of all.

If your page goes over the game, leave `html` and `body` without a background, as this one does: with one, even a see-through one,
the page keeps every click on the screen from the game. Give the background to the panels instead.

Emoji are drawn in Google's Noto Color Emoji, which is built in and takes 5 MB: `default-features = false`, with the other features you want named,
leaves it out. Ship the font's license with your game: it's `crates/bevy_ruin/ruin-emoji/OFL.txt`.

[Ruin in Bevy](https://github.com/Azazel-Labs/Ruin/blob/v{{version}}/examples/bevy/README.md) says how to use it.
