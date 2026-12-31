- In Bevy and macroquad, the setup adds a page to start from: `cargo run --example first_page` in your game.
- In Bevy, `RuinPage::takes` has a page keep all of its input from the game and the pages behind it, as a window does, or none.
- In macroquad, several pages share the player's input: update the one in front first, and the others have what it left. A struct
  with `#[derive(Bind)]` is its page's values and handlers there too.
