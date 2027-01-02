//! A game's menu in HTML and CSS on the Analogue Pocket: the page is compiled ahead of time (`build.rs`), laid out by
//! `ruin-small`, and drawn in 16-bit colors. `glue` is what the program on the Pocket calls.
#![no_std]
extern crate alloc;

pub mod app;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
/// The ESP32's: openfpgaOS shows the same colors.
#[path = "../../esp32/src/paint.rs"]
pub mod paint;
pub mod script;
