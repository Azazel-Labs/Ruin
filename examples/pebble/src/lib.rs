//! A watch's day in HTML and CSS on the Pebble Time 2: the page is compiled ahead of time (`build.rs`), laid out by
//! `ruin-small`, and drawn here in the watch's 64 colors. `glue` is what the watch's C code calls.
#![no_std]
extern crate alloc;

pub mod app;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
pub mod paint;
