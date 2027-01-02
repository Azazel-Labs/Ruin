//! What grade you need on the final, in HTML and CSS: the page is compiled ahead of time (`build.rs`), laid out by
//! `ruin-small`, and drawn in the screen's 16-bit colors. `glue` and `app` put it on the NumWorks calculator.
#![no_std]
extern crate alloc;

pub mod app;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
/// The ESP32's: that display takes the same colors.
#[path = "../../esp32/src/paint.rs"]
pub mod paint;
