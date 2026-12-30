//! Five dice in HTML and CSS: the page is compiled ahead of time (`build.rs`), laid out by `ruin-small`, and drawn in
//! black and white. `board` puts it on the Flipper Zero.
#![no_std]
extern crate alloc;

pub mod app;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
/// The Playdate's: that screen has a bit a pixel too.
#[path = "../../playdate/src/paint.rs"]
pub mod paint;
