//! Pages in RNX (Rune + HTML), a language that mixes HTML with [Rune](https://rune-rs.github.io), a small language made for Rust, as
//! TSX mixes it with TypeScript. Its files end in `.rnx`. Needs the feature `rnx`.
//!
//! ```text
//! pub fn App({ name }) {
//!     let count = use_state(0);
//!     <main>
//!         <h1>Hello, {name}</h1>
//!         <button onclick={|| count.value += 1}>{count.value} clicks</button>
//!     </main>
//! }
//! ```
//!
//! [`App`] says what a page is made of: its files, the types of the app's own that they may use, and what its main
//! component, `App`, is given. Mounted on an element, it's a [`Ui`], which an app runs once a frame.
//!
//! ```
//! use ruin::Document;
//! use ruin::rnx::{App, Files};
//!
//! let files = Files::new("main.rnx", "pub fn App({ name }) { <h1>Hello, {name}</h1> }");
//! let mut doc = Document::new();
//! let body = doc.body().unwrap();
//! let mut ui = App::new(files).prop("name", "Ruin").mount(&mut doc, body);
//! assert_eq!(ui.problems(), "");
//! assert_eq!(doc.text_content(body), "Hello, Ruin");
//! # ui.frame(&mut doc);
//! ```
//!
//! Files on disk are read again when one is saved, and what the page remembers stays. A mistake leaves the page as it was,
//! and is shown over it in a debug build: see [`Ui::problems`].
//!
//! `docs/rnx.md` in the repository has the language, and `examples/rune` a game made with it. It's made of what any front
//! end has, [`reconcile`](crate::document::reconcile) and [`bind`](mod@crate::bind), and nothing of Ruin's knows it's there.

mod app;
mod background;
mod check;
#[doc(hidden)]
pub mod editor;
mod events;
mod files;
mod form;
mod format;
mod hooks;
mod markup;
mod node;
mod page;
mod program;
mod report;
mod tasks;
mod tell;
mod tree;
mod types;
mod ui;
mod value;

pub use app::App;
pub use background::background;
pub use files::Files;
pub use format::{WIDTH, format};
pub use ui::Ui;

pub use crate::__rnx_files as files;
