//! The periodic table in HTML and CSS: the page is compiled ahead of time (`build.rs`), laid out by `ruin-small`, and
//! drawn in black and white. `ti89` puts it on the TI-89.
#![no_std]
extern crate alloc;

pub mod app;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
pub mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
/// The Playdate's: that screen has a bit a pixel too.
#[path = "../../playdate/src/paint.rs"]
pub mod paint;
