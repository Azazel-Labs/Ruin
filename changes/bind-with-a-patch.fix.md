**In Bevy and macroquad, `#[derive(Bind)]` compiles in a game that patches Ruin.** With `ruin` under `[patch.crates-io]` in the
game's `Cargo.toml`, the macro looked for a dependency that the game doesn't have.
