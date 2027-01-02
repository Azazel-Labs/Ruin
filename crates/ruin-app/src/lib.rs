//! A small API for making apps with Ruin, written once here and given to Python, Swift, Kotlin and Ruby by
//! [UniFFI](https://mozilla.github.io/uniffi-rs/).
//!
//! It's a [`Page`] of HTML and CSS: give it the values its markup reads, take the calls its markup makes, and either
//! open it in a window (`Page::run`) or pass it input and draw it yourself. Each language puts a thin layer of its own
//! on top, so that a page there feels like an ordinary object: `bindings/python/ruin` is Python's.
//!
//! An engine wants the C API instead (`ruin-capi`), which has all of Ruin.
//!
//! What's here is kept to what each language can have as its own: names, numbers, text, lists, records and errors. A
//! page stays on the thread that made it.

mod element;
mod page;
mod value;
#[cfg(feature = "window")]
mod window;

pub use element::Element;
pub use page::{Argument, Call, Edit, Function, Image, MouseButton, Origin, Page, Rect, Taken};
pub use value::{PageError, Value, find_row};
#[cfg(feature = "window")]
pub use window::Frame;

uniffi::setup_scaffolding!();

/// Ruin's version.
#[uniffi::export]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

#[cfg(test)]
mod tests;
