//! A home dashboard on electronic paper, in HTML and CSS: the page is compiled ahead of time (`build.rs`), laid out by
//! `ruin-small`, drawn here in black and white, and sent to the panel only where it changed. `board` puts it on the
//! ESP32-C3, and `panel` is a panel that's only pretend, to try it with.
#![no_std]
extern crate alloc;

pub mod dashboard;
pub mod home;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
pub mod paint;
pub mod uc8179;
