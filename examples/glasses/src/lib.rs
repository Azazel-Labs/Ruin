//! A guide to five constellations in HTML and CSS, for glasses with a screen in them. The page is compiled ahead of time
//! (`build.rs`) and laid out by `ruin-small`. `ray-ban/` shows it on Meta Ray-Ban Display, and `g2/`, with the feature
//! `g2`, on the Even Realities G2.
extern crate alloc;

pub mod app;
/// Written by the page compiler. No program uses all of it.
#[allow(dead_code, clippy::all)]
mod page {
    include!(concat!(env!("OUT_DIR"), "/page.rs"));
}
/// The ESP32's, which draws boxes and letters a strip at a time.
#[path = "../../esp32/src/paint.rs"]
pub mod paint;
/// The four pictures that the G2's screen is made of.
#[cfg(feature = "g2")]
pub mod pictures;
pub mod sky;
#[cfg(target_arch = "wasm32")]
mod web;
