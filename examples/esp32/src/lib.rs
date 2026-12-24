//! A thermostat with a touchscreen, in HTML and CSS: the page is compiled ahead of time (`build.rs`), laid out by
//! `ruin-small`, and drawn here in the display's 16-bit colors. `board` puts it on the ESP32-C3.
#![no_std]
extern crate alloc;

pub mod app;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
pub mod paint;
