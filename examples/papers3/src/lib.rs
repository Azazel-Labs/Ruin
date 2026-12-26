//! A shopping list on the M5Stack PaperS3, in HTML and CSS, that scrolls under a finger though its screen is electronic
//! paper. The page is compiled ahead of time (`build.rs`), laid out by `ruin-small` and drawn here in black and white. The
//! panel has no controller of its own, so [`ink`] works out which way to push every dot of ink, 83 times a second, and
//! [`epd`] works its wires. `board` puts it on the device, and `panel` is a panel that's only pretend, to try it with.
#![no_std]
extern crate alloc;

pub mod app;
pub mod demo;
pub mod epd;
pub mod ink;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
pub mod paint;
pub mod screen;
