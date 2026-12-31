//! Low Tide, a small game whose UI is written in Rune with HTML and CSS in it. README.md has the tour.
//!
//! [`markup`] and [`ui`] are the way to write a UI, and know nothing of the game: copy them. [`game`] is the game, in
//! Rust, and the files in `ui` are what's on the screen.

pub mod game;
pub mod markup;
pub mod ui;
