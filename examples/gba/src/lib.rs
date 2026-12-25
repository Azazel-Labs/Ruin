//! A game's menu in HTML and CSS on the Game Boy Advance: the page is compiled ahead of time (`build.rs`), laid out by
//! `ruin-small`, and drawn here as the tiles the console's screen is made of. `game` puts them on the screen.
#![no_std]
extern crate alloc;

pub mod app;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
pub mod paint;
mod start;
pub mod tiles;
