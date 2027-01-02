//! Ruin pages in macroquad: HTML and CSS as a game's UI.
//!
//! ```no_run
//! use macroquad::prelude::*;
//! use macroquad_ruin::RuinPage;
//!
//! fn conf() -> Conf {
//!     Conf { window_title: "A game".to_owned(), high_dpi: true, ..Default::default() }
//! }
//!
//! #[macroquad::main(conf)]
//! async fn main() {
//!     let mut ui = RuinPage::load("hud.html").await.expect("the HUD");
//!     loop {
//!         for event in ui.update() {
//!             if event.activated() == Some("heal") {
//!                 ui.set_text("health", "100");
//!             }
//!         }
//!         if is_mouse_button_pressed(MouseButton::Left) && !ui.wants_pointer() {
//!             // The press is the game's.
//!         }
//!         clear_background(DARKBLUE);
//!         // Draw the game here.
//!         ui.draw();
//!         next_frame().await
//!     }
//! }
//! ```
//!
//! A [`RuinPage`] covers the screen, or a part of it. Ruin's CPU renderer draws it into a texture, only the parts that
//! change and only when they do, and macroquad draws the texture. So it's the same on every platform and graphics API
//! macroquad has, the web's WebGL 1 and phones too, and there are no shaders to compile.
//!
//! Once a frame, [`RuinPage::update`] gives the page the player's input and returns what they did to it, and
//! [`RuinPage::draw`] draws it over what's been drawn so far. [`RuinPage::wants_pointer`] and
//! [`RuinPage::wants_keyboard`] say when a press or a key was the page's and not the game's.
//!
//! With feature `inspector`, Ctrl+Shift+W (Alt+Shift+W on the web) opens Ruin's inspector over the page under the mouse:
//! what each element is, where its styles come from, what frames cost and why, and what one draws. Leave the feature out
//! of a game you ship.

mod event;
mod input;
mod inspect;
mod load;
mod page;
mod paint;
mod window;

pub use event::RuinEvent;
pub use input::PageInput;
pub use page::RuinPage;
#[cfg(feature = "derive")]
pub use ruin::bind;
pub use ruin::{self, Document, EventKind, FocusFrom, NodeId, Takes, User};
