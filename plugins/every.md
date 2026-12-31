## Updating

Get the new release's bundle and run its setup on the same folder. It replaces the plugin's own files, takes away the
ones that are gone, and leaves everything else alone.

## What the setup does

It finds Rust {{rust}} or newer, or asks to install it from [rustup.rs](https://rustup.rs) (`--yes` says yes to all it
asks). Cargo, which comes with Rust, then gets [Ruin {{version}}](https://crates.io/crates/ruin/{{version}}) from
crates.io and builds it from source on your computer: nothing in this bundle is compiled already. The script itself is a
small Rust program with no dependencies, in `setup/src`.

Ruin is free to use in anything, with no credit asked for ([LICENSE](LICENSE)). [Notices.md](Notices.md) lists the
licenses of what it's made with, which a game you ship may have to name.
