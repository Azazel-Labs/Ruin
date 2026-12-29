//! A tea timer in HTML and CSS: the page is compiled ahead of time (`build.rs`), laid out by `ruin-small`, and drawn in
//! the display's 16-bit colors. `board` puts it on the Raspberry Pi Pico.
#![no_std]
extern crate alloc;

pub mod app;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
/// The ESP32's: that display takes the same colors, and that chip has no floating point of its own either.
#[path = "../../esp32/src/paint.rs"]
pub mod paint;
