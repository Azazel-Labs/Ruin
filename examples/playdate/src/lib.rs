//! A game's menu in HTML and CSS on the Playdate: the page is compiled ahead of time (`build.rs`), laid out by
//! `ruin-small`, and drawn here in black and white. `game` puts it on the device.
#![no_std]
extern crate alloc;

pub mod app;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
pub mod paint;
